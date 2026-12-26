use super::*;
use crate::cup::{Cup, CupFormat};
use std::path::PathBuf;

type Podium = ([(u8, usize); 3], [Look; 8], [crate::kit::Kit; 8]);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum CupAction {
    Open,
    Begin,
    Next,
    Reset,
    Table,
    Cancel,
}

#[derive(Default)]
pub(super) struct Season {
    menu: Option<Cup>,
    owner: String,
    pub(super) naming: bool,
    pub(super) saved: bool,
    pub(super) confirm: bool,
    pub(super) table: bool,
    path: Option<PathBuf>,
    warning: String,
}
impl Season {
    fn open_mode(
        &mut self,
        format: CupFormat,
        name: &str,
        interactive: bool,
        field: crate::bots::Field,
    ) -> Result<(), String> {
        let computer = Some(field);
        self.confirm = false;
        self.table = false;
        if self.owner == name.to_lowercase()
            && self.menu.as_ref().is_some_and(|c| c.format == format)
        {
            if !self.saved {
                self.menu.as_mut().unwrap().computer = computer;
            }
            return Ok(());
        }
        *self = Self::default();
        self.owner = name.to_lowercase();
        if interactive {
            let file = self
                .owner
                .bytes()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            let dir = config()
                .and_then(|p| {
                    p.parent().map(|path| {
                        path.join(match format {
                            CupFormat::Slalom => "Weltcup-Slalom",
                            CupFormat::Downhill => "Weltcup-Schi",
                            CupFormat::Sled => "Weltcup",
                        })
                    })
                })
                .ok_or("Kein lokales Profil für den Weltcup gefunden.")?;
            let path = dir.join(file).with_extension("ki.cup");
            match Cup::load(&path) {
                Ok(mut cup)
                    if cup.field[0].name.to_lowercase() == self.owner && cup.computer.is_some() =>
                {
                    if format == CupFormat::Downhill {
                        cup.migrate_downhill();
                    }
                    if cup.format != format {
                        return Err("Der Spielstand gehört zu einer anderen Disziplin.".into());
                    }
                    self.menu = Some(cup);
                    self.saved = true;
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                _ => return Err("Spielstand nicht lesbar. Die Datei bleibt unverändert.".into()),
            }
            self.path = Some(path);
        }
        if self.menu.is_none() {
            self.menu = Some(Cup {
                format,
                computer,
                ..Cup::draw()
            });
        }
        Ok(())
    }
    fn save(&mut self, cup: &Cup) {
        self.menu = Some(cup.clone());
        self.saved = true;
        self.warning.clear();
        if let Some(path) = &self.path {
            if cup.save(path).is_err() {
                self.warning =
                    "Speichern fehlgeschlagen. Stand nur in dieser Sitzung verfügbar.".into();
            }
        }
    }
    fn archive(&mut self, field: crate::bots::Field) -> Result<(), String> {
        if let (Some(path), Some(cup)) = (&self.path, &self.menu) {
            let t = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default();
            cup.save(&path.with_extension(format!("{}.cup", t.as_nanos())))
                .map_err(|_| "Archiv konnte nicht geschrieben werden.")?;
        }
        self.saved = false;
        self.confirm = false;
        let computer = Some(field);
        self.menu = Some(Cup {
            format: self.menu.as_ref().unwrap().format,
            computer,
            ..Cup::draw()
        });
        Ok(())
    }
}

impl Game {
    pub(super) fn reopen_cup(&mut self) {
        if let Some(field) = self.season.menu.as_ref().and_then(|c| c.computer) {
            self.extras.field = field;
        }
        self.cup_action(CupAction::Open);
    }
    pub(super) fn cup_preview(&self) -> Option<(Track, Weather)> {
        if self.page != Page::Cup {
            return None;
        }
        self.season
            .menu
            .as_ref()
            .map(|cup| cup.event(cup.finished()))
    }
    pub(super) fn cup_session(&self) -> bool {
        self.session.as_ref().is_some_and(|n| n.cup.is_some())
    }
    pub(super) fn cup_action(&mut self, action: CupAction) {
        use CupAction::*;
        match action {
            Open if matches!(self.page, Page::Home | Page::Bots) => {
                match self.season.open_mode(
                    if self.track.is_slalom() {
                        CupFormat::Slalom
                    } else if self.sport == Sport::Schi {
                        CupFormat::Downhill
                    } else {
                        CupFormat::Sled
                    },
                    &self.name,
                    self.interactive,
                    self.extras.field,
                ) {
                    Ok(()) => self.go(Page::Cup),
                    Err(message) => self.error = message,
                }
            }
            Begin if self.page == Page::Cup && !self.season.confirm => {
                let Some(cup) = self.season.menu.clone().filter(|c| !c.finished()) else {
                    return;
                };
                let Some(field) = cup.computer else {
                    self.error = "Für diese Saison fehlt das KI-Feld.".into();
                    return;
                };
                match Session::computer(&self.name, field) {
                    Ok(n) => {
                        self.session = Some(n.with_look(self.look));
                        if let Err(e) = self.open_stage(cup) {
                            self.session = None;
                            self.error = e;
                        } else {
                            self.season
                                .save(self.session.as_ref().unwrap().cup.as_ref().unwrap());
                        }
                    }
                    Err(e) => self.error = e,
                }
            }
            Reset if self.page == Page::Cup && self.season.saved => {
                if self.season.confirm {
                    if let Err(e) = self.season.archive(self.extras.field) {
                        self.error = e;
                        return;
                    }
                } else {
                    self.season.confirm = true;
                }
                self.season.table = false;
                self.go(Page::Cup);
            }
            Cancel => {
                self.season.confirm = false;
                self.go(Page::Cup);
            }
            Next if self.page == Page::Results => {
                if let Some(cup) = self.session.as_ref().and_then(|n| n.cup.clone()) {
                    if let Err(e) = self.open_stage(cup) {
                        self.error = e;
                    }
                }
            }
            Table => {
                self.season.table = !self.season.table;
                self.buttons.clear();
                self.selected = 0;
            }
            _ => {}
        }
    }
    fn open_stage(&mut self, cup: Cup) -> Result<(), String> {
        let (track, w) = cup.event(false);
        let tune = self.garage.load(&self.name, track, w).tune;
        self.session.as_mut().unwrap().prepare_stage(cup, tune)?;
        track.activate();
        self.phase = Phase::Ready;
        self.season.table = false;
        self.go(Page::Waiting);
        Ok(())
    }
    pub(super) fn cup_finish(&mut self) {
        if let Some(cup) = self.session.as_ref().and_then(|n| n.cup.as_ref()) {
            self.season.save(cup);
        }
        self.season.table = false;
    }
}

pub(super) fn time(t: u32) -> String {
    if t == crate::cup::DNF {
        "DNF".into()
    } else if t == 0 {
        "–".into()
    } else {
        format!("{:02}:{:02},{:02}", t / 6000, t / 100 % 60, t % 100)
    }
}
fn trophy(c: &mut Canvas, x: f32, y: f32, s: f32) {
    let pt = |u: f32, v: f32| vec2(x + s * u, y + s * v);
    for side in [-1., 1.] {
        let mut last = pt(0.27 * side, 0.11);
        for j in 1..=12 {
            let t = std::f32::consts::PI * j as f32 / 12.;
            let next = pt((0.23 + 0.22 * t.sin()) * side, 0.28 - 0.18 * t.cos());
            c.line(last, next, 0.052 * s, GOLD, 1.);
            last = next;
        }
    }
    c.polygon(
        [pt(-0.32, 0.), pt(0.32, 0.), pt(0.21, 0.47), pt(-0.21, 0.47)],
        GOLD,
        1.,
    );
    c.polygon(
        [
            pt(-0.21, 0.46),
            pt(0.21, 0.46),
            pt(0.055, 0.63),
            pt(-0.055, 0.63),
        ],
        GOLD,
        1.,
    );
    c.polygon(
        [
            pt(-0.24, 0.04),
            pt(-0.16, 0.04),
            pt(-0.09, 0.46),
            pt(-0.15, 0.46),
        ],
        0xffedb5,
        1.,
    );
    c.rect(x - s * 0.045, y + s * 0.6, s * 0.09, s * 0.22, GOLD, 1.);
    c.rect(x - s * 0.21, y + s * 0.80, s * 0.42, s * 0.07, GOLD, 1.);
    c.rect(x - s * 0.28, y + s * 0.89, s * 0.56, s * 0.11, GOLD, 1.);
}

fn ranking(c: &mut Canvas, cup: &Cup, x: f32, y: f32, local: &str, race: Option<usize>) {
    if cup.slalom() {
        return slalom_cup::ranking(c, cup, x, y, local, race);
    }
    let mut order = cup.standings();
    if let Some(r) = race {
        order.sort_by_key(|&i| cup.race_time(i, r).unwrap_or(u32::MAX));
    }
    c.label("PL.", x, y, 16., ICE);
    c.label("FAHRER", x + 60., y, 16., ICE);
    if race.is_some() && cup.format == CupFormat::Downhill {
        c.right(0, "ZEIT", x + 441., y, 16., ICE);
        c.right(0, "PKT.", x + 537., y, 16., ICE);
    } else if race.is_some() {
        for (off, title) in [(348., "LAUF 1"), (456., "LAUF 2"), (537., "PKT.")] {
            c.right(0, title, x + off, y, 16., ICE);
        }
    } else {
        for (j, code) in [
            "KIT", "WEN", "GRÖ", "BOR", "GAP", "STM", "CRA", "BC", "KVI", "COR", "COU", "ZAU",
        ]
        .iter()
        .enumerate()
        {
            c.right(
                1,
                code,
                x + 218. + j as f32 * 30.5,
                y,
                15.,
                if j % 2 == 0 { WHITE } else { ICE },
            );
        }
    }
    c.right(0, "GESAMT", x + 627., y, 16., GOLD);
    for (j, i) in order.into_iter().enumerate() {
        let f = &cup.field[i];
        let yy = y + 43. + j as f32 * 44.;
        let me = f.name.to_lowercase() == local.to_lowercase();
        let rank = match race {
            Some(r) => cup.place(i, r),
            None => (cup.total(i) > 0).then(|| cup.rank(i)),
        };
        c.plate(
            x - 6.,
            yy - 30.,
            652.,
            40.,
            if me { 0x19547e } else { 0x122e48 },
            0.95,
        );
        c.plate(
            x - 6.,
            yy - 30.,
            5.,
            40.,
            if me { FIRE } else { f.look.marker(i as u8) },
            1.,
        );
        c.big(
            &rank.map_or("–".into(), |v| format!("{v:02}")),
            x + 8.,
            yy,
            27.,
            if rank == Some(1) { GOLD } else { WHITE },
        );
        c.fit(
            &f.name,
            x + 60.,
            yy,
            21.,
            if race.is_some() { 176. } else { 125. },
            WHITE,
        );
        if let Some(r) = race {
            let runs = cup.runs_per_race();
            for k in 0..runs {
                let t = f.times[runs * r + k];
                c.right(
                    0,
                    &time(t),
                    x + if runs == 1 {
                        441.
                    } else {
                        348. + 108. * k as f32
                    },
                    yy,
                    20.,
                    if t == crate::cup::DNF {
                        FIRE
                    } else if Some(t) == cup.race_time(i, r) {
                        MINT
                    } else {
                        ICE
                    },
                );
            }
            let p = cup.points(i, r);
            c.right(
                0,
                &if p > 0 { format!("+{p}") } else { "–".into() },
                x + 537.,
                yy,
                19.,
                WHITE,
            );
        } else {
            for r in 0..cup.tracks().len() {
                let p = cup.points(i, r);
                c.right(
                    0,
                    &if p > 0 { p.to_string() } else { "–".into() },
                    x + 218. + r as f32 * 30.5,
                    yy,
                    16.,
                    if p == 100 { MINT } else { ICE },
                );
            }
        }
        c.right(1, &cup.total(i).to_string(), x + 627., yy, 28., GOLD);
    }
}

impl Game {
    fn visible_cup(&self) -> Option<&Cup> {
        match self.page {
            Page::Cup => self.season.menu.as_ref(),
            Page::Results | Page::Waiting => self.session.as_ref()?.cup.as_ref(),
            _ => None,
        }
    }
    pub(super) fn awards(&self) -> Option<Podium> {
        let cup = self.visible_cup().filter(|c| c.finished())?;
        let mut winners = [(u8::MAX, 0); 3];
        let mut looks = [Look::default(); 8];
        for (place, id) in cup.standings().into_iter().take(3).enumerate() {
            if cup.total(id) > 0 {
                winners[place] = (id as u8, cup.rank(id) - 1);
                looks[id] = cup.field[id].look;
            }
        }
        let mut kits = [crate::kit::Kit::default(); 8];
        for (i, p) in cup.field.iter().enumerate() {
            kits[i] = p.kit;
        }
        (winners[0].0 != u8::MAX).then_some((winners, looks, kits))
    }
    pub(super) fn cup_screen(&mut self, c: &mut Canvas) {
        let Some(cup) = self.visible_cup().cloned() else {
            return;
        };
        let home = self.page == Page::Cup;
        let results = self.page == Page::Results;
        let finished = cup.finished();
        let stage = cup.current(results);
        let runs = cup.runs_per_race();
        let race = stage / runs;
        let (track, w) = cup.event(results);
        let track = track.info();
        let x = 65.;
        let y = (c.h - 810.) * 0.5;
        let local = self
            .session
            .as_ref()
            .and_then(Session::local)
            .map_or(&self.name, |p| &p.name);
        let total = if finished {
            !self.season.table
        } else {
            self.season.table
        };
        c.grad(0., 0., 725., c.h, DARK, 1., 0.955);
        c.grad(
            725.,
            0.,
            if finished { 96. } else { 214. },
            c.h,
            DARK,
            0.955,
            0.,
        );
        trophy(c, x + 17., y + 35., 32.);
        c.label(
            if cup.slalom() {
                "SLALOM    /    KI-WELTCUP"
            } else if ski() {
                "SCHI ALPIN    /    KI-WELTCUP"
            } else {
                "RODEL    /    KI-WELTCUP"
            },
            x + 53.,
            y + 59.,
            19.,
            GOLD,
        );
        c.right(
            0,
            if home {
                "SAISON"
            } else if results
                && cup.slalom()
                && stage % 2 == 1
                && cup.field[0].times[stage - 1] == crate::cup::DNF
            {
                "AUS IN LAUF 1"
            } else if results && self.r.out() {
                "STURZ   /   DNF"
            } else if results && cup.slalom() && cup.second_run() {
                "ZWISCHENSTAND"
            } else if results {
                "ERGEBNIS"
            } else {
                "VORBEREITUNG"
            },
            x + 632.,
            y + 59.,
            17.,
            ICE,
        );
        let title = if self.season.confirm && home {
            "NEUE SAISON?"
        } else if total {
            "GESAMTWERTUNG"
        } else if home && !finished {
            if cup.slalom() {
                "SLALOM-WELTCUP"
            } else {
                "KI-WELTCUP"
            }
        } else {
            track.town
        };
        let title = title.to_uppercase();
        let size = if title.len() > 13 { 75. } else { 84. };
        let scale = (637. / c.width(1, &title, size)).min(1.);
        c.big(&title, x - 3., y + 146., size * scale, WHITE);
        for r in 0..cup.tracks().len() {
            let width = 636. / cup.tracks().len() as f32;
            let px = x + r as f32 * width;
            let segment = (width - 3.) / runs as f32;
            for k in 0..runs {
                let idx = runs * r + k;
                c.plate(
                    px + k as f32 * segment,
                    y + 168.,
                    segment - 2.,
                    6.,
                    if idx < cup.done {
                        MINT
                    } else if idx == cup.done {
                        FIRE
                    } else {
                        0x31516a
                    },
                    1.,
                );
            }
        }
        if home && self.season.confirm {
            c.label(
                "Der bisherige Stand wird als Datei archiviert.",
                x,
                y + 253.,
                26.,
                WHITE,
            );
            c.label(
                &format!(
                    "Die neue Saison beginnt in {}.",
                    cup.tracks()[0].info().town
                ),
                x,
                y + 293.,
                23.,
                ICE,
            );
            self.button(
                c,
                Act::Cup(CupAction::Cancel),
                "ABBRECHEN",
                "ESC",
                x,
                y + 651.,
                260.,
                58.,
            );
            self.button(
                c,
                Act::Cup(CupAction::Reset),
                "ARCHIVIEREN & NEU",
                "",
                x + 279.,
                y + 651.,
                349.,
                58.,
            );
            return;
        }
        let status = if total {
            format!(
                "{} VON {} RENNEN GEWERTET",
                cup.completed_races(),
                cup.tracks().len()
            )
        } else if home && !finished && runs == 1 {
            format!("RENNKALENDER     /     {} ABFAHRTEN", cup.tracks().len())
        } else if home && !finished {
            format!(
                "RENNKALENDER     /     {} ORTE     ·     {} LÄUFE",
                cup.tracks().len(),
                cup.runs()
            )
        } else if runs == 1 {
            format!("{}   /   {}", track.name, w.title()).to_uppercase()
        } else {
            format!(
                "{}   /   {}   /   LAUF {} VON 2",
                track.name,
                w.title(),
                stage % 2 + 1
            )
            .to_uppercase()
        };
        c.fit(&status, x, y + 214., 20., 636., ICE);
        if total || results || finished {
            ranking(c, &cup, x, y + 255., local, (!total).then_some(race));
        } else if home {
            for (i, t) in cup.tracks().iter().enumerate() {
                let rows = cup.tracks().len().div_ceil(2);
                let yy = y + 230. + (i % rows) as f32 * 62.;
                let left = x + (i / rows) as f32 * 322.;
                let info = t.info();
                let active = i == race;
                let col = if active {
                    FIRE
                } else if i < race {
                    MINT
                } else {
                    0x5888aa
                };
                c.plate(
                    left,
                    yy,
                    312.,
                    58.,
                    if active { 0x19547e } else { 0x102f4b },
                    0.98,
                );
                c.plate(left, yy, 5., 58., col, 1.);
                c.big(
                    &format!("{:02}", i + 1),
                    left + 14.,
                    yy + 40.,
                    32.,
                    if active { WHITE } else { ICE },
                );
                c.fit(
                    &info.town.to_uppercase(),
                    left + 57.,
                    yy + 25.,
                    21.,
                    163.,
                    WHITE,
                );
                c.fit(info.name, left + 58., yy + 47., 17., 148., ICE);
                garage::symbol(c, vec2(left + 275., yy + 18.), cup.plan[i]);
                let state = if active && runs == 2 {
                    if stage % 2 == 0 {
                        "L1"
                    } else {
                        "L2"
                    }
                } else if i < race {
                    "OK"
                } else {
                    ""
                };
                c.right(
                    0,
                    state,
                    left + 248.,
                    yy + 24.,
                    15.,
                    if active { GOLD } else { MINT },
                );
                c.right(0, cup.plan[i].title(), left + 295., yy + 47., 16., WHITE);
            }
        } else if cup.slalom() && cup.second_run() {
            if let Some(n) = &self.session {
                slalom_cup::start_list(c, &cup, n, x, y + 255.);
            }
        } else if let Some(n) = &self.session {
            c.label(
                &format!("STARTFELD     {} / 8", n.players.len()),
                x,
                y + 255.,
                17.,
                ICE,
            );
            c.right(
                0,
                "GLEITEN  /  GRIFF  /  STABILITÄT",
                x + 475.,
                y + 255.,
                15.,
                ICE,
            );
            // Im Weltcup ist der eigene Start immer der letzte.
            for (j, p) in n.players[1..].iter().chain(&n.players[..1]).enumerate() {
                let yy = y + 297. + j as f32 * 44.;
                c.plate(
                    x,
                    yy - 30.,
                    634.,
                    40.,
                    if p.id == n.me { 0x19547e } else { 0x122e48 },
                    0.96,
                );
                c.plate(x, yy - 30., 6., 40., p.look.marker(p.id), 1.);
                c.fit(&p.name, x + 22., yy, 21., 189., WHITE);
                c.label(
                    if p.id == n.me { "DU" } else { "KI" },
                    x + 217.,
                    yy,
                    16.,
                    ICE,
                );
                let [a, b, d] = p.tune.bytes();
                c.right(
                    0,
                    &format!("{a}   /   {b}   /   {d}"),
                    x + 444.,
                    yy,
                    19.,
                    WHITE,
                );
                c.right(
                    0,
                    if p.editing { "RÜSTET" } else { "BEREIT" },
                    x + 614.,
                    yy,
                    16.,
                    if p.editing { GOLD } else { MINT },
                );
            }
        }
        let foot = y + 652.;
        let right = c.w - 579.;
        let bottom = c.h - 209.;
        if finished {
            let winners = cup
                .standings()
                .into_iter()
                .filter(|&i| cup.total(i) > 0 && cup.rank(i) == 1)
                .map(|i| cup.field[i].name.as_str())
                .collect::<Vec<_>>()
                .join("  /  ");
            c.plate(right, y + 56., 510., 107., DARK, 0.94);
            trophy(c, right + 57., y + 81., 54.);
            c.label("WELTCUPSIEG", right + 112., y + 96., 17., GOLD);
            c.fit(
                if winners.is_empty() {
                    "Keine gültige Zeit"
                } else {
                    &winners
                },
                right + 112.,
                y + 139.,
                34.,
                367.,
                WHITE,
            );
        } else if home {
            c.plate(right, bottom, 516., 149., DARK, 0.93);
            c.plate(right, bottom, 6., 149., GOLD, 1.);
            c.big(
                if runs == 1 {
                    "EIN LAUF PRO ABFAHRT"
                } else {
                    "ZWEI LÄUFE PRO RENNEN"
                },
                right + 31.,
                bottom + 48.,
                38.,
                WHITE,
            );
            c.label(
                match cup.format {
                    CupFormat::Slalom => "Beide Zeiten inklusive Torstrafen zählen.",
                    CupFormat::Downhill => "Deine Zeit inklusive Torstrafen zählt.",
                    CupFormat::Sled => "Die bessere Zeit inklusive Strafen zählt.",
                },
                right + 31.,
                bottom + 85.,
                21.,
                WHITE,
            );
            c.label(
                "Du startest als Letzter und hast die Piste für dich.",
                right + 31.,
                bottom + 120.,
                19.,
                ICE,
            );
        } else if results {
            c.plate(right, bottom, 516., 149., DARK, 0.94);
            c.plate(right, bottom, 6., 149., GOLD, 1.);
            c.label("ALS NÄCHSTES", right + 34., bottom + 36., 17., GOLD);
            let (next, w) = cup.event(false);
            let town = next.info().town.to_uppercase();
            let scale = (459. / c.width(1, &town, 48.)).min(1.);
            c.big(&town, right + 31., bottom + 88., 48. * scale, WHITE);
            c.fit(
                &if runs == 1 {
                    format!("{}    /    {}", next.info().name, w.title())
                } else {
                    format!(
                        "{}    /    {}    /    Lauf {}",
                        next.info().name,
                        w.title(),
                        cup.done % 2 + 1
                    )
                },
                right + 31.,
                bottom + 123.,
                21.,
                459.,
                ICE,
            );
        }
        let mut hint = String::new();
        if home {
            if !finished {
                self.button(
                    c,
                    Act::Cup(CupAction::Begin),
                    if self.season.saved {
                        "FORTSETZEN"
                    } else {
                        "ZUM AUFTAKT"
                    },
                    "ENTER",
                    x,
                    foot,
                    385.,
                    58.,
                );
            }
            if self.season.saved {
                self.button(
                    c,
                    Act::Cup(CupAction::Reset),
                    "NEUE SAISON",
                    "",
                    x + if finished { 0. } else { 401. },
                    foot,
                    234.,
                    58.,
                );
            }
            if let Some(field) = cup.computer {
                hint = format!(
                    "{}    ·    {}    ·    Fahrer ändern [N]",
                    self.name,
                    field.label()
                );
            }
        } else if results {
            if finished {
                self.button(c, Act::Back, "HAUPTMENÜ", "ESC", x, foot, 280., 58.);
                hint = "Saison abgeschlossen.".into();
            } else {
                self.button(
                    c,
                    Act::Cup(CupAction::Next),
                    if cup.second_run() {
                        "ZUM ZWEITEN LAUF"
                    } else {
                        "NÄCHSTES RENNEN"
                    },
                    "ENTER",
                    x,
                    foot,
                    414.,
                    58.,
                );
                hint = if cup.slalom() && cup.second_run() {
                    "Zwischenstand inklusive Strafen. Die KI fährt vor dir."
                } else {
                    "Stand gespeichert. Mit Esc kannst du die Saison unterbrechen."
                }
                .into();
            }
        } else if let Some(n) = &self.session {
            c.plate(right, bottom + 23., 516., 126., DARK, 0.93);
            c.label("KI-GEGNER", right + 31., bottom + 61., 17., ICE);
            c.fit(
                &n.computer.label(),
                right + 31.,
                bottom + 94.,
                24.,
                456.,
                WHITE,
            );
            c.fit(
                "P   Abstimmung     ·     R   Werkstatt",
                right + 31.,
                bottom + 126.,
                18.,
                459.,
                ICE,
            );
            self.button(c, Act::Start, "LAUF STARTEN", "ENTER", x, foot, 373., 58.);
            self.garage_badge(c);
        }
        if !self.season.warning.is_empty() {
            hint.clone_from(&self.season.warning);
        }
        if !hint.is_empty() {
            c.fit(
                &hint,
                x,
                y + 633.,
                18.,
                645.,
                if self.season.warning.is_empty() {
                    ICE
                } else {
                    GOLD
                },
            );
        }
        if !home || self.season.saved {
            self.button(
                c,
                Act::Cup(CupAction::Table),
                if total {
                    if finished || results {
                        "LAUFZEITEN"
                    } else if home {
                        "KALENDER"
                    } else {
                        "STARTFELD"
                    }
                } else {
                    "GESAMTWERTUNG"
                },
                "G",
                x,
                y + 732.,
                302.,
                42.,
            );
        }
        if !finished || home {
            self.button(
                c,
                Act::Back,
                if home { "ZURÜCK" } else { "VERLASSEN" },
                "ESC",
                x + 405.,
                y + 732.,
                229.,
                42.,
            );
        }
    }
}

impl Game {
    // Durchläuft die lokale KI-Saison, ohne das Benutzerprofil zu ändern.
    pub fn preview_cup(&mut self, c: &mut Canvas, mut capture: impl FnMut(&View, &Canvas, &str)) {
        assert!(!self.interactive);
        self.name = "Mira".into();
        self.draw(c);
        capture(&self.view, c, "Start");
        self.extras.field = crate::bots::Field { count: 3, level: 1 };
        self.key(Key::KeyW, None);
        let mut cup = self.season.menu.clone().unwrap();
        cup.plan = [
            Weather::Ice,
            Weather::Sunny,
            Weather::Snow,
            Weather::Night,
            Weather::Alpine,
            Weather::Powder,
            Weather::Fog,
            Weather::Sunny,
            Weather::Powder,
            Weather::Alpine,
            Weather::Snow,
            Weather::Ice,
        ];
        self.season.menu = Some(cup.clone());
        self.draw(c);
        capture(&self.view, c, "Kalender");
        let runs = cup.runs();
        let slalom = cup.slalom();
        self.key(Key::Enter, None);
        for run in 0..runs {
            assert!(self.phase == Phase::Ready);
            assert_eq!(
                self.active_course(),
                cup.tracks()[run / cup.runs_per_race()]
            );
            assert_eq!(self.session.as_ref().unwrap().players.len(), 4);
            self.draw(c);
            if run == 0 {
                capture(&self.view, c, "Vorbereitung");
            }
            if slalom && run == 1 {
                capture(&self.view, c, "Startliste");
            }
            if run == 0 {
                self.key(Key::KeyP, None);
                self.draw(c);
                capture(&self.view, c, "Abstimmung");
                self.key(Key::KeyE, None);
                self.key(Key::Enter, None);
            }
            self.draw(c);
            self.key(Key::Enter, None);
            assert_eq!(self.phase, Phase::Countdown);
            for tick in 0..7000 {
                let ctrl = self.active_setup().during(|| autopilot(&self.r));
                self.update(0.05, ctrl);
                if slalom && run == 1 && tick == 70 {
                    self.draw(c);
                    capture(&self.view, c, "Startfolge");
                }
                if run == 0 && tick == 240 {
                    self.draw(c);
                    capture(&self.view, c, "Lauf");
                }
                if self.phase == Phase::Results && self.view.runout.is_none() {
                    break;
                }
            }
            assert_eq!(self.phase, Phase::Results);
            let cup = self.session.as_ref().unwrap().cup.as_ref().unwrap();
            assert_eq!(cup.done, run + 1);
            assert!(cup.field.iter().all(|f| f.times[run] > 0));
            self.draw(c);
            if run == 0 {
                capture(&self.view, c, "Erster");
            }
            if run == 1 {
                capture(&self.view, c, "Zweiter");
            }
            if run == 7 {
                self.key(Key::KeyG, None);
                self.draw(c);
                capture(&self.view, c, "Stand");
            }
            if run + 1 < runs {
                self.key(Key::Enter, None);
            } else {
                capture(&self.view, c, "Finale");
                self.key(Key::KeyG, None);
                self.draw(c);
                capture(&self.view, c, "Zeiten");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slalom_cup_with_three_bots_reaches_the_final() {
        Sport::Schi.during(|| {
            Track::Levi.during(|| {
                let mut game = Game::new(false);
                let mut c = Canvas::new(1440, 810);
                game.preview_cup(&mut c, |_, _, _| {});
                let cup = game.season.menu.clone().unwrap();
                assert!(cup.slalom() && cup.finished());
                assert_eq!(cup.done, 14);
                assert_eq!(Cup::decode(&cup.encode()), Some(cup.clone()));
                for i in 0..4 {
                    assert!(cup.total(i) > 0);
                }
                game.key(Key::Escape, None);
                assert_eq!(game.active_course(), Track::Levi);
                assert!(!course::second_run());
            })
        });
    }

    #[test]
    fn sled_cup_awards_a_podium_and_can_restart() {
        Track::Streif.during(|| {
            let mut game = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            game.preview_cup(&mut c, |_, _, _| {});
            let standings = game.season.menu.clone().unwrap();
            assert!(standings.finished());
            assert_eq!(standings.field.len(), 4);
            assert!(standings
                .standings()
                .iter()
                .all(|&id| standings.total(id) > 0));
            assert_eq!(
                game.awards()
                    .unwrap()
                    .0
                    .iter()
                    .filter(|(id, _)| *id != u8::MAX)
                    .count(),
                3
            );
            game.key(Key::Escape, None);
            assert_eq!(game.active_course(), Track::Streif);
            assert_eq!(game.active_setup(), Setup::default());
            game.key(Key::KeyW, None);
            assert_eq!(game.season.menu, Some(standings.clone()));
            game.cup_action(CupAction::Reset);
            game.key(Key::Escape, None);
            assert_eq!(game.season.menu, Some(standings));
            assert!(!game.season.confirm);
            game.cup_action(CupAction::Reset);
            game.cup_action(CupAction::Reset);
            assert_eq!(game.season.menu.as_ref().unwrap().done, 0);
            assert!(!game.season.saved);
        })
    }

    #[test]
    fn ski_cup_goes_straight_to_wengen_and_finishes_after_twelve_runs() {
        Sport::Schi.during(|| {
            Track::Streif.during(|| {
                let mut game = Game::new(false);
                let mut canvas = Canvas::new(1440, 810);
                game.preview_cup(&mut canvas, |_, _, _| {});
                let cup = game.season.menu.as_ref().unwrap();
                assert_eq!(cup.format, CupFormat::Downhill);
                assert_eq!(cup.done, course::ALL.len());
                assert!(cup.finished());
                assert!(cup
                    .field
                    .iter()
                    .all(|f| f.times[course::ALL.len()..].iter().all(|&t| t == 0)));
                assert_eq!(Cup::decode(&cup.encode()).as_ref(), Some(cup));
                assert!(game.awards().is_some());
                game.key(Key::Escape, None);
                game.key(Key::KeyW, None);
                game.cup_action(CupAction::Reset);
                game.cup_action(CupAction::Reset);
                assert_eq!(game.season.menu.as_ref().unwrap().runs_per_race(), 1);
            })
        });
    }

    fn second_run(first: u32) -> Game {
        let mut game = Game::new(false);
        let field = crate::bots::Field { count: 2, level: 1 };
        game.extras.field = field;
        game.cup_action(CupAction::Open);
        let cup = game.season.menu.as_mut().unwrap();
        cup.register(&game.name, game.look).unwrap();
        for i in 0..field.count {
            cup.register(field.name(i), field.look(i)).unwrap();
        }
        cup.finish([first, 4200, 4300, 0, 0, 0, 0, 0]);
        game.cup_action(CupAction::Begin);
        game.act(Act::Start);
        game
    }

    #[test]
    fn second_run_pause_and_fast_forward_preserve_personal_time() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                let mut g = second_run(4100);
                for _ in 0..14 {
                    g.update(0.25, Input::default());
                }
                assert_eq!(g.phase, Phase::Racing);
                assert!((g.r.time - 0.5).abs() < 0.02);
                let elapsed = g.r.time;
                let other = g.session.as_ref().unwrap().players[2].rider.time;
                assert!(g.session.as_ref().unwrap().players[2].rider.done());
                g.key(Key::Escape, None);
                assert!(g.page == Page::Pause);
                g.update(1.0, Input::default());
                assert_eq!(g.r.time, elapsed);
                assert_eq!(g.session.as_ref().unwrap().players[2].rider.time, other);
                g.key(Key::Escape, None);
                g.update(0.25, Input::default());
                assert!((g.r.time - 0.75).abs() < 0.02);
                let player = &mut g.session.as_mut().unwrap().players[0].rider;
                player.s = course::length();
                player.time = 42.5;
                player.penalty = 2.;
                g.update(STEP, Input::default());
                assert!(g.r.finished());
                g.key(Key::KeyR, None);
                assert!(g.r.finished());
                g.key(Key::Enter, None);
                g.update(STEP, Input::default());
                assert_eq!(g.phase, Phase::Results);
                let cup = g.season.menu.as_ref().unwrap();
                assert_eq!(cup.done, 2);
                assert_eq!(cup.race_time(0, 0), Some(8550));
                assert!(cup.field.iter().all(|p| p.times[1] > 0));
                course::set_second_run(false);
            })
        });
    }

    #[test]
    fn nonstarter_in_second_run_gets_no_time_or_points() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                let mut g = second_run(crate::cup::DNF);
                for _ in 0..14 {
                    g.update(0.25, Input::default());
                }
                assert_eq!(g.phase, Phase::Results);
                assert_eq!(g.r.time, 0.);
                let cup = g.season.menu.as_ref().unwrap();
                assert_eq!(cup.done, 2);
                assert_eq!(cup.field[0].times[1], crate::cup::DNF);
                assert_eq!(cup.race_time(0, 0), None);
                assert_eq!(cup.points(0, 0), 0);
                assert!(cup.field.iter().all(|p| p.times[1] > 0));
                course::set_second_run(false);
            })
        });
    }

    #[test]
    fn cup_tuning_has_no_time_limit_and_keeps_the_calendar() {
        Track::Lauberhorn.during(|| {
            let mut g = Game::new(false);
            g.cup_action(CupAction::Open);
            g.cup_action(CupAction::Begin);
            let race = g.active_course();
            let weather = g.active_setup().weather;
            g.key(Key::KeyT, None);
            assert!(g.page == Page::Waiting);
            g.key(Key::KeyP, None);
            g.key(Key::KeyZ, None);
            for _ in 0..610 {
                g.update(0.1, Input::default());
            }
            assert!(g.page == Page::Garage);
            assert_eq!(
                (g.active_course(), g.active_setup().weather),
                (race, weather)
            );
            g.key(Key::Digit5, None);
            g.key(Key::Enter, None);
            assert_eq!(g.active_setup().tune, crate::weather::PRESETS[4].1);
            assert!(g.page == Page::Waiting);
            g.act(Act::Start);
            assert_eq!(g.phase, Phase::Countdown);
        })
    }
}
