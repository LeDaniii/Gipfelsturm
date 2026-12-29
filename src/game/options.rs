//! Die Optionen liegen über dem bisherigen Bildschirm. Damit bleibt eine
//! Rennuhr auch im KI-Feld während der Pause stehen.
use super::*;
use crate::graphics::Quality;
use std::path::PathBuf;

const LEFT: f32 = 72.;
const WIDTH: f32 = 742.;
const BAR: f32 = LEFT + 206.;
const SPAN: f32 = 406.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Setting {
    Volume(usize),
    Graphics(Quality),
    Camera,
    Essig,
    Blur,
    Ghost,
    Guide,
    GateCounter,
    GateTone,
}

pub(super) struct Options {
    pub(super) open: bool,
    pub(super) drag: Option<usize>,
    pub(super) blur: bool,
    pub(super) essig: bool,
    pub(super) gate_counter: bool,
    pub(super) gate_tone: bool,
    quality: Quality,
    quality_override: Option<Quality>,
    levels: [u8; 3],
    failed: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            open: false,
            drag: None,
            blur: true,
            essig: false,
            gate_counter: false,
            gate_tone: false,
            quality: Quality::Auto,
            quality_override: None,
            levels: [100; 3],
            failed: false,
        }
    }
}

fn path() -> Option<PathBuf> {
    // Bestehende Optionen bleiben in der bisherigen Konfigurationsdatei.
    if let Some(p) = crate::profile::local_app_data() {
        return Some(p.join("Gipfelsturm/Optionen.cfg"));
    }
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| Some(PathBuf::from(std::env::var_os("HOME")?).join(".config")))?;
    Some(base.join("Gipfelsturm/Optionen.cfg"))
}

impl Game {
    pub(crate) fn graphics_quality(&self) -> Quality {
        self.options
            .quality_override
            .unwrap_or(self.options.quality)
    }

    // Ein Startparameter gilt nur für diese Sitzung, auch wenn z. B. die Musik geändert wird.
    pub(crate) fn set_graphics_quality(&mut self, quality: Quality) {
        self.options.quality_override = Some(quality);
    }

    pub(super) fn load_options(&mut self) {
        if self.interactive {
            if let Some(text) = path().and_then(|p| std::fs::read_to_string(p).ok()) {
                self.restore_options(&text);
            }
            self.apply_volumes();
        }
    }

    fn restore_options(&mut self, text: &str) {
        for (name, value) in text.lines().filter_map(|s| s.split_once('=')) {
            if name.trim() == "grafik" {
                if let Some(quality) = Quality::parse(value.trim()) {
                    self.options.quality = quality;
                }
                continue;
            }
            let Ok(n) = value.trim().parse::<u8>() else {
                continue;
            };
            match name.trim() {
                "gesamt" => self.options.levels[0] = n.min(100),
                "musik" => self.options.levels[1] = n.min(100),
                "effekte" => self.options.levels[2] = n.min(100),
                "kamera" => {
                    self.race_view = match n {
                        1 => RaceView::Near,
                        2 => RaceView::Helmet,
                        _ => RaceView::Chase,
                    }
                }
                "essig" if n <= 1 => self.options.essig = n == 1,
                "bewegungsunschaerfe" if n <= 1 => self.options.blur = n == 1,
                "geist" if n <= 1 => self.ghost = n == 1,
                "slalomhilfe" if n <= 1 => self.slalom_help = n == 1,
                "torzaehler" if n <= 1 => self.options.gate_counter = n == 1,
                "zaehlton" if n <= 1 => self.options.gate_tone = n == 1,
                _ => {}
            }
        }
    }

    fn options_text(&self) -> String {
        let [master, music, effects] = self.options.levels;
        let camera = match self.race_view {
            RaceView::Chase => 0,
            RaceView::Near => 1,
            RaceView::Helmet => 2,
        };
        format!(
            "gesamt={master}\nmusik={music}\neffekte={effects}\nkamera={camera}\nbewegungsunschaerfe={}\ngeist={}\nslalomhilfe={}\ntorzaehler={}\nzaehlton={}\nessig={}\ngrafik={}\n",
            self.options.blur as u8, self.ghost as u8, self.slalom_help as u8,
            self.options.gate_counter as u8, self.options.gate_tone as u8, self.options.essig as u8,
            self.options.quality.key()
        )
    }

    fn save_options(&mut self) {
        if !self.interactive {
            return;
        }
        let write = || -> std::io::Result<()> {
            let p = path().ok_or_else(|| std::io::Error::other("Kein Benutzerverzeichnis"))?;
            std::fs::create_dir_all(p.parent().unwrap())?;
            let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
            std::fs::write(&tmp, self.options_text())?;
            if let Err(e) = std::fs::rename(&tmp, p) {
                let _ = std::fs::remove_file(tmp);
                return Err(e);
            }
            Ok(())
        };
        self.options.failed = write().is_err();
    }

    fn apply_volumes(&self) {
        if let Some(a) = &self.audio {
            let [master, music, effects] = self.options.levels;
            a.set_volumes(master, music, effects);
        }
    }

    pub(super) fn toggle_options(&mut self) {
        self.finish_volume();
        self.options.open = !self.options.open;
        self.buttons.clear();
        self.selected = 0;
    }

    pub(super) fn slide_volume(&mut self, index: usize) {
        let level = ((self.cursor.x - BAR) * 100. / SPAN)
            .round()
            .clamp(0., 100.) as u8;
        if self.options.levels[index] != level {
            self.options.levels[index] = level;
            self.apply_volumes();
        }
    }

    // Beim Ziehen ist der Pegel sofort hörbar. Geschrieben wird erst beim Loslassen.
    pub(super) fn finish_volume(&mut self) {
        if let Some(i) = self.options.drag.take() {
            if i != 1 {
                self.sound(Cue::Click);
            }
            self.save_options();
        }
    }

    pub(super) fn change_setting(&mut self, setting: Setting, up: bool) {
        match setting {
            Setting::Volume(i) => {
                let v = &mut self.options.levels[i];
                *v = if up {
                    (*v + 5).min(100)
                } else {
                    v.saturating_sub(5)
                };
                self.apply_volumes();
            }
            Setting::Graphics(quality) => {
                self.options.quality_override = None;
                self.options.quality = quality;
            }
            Setting::Camera => {
                let helmet = self.helmet_available();
                self.race_view = self.race_view.next(helmet);
                if !up && helmet {
                    self.race_view = self.race_view.next(helmet);
                }
            }
            Setting::Essig => {
                self.options.essig = !self.options.essig;
                self.steering = Default::default();
            }
            Setting::Blur => self.options.blur = !self.options.blur,
            Setting::Ghost => self.ghost = !self.ghost,
            Setting::Guide => self.slalom_help = !self.slalom_help,
            Setting::GateCounter => {
                self.options.gate_counter = !self.options.gate_counter;
                self.gate_flash = 0.;
            }
            Setting::GateTone => self.options.gate_tone = !self.options.gate_tone,
        }
        self.save_options();
    }

    pub(super) fn options_key(&mut self, key: Key) {
        use Key::*;
        let current = self.buttons.get(self.selected).map(|b| b.act);
        match key {
            Escape | KeyO => self.act(Act::Options),
            KeyM => self.act(Act::Sound),
            KeyB => self.act(Act::Music),
            ArrowUp | ArrowDown | Tab if !self.buttons.is_empty() => {
                let n = self.buttons.len();
                let step = if key == ArrowUp { n - 1 } else { 1 };
                // Alle Grafikstufen bilden für die vertikale Navigation eine Zeile.
                let leaving_row = matches!(current, Some(Act::Setting(Setting::Graphics(_))));
                for _ in 0..n {
                    self.selected = (self.selected + step) % n;
                    let Act::Setting(Setting::Graphics(q)) = self.buttons[self.selected].act else {
                        break;
                    };
                    if !leaving_row && q == self.graphics_quality() {
                        break;
                    }
                }
                self.sound(Cue::Click);
            }
            ArrowLeft | ArrowRight => {
                if let Some(Act::Setting(Setting::Graphics(q))) = current {
                    let levels = Quality::ALL;
                    let i = levels.iter().position(|&level| level == q).unwrap();
                    let delta = if key == ArrowRight {
                        1
                    } else {
                        levels.len() - 1
                    };
                    self.selected = self.selected - i + (i + delta) % levels.len();
                }
                if let Some(Act::Setting(setting)) = self.buttons.get(self.selected).map(|b| b.act)
                {
                    self.change_setting(setting, key == ArrowRight);
                    self.sound(Cue::Click);
                }
            }
            Enter | NumpadEnter | Space => {
                if let Some(Act::Setting(Setting::Volume(_))) = current {
                    self.selected += 1;
                } else if let Some(act) = current {
                    self.act(act);
                }
            }
            _ => {}
        }
    }

    pub(super) fn options_screen(&mut self, c: &mut Canvas) {
        let y = (c.h - 810.) * 0.5;
        let x = LEFT;
        c.rect(
            0.,
            0.,
            c.w,
            c.h,
            DARK,
            if self.page == Page::Home { 0.16 } else { 0.47 },
        );
        c.grad(0., 0., x + WIDTH + 28., c.h, DARK, 0.995, 0.94);
        c.grad(x + WIDTH + 28., 0., 286., c.h, DARK, 0.94, 0.);
        c.peak(x, y + 31., 41.);
        c.big("OPTIONEN", x + 78., y + 76., 75., WHITE);
        c.label("LAUTSTÄRKE", x + 2., y + 122., 21., ICE);
        if self.muted {
            c.right(0, "STUMM", x + WIDTH, y + 122., 19., GOLD);
        }
        for (i, label) in ["Gesamt", "Musik", "Effekte"].into_iter().enumerate() {
            let top = y + 136. + i as f32 * 58.;
            let focus = self.selected == self.buttons.len();
            self.buttons.push(Button {
                act: Act::Setting(Setting::Volume(i)),
                pos: vec2(BAR - 17., top),
                size: vec2(SPAN + 34., 52.),
            });
            let amount = self.options.levels[i];
            let fill = SPAN * amount as f32 / 100.;
            let accent = if focus { FIRE } else { MINT };
            c.plate(
                x,
                top,
                WIDTH,
                52.,
                if focus { 0x214869 } else { 0x10304d },
                0.95,
            );
            if focus {
                c.plate(x, top, 5., 52., FIRE, 1.);
            }
            c.label(label, x + 24., top + 34., 24., WHITE);
            c.rect(BAR, top + 22., SPAN, 8., 0x476681, 1.);
            c.rect(BAR, top + 22., fill, 8., accent, 1.);
            for j in 1..10 {
                c.rect(BAR + SPAN * j as f32 / 10., top + 22., 1.5, 8., DARK, 0.47);
            }
            c.plate(BAR + fill - 8., top + 12., 12., 28., WHITE, 1.);
            c.right(
                1,
                &format!("{amount} %"),
                x + WIDTH - 19.,
                top + 37.,
                30.,
                WHITE,
            );
        }
        let music = self.music_label();
        self.button(
            c,
            Act::Sound,
            if self.muted { "TON AN" } else { "STUMM" },
            "M",
            x,
            y + 320.,
            172.,
            41.,
        );
        self.button(
            c,
            Act::Music,
            music.strip_prefix("B   ").unwrap_or(music),
            "B",
            x + 187.,
            y + 320.,
            WIDTH - 187.,
            41.,
        );
        c.label("GRAFIK, KAMERA & RENNEN", x + 2., y + 391., 21., ICE);
        let top = y + 403.;
        let step = (WIDTH - 187. + 6.) / Quality::ALL.len() as f32;
        c.plate(x, top, 181., 38., 0x10304d, 0.95);
        c.label("Grafikqualität", x + 24., top + 26., 21., WHITE);
        for (i, q) in Quality::ALL.into_iter().enumerate() {
            let left = x + 187. + i as f32 * step;
            let focus = self.selected == self.buttons.len();
            let active = q == self.graphics_quality();
            self.buttons.push(Button {
                act: Act::Setting(Setting::Graphics(q)),
                pos: vec2(left, top),
                size: vec2(step - 6., 38.),
            });
            let bg = if active {
                MINT
            } else if focus {
                0x214869
            } else {
                0x10304d
            };
            c.plate(left, top, step - 6., 38., bg, 0.98);
            if focus {
                c.plate(left, top, 5., 38., FIRE, 1.);
            }
            c.mid(
                0,
                q.label(),
                left + step * 0.5,
                top + 26.,
                21.,
                if active { DARK } else { WHITE },
            );
        }
        let camera = match self.race_view {
            RaceView::Helmet if self.helmet_available() => "Helmkamera",
            RaceView::Near => "Nah",
            _ => "Verfolger",
        };
        let toggle = |on| if on { "An" } else { "Aus" };
        for (i, (act, label, value)) in [
            (Setting::Camera, "Rennkamera", camera),
            (
                Setting::Essig,
                "Essig",
                if self.options.essig {
                    "Drei Lenkstufen"
                } else {
                    "Klassisch"
                },
            ),
            (
                Setting::Blur,
                "Bewegungsunschärfe",
                toggle(self.options.blur),
            ),
            (Setting::Ghost, "Geist im Zeitfahren", toggle(self.ghost)),
            (
                Setting::Guide,
                "Goldene Linie im Slalom",
                toggle(self.slalom_help),
            ),
            (
                Setting::GateCounter,
                "Torzähler",
                toggle(self.options.gate_counter),
            ),
            (
                Setting::GateTone,
                "Zählton am Tor",
                toggle(self.options.gate_tone),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let top = y + 444. + i as f32 * 41.;
            let focus = self.selected == self.buttons.len();
            self.buttons.push(Button {
                act: Act::Setting(act),
                pos: vec2(x, top),
                size: vec2(WIDTH, 38.),
            });
            c.plate(
                x,
                top,
                WIDTH,
                38.,
                if focus { 0x214869 } else { 0x10304d },
                0.95,
            );
            if focus {
                c.plate(x, top, 5., 38., FIRE, 1.);
            }
            let label_x = x + 24.;
            let value_x = x + WIDTH - 55.;
            c.label(label, label_x, top + 26., 21., WHITE);
            if act == Setting::Essig {
                let note_x = label_x + c.width(0, label, 21.) + 12.;
                c.fit(
                    "(Kann mi net für an Spielstil entscheiden)",
                    note_x,
                    top + 26.,
                    18.,
                    value_x - c.width(0, value, 21.) - note_x - 16.,
                    ICE,
                );
            }
            c.right(
                0,
                value,
                value_x,
                top + 26.,
                21.,
                if value == "Aus" { ICE } else { MINT },
            );
            if act == Setting::Essig {
                let left = x + WIDTH - 38.;
                let edge = if focus { WHITE } else { ICE };
                c.rect(
                    left,
                    top + 8.,
                    22.,
                    22.,
                    if self.options.essig { MINT } else { edge },
                    1.,
                );
                if self.options.essig {
                    let joint = vec2(left + 9., top + 24.);
                    c.line(vec2(left + 4., top + 19.), joint, 3., DARK, 1.);
                    c.line(joint, vec2(left + 18., top + 14.), 3., DARK, 1.);
                } else {
                    c.rect(left + 2., top + 10., 18., 18., DARK, 1.);
                }
                continue;
            }
            let tip = vec2(x + WIDTH - 21., top + 19.);
            for sign in [-1., 1.] {
                c.line(
                    tip + vec2(-7., sign * 7.),
                    tip,
                    2.4,
                    if focus { WHITE } else { ICE },
                    1.,
                );
            }
        }
        self.button(c, Act::Options, "ZURÜCK", "ESC", x, y + 738., 212., 50.);
        if self.options.failed {
            c.fit(
                "Speichern fehlgeschlagen. Gilt nur für diese Sitzung.",
                x + 244.,
                y + 770.,
                19.,
                WIDTH - 250.,
                GOLD,
            );
        } else if self
            .buttons
            .get(self.selected)
            .is_some_and(|b| b.act == Act::Setting(Setting::Essig))
        {
            c.fit(
                "Abfahrt    ·    A/D mittel    ·    mit W weit    ·    mit S eng",
                x + 244.,
                y + 770.,
                19.,
                WIDTH - 250.,
                ICE,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn graphics_preferences_preserve_legacy_settings_and_session_overrides() {
        let mut game = Game::new(false);
        game.restore_options("musik=58\nkamera=2\n");
        assert_eq!(game.graphics_quality(), Quality::Auto);
        game.restore_options("grafik=unbekannt\n");
        assert_eq!(game.graphics_quality(), Quality::Auto);
        for q in Quality::ALL {
            game.change_setting(Setting::Graphics(q), true);
            assert_eq!(game.graphics_quality(), q);
            game.set_graphics_quality(Quality::Low);
            assert_eq!(game.graphics_quality(), Quality::Low);
            let mut other = Game::new(false);
            other.restore_options(&game.options_text());
            assert_eq!(other.graphics_quality(), q);
            assert_eq!(other.options.levels[1], 58);
            assert_eq!(other.race_view, RaceView::Helmet);
        }
    }

    #[test]
    fn graphics_selection_with_mouse_and_keyboard_from_home_and_pause() {
        let mut g = Game::new(false);
        let mut c = Canvas::new(1280, 720);
        g.key(Key::KeyO, None);
        g.draw(&mut c);
        for q in Quality::ALL {
            let b = g
                .buttons
                .iter()
                .find(|b| b.act == Act::Setting(Setting::Graphics(q)))
                .unwrap();
            let center = b.pos + b.size * 0.5;
            assert!(b.pos.cmpge(Vec2::ZERO).all() && (b.pos + b.size).cmple(vec2(c.w, c.h)).all());
            assert!(c.width(0, q.label(), 21.) < b.size.x - 12.);
            assert_eq!(g.buttons.iter().filter(|b| b.hit(center)).count(), 1);
            g.mouse(center);
            g.click();
            assert_eq!(g.graphics_quality(), q);
        }
        g.key(Key::Escape, None);
        g.new_run();
        g.key(Key::Escape, None);
        g.key(Key::KeyO, None);
        g.draw(&mut c);
        let before = g.r;
        g.selected = g.buttons.iter().position(|b| b.act == Act::Music).unwrap();
        g.key(Key::ArrowDown, None);
        assert_eq!(
            g.buttons[g.selected].act,
            Act::Setting(Setting::Graphics(Quality::Ultra))
        );
        g.key(Key::ArrowRight, None);
        assert_eq!(g.graphics_quality(), Quality::Auto);
        g.key(Key::ArrowDown, None);
        assert_eq!(g.buttons[g.selected].act, Act::Setting(Setting::Camera));
        g.key(Key::ArrowUp, None);
        g.key(Key::ArrowLeft, None);
        assert_eq!(g.graphics_quality(), Quality::Ultra);
        g.key(Key::ArrowUp, None);
        assert_eq!(g.buttons[g.selected].act, Act::Music);
        g.key(Key::Escape, None);
        g.key(Key::Escape, None);
        assert!(g.page == Page::Run);
        assert_eq!(g.r, before);
    }

    #[test]
    fn drag_mix_and_keep_keyboard_changes_in_a_paused_race() {
        Track::Schladming.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.draw(&mut c);
            let button = g.buttons.iter().find(|b| b.act == Act::Options).unwrap();
            let center = button.pos + button.size * 0.5;
            assert!(center.x > 0. && center.x < c.w && center.y > 0. && center.y < c.h);
            g.mouse(center);
            g.click();
            assert!(g.options.open);
            g.draw(&mut c);
            g.mouse(vec2(BAR + SPAN * 0.4, 240.));
            g.click();
            assert_eq!(g.options.levels, [100, 40, 100]);
            g.mouse(vec2(BAR + SPAN * 0.20, 100.));
            g.release();
            g.key(Key::ArrowRight, None);
            assert_eq!(g.options.levels, [100, 25, 100]);
            g.key(Key::Escape, None);
            assert!(!g.options.open && g.page == Page::Home);
            g.new_run();
            g.key(Key::Escape, None);
            g.key(Key::KeyO, None);
            g.draw(&mut c);
            g.key(Key::ArrowLeft, None);
            g.update(0.1, Input::default());
            assert!(g.options.open && g.page == Page::Pause && g.options.levels[0] == 95);
            g.key(Key::Escape, None);
            assert!(!g.options.open && g.page == Page::Pause);
            g.key(Key::Escape, None);
            assert!(g.page == Page::Run);
        });
    }
    #[test]
    fn essig_is_optional_and_switches_from_pause_without_restarting() {
        Sport::Schi.during(|| {
            Track::Streif.during(|| {
                let mut g = Game::new(false);
                g.restore_options("musik=58\nkamera=2\nessig=9\n");
                assert!(!g.options.essig);
                g.new_run();
                g.phase = Phase::Racing;
                g.r.s = 760.;
                g.r.speed = 30.;
                g.r.tuck = 1.;
                let before = g.r;
                g.key(Key::Escape, None);
                g.key(Key::KeyO, None);
                let mut canvas = Canvas::new(1280, 720);
                g.draw(&mut canvas);
                let row = g
                    .buttons
                    .iter()
                    .find(|b| b.act == Act::Setting(Setting::Essig))
                    .unwrap();
                let check = row.pos + vec2(row.size.x - 27., row.size.y * 0.5);
                g.mouse(check);
                g.click();
                assert!(g.options.essig);
                let mut saved = Game::new(false);
                saved.restore_options(&g.options_text());
                assert!(saved.options.essig);
                assert_eq!(saved.race_view, RaceView::Helmet);
                assert_eq!(saved.options.levels[1], 58);
                g.key(Key::ArrowLeft, None);
                assert!(!g.options.essig);
                saved.restore_options(&g.options_text());
                assert!(!saved.options.essig);
                g.key(Key::Space, None);
                g.key(Key::Escape, None);
                g.key(Key::Escape, None);
                assert!(g.options.essig && g.page == Page::Run);
                assert_eq!(g.r, before);
                g.new_run();
                assert!(g.options.essig);
            })
        });
    }

    #[test]
    fn gate_settings_default_off_and_round_trip_independently() {
        let mut game = Game::new(false);
        assert!(!game.options.gate_counter && !game.options.gate_tone);
        game.restore_options("musik=58\nslalomhilfe=1\n");
        assert!(!game.options.gate_counter && !game.options.gate_tone);
        for (setting, show, tone) in [
            (Setting::GateCounter, true, false),
            (Setting::GateTone, true, true),
            (Setting::GateCounter, false, true),
            (Setting::GateTone, false, false),
        ] {
            game.change_setting(setting, true);
            let mut other = Game::new(false);
            other.restore_options(&game.options_text());
            assert_eq!(other.options.gate_counter, show);
            assert_eq!(other.options.gate_tone, tone);
            assert!(other.slalom_help);
            assert_eq!(other.options.levels[1], 58);
        }
    }

    #[test]
    fn crossing_gates_does_not_depend_on_counter_or_tone() {
        Sport::Schi.during(|| {
            for course in [Track::Nationale, Track::Schladming] {
                course.during(|| {
                    for show in [false, true] {
                        for tone in [false, true] {
                            let mut game = Game::new(false);
                            game.audio = Some(Audio::offline());
                            game.options.gate_counter = show;
                            game.options.gate_tone = tone;
                            game.new_run();
                            game.phase = Phase::Racing;
                            game.r.time = 3.;
                            game.r.s = gates()[0].s - 0.02;
                            game.r.x = gates()[0].x;
                            game.r.speed = 18.;
                            game.update(STEP, Input::default());
                            assert_eq!(
                                (game.r.next_gate, game.r.missed, game.r.penalty),
                                (1, 0, 0.)
                            );
                            assert_eq!(game.gate_flash > 0., show && !course.is_slalom());
                            assert_eq!(game.audio.as_ref().unwrap().cue_pending(Cue::Gate), tone);
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn restore_is_bounded_and_round_trips_without_io() {
        let mut game = Game::new(false);
        game.restore_options("musik=174\ngesamt=0\neffekte=39\nkamera=2\nslalomhilfe=0\ngeist=0\nbewegungsunschaerfe=0\nmusik=abc");
        let mut other = Game::new(false);
        other.restore_options(&game.options_text());
        assert_eq!(other.options.levels, [0, 100, 39]);
        assert_eq!(other.race_view, RaceView::Helmet);
        assert!(!other.ghost && !other.slalom_help && !other.options.blur);
    }
}
