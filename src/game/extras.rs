use super::*;
type Options = [(&'static str, &'static str); 3];
fn models() -> Options {
    if course::slalom() {
        [
            ("Slalom", "165 cm. Direkt und wendig beim Umkanten."),
            ("Slalom Flex", "165 cm. Ruhige Führung, weniger aggressiv."),
            (
                "Slalom Pro",
                "165 cm. Viel Griff, reagiert auf kleine Impulse.",
            ),
        ]
    } else if ski() {
        [
            (
                "Allround",
                "184 cm. Direkt beim Einlenken, gut ausbalanciert.",
            ),
            ("Super-G", "198 cm. Gedämpft und ruhig bei der Landung."),
            (
                "Abfahrt",
                "218 cm. Schnell im Schuss, sensibel auf der Kante.",
            ),
        ]
    } else {
        MODELS
    }
}
fn rails() -> Options {
    if ski() {
        [
            ("Universal", "Mittlerer Schliff für wechselnde Bedingungen."),
            ("Rennschliff", "Scharfe Kanten für harte, eisige Pisten."),
            ("Neuschnee", "Offene Belagstruktur für weichen Schnee."),
        ]
    } else {
        RAILS
    }
}
use crate::{
    bots::{Field, LEVELS},
    kit::{Kit, MODELS, RAILS},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Extra {
    Shop,
    Model(usize),
    Rail(usize),
    Tip,
    Fit,
    Bots,
    Level(usize),
    Count(usize),
    Single,
    Championship,
}

#[derive(Default)]
pub(super) struct Extras {
    pub(super) from: Option<Page>,
    pub(super) kit: Kit,
    pub(super) angle: f32,
    pub(super) drag: Option<f32>,
    pub(super) field: Field,
    row: usize,
}

impl Game {
    pub(super) fn cpu(&self) -> bool {
        self.net.as_ref().is_some_and(|n| n.computer.is_some())
    }

    pub(super) fn extra(&mut self, action: Extra) {
        use Extra::*;
        match action {
            Shop if self.can_prepare() || self.page == Page::Garage => {
                let setup = self.active_setup();
                self.extras.from = Some(self.page);
                self.extras.kit = setup.tune.kit;
                self.extras.row = 0;
                self.extras.angle = if ski() { -1.97 } else { -2.18 };
                if let Some(n) = &mut self.net {
                    n.prepare(n.selected_tune(), true);
                }
                self.go(Page::Workshop);
            }
            Model(i) => {
                self.extras.kit.sled = i;
                self.extras.row = 0;
            }
            Rail(i) => {
                self.extras.kit.rail = i;
                self.extras.row = 1;
            }
            Tip => self.extras.kit = Kit::for_weather(self.active_setup().weather),
            Fit => self.leave_extra(true),
            Bots if self.page == Page::Home || self.page == Page::Cup => {
                self.extras.from = Some(self.page);
                self.extras.row = 0;
                self.go(Page::Bots);
            }
            Level(i) => {
                self.extras.field.level = i;
                self.extras.row = 0;
            }
            Count(i) => {
                self.extras.field.count = i;
                self.extras.row = 1;
            }
            Single if self.page == Page::Bots => {
                let field = self.extras.field;
                match Session::computer(&self.name, field) {
                    Ok(n) => {
                        let mut n = n.with_look(self.look);
                        n.configure(self.track, self.setup);
                        self.addresses = field.label();
                        self.net = Some(n);
                        self.phase = Phase::Lobby;
                        self.go(Page::Waiting);
                    }
                    Err(e) => self.error = e,
                }
            }
            Championship if self.page == Page::Bots && self.track.is_slalom() => {
                self.act(Act::Cup(CupAction::Slalom));
            }
            Championship if self.page == Page::Bots => {
                match self
                    .season
                    .open(&self.name, self.interactive, Some(self.extras.field))
                {
                    Ok(()) => self.go(Page::Cup),
                    Err(e) => self.error = e,
                }
            }
            _ => {}
        }
    }

    pub(super) fn leave_extra(&mut self, save: bool) {
        let page = self.extras.from.take().unwrap_or(Page::Home);
        let mut failed = false;
        if self.page == Page::Workshop {
            if save {
                let track = self.active_course();
                if self.sport == sport::active() && self.track.is_slalom() == track.is_slalom() {
                    self.setup.tune.kit = self.extras.kit;
                }
                failed = self
                    .garage
                    .save_kit(&self.name, track, self.extras.kit)
                    .is_err();
            }
            if let Some(n) = &mut self.net {
                let mut tune = n.selected_tune();
                if save {
                    tune.kit = self.extras.kit;
                }
                n.prepare(tune, page == Page::Garage);
            }
        }
        self.go(page);
        if failed {
            self.error = "Ausrüstung nur für diese Sitzung gespeichert.".into();
        }
    }
    pub(super) fn extra_key(&mut self, key: Key) -> bool {
        use Key::*;
        let ai = self.page == Page::Bots;
        let row = self.extras.row;
        let k = self.extras.kit;
        let field = self.extras.field;
        let step = |i: usize, n: usize| (i + if key == ArrowLeft { n - 1 } else { 1 }) % n;
        let action = match key {
            ArrowUp | ArrowDown | Tab => {
                self.extras.row = 1 - row;
                return true;
            }
            ArrowLeft | ArrowRight => match (ai, row) {
                (true, 0) => Extra::Level(step(field.level, 3)),
                (true, _) => Extra::Count(1 + step(field.count - 1, 7)),
                (false, 0) => Extra::Model(step(k.sled, 3)),
                (false, _) => Extra::Rail(step(k.rail, 3)),
            },
            KeyA | KeyD if !ai => {
                self.extras.angle += if key == KeyA { -0.42 } else { 0.42 };
                return true;
            }
            KeyE if !ai => Extra::Tip,
            KeyW if ai => Extra::Championship,
            Enter | NumpadEnter | Space => {
                if ai {
                    Extra::Single
                } else {
                    Extra::Fit
                }
            }
            _ => return false,
        };
        self.act(Act::Extra(action));
        true
    }

    pub(super) fn shop_badge(&mut self, c: &mut Canvas, x: f32, y: f32) {
        let kit = self.active_setup().tune.kit;
        let focus = self.selected == self.buttons.len();
        self.buttons.push(Button {
            act: Act::Extra(Extra::Shop),
            pos: vec2(x, y),
            size: vec2(260., 83.),
        });
        c.plate(x, y, 260., 83., if focus { 0x214d70 } else { DARK }, 0.95);
        c.plate(x, y, 6., 83., if focus { FIRE } else { GOLD }, 1.);
        c.label("[R]   WERKSTATT", x + 26., y + 29., 17., ICE);
        c.fit(
            &format!("{}  /  {}", models()[kit.sled].0, rails()[kit.rail].0),
            x + 23.,
            y + 62.,
            23.,
            218.,
            WHITE,
        );
    }

    fn option_card(&mut self, c: &mut Canvas, p: Vec2, size: Vec2, action: Extra, picked: bool) {
        let b = Button {
            act: Act::Extra(action),
            pos: p,
            size,
        };
        let hot = b.hit(self.cursor);
        self.buttons.push(b);
        c.plate(
            p.x,
            p.y,
            size.x,
            size.y,
            if picked {
                0x19547e
            } else if hot {
                0x284d6b
            } else {
                0x102e49
            },
            1.,
        );
        if picked || hot {
            c.plate(p.x, p.y, 5., size.y, if picked { FIRE } else { MINT }, 1.);
        }
    }

    pub(super) fn extra_screen(&mut self, c: &mut Canvas) {
        let x = 66.;
        let y = (c.h - 810.) * 0.5;
        let ai = self.page == Page::Bots;
        let field = self.extras.field;
        let kit = self.extras.kit;
        let setup = self.active_setup();
        c.grad(0., 0., 674., c.h, DARK, 1., 0.967);
        c.grad(674., 0., 222., c.h, DARK, 0.967, 0.);
        c.peak(x, y + 38., 28.);
        c.label(
            &format!("{}    /    {}", course::info().town, setup.weather.title()).to_uppercase(),
            x + 55.,
            y + 61.,
            20.,
            ICE,
        );
        c.big(
            if ai {
                "KI-RENNEN"
            } else if ski() {
                "SCHIWERKSTATT"
            } else {
                "RODELWERKSTATT"
            },
            x - 2.,
            y + 139.,
            if ai { 82. } else { 69. },
            WHITE,
        );
        if !ai {
            self.cup_timer(c, c.w - 287., 45., 225.);
        }
        for row in 0..2 {
            let yy = y + if row == 0 {
                196.
            } else if ai {
                512.
            } else {
                416.
            };
            let title = match (ai, row) {
                (true, 0) => "SCHWIERIGKEIT",
                (true, _) => "ANZAHL DER GEGNER",
                (false, 0) => {
                    if ski() {
                        "01    SCHI"
                    } else {
                        "01    RODEL"
                    }
                }
                (false, _) => {
                    if ski() {
                        "02    SCHLIFF"
                    } else {
                        "02    KUFEN"
                    }
                }
            };
            c.label(
                title,
                x,
                yy,
                20.,
                if row == self.extras.row { MINT } else { ICE },
            );
            if ai && row == 0 {
                for (i, (level, desc)) in LEVELS.iter().enumerate() {
                    let py = yy + 17. + i as f32 * 84.;
                    self.option_card(
                        c,
                        vec2(x, py),
                        vec2(584., 75.),
                        Extra::Level(i),
                        field.level == i,
                    );
                    c.big(&level.to_uppercase(), x + 27., py + 34., 30., WHITE);
                    c.fit(desc, x + 23., py + 60., 18., 518., ICE);
                    for j in 0..3 {
                        c.plate(
                            x + 500. + j as f32 * 19.,
                            py + 30. - j as f32 * 6.,
                            13.,
                            12. + j as f32 * 6.,
                            if j <= i { GOLD } else { 0x365877 },
                            1.,
                        );
                    }
                }
            } else if ai {
                for i in 1..=7 {
                    let px = x + (i - 1) as f32 * 84.5;
                    self.option_card(
                        c,
                        vec2(px, yy + 18.),
                        vec2(75., 63.),
                        Extra::Count(i),
                        field.count == i,
                    );
                    c.mid(1, &i.to_string(), px + 37., yy + 61., 36., WHITE);
                }
            } else {
                let choices = if row == 0 { models() } else { rails() };
                let selected = if row == 0 { kit.sled } else { kit.rail };
                for (i, (name, _)) in choices.iter().enumerate() {
                    let px = x + i as f32 * 198.;
                    let py = yy + 17.;
                    self.option_card(
                        c,
                        vec2(px, py),
                        vec2(187., 94.),
                        if row == 0 {
                            Extra::Model(i)
                        } else {
                            Extra::Rail(i)
                        },
                        i == selected,
                    );
                    let col = if row == 0 {
                        [0xe1a567, 0x68d4de, 0xff653b][i]
                    } else {
                        [0xc0d4ea, 0x51c4ff, 0xffb640][i]
                    };
                    if row == 0 && ski() {
                        let color = [0xfc4515, 0x24b6ed, 0xffcb22][i];
                        for offset in [0., 14.] {
                            let p = vec2(px + 40. - i as f32 * 5., py + 29. + offset);
                            let tip = p + vec2(98. + i as f32 * 10., -7.);
                            c.line(p, tip, 6., color, 1.);
                            c.line(tip, tip + vec2(6., -5.), 5., WHITE, 1.);
                            for q in [0.36, 0.54] {
                                let binding = p.lerp(tip, q);
                                c.line(binding, binding + vec2(9., -1.), 8., WHITE, 1.);
                            }
                        }
                    } else if row == 0 {
                        let p = vec2(px + 49., py + 43.);
                        c.line(p, p + vec2(77., 0.), 4., col, 1.);
                        let mut last = p + vec2(77., 0.);
                        for j in 1..=14 {
                            let a = j as f32 * 0.302;
                            let h = [13., 16., 9.][i];
                            let u = p + vec2(77. + 14. * a.sin(), h * (a.cos() - 1.));
                            c.line(last, u, 3.8, col, 1.);
                            last = u;
                        }
                        c.line(p + vec2(9., -21.), p + vec2(67., -21.), 5., WHITE, 1.);
                        for dx in [15., 60.] {
                            c.line(p + vec2(dx, -21.), p + vec2(dx - 5., 0.), 3., col, 1.);
                        }
                    } else {
                        for n in 0..2 {
                            let p = vec2(px + 51., py + 24. + n as f32 * 15.);
                            c.line(p, p + vec2(87., -5.), [5., 3., 9.][i], col, 1.);
                        }
                    }
                    c.mid(0, name, px + 92., py + 78., 21., WHITE);
                }
                c.fit(choices[selected].1, x, yy + 146., 20., 579., ICE);
            }
        }
        if ai {
            c.label(
                if self.track.is_slalom() {
                    "Slalom-Weltcup   /   7 Rennen mit je zwei Läufen"
                } else {
                    "Der KI-Weltcup hat einen eigenen Spielstand."
                },
                x,
                y + 636.,
                19.,
                ICE,
            );
            self.button(
                c,
                Act::Extra(Extra::Single),
                "EINZELRENNEN",
                "ENTER",
                x,
                y + 666.,
                303.,
                61.,
            );
            self.button(
                c,
                Act::Extra(Extra::Championship),
                "WELTCUP",
                "W",
                x + 320.,
                y + 666.,
                264.,
                61.,
            );
        } else {
            self.button(
                c,
                Act::Extra(Extra::Tip),
                "EMPFEHLUNG",
                "E",
                x,
                y + 589.,
                248.,
                43.,
            );
            let tip = Kit::for_weather(setup.weather);
            c.fit(
                &format!("{}  /  {}", models()[tip.sled].0, rails()[tip.rail].0),
                x + 274.,
                y + 619.,
                21.,
                310.,
                if tip == kit { MINT } else { ICE },
            );
            self.button(
                c,
                Act::Extra(Extra::Fit),
                "MONTIEREN",
                "ENTER",
                x,
                y + 666.,
                368.,
                61.,
            );
            self.button(c, Act::Back, "ZURÜCK", "ESC", x + 384., y + 666., 200., 61.);
        }
        c.label(
            if ai {
                "Pfeiltasten zum Ändern     •     Esc zurück"
            } else {
                "Pfeiltasten zum Ändern     •     A / D oder Maus zum Drehen"
            },
            x,
            y + 772.,
            17.,
            ICE,
        );
        let px = c.w - 574.;
        let py = c.h - 181.;
        c.plate(px, py, 514., 122., DARK, 0.935);
        c.plate(px, py, 5., 122., GOLD, 1.);
        if ai {
            c.big(
                &format!("{} AM START", field.count + 1),
                px + 31.,
                py + 48.,
                40.,
                WHITE,
            );
            c.fit(
                "Gleiche Piste und Fahrphysik für dich und die KI.",
                px + 30.,
                py + 88.,
                20.,
                455.,
                ICE,
            );
        } else {
            c.big(
                &models()[kit.sled].0.to_uppercase(),
                px + 33.,
                py + 47.,
                40.,
                WHITE,
            );
            c.fit(
                &format!(
                    "{}    /    {}      ·      {}",
                    if ski() { "Schliff" } else { "Kufen" },
                    rails()[kit.rail].0,
                    self.name
                ),
                px + 30.,
                py + 87.,
                20.,
                450.,
                ICE,
            );
        }
    }
}

impl Game {
    pub fn preview_extras(&mut self, c: &mut Canvas, mut shot: impl FnMut(&View, &Canvas, &str)) {
        assert!(!self.interactive);
        self.draw(c);
        shot(&self.view, c, "Start");
        self.key(Key::KeyR, None);
        for (i, tag) in ["Klassik", "Tour", "Rennen"].iter().enumerate() {
            self.extra(Extra::Model(i));
            self.extra(Extra::Rail(i));
            self.draw(c);
            shot(&self.view, c, tag);
        }
        self.key(Key::Enter, None);
        self.key(Key::KeyK, None);
        self.draw(c);
        shot(&self.view, c, "Gegner");
        self.extra(Extra::Count(7));
        self.key(Key::Enter, None);
        self.draw(c);
        shot(&self.view, c, "Lobby");
        self.key(Key::Enter, None);
        for i in 0..110 {
            self.update(
                0.05,
                Input {
                    tuck: true,
                    ..Default::default()
                },
            );
            if i == 79 {
                self.draw(c);
                shot(&self.view, c, "Feld");
            }
        }
        self.act(Act::Leave);
        self.key(Key::KeyK, None);
        self.extra(Extra::Count(3));
        self.key(Key::KeyW, None);
        self.draw(c);
        shot(&self.view, c, "Cup");
        self.key(Key::Enter, None);
        self.draw(c);
        shot(&self.view, c, "CupLobby");
        self.key(Key::Enter, None);
        assert_eq!(self.phase, Phase::Countdown);
        self.act(Act::Leave);
        self.preview(281.);
        let edge = half_width(self.r.s) - 0.45;
        self.r.x = edge - 0.01;
        self.r.speed = 32.;
        self.r.vx = 9.;
        self.r.air = 0.;
        self.r.vy = 0.;
        self.update(STEP, Input::default());
        assert_ne!(self.r.fall, 0);
        for i in 0..300 {
            self.update(STEP, Input::default());
            if [8, 18, 31, 43, 61, 78, 99, 121, 136, 165, 188, 270, 296].contains(&i) {
                self.draw(c);
                shot(&self.view, c, &format!("Sturz{i}"));
            }
        }
        assert!(self.r.out() && self.r.done() && self.page == Page::Results);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cup::{Cup, RUNS};

    #[test]
    fn lan_cup_from_before_equipment_update_still_loads() {
        let mut cup = Cup::draw();
        cup.register("Mira", Look::default()).unwrap();
        let mut old = vec![0, 1];
        old.extend(cup.plan[..5].iter().map(|w| *w as u8));
        old.extend(b"\x04Mira");
        old.extend(Look::default().bytes());
        let loaded = Cup::decode(&old).unwrap();
        assert_eq!(loaded.field, cup.field);
        assert_eq!(loaded.plan[..5], cup.plan[..5]);
        assert!(!loaded.plan[..5].contains(&loaded.plan[5]));
    }

    #[test]
    fn workshop_models_stay_between_the_menu_and_right_edge_when_rotated() {
        for sport in [Sport::Rodel, Sport::Schi] {
            sport.during(|| {
                Track::Streif.during(|| {
                    let mut view = View::new();
                    for sled in 0..3 {
                        let mut setup = Setup::default();
                        setup.tune.kit = Kit { sled, rail: 2 };
                        setup.during(|| {
                            for i in 0..24 {
                                let angle = std::f32::consts::TAU * (i as f32 / 24.);
                                let aspect = if i % 2 == 0 { 16. / 9. } else { 4. / 3. };
                                view.camera(&Rider::default(), 0., aspect, Camera::Workshop(angle));
                                let mut vertices = 0;
                                for v in
                                    view.mesh.v.iter().filter(|v| (20. ..35.).contains(&v.kind))
                                {
                                    let p = view
                                        .scene
                                        .vp
                                        .project_point3(v.p - view.scene.eye.truncate());
                                    assert!(
                                        (0.01..0.99).contains(&p.x) && (-0.54..0.98).contains(&p.y),
                                        "{sled} {angle} {p:?}"
                                    );
                                    vertices += 1;
                                }
                                assert!(vertices > 100);
                            }
                        });
                    }
                })
            });
        }
    }

    #[test]
    fn workshop_fits_one_profile_and_does_not_replace_tuning() {
        let mut g = Game::new(false);
        let tap = |g: &mut Game, k| g.key(k, None);
        let orig = g.setup;
        tap(&mut g, Key::KeyR);
        tap(&mut g, Key::ArrowRight);
        tap(&mut g, Key::Escape);
        assert_eq!(g.setup, orig);
        tap(&mut g, Key::KeyP);
        tap(&mut g, Key::KeyR);
        tap(&mut g, Key::ArrowLeft);
        tap(&mut g, Key::ArrowDown);
        tap(&mut g, Key::ArrowRight);
        tap(&mut g, Key::Enter);
        let kit = Kit { sled: 2, rail: 1 };
        assert_eq!(g.active_setup().tune.kit, kit);
        tap(&mut g, Key::Enter);
        assert_eq!(g.setup.tune, orig.tune.equip(kit));
        assert_eq!(
            g.garage
                .load(&g.name, Track::Stelvio, Weather::Ice)
                .tune
                .kit,
            kit
        );
        assert_eq!(
            g.garage
                .load("Gast2", Track::Stelvio, Weather::Ice)
                .tune
                .kit,
            Kit::default()
        );
        for i in 0..=8 {
            assert_eq!(Kit::from_code(i).unwrap().code(), i);
        }
        assert!(Kit::from_code(9).is_none());
    }

    #[test]
    fn cpu_cup_from_menu_with_pause_restart_and_all_twelve_results() {
        Track::Streif.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.key(Key::KeyK, None);
            g.extra(Extra::Count(3));
            g.key(Key::KeyW, None);
            let enter = |g: &mut Game, c: &mut Canvas| {
                g.draw(c);
                g.key(Key::Enter, None);
            };
            enter(&mut g, &mut c);
            assert!(g.cpu() && g.cup_session());
            for run in 0..RUNS {
                enter(&mut g, &mut c);
                assert_eq!(g.phase, Phase::Countdown);
                if run == 0 {
                    for _ in 0..96 {
                        g.update(0.05, Input::default());
                    }
                    g.key(Key::Space, None);
                    let d = g.net.as_ref().unwrap().players[1].rider.s;
                    assert!(d > 0.);
                    g.update(0.1, Input::default());
                    assert_eq!(g.net.as_ref().unwrap().players[1].rider.s, d);
                    g.key(Key::KeyR, None);
                    assert_eq!(g.phase, Phase::Countdown);
                    assert!(g
                        .net
                        .as_ref()
                        .unwrap()
                        .players
                        .iter()
                        .all(|p| p.rider.s == 0.));
                }
                for _ in 0..7000 {
                    let ctrl = g.active_setup().during(|| autopilot(&g.r));
                    g.update(0.05, ctrl);
                    if g.phase == Phase::Results {
                        break;
                    }
                    if g.r.finished() {
                        g.key(Key::Enter, None);
                    }
                }
                assert_eq!(g.phase, Phase::Results);
                let cup = g.net.as_ref().unwrap().cup.as_ref().unwrap();
                assert_eq!(cup.done, run + 1);
                assert_eq!(cup.field.len(), 4);
                assert!(cup.field.iter().all(|f| f.times[run] > 0));
                assert_eq!(Cup::decode(&cup.encode()).as_ref(), Some(cup));
                if run + 1 < RUNS {
                    enter(&mut g, &mut c);
                }
            }
            assert!(g.awards().is_some());
        })
    }

    #[test]
    fn time_trial_crash_freezes_clock_and_cannot_set_a_record_even_across_finish() {
        Track::Streif.during(|| {
            let mut g = Game::new(false);
            g.new_run();
            g.phase = Phase::Racing;
            let s = length() - 1.;
            g.r = Rider {
                s,
                x: half_width(s) - 0.451,
                speed: 32.,
                vx: 9.,
                time: 112.,
                ..Default::default()
            };
            g.update(STEP, Input::default());
            assert!(g.r.out());
            let stamp = g.r.time;
            for _ in 0..60 {
                g.update(0.05, Input::default());
            }
            assert!(g.page == Page::Results && g.r.out() && !g.r.finished());
            assert_eq!(g.r.s, length());
            assert_eq!(g.r.time, stamp);
            assert!(g.records.best(&g.name).is_none());
            g.key(Key::KeyR, None);
            assert!(g.phase == Phase::Countdown && !g.r.out() && g.r.time == 0.);
        })
    }

    #[test]
    fn cpu_cup_crash_fast_forwards_and_next_run_starts_clean() {
        Track::Streif.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.key(Key::KeyK, None);
            g.key(Key::KeyW, None);
            for _ in 0..2 {
                g.draw(&mut c);
                g.key(Key::Enter, None);
            }
            for _ in 0..80 {
                g.update(0.05, Input::default());
            }
            let r = &mut g.net.as_mut().unwrap().players[0].rider;
            r.s = 281.;
            r.speed = 32.;
            r.vx = 10.;
            r.x = half_width(r.s) - 0.451;
            g.update(0.05, Input::default());
            assert!(g.r.out());
            g.key(Key::KeyR, None);
            assert_eq!(g.phase, Phase::Racing);
            for _ in 0..55 {
                g.update(0.05, Input::default());
            }
            assert_eq!(g.phase, Phase::Results);
            let cup = g.net.as_ref().unwrap().cup.as_ref().unwrap();
            assert_eq!(cup.field[0].times[0], crate::cup::DNF);
            assert_eq!(cup.place(0, 0), None);
            assert!(cup.field[1..].iter().any(|e| e.best(0).is_some()));
            assert_eq!(Cup::decode(&cup.encode()).as_ref(), Some(cup));
            for _ in 0..2 {
                g.draw(&mut c);
                g.key(Key::Enter, None);
            }
            assert!(g.phase == Phase::Countdown && !g.r.out());
        })
    }

    #[test]
    fn heavy_impact_and_bad_landing_end_the_run_permanently() {
        Track::Streif.during(|| {
            let mut a = Rider {
                speed: 32.,
                s: 281.,
                x: half_width(281.) - 0.451,
                vx: 9.,
                ..Default::default()
            };
            let mut minor = Rider { vx: 1., ..a };
            minor.step(Input::default());
            assert_eq!(minor.fall, 0);
            a.step(Input::default());
            assert_eq!(a.fall, FALL_STEPS);
            let mut b = a;
            for _ in 0..FALL_STEPS {
                a.step(Input::default());
                b.step(Input {
                    steer: 1.,
                    brake: true,
                    press: true,
                    ..Default::default()
                });
                assert_eq!((a.s, a.speed, a.x), (b.s, b.speed, b.x));
            }
            assert!(
                a.s > 281.
                    && a.time == STEP
                    && a.speed == 0.
                    && a.done()
                    && a.out()
                    && !a.finished()
            );
            let end = a;
            a.step(Input {
                steer: 1.,
                tuck: true,
                ..Default::default()
            });
            assert_eq!(a, end);
            let land = Rider {
                speed: 30.,
                s: 281.,
                air: 0.01,
                vy: -11.,
                ..Default::default()
            };
            let mut straight = land;
            let mut skew = Rider {
                vx: -6.,
                lean: -1.,
                ..land
            };
            skew.step(Input::default());
            straight.step(Input::default());
            assert_eq!(straight.fall, 0);
            assert_eq!(skew.fall, -FALL_STEPS);
        })
    }

    #[test]
    fn lan_guest_and_host_share_the_fitted_kit_and_crash() {
        Track::Streif.during(|| {
            let (mut h, mut guests) = Session::local_grid(2).unwrap();
            let g = &mut guests[0];
            let tick = |h: &mut Session, g: &mut Session| {
                g.update(0.05, Input::default());
                h.update(0.05, Input::default());
            };
            for _ in 0..20 {
                tick(&mut h, g);
            }
            let kit = Kit { sled: 2, rail: 2 };
            g.prepare(Tune::default().equip(kit), false);
            for _ in 0..15 {
                tick(&mut h, g);
            }
            assert_eq!(h.players[1].tune.kit, kit);
            assert!(h.start());
            for _ in 0..85 {
                tick(&mut h, g);
            }
            let r = &mut h.players[1].rider;
            r.s = 281.;
            r.speed = 32.;
            r.vx = 9.;
            r.x = half_width(r.s) - 0.451;
            for _ in 0..6 {
                tick(&mut h, g);
            }
            assert!(h.players[1].rider.fall > 0);
            assert!(g.local().unwrap().rider.fall > 0);
            assert_eq!(g.local().unwrap().rider.kit, kit);
            for _ in 0..55 {
                tick(&mut h, g);
            }
            assert_eq!(h.phase, Phase::Racing);
            assert!(h.players[1].rider.out() && h.players[1].rider.done());
            assert!(g.local().unwrap().rider.done());
            assert!(h.players[0].rider.standing(&h.players[1].rider).is_lt());
            h.players[0].rider.s = length();
            for _ in 0..5 {
                tick(&mut h, g);
            }
            assert_eq!(g.phase, Phase::Results);
            assert!(g.players[0].rider.finished());
            assert!(g.local().unwrap().rider.out());
        })
    }
}
