use super::*;
use crate::kit::Kit;
use crate::weather::{OPTIONS, PRESETS};
use std::{collections::BTreeMap, fs, path::PathBuf};

const BAR_X: f32 = 66. + 198.;
const BAR_STEP: f32 = 13.4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Tool {
    Weather(Weather),
    Roll,
    Points(usize, bool),
    Slider(usize),
    Preset(usize),
    Tip,
    Save,
}
#[derive(Default)]
pub(super) struct Garage {
    dir: Option<PathBuf>,
    tunes: BTreeMap<(Sport, String, u8, u8), Tune>,
    kits: BTreeMap<(Sport, String, &'static str), Kit>,
    draft: Weather,
    points: [u8; 3],
    pub(super) drag: Option<(usize, [u8; 3])>,
    row: usize,
}
impl Garage {
    fn kit_file(track: Track) -> &'static str {
        if track.is_slalom() {
            "Werkstatt-Slalom.cfg"
        } else {
            "Werkstatt.cfg"
        }
    }
    pub(super) fn new(interactive: bool) -> Self {
        Self {
            dir: config()
                .filter(|_| interactive)
                .and_then(|p| Some(p.parent()?.to_owned())),
            ..Default::default()
        }
    }
    fn path(&self, name: &str, track: Track, w: Weather) -> Option<PathBuf> {
        let id = name
            .to_lowercase()
            .as_bytes()
            .iter()
            .fold(0xcbf29ce484222325u64, |h, &v| {
                (h ^ v as u64).wrapping_mul(0x100000001b3)
            });
        Some(
            self.dir
                .as_ref()?
                .join(sport::active().name())
                .join(format!("{id:016x}"))
                .join(format!("{}-{}.cfg", track.info().name, w as u8)),
        )
    }
    pub(super) fn load(&mut self, name: &str, track: Track, w: Weather) -> Setup {
        let key = (sport::active(), name.to_lowercase(), track as u8, w as u8);
        let tune = self
            .tunes
            .get(&key)
            .copied()
            .or_else(|| {
                let raw = fs::read(self.path(name, track, w)?).ok()?;
                Tune::read(raw.try_into().ok()?)
            })
            .unwrap_or_else(|| w.recommended(track));
        self.tunes.insert(key, tune);
        let file = Self::kit_file(track);
        let id = (sport::active(), name.to_lowercase(), file);
        let kit = self
            .kits
            .get(&id)
            .copied()
            .or_else(|| {
                let path = self.path(name, track, w)?.with_file_name(file);
                let [byte]: [u8; 1] = fs::read(path).ok()?.try_into().ok()?;
                Kit::from_code(byte)
            })
            .unwrap_or_default();
        self.kits.insert(id, kit);
        Setup {
            weather: w,
            tune: tune.equip(kit),
        }
    }
    pub(super) fn save_kit(&mut self, name: &str, track: Track, kit: Kit) -> std::io::Result<()> {
        let file = Self::kit_file(track);
        self.kits
            .insert((sport::active(), name.to_lowercase(), file), kit);
        if let Some(base) = self.path(name, track, Weather::Original) {
            let path = base.with_file_name(file);
            fs::create_dir_all(path.parent().unwrap())?;
            let next = path.with_extension(format!("{}.tmp", std::process::id()));
            fs::write(&next, [kit.code()])?;
            fs::rename(next, path)?;
        }
        Ok(())
    }
    fn save(&mut self, name: &str, track: Track, setup: Setup) -> std::io::Result<()> {
        self.tunes.insert(
            (
                sport::active(),
                name.to_lowercase(),
                track as u8,
                setup.weather as u8,
            ),
            setup.tune,
        );
        if let Some(path) = self.path(name, track, setup.weather) {
            fs::create_dir_all(path.parent().unwrap())?;
            let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
            fs::write(&tmp, setup.tune.bytes())?;
            fs::rename(tmp, path)?;
        }
        Ok(())
    }
    pub(super) fn reset(&mut self, setup: Setup) {
        self.drag = None;
        self.draft = setup.weather;
        self.points = setup.tune.bytes();
    }
    fn left(&self) -> u8 {
        100 - self.points.iter().sum::<u8>()
    }
    pub(super) fn slide_to(&mut self, x: f32) -> bool {
        let Some((i, original)) = self.drag else {
            return false;
        };
        let goal = ((x - BAR_X) / BAR_STEP).round().clamp(0., 20.) as u8 * 5;
        // Zurückziehen bis zum Ausgangspunkt stellt auch die beiden anderen Werte wieder her.
        self.points = original;
        self.row = i + 1;
        for _ in 0..goal.abs_diff(original[i]) / 5 {
            self.change(i, goal > original[i]);
        }
        true
    }
    fn change(&mut self, i: usize, up: bool) {
        self.row = i + 1;
        if !up {
            self.points[i] = self.points[i].saturating_sub(5);
        } else if self.points[i] < 100 {
            if self.left() == 0 {
                // Ist das Budget ausgeschöpft, gibt der größere andere Wert fünf Punkte ab.
                let j = (0..3)
                    .filter(|&j| j != i)
                    .max_by_key(|&j| self.points[j])
                    .unwrap();
                self.points[j] -= 5;
            }
            self.points[i] += 5;
        }
    }
}

impl Game {
    pub(super) fn can_prepare(&self) -> bool {
        self.page == Page::Home || (self.page == Page::Waiting && self.phase == Phase::Lobby)
    }
    fn fixed_weather(&self) -> bool {
        self.net
            .as_ref()
            .is_some_and(|n| !n.is_host() || n.cup.is_some())
    }
    pub(super) fn active_setup(&self) -> Setup {
        let mut a = self.net.as_ref().map_or(self.setup, |n| Setup {
            weather: n.weather,
            tune: n.selected_tune(),
        });
        if let Some((_, w)) = self.cup_preview() {
            a.weather = w;
        }
        if self.page == Page::Workshop {
            if self.extras.from == Some(Page::Garage) {
                a.weather = self.garage.draft;
            }
            a.tune.kit = self.extras.kit;
        }
        if self.page == Page::Garage {
            a.weather = self.garage.draft;
            a.tune = Tune::read(self.garage.points)
                .unwrap_or_default()
                .equip(a.tune.kit);
        }
        a
    }
    pub(super) fn set_combo(&mut self, track: Track, setup: Setup) {
        self.change_profile(self.sport, track, setup);
    }
    pub(super) fn change_profile(&mut self, sport: Sport, track: Track, setup: Setup) {
        sport.activate();
        track.activate();
        let old = (self.sport, self.track as u8, self.setup.weather as u8);
        let new = (sport, track as u8, setup.weather as u8);
        self.sport = sport;
        if old != new {
            self.banks.insert(old, std::mem::take(&mut self.records));
            self.records = self.banks.remove(&new).unwrap_or_else(|| {
                if self.interactive {
                    Records::load(setup.weather)
                } else {
                    Records::default()
                }
            });
        }
        if !track.is_slalom() {
            self.downhill = track;
        }
        self.track = track;
        self.setup = setup;
        if let Some(net) = &mut self.net {
            net.configure(track, setup);
        }
    }
    pub(super) fn open_garage(&mut self) {
        if !self.can_prepare() {
            return;
        }
        let setup = self.active_setup();
        self.garage.reset(setup);
        self.garage.row = usize::from(self.fixed_weather());
        self.course_clock = 0.;
        if let Some(net) = &mut self.net {
            net.prepare(setup.tune, true);
        }
        self.go(Page::Garage);
    }
    pub(super) fn close_garage(&mut self, save: bool) {
        if self.page != Page::Garage {
            return;
        }
        let mut failed = false;
        if save {
            let Some(tune) = Tune::read(self.garage.points) else {
                self.error = format!("Noch {} Punkte verteilen.", self.garage.left());
                return;
            };
            let track = self.active_course();
            let kit = self
                .net
                .as_ref()
                .map_or(self.setup.tune.kit, |n| n.selected_tune().kit);
            let tune = tune.equip(kit);
            let setup = Setup {
                weather: self.garage.draft,
                tune,
            };
            failed = self.garage.save(&self.name, track, setup).is_err();
            if self.fixed_weather() {
                if self.sport == sport::active()
                    && track == self.track
                    && setup.weather == self.setup.weather
                {
                    self.setup.tune = tune;
                }
                self.net.as_mut().unwrap().prepare(tune, false);
            } else {
                self.set_combo(track, setup);
            }
        } else if let Some(net) = &mut self.net {
            net.prepare(net.selected_tune(), false);
        }
        self.go(if self.net.is_some() {
            Page::Waiting
        } else {
            Page::Home
        });
        if failed {
            self.error = "Abstimmung nur für diese Sitzung gespeichert.".into();
        }
    }
    pub(super) fn adjust(&mut self, tool: Tool) {
        if self.page != Page::Garage {
            return;
        }
        self.error.clear();
        self.garage.drag = None;
        match tool {
            Tool::Weather(_) | Tool::Roll => {
                if self.fixed_weather() {
                    return;
                }
                let w = if let Tool::Weather(w) = tool {
                    w
                } else {
                    self.garage.draft.roll()
                };
                self.garage.row = 0;
                if w != self.garage.draft {
                    let a = self.garage.load(&self.name, self.active_course(), w);
                    self.garage.reset(a);
                    self.course_clock = 0.;
                }
            }
            Tool::Slider(i) => {
                self.garage.drag = Some((i, self.garage.points));
                self.garage.slide_to(self.cursor.x);
            }
            Tool::Points(i, up) => self.garage.change(i, up),
            Tool::Tip => {
                self.garage.points = self.garage.draft.recommended(self.active_course()).bytes()
            }
            Tool::Preset(i) => self.garage.points = PRESETS[i].1.bytes(),
            Tool::Save => self.close_garage(true),
        }
    }
    pub(super) fn garage_key(&mut self, key: Key) -> bool {
        use Key::*;
        let row = self.garage.row;
        let start = usize::from(self.fixed_weather());
        let tool = match key {
            ArrowUp | ArrowDown | Tab => {
                self.garage.row = if key == ArrowUp {
                    if row <= start {
                        3
                    } else {
                        row - 1
                    }
                } else if row == 3 {
                    start
                } else {
                    row + 1
                };
                return true;
            }
            ArrowLeft | ArrowRight | KeyA | KeyD => {
                let up = matches!(key, ArrowRight | KeyD);
                if row == 0 {
                    let len = OPTIONS.len();
                    Tool::Weather(
                        OPTIONS[(self.garage.draft as usize + if up { 1 } else { len - 1 }) % len],
                    )
                } else {
                    Tool::Points(row - 1, up)
                }
            }
            KeyZ => Tool::Roll,
            KeyE => Tool::Tip,
            Digit1 | Numpad1 => Tool::Preset(0),
            Digit2 | Numpad2 => Tool::Preset(1),
            Digit3 | Numpad3 => Tool::Preset(2),
            Digit4 | Numpad4 => Tool::Preset(3),
            Digit5 | Numpad5 => Tool::Preset(4),
            Enter | NumpadEnter | Space => Tool::Save,
            _ => return false,
        };
        self.act(Act::Adjust(tool));
        true
    }
}

fn disc(c: &mut Canvas, p: Vec2, r: f32, col: u32) {
    let pt = |i: usize| p + Vec2::from_angle(i as f32 * std::f32::consts::TAU / 18.) * r;
    for i in 0..18 {
        c.polygon([p, pt(i), pt(i + 1), p], col, 1.);
    }
}
pub(super) fn symbol(c: &mut Canvas, p: Vec2, w: Weather) {
    let cyan = 0x70dbff;
    match w {
        Weather::Original => c.peak(p.x - 15., p.y - 11., 22.),
        Weather::Sunny | Weather::Alpine if course::active().floodlit() => {
            disc(c, p - vec2(3., 3.), 11., ICE);
            disc(c, p + vec2(2., -7.), 9.5, 0x173554);
            if w == Weather::Alpine {
                for (dx, dy, r) in [(-3., 6., 5.), (3., 3., 8.), (11., 6., 5.)] {
                    disc(c, p + vec2(dx, dy), r, WHITE);
                }
            } else {
                for q in [p + vec2(8., -3.), p + vec2(4., 7.)] {
                    c.line(q - Vec2::Y * 3., q + Vec2::Y * 3., 1.5, GOLD, 1.);
                    c.line(q - Vec2::X * 3., q + Vec2::X * 3., 1.5, GOLD, 1.);
                }
            }
        }
        Weather::Sunny | Weather::Alpine => {
            let sun = if w == Weather::Sunny {
                p
            } else {
                p - vec2(4., 4.)
            };
            for i in 0..8 {
                let d = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4);
                c.line(sun + d * 9., sun + d * 13., 2.3, GOLD, 1.);
            }
            disc(c, sun, 6.8, GOLD);
            if w == Weather::Alpine {
                for (dx, dy, r) in [(-3., 6., 5.), (3., 3., 8.), (11., 6., 5.)] {
                    disc(c, p + vec2(dx, dy), r, WHITE);
                }
                c.rect(p.x - 3., p.y + 5., 14., 6., WHITE, 1.);
            }
        }
        Weather::Night => {
            disc(c, p, 12., ICE);
            disc(c, p + vec2(5., -4.), 10.3, 0x173554);
            disc(c, p + vec2(9., -7.), 2.3, WHITE);
        }
        Weather::Ice => {
            for i in 0..6 {
                let d = Vec2::from_angle(i as f32 * std::f32::consts::FRAC_PI_3);
                c.line(p, p + d * 14., 2., cyan, 1.);
                for r in [-1., 1.] {
                    c.line(p + d * 7., p + d * 10.8 + d.perp() * 3.8 * r, 1.9, cyan, 1.);
                }
            }
        }
        Weather::Snow | Weather::Powder => {
            for (dx, dy, r) in [(-7., -4., 5.8), (0., -7., 7.5), (7., -4., 5.8)] {
                disc(c, p + vec2(dx, dy), r, WHITE);
            }
            c.rect(p.x - 7., p.y - 4., 14., 6., WHITE, 1.);
            for j in -1..=1 {
                let b = p + vec2(j as f32 * 7., 6.);
                disc(c, b, 1.75, cyan);
                disc(c, b + vec2(-2., 5.), 1.75, cyan);
            }
            if w == Weather::Powder {
                c.line(p + vec2(-14., 14.), p + vec2(14., 11.), 3., WHITE, 1.);
            }
        }
        Weather::Fog => {
            for i in 0..4 {
                let q = p + vec2(if i % 2 == 0 { 3. } else { -3. }, i as f32 * 6. - 9.);
                c.line(q - Vec2::X * 11., q + Vec2::X * 11., 2.6, ICE, 1.);
            }
        }
    }
}

impl Game {
    pub(super) fn garage_badge(&mut self, c: &mut Canvas) {
        let s = self.active_setup();
        let x = c.w - 413.;
        let y = 48.;
        let focus = self.selected == self.buttons.len();
        self.buttons.push(Button {
            act: Act::Prepare,
            pos: vec2(x, y),
            size: vec2(355., 83.),
        });
        c.plate(x, y, 355., 83., if focus { 0x214d70 } else { DARK }, 0.94);
        c.plate(x, y, 6., 83., if focus { FIRE } else { 0x63d5fc }, 1.);
        symbol(c, vec2(x + 42., y + 40.), s.weather);
        c.label(
            if ski() {
                "[P]   WETTER & SCHI"
            } else {
                "[P]   WETTER & RODEL"
            },
            x + 76.,
            y + 29.,
            17.,
            ICE,
        );
        c.big(
            &s.weather.title().to_uppercase(),
            x + 74.,
            y + 65.,
            32.,
            WHITE,
        );
        let [a, b, d] = s.tune.bytes();
        c.right(0, &format!("{a} / {b} / {d}"), x + 327., y + 62., 17., MINT);
        self.shop_badge(c, x - 275., y);
    }
    fn tool_hit(&mut self, tool: Tool, pos: Vec2, size: Vec2) -> bool {
        let b = Button {
            act: Act::Adjust(tool),
            pos,
            size,
        };
        let hot = b.hit(self.cursor);
        self.buttons.push(b);
        hot
    }
    pub(super) fn garage_screen(&mut self, c: &mut Canvas) {
        self.shop_badge(c, c.w - 329., 44.);
        let x = 66.;
        let y = (c.h - 810.) * 0.5;
        let guest = self.fixed_weather();
        let weather = self.garage.draft;
        let row = self.garage.row;
        c.grad(0., 0., 691., c.h, DARK, 1., 0.958);
        c.grad(691., 0., 266., c.h, DARK, 0.958, 0.);
        c.peak(x, y + 33., 29.);
        let info = course::info();
        c.label(
            &format!("{}   /   {}", info.name, info.town).to_uppercase(),
            x + 54.,
            y + 56.,
            20.,
            ICE,
        );
        c.right(
            0,
            if self.cup_session() {
                "WELTCUP"
            } else if guest {
                "WETTER VOM HOST"
            } else if self.net.is_some() {
                "RENNLOBBY"
            } else {
                "RENNVORBEREITUNG"
            },
            x + 589.,
            y + 56.,
            17.,
            ICE,
        );
        c.big(
            if ski() {
                "WETTER & SCHI"
            } else {
                "WETTER & RODEL"
            },
            x - 2.,
            y + 126.,
            67.,
            WHITE,
        );
        self.cup_timer(c, x + 424., y + 85., 166.);
        if !guest {
            let p = vec2(x + 424., y + 85.);
            let hot = self.tool_hit(Tool::Roll, p, vec2(166., 43.));
            c.plate(p.x, p.y, 166., 43., if hot { FIRE } else { 0x21496b }, 1.);
            c.mid(0, "[Z]   ZUFALL", p.x + 84., p.y + 28., 17., WHITE);
        }
        for (i, w) in OPTIONS.iter().copied().enumerate() {
            let p = vec2(x + (i % 4) as f32 * 150., y + 151. + (i / 4) as f32 * 75.);
            let hot = !guest && self.tool_hit(Tool::Weather(w), p, vec2(142., 67.));
            let sel = w == weather;
            c.plate(
                p.x,
                p.y,
                142.,
                67.,
                if sel {
                    0x19547e
                } else if hot {
                    0x2d5373
                } else {
                    0x102e49
                },
                1.,
            );
            if sel {
                c.plate(p.x, p.y, 5., 67., if row == 0 { FIRE } else { MINT }, 1.);
            }
            symbol(c, p + vec2(73., 21.), w);
            c.mid(
                0,
                w.title(),
                p.x + 70.,
                p.y + 57.,
                19.,
                if sel || !guest { WHITE } else { 0x7695ac },
            );
        }
        c.big("ABSTIMMUNG", x, y + 352., 39., WHITE);
        let hot = self.tool_hit(Tool::Tip, vec2(x + 216., y + 319.), vec2(176., 39.));
        let recommended = weather.recommended(self.active_course()).bytes() == self.garage.points;
        c.plate(
            x + 216.,
            y + 319.,
            176.,
            39.,
            if hot { FIRE } else { 0x21496b },
            1.,
        );
        c.mid(
            0,
            "[E]   EMPFEHLUNG",
            x + 304.,
            y + 345.,
            16.,
            if recommended { MINT } else { WHITE },
        );
        let free = self.garage.left();
        c.right(
            0,
            &if free == 0 {
                "100 / 100 PUNKTE".to_owned()
            } else {
                format!("{free} PUNKTE FREI")
            },
            x + 588.,
            y + 346.,
            19.,
            if free == 0 { MINT } else { GOLD },
        );
        for (i, title) in ["Gleiten", "Kantengriff", "Stabilität"].iter().enumerate() {
            let yy = y + 375. + i as f32 * 62.;
            let value = self.garage.points[i];
            let selected = row == i + 1;
            let hot = self.tool_hit(Tool::Slider(i), vec2(BAR_X, yy), vec2(BAR_STEP * 20., 42.));
            let col = if selected {
                FIRE
            } else if hot {
                MINT
            } else {
                0x56cdee
            };
            c.label(title, x, yy + 29., 22., if selected { WHITE } else { ICE });
            for j in 0..20 {
                c.plate(
                    BAR_X + j as f32 * BAR_STEP,
                    yy + 11.,
                    11.1,
                    19.,
                    if value > j * 5 { col } else { 0x264763 },
                    1.,
                );
            }
            c.right(1, &value.to_string(), x + 524., yy + 32., 32., WHITE);
            for (up, dx) in [(false, 141.), (true, 540.)] {
                let hot = self.tool_hit(Tool::Points(i, up), vec2(x + dx, yy), vec2(49., 42.));
                c.plate(x + dx, yy, 49., 42., if hot { FIRE } else { 0x21496b }, 1.);
                c.mid(
                    0,
                    if up { "+" } else { "−" },
                    x + dx + 24.,
                    yy + 31.,
                    30.,
                    WHITE,
                );
            }
        }
        for (i, (name, tune)) in PRESETS.iter().enumerate() {
            let px = x + 119.5 * i as f32;
            let hot = self.tool_hit(Tool::Preset(i), vec2(px, y + 563.), vec2(111., 65.));
            let sel = self.garage.points == tune.bytes();
            c.plate(
                px,
                y + 563.,
                111.,
                65.,
                if hot {
                    0x2d5373
                } else if sel {
                    0x19547e
                } else {
                    0x183853
                },
                1.,
            );
            if sel || hot {
                c.plate(px, y + 625., 111., 3., if hot { FIRE } else { MINT }, 1.);
            }
            c.mid(
                0,
                &format!("{}  {name}", i + 1),
                px + 56.,
                y + 589.,
                16.,
                WHITE,
            );
            let [a, b, d] = tune.bytes();
            c.mid(
                0,
                &format!("{a} / {b} / {d}"),
                px + 55.,
                y + 614.,
                15.,
                if sel { MINT } else { ICE },
            );
        }
        if self.error.is_empty() {
            c.fit(
                "− gibt Punkte frei. Bei 100 nimmt + fünf vom höchsten anderen Wert.",
                x,
                y + 660.,
                17.,
                585.,
                ICE,
            );
        } else {
            c.fit(&self.error, x, y + 660., 19., 585., GOLD);
        }
        let hot = self.tool_hit(Tool::Save, vec2(x, y + 685.), vec2(398., 59.));
        c.plate(
            x,
            y + 685.,
            398.,
            59.,
            if free != 0 {
                0x704830
            } else if hot {
                0xff7038
            } else {
                FIRE
            },
            1.,
        );
        c.big("ÜBERNEHMEN", x + 28., y + 726., 34., WHITE);
        c.right(0, "ENTER", x + 371., y + 721., 17., WHITE);
        self.button(c, Act::Back, "ZURÜCK", "ESC", x + 411., y + 685., 178., 59.);
        c.label(
            "Balken ziehen oder Pfeile nutzen   •   Speichert je Fahrer, Strecke und Wetter",
            x,
            y + 782.,
            16.,
            ICE,
        );

        let (heading, tip, more) = match weather {
            Weather::Original if course::active().floodlit() => (
                "NACHTSLALOM",
                "Flutlicht und harter Schnee im Steilhang.",
                "Kantengriff hilft bei den kurzen Schwüngen.",
            ),
            Weather::Original if course::slalom() => (
                "TAGSLALOM",
                "Präparierter Rennhang bei Tageslicht.",
                "Im Steilhang früh auf die neue Kante wechseln.",
            ),
            Weather::Original => (
                "ORIGINAL",
                "Wie bei der bisherigen Abfahrt.",
                "Die bisherigen Bestzeiten und Geister bleiben hier.",
            ),
            Weather::Sunny if course::active().floodlit() => (
                "KLARE NACHT",
                "Die schnelle Spur macht den Schwungwechsel enger.",
                "Schon vor der Stange die Kanten wechseln.",
            ),
            Weather::Sunny => (
                "SONNIG",
                "Die feste Spur trägt, du gleitest leichter.",
                "Auf den Geraden in die Hocke gehen.",
            ),
            Weather::Ice => (
                "VEREIST",
                "Du driftest länger und bremst schwächer.",
                "Mehr Kantengriff wählen und früher einlenken.",
            ),
            Weather::Snow => (
                "SCHNEEFALL",
                "Neuschnee kostet Tempo und schluckt Kontrast.",
                "Mehr Gleiten hilft auf den flachen Abschnitten.",
            ),
            Weather::Fog => (
                "NEBEL",
                "Die Sicht reicht nur noch wenige Tore weit.",
                "Vor Kuppen aufrichten und auf die Pfeile achten.",
            ),
            Weather::Powder => (
                "TIEFSCHNEE",
                "Die blaue Spur zwischen den Toren ist schneller.",
                "Stabilität hilft im lockeren Schnee am Rand.",
            ),
            Weather::Night if course::active().floodlit() => (
                "NACHTFROST",
                "Auf dem gefrorenen Hang rutschen die Schi länger.",
                "Mehr Kantengriff wählen und früher umkanten.",
            ),
            Weather::Night => (
                "FLUTLICHT",
                "Die Leuchten markieren den Pistenrand.",
                "Den Blick zum nächsten Tor richten.",
            ),
            Weather::Alpine => (
                "DYNAMISCH",
                if course::active().floodlit() {
                    "Oben klar, im Mittelteil eine eisige Nebelbank."
                } else {
                    "Oben Sonne, im Mittelteil eine eisige Nebelbank."
                },
                "Im Zielhang fällt Schnee. In der Spur bleiben.",
            ),
        };
        let px = c.w - 592.;
        let py = c.h - 209.;
        if weather == Weather::Alpine {
            let s = Weather::preview_distance(self.course_clock);
            let stage = weather.stage(s);
            for (j, (symbol_weather, title)) in [
                (
                    Weather::Sunny,
                    if course::active().floodlit() {
                        "Klar"
                    } else {
                        "Sonne"
                    },
                ),
                (Weather::Fog, "Nebelbank"),
                (Weather::Snow, "Schneefall"),
            ]
            .into_iter()
            .enumerate()
            {
                let x = px + 28. + j as f32 * 177.;
                let sel = stage == title;
                c.plate(
                    x,
                    py - 65.,
                    170.,
                    54.,
                    if sel { 0x19547e } else { DARK },
                    0.95,
                );
                symbol(c, vec2(x + 32., py - 39.), symbol_weather);
                c.label(title, x + 56., py - 33., 18., if sel { WHITE } else { ICE });
            }
            c.plate(
                px + 28.,
                py - 15.,
                524. * s / course::length(),
                4.,
                MINT,
                1.,
            );
        }
        c.plate(px, py, 531., 146., DARK, 0.93);
        c.plate(px, py, 6., 146., FIRE, 1.);
        c.big(heading, px + 33., py + 51., 45., WHITE);
        c.fit(tip, px + 31., py + 88., 21., 466., WHITE);
        c.fit(more, px + 31., py + 119., 19., 460., ICE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Key::*;

    #[test]
    fn presets_mouse_keyboard_budget_and_cancel() {
        Track::Streif.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.draw(&mut c);
            g.mouse(vec2(1150., 90.));
            g.click();
            assert!(g.page == Page::Garage);
            g.draw(&mut c);
            g.mouse(vec2(410., 198.));
            g.click();
            assert_eq!(g.garage.draft, Weather::Ice);
            for (i, key) in [Digit1, Digit2, Digit3, Digit4, Digit5]
                .into_iter()
                .enumerate()
            {
                g.key(key, None);
                assert_eq!(g.garage.points, PRESETS[i].1.bytes());
                g.key(KeyE, None);
                assert_eq!(g.garage.points, [30, 50, 20]);
                g.mouse(vec2(114. + 119.5 * i as f32, 590.));
                g.click();
                assert_eq!(g.garage.points, PRESETS[i].1.bytes());
            }
            g.key(ArrowDown, None);
            g.key(ArrowLeft, None);
            g.key(Enter, None);
            assert!(g.page == Page::Garage && !g.error.is_empty() && g.garage.left() == 5);
            g.key(ArrowDown, None);
            g.key(ArrowRight, None);
            assert_eq!(g.garage.points, [40, 15, 45]);
            for _ in 0..25 {
                g.key(ArrowRight, None);
            }
            assert_eq!(g.garage.points, [0, 100, 0]);
            g.key(Digit1, None);
            g.mouse(vec2(BAR_X + BAR_STEP * 12., 395.));
            g.click();
            assert_eq!(g.garage.points[0], 60);
            assert_eq!(g.garage.left(), 0);
            g.mouse(vec2(BAR_X + BAR_STEP * 7., 395.));
            assert_eq!(g.garage.points, [35, 35, 30]);
            g.mouse(vec2(BAR_X - 80., 395.));
            assert_eq!(g.garage.left(), 35);
            g.release();
            g.mouse(vec2(BAR_X + 300., 395.));
            assert_eq!(g.garage.left(), 35);
            g.key(Digit3, None);
            g.key(Enter, None);
            let ice = Setup {
                weather: Weather::Ice,
                tune: PRESETS[2].1,
            };
            assert_eq!(g.setup, ice);
            g.key(KeyP, None);
            g.key(KeyZ, None);
            assert!(!matches!(g.garage.draft, Weather::Original | Weather::Ice));
            g.key(Escape, None);
            assert!(g.page == Page::Home);
            assert_eq!(g.setup, ice);
            g.key(KeyP, None);
            g.key(KeyE, None);
            g.key(Escape, None);
            g.key(KeyP, None);
            assert_eq!(g.active_setup(), ice);
        });
    }

    #[test]
    fn saved_tune_is_specific_to_driver_track_and_weather() {
        let dir = std::env::temp_dir().join(format!("Gipfelsturm-Rodel-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let mut g = Garage {
            dir: Some(dir.clone()),
            ..Garage::default()
        };
        let track = Track::Lauberhorn;
        let w = Weather::Sunny;
        let setup = Setup {
            weather: w,
            tune: PRESETS[3].1,
        };
        g.save("Mira", track, setup).unwrap();
        g.tunes.clear();
        assert_eq!(g.load("mira", track, w), setup);
        assert_ne!(g.load("Mira", track, Weather::Fog).tune, setup.tune);
        assert_ne!(g.load("Mira", Track::Kandahar, w), setup);
        assert_ne!(g.load("Max", track, w), setup);
        let path = g.path("Mira", track, w).unwrap();
        fs::write(&path, [60, 60, 60]).unwrap();
        g.tunes.clear();
        assert_eq!(g.load("Mira", track, w).tune, w.recommended(track));
        let kit = Kit { sled: 2, rail: 1 };
        g.save_kit("Mira", track, kit).unwrap();
        g.kits.clear();
        assert_eq!(g.load("mira", Track::Streif, Weather::Ice).tune.kit, kit);
        assert_eq!(g.load("Max", track, w).tune.kit, Kit::default());
        fs::remove_file(path.with_file_name("Werkstatt.cfg")).unwrap();
        fs::remove_file(&path).unwrap();
        fs::remove_dir(path.parent().unwrap()).unwrap();
        fs::remove_dir(dir.join("Rodel")).unwrap();
        fs::remove_dir(dir).unwrap();
    }

    #[test]
    fn weather_separates_ghosts_but_tuning_shares_the_same_board() {
        Track::Streif.during(|| {
            let mut g = Game::new(false);
            g.preview_result();
            let original = g.records.best("Gast").unwrap();
            g.key(Escape, None);
            g.key(KeyP, None);
            g.adjust(Tool::Weather(Weather::Powder));
            g.key(Enter, None);
            assert_eq!(g.records.best("Gast"), None);
            g.preview_result();
            let powder = g.records.best("Gast").unwrap();
            assert!(powder > original);
            g.key(Escape, None);
            for (w, score) in [(Weather::Original, original), (Weather::Powder, powder)] {
                g.key(KeyP, None);
                g.adjust(Tool::Weather(w));
                g.key(Digit2, None);
                g.key(Enter, None);
                assert_eq!(g.records.best("Gast"), Some(score));
                g.records.begin("Gast");
                assert!(g.records.ghost(score).unwrap().finished());
            }
        });
    }

    #[test]
    fn lan_host_sets_conditions_and_waits_for_guest_tuning() {
        Track::Streif.during(|| {
            let (host, mut peers) = Session::local_grid(2).unwrap();
            let mut a = Game::new(false);
            let mut b = Game::new(false);
            a.net = Some(host);
            b.net = peers.pop();
            a.go(Page::Waiting);
            b.go(Page::Waiting);
            let step = |a: &mut Game, b: &mut Game| {
                for _ in 0..15 {
                    a.update(0.05, Input::default());
                    b.update(0.05, Input::default());
                }
            };
            step(&mut a, &mut b);
            a.key(KeyP, None);
            a.adjust(Tool::Weather(Weather::Ice));
            a.key(Digit3, None);
            step(&mut a, &mut b);
            assert_eq!(b.active_setup().weather, Weather::Original);
            a.key(Enter, None);
            a.act(Act::Start);
            assert!(a.page == Page::Waiting);
            step(&mut a, &mut b);
            b.key(KeyP, None);
            b.key(KeyZ, None);
            b.adjust(Tool::Weather(Weather::Fog));
            b.key(Digit2, None);
            assert_eq!(b.active_setup().weather, Weather::Ice);
            step(&mut a, &mut b);
            a.act(Act::Start);
            assert!(a.page == Page::Waiting);
            b.key(Enter, None);
            step(&mut a, &mut b);
            for session in [a.net.as_ref().unwrap(), b.net.as_ref().unwrap()] {
                assert_eq!(session.weather, Weather::Ice);
                assert_eq!(session.players[0].tune, PRESETS[2].1);
                assert_eq!(session.players[1].tune, PRESETS[1].1);
            }
            a.act(Act::Start);
            for _ in 0..7 {
                step(&mut a, &mut b);
            }
            assert!(a.phase == Phase::Racing && b.phase == Phase::Racing);
            let players = &a.net.as_ref().unwrap().players;
            assert!(players[1].rider.speed > players[0].rider.speed);
            b.act(Act::Leave);
            assert_eq!(b.setup.weather, Weather::Original);
        });
    }

    #[test]
    fn dynamic_four_player_race() {
        Track::Kandahar.during(|| {
            let mut game = Game::new(false);
            game.key(KeyP, None);
            game.adjust(Tool::Weather(Weather::Alpine));
            game.key(Enter, None);
            game.preview_lan(&mut Canvas::new(1440, 810), |_, _, _| {});
            let n = game.net.as_ref().unwrap();
            assert_eq!(n.weather, Weather::Alpine);
            assert!(n.players.iter().all(|p| p.rider.finished()));
        });
    }
}
