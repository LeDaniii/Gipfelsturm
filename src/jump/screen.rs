use super::*;
use crate::{
    ui::{Canvas, DARK, FIRE, GOLD, ICE, MINT, WHITE},
    view::View,
};
use glam::vec2;

const BLUE: u32 = 0x143956;

impl Jump {
    fn hud(&self, c: &mut Canvas) {
        let r = self.run;
        let h = self.hill;
        let w = c.w;
        let x = w * 0.5;
        let y = c.h - 137.;
        c.plate(42., 34., 335., 87., DARK, 0.9);
        c.plate(42., 34., 6., 87., FIRE, 1.);
        c.big(h.name(), 69., 83., 46., WHITE);
        c.right(0, &format!("HS {:.0}", h.hs()), 359., 80., 21., MINT);
        c.label(
            &format!("{}    /    {}. DG", h.sport(), self.round + 1),
            67.,
            109.,
            18.,
            ICE,
        );
        c.plate(w - 354., 34., 293., 87., DARK, 0.9);
        c.right(
            1,
            &format!("{:.1} km/h", r.velocity() * 3.6),
            w - 76.,
            82.,
            43.,
            WHITE,
        );
        c.right(
            0,
            &format!(
                "{}  {:.1} m/s",
                if r.wind >= 0. {
                    "AUFWIND"
                } else {
                    "RÜCKENWIND"
                },
                r.wind.abs()
            ),
            w - 75.,
            108.,
            18.,
            if r.wind >= 0. { MINT } else { GOLD },
        );
        c.plate(x - 273., y, 533., 104., DARK, 0.93);
        let label = |c: &mut Canvas, txt: &str, col| c.mid(1, txt, x, y + 43., 36., col);
        let hint = |c: &mut Canvas, txt: &str| c.mid(0, txt, x, y + 82., 21., ICE);
        let gauge = |c: &mut Canvas, pos: f32, lo: f32, hi: f32| {
            let a = x - 213.;
            c.rect(a, y + 68., 426., 10., 0x476483, 1.);
            c.rect(a + 426. * lo, y + 68., 426. * (hi - lo), 10., MINT, 1.);
            c.plate(
                a + pos.clamp(0., 1.) * 426. - 4.,
                y + 59.,
                6.,
                28.,
                WHITE,
                1.,
            );
        };
        match r.stage {
            Stage::Gate => {
                label(
                    c,
                    &format!("{}     BEREIT AM BALKEN", (-r.time).ceil() as i32),
                    WHITE,
                );
                hint(c, "W  Hocke halten       C  Flugkamera");
            }
            Stage::Inrun if r.s < -24. => {
                label(
                    c,
                    if r.tuck > 0.85 {
                        "TIEFE HOCKE"
                    } else {
                        "W   IN DIE HOCKE"
                    },
                    if r.tuck > 0.85 { MINT } else { WHITE },
                );
                hint(c, &format!("Noch {:.0} m bis zum Absprung", -r.s));
            }
            Stage::Inrun => {
                label(
                    c,
                    if r.pop.is_some() {
                        "ABSPRUNG"
                    } else {
                        "LEER   ABSPRINGEN"
                    },
                    if (-5.5..=0.).contains(&r.s) {
                        MINT
                    } else {
                        WHITE
                    },
                );
                gauge(c, 1. + r.s / 24., 0.77, 0.99);
            }
            Stage::Air => {
                c.plate(43., 139., 208., 68., DARK, 0.88);
                c.big(&format!("{:.1} m", h.distance(r.s)), 65., 190., 48., WHITE);
                if r.air < 1.6 {
                    let q = r.pop.unwrap_or_default();
                    c.plate(44., 215., 205., 43., DARK, 0.88);
                    c.mid(
                        1,
                        if q > 0.89 {
                            "PERFEKT!"
                        } else if q > 0.55 {
                            "GUTER ABSPRUNG"
                        } else if r.pop.is_none() {
                            "ZU SPÄT"
                        } else {
                            "ZU FRÜH"
                        },
                        148.,
                        245.,
                        25.,
                        if q > 0.55 { MINT } else { GOLD },
                    );
                }
                if r.eta < 1.35 || r.tele.is_some() {
                    label(
                        c,
                        if r.tele.is_some() {
                            if r.telemark() {
                                "TELEMARK"
                            } else {
                                "TIMING VERPASST"
                            }
                        } else {
                            "LEER   TELEMARK"
                        },
                        if r.telemark() || r.tele.is_none() && r.eta <= 0.56 {
                            MINT
                        } else {
                            WHITE
                        },
                    );
                    gauge(c, 1. - r.eta / 1.35, 1. - 0.56 / 1.35, 1. - 0.055 / 1.35);
                } else {
                    label(
                        c,
                        "A     BALANCE     D",
                        if r.lean.abs() > 0.68 { GOLD } else { WHITE },
                    );
                    gauge(c, 0.5 + 0.4 * r.lean, 0.40, 0.60);
                }
            }
            Stage::Out | Stage::Done => {
                let z = r.result;
                let landing = if z.crash {
                    "STURZ"
                } else if z.telemark {
                    "TELEMARK"
                } else {
                    "PARALLEL"
                };
                label(
                    c,
                    &format!("{}      {:.1} m", landing, z.meters),
                    if z.crash { FIRE } else { MINT },
                );
                hint(
                    c,
                    &format!(
                        "Haltung {:.1}     Wind {:+.1}     {:.1} Punkte",
                        z.style, z.wind, z.points
                    ),
                );
            }
        }
        c.plate(43., c.h - 68., 180., 35., DARK, 0.82);
        c.mid(
            0,
            if self.side {
                "[C]  TV-ANSICHT"
            } else {
                "[C]  VERFOLGER"
            },
            137.,
            c.h - 44.,
            17.,
            WHITE,
        );
    }
}

impl Jump {
    pub fn draw(&mut self, c: &mut Canvas, v: &mut View, reduced: bool) {
        c.v.clear();
        self.buttons.clear();
        self.render(v, c.w / c.h, reduced);
        match self.page {
            Page::Run | Page::Pause => self.hud(c),
            _ => self.menu(c),
        }
        if self.page == Page::Pause || self.quit {
            let x = (c.w - 470.) * 0.5;
            let y = (c.h - 330.) * 0.5;
            c.rect(0., 0., c.w, c.h, DARK, 0.65);
            c.plate(x - 42., y, 515., 330., DARK, 0.98);
            c.big(
                if self.quit { "LAN VERLASSEN?" } else { "PAUSE" },
                x + 4.,
                y + 80.,
                65.,
                WHITE,
            );
            if self.quit {
                c.label("Der Durchgang läuft weiter.", x + 6., y + 134., 22., ICE);
                self.button(
                    c,
                    Key::Escape,
                    "WEITER   [ESC]",
                    [x, y + 168., 432., 56.],
                    FIRE,
                );
                self.button(
                    c,
                    Key::Enter,
                    "VERLASSEN   [ENTER]",
                    [x, y + 236., 432., 56.],
                    BLUE,
                );
            } else {
                for (i, (key, label)) in [
                    (Key::Enter, "WEITER   [ENTER]"),
                    (Key::KeyR, "SPRUNG NEU   [R]"),
                    (Key::KeyQ, "ZUR AUSWAHL   [Q]"),
                ]
                .into_iter()
                .enumerate()
                {
                    self.button(
                        c,
                        key,
                        label,
                        [x, y + 106. + i as f32 * 65., 432., 55.],
                        if i == 0 { FIRE } else { BLUE },
                    );
                }
            }
        }
    }
    fn button(&mut self, c: &mut Canvas, key: Key, txt: &str, rect: [f32; 4], color: u32) {
        let [x, y, w, h] = rect;
        let a = vec2(x, y);
        let b = a + vec2(w, h);
        let hover = self.cursor.cmpge(a).all() && self.cursor.cmple(b).all();
        self.buttons.push((key, a, b));
        c.plate(x, y, w, h, if hover { 0x2873a2 } else { color }, 1.);
        if hover {
            c.plate(x, y, 5., h, MINT, 1.);
        }
        let px = (h * 0.52).min(33.);
        c.mid(1, txt, x + w * 0.5 + 4., y + h * 0.5 + px * 0.34, px, WHITE);
    }
    fn menu(&mut self, c: &mut Canvas) {
        let x = 72.;
        let y = (c.h - 810.) * 0.5;
        let h = self.hill;
        c.grad(0., 0., 645., c.h, 0x031328, 0.996, 0.945);
        c.grad(645., 0., c.w * 0.24, c.h, 0x031328, 0.945, 0.);
        c.peak(x, y + 42., 32.);
        c.label("GIPFELSTURM", x + 56., y + 66., 21., WHITE);
        c.rect(x + 226., y + 49., 3., 18., FIRE, 1.);
        c.label("NORDISCH", x + 247., y + 66., 19., MINT);
        for (i, col) in [0xeb1437, WHITE, 0xeb1437].into_iter().enumerate() {
            c.rect(x + 510., y + 42. + i as f32 * 10., 47., 10., col, 1.);
        }
        let title = match self.page {
            Page::Search => "BEITRETEN",
            Page::Lobby => "STARTFELD",
            Page::Board if self.round == 1 => "ENDSTAND",
            Page::Board => "ZWISCHENSTAND",
            _ => h.sport(),
        };
        c.big(
            title,
            x - 3.,
            y + 160.,
            if title.len() > 13 { 72. } else { 87. },
            WHITE,
        );
        let meta = format!(
            "{}    /    {}     ·     K {:.0}    HS {:.0}",
            h.name(),
            h.town(),
            h.k(),
            h.hs()
        );
        c.fit(&meta, x, y + 200., 21., 555., MINT);
        match self.page {
            Page::Home => {
                for (i, (hill, key)) in [(Hill::Bergisel, Key::Digit1), (Hill::Kulm, Key::Digit2)]
                    .into_iter()
                    .enumerate()
                {
                    let selected = h == hill;
                    let bx = x + i as f32 * 282.;
                    self.button(
                        c,
                        key,
                        if i == 0 { "[1]  BERGISEL" } else { "[2]  KULM" },
                        [bx, y + 231., 269., 60.],
                        if selected { 0x226293 } else { BLUE },
                    );
                    if selected {
                        c.plate(bx, y + 288., 269., 4., MINT, 1.);
                    }
                }
                c.label("ZWEI DURCHGÄNGE", x, y + 347., 20., GOLD);
                let best = self.best[h as usize];
                if best > 0. {
                    c.right(
                        0,
                        &format!("BESTWEITE   {best:.1} m"),
                        x + 552.,
                        y + 347.,
                        20.,
                        WHITE,
                    );
                }
                for (i, (key, label)) in [
                    ("W", "In der Anlaufspur tief bleiben"),
                    ("LEER", "Am grünen Bereich abspringen"),
                    ("A / D", "Im Flug die Mitte halten"),
                    ("LEER", "Kurz vor der Landung Telemark setzen"),
                ]
                .into_iter()
                .enumerate()
                {
                    let by = y + 392. + i as f32 * 43.;
                    c.plate(x, by - 26., 83., 33., BLUE, 1.);
                    c.mid(1, key, x + 44., by, 24., WHITE);
                    c.fit(label, x + 107., by, 22., 450., ICE);
                }
                self.button(
                    c,
                    Key::Enter,
                    "GEGEN 5 KI SPRINGEN    [ENTER]",
                    [x, y + 568., 552., 66.],
                    FIRE,
                );
                self.button(
                    c,
                    Key::KeyH,
                    "LAN ERSTELLEN   [H]",
                    [x, y + 648., 269., 53.],
                    BLUE,
                );
                self.button(
                    c,
                    Key::KeyJ,
                    "BEITRETEN   [J]",
                    [x + 282., y + 648., 270., 53.],
                    BLUE,
                );
                c.plate(c.w - 365., c.h - 100., 298., 57., DARK, 0.9);
                c.plate(c.w - 365., c.h - 100., 5., 57., FIRE, 1.);
                c.fit(&self.name, c.w - 336., c.h - 63., 25., 254., WHITE);
            }
            Page::Lobby => {
                let n = self.net.as_ref().unwrap();
                c.fit(
                    &format!(
                        "{}   {}",
                        if n.is_host() { "DEINE IP" } else { "HOST" },
                        self.notice
                    ),
                    x,
                    y + 251.,
                    22.,
                    560.,
                    GOLD,
                );
                for (i, p) in n.players.iter().enumerate() {
                    let yy = y + 309. + i as f32 * 43.;
                    c.big(&format!("{:02}", i + 1), x, yy, 31., ICE);
                    c.fit(&p.name, x + 56., yy, 23., 350., WHITE);
                    c.right(
                        0,
                        if p.id == 0 {
                            "HOST"
                        } else if p.id == n.me {
                            "DU"
                        } else {
                            "BEREIT"
                        },
                        x + 540.,
                        yy,
                        18.,
                        MINT,
                    );
                }
                if n.is_host() && n.players.len() >= 2 {
                    self.button(
                        c,
                        Key::Enter,
                        "WETTKAMPF STARTEN    [ENTER]",
                        [x, y + 646., 550., 60.],
                        FIRE,
                    );
                } else {
                    c.label(
                        if n.is_host() {
                            "Warte auf Mitspieler ..."
                        } else if n.local().is_none() {
                            "Verbindung wird aufgebaut ..."
                        } else {
                            "Der Host startet den Wettkampf."
                        },
                        x,
                        y + 680.,
                        23.,
                        ICE,
                    );
                }
            }
            Page::Search => {
                c.label(
                    "HOST IM NETZ SUCHEN   /   PFEIL AUF UND AB",
                    x,
                    y + 256.,
                    20.,
                    GOLD,
                );
                let offset = self.room.saturating_sub(4);
                for (i, (name, ip)) in self.rooms().iter().enumerate().skip(offset).take(5) {
                    let yy = y + 276. + (i - offset) as f32 * 49.;
                    c.plate(
                        x,
                        yy,
                        544.,
                        43.,
                        if i == self.room && self.ip.is_empty() {
                            0x267591
                        } else {
                            BLUE
                        },
                        1.,
                    );
                    c.fit(name, x + 17., yy + 29., 22., 300., WHITE);
                    c.right(0, ip, x + 530., yy + 29., 21., ICE);
                }
                if self.rooms().is_empty() {
                    c.label("Noch keine offene Partie gefunden.", x, y + 320., 22., ICE);
                }
                c.label("ODER IP EINGEBEN", x, y + 554., 19., ICE);
                c.big(&format!("{}_", self.ip), x, y + 605., 48., WHITE);
                self.button(
                    c,
                    Key::Enter,
                    "VERBINDEN   [ENTER]",
                    [x, y + 646., 550., 60.],
                    FIRE,
                );
            }
            Page::Board => self.board(c, x, y),
            _ => {}
        }
        if !self.notice.is_empty() && self.page != Page::Lobby {
            c.fit(&self.notice, x, y + 733., 19., 564., GOLD);
        }
        self.button(
            c,
            Key::Escape,
            "[ESC]  ZURÜCK",
            [x, y + 752., 160., 38.],
            BLUE,
        );
        c.right(0, "[M]  TON      [B]  MUSIK", x + 554., y + 779., 18., ICE);
    }
    fn board(&mut self, c: &mut Canvas, x: f32, y: f32) {
        let r = self.run.result;
        let n = self.net.as_ref();
        let my_id = n.map_or(0, |n| n.me);
        let players = n.map_or(&self.players, |n| &n.players);
        let total = |p: &Player| p.results.iter().flatten().map(|r| r.points).sum::<f32>();
        let mut ranking: Vec<_> = players.iter().collect();
        ranking.sort_by(|a, b| total(b).total_cmp(&total(a)));
        c.plate(x, y + 222., 547., 67., BLUE, 1.);
        c.big(&format!("{:.1} m", r.meters), x + 14., y + 273., 52., WHITE);
        c.right(
            1,
            if r.crash {
                "STURZ"
            } else if r.telemark {
                "TELEMARK"
            } else {
                "PARALLEL"
            },
            x + 363.,
            y + 266.,
            30.,
            if r.crash { FIRE } else { MINT },
        );
        c.right(
            1,
            &format!("{:.1} P", r.points),
            x + 535.,
            y + 271.,
            42.,
            GOLD,
        );
        let details = format!(
            "{:.1} km/h     ·     Haltung {:.1}     ·     Wind {:+.1}     {}",
            r.speed,
            r.style,
            r.wind,
            if self.record { "REKORD" } else { "" }
        );
        c.fit(&details, x, y + 318., 20., 555., ICE);
        c.label("RANG    NAME", x, y + 363., 17., ICE);
        for (bx, col) in [(342., "1. DG"), (443., "2. DG"), (550., "GESAMT")] {
            c.right(0, col, x + bx, y + 363., 17., ICE);
        }
        for (i, p) in ranking.iter().enumerate() {
            let by = y + 397. + i as f32 * 31.5;
            let col = if p.id == my_id { MINT } else { WHITE };
            if p.id == my_id {
                c.plate(x - 8., by - 24., 566., 31., 0x19566a, 0.75);
            }
            c.big(&format!("{:02}", i + 1), x, by, 25., col);
            c.fit(&p.name, x + 57., by, 21., 179., col);
            for (j, res) in p.results.iter().enumerate() {
                let dist = res.map_or_else(
                    || "–".into(),
                    |r| {
                        if r.crash {
                            "Sturz".into()
                        } else {
                            format!("{:.1} m", r.meters)
                        }
                    },
                );
                c.right(0, &dist, x + 342. + j as f32 * 101., by, 19., col);
            }
            c.right(0, &format!("{:.1}", total(p)), x + 550., by, 21., col);
        }
        if let Some(n) = n {
            if n.phase != Phase::Board || !n.is_host() {
                c.label(
                    if n.phase == Phase::Board {
                        "Warte auf den Host ..."
                    } else {
                        "Warte auf alle Wertungen ..."
                    },
                    x,
                    y + 690.,
                    23.,
                    ICE,
                );
                return;
            }
        }
        self.button(
            c,
            Key::Enter,
            if self.round == 0 {
                "2. DURCHGANG   [ENTER]"
            } else {
                "REVANCHE   [ENTER]"
            },
            [x, y + 655., 553., 58.],
            FIRE,
        );
    }
}
