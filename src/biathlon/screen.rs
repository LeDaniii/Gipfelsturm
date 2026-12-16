use super::{
    net::{Phase, Player},
    session::Page,
    Biathlon, Runner, CENTRE, ENTRY, EXIT, EXTRA, LAP, PENALTY, STOP,
};
use crate::{
    hochfilzen::{grade, pose, section},
    ui::*,
};
use glam::{vec2, Vec2};
use std::f32::consts::TAU;
use winit::keyboard::KeyCode as Key;

const BLUE: u32 = 0x143951;
const TEAL: u32 = 0x006a70;
fn stamp(seconds: f32) -> String {
    let n = (seconds * 100.).round() as u32;
    format!("{:02}:{:02},{:02}", n / 6000, n / 100 % 60, n % 100)
}
fn arc(c: &mut Canvas, centre: Vec2, r: f32, thickness: f32, fraction: f32, col: u32) {
    let n = ((r * 1.6).clamp(16., 112.) * fraction).ceil() as i32;
    let point = |i: i32| Vec2::from_angle(TAU * (fraction * i as f32 / n as f32 - 0.25));
    for i in 0..n {
        let a = point(i);
        let b = point(i + 1);
        c.polygon(
            [
                centre + a * r,
                centre + b * r,
                centre + b * (r - thickness),
                centre + a * (r - thickness),
            ],
            col,
            1.,
        );
    }
}
fn disc(c: &mut Canvas, p: Vec2, r: f32, col: u32) {
    arc(c, p, r, r, 1., col);
}
fn number(c: &mut Canvas, p: &Player, x: f32, y: f32) {
    c.plate(x, y - 23., 38., 30., p.look.marker(p.id), 1.);
    c.mid(1, &format!("{:02}", p.id + 1), x + 21., y, 23., WHITE);
}
fn dots(c: &mut Canvas, r: &Runner, x: f32, y: f32, spacing: f32) {
    for j in 0..10 {
        let pos = vec2(x + spacing * (j as f32 + if j >= 5 { 0.52 } else { 0. }), y);
        let filled = j < r.attempts;
        disc(
            c,
            pos,
            spacing * 0.36,
            if filled {
                if r.hits & (1 << j) != 0 {
                    MINT
                } else {
                    FIRE
                }
            } else {
                0x537188
            },
        );
        if !filled {
            disc(c, pos, spacing * 0.21, DARK);
        }
    }
}
impl Biathlon {
    fn button(&mut self, c: &mut Canvas, key: Key, rect: [f32; 4], text: &str, hint: &str) {
        let [x, y, w, h] = rect;
        let focus = self.selected == self.buttons.len();
        self.buttons.push((vec2(x, y), vec2(x + w, y + h), key));
        c.plate(x, y, w, h, if focus { FIRE } else { BLUE }, 0.98);
        if !focus {
            c.plate(x, y, 4., h, 0x6799b2, 1.);
        }
        if hint.is_empty() {
            c.mid(
                1,
                text,
                x + w / 2. + h * 0.09,
                y + h * 0.69,
                h * 0.57,
                WHITE,
            );
        } else {
            c.big(text, x + 21., y + h * 0.69, h * 0.53, WHITE);
            c.right(
                0,
                hint,
                x + w - 15.,
                y + h * 0.62,
                16.,
                if focus { WHITE } else { ICE },
            );
        }
    }
    pub(super) fn overlay(&mut self, c: &mut Canvas) {
        if matches!(self.page, Page::Run | Page::Pause | Page::Quit) {
            self.hud(c);
            if self.page != Page::Run {
                let x = c.w / 2. - 237.;
                let y = c.h / 2. - 155.;
                c.rect(0., 0., c.w, c.h, DARK, 0.54);
                c.rect(x - 32., y - 22., 536., 347., DARK, 0.96);
                c.big(
                    if self.page == Page::Pause {
                        "PAUSE"
                    } else {
                        "LAN-RENNEN"
                    },
                    x,
                    y + 43.,
                    55.,
                    WHITE,
                );
                self.button(c, Key::Enter, [x, y + 73., 452., 57.], "WEITER", "ENTER");
                if self.page == Page::Pause {
                    self.button(c, Key::KeyR, [x, y + 142., 452., 57.], "NEUSTART", "R");
                } else {
                    c.label(
                        "Währenddessen läuft das Rennen weiter.",
                        x,
                        y + 178.,
                        20.,
                        GOLD,
                    );
                }
                self.button(
                    c,
                    Key::KeyQ,
                    [x, y + 211., 452., 57.],
                    "RENNEN VERLASSEN",
                    "Q",
                );
            }
        } else {
            self.menu(c);
        }
        if let Some((msg, t)) = &self.audio_status {
            if self.time - t < 1.6 {
                c.plate(c.w * 0.5 - 154., c.h - 65., 308., 39., DARK, 0.98);
                c.mid(0, msg, c.w / 2., c.h - 40., 19., WHITE);
            }
        }
    }
    fn menu(&mut self, c: &mut Canvas) {
        let y = (c.h - 810.) / 2.;
        let x = 74.;
        c.grad(0., 0., 620., c.h, 0x031328, 0.995, 0.94);
        c.grad(620., 0., c.w * 0.26, c.h, 0x031328, 0.94, 0.);
        c.peak(x, y + 43., 32.);
        c.label("GIPFELSTURM", x + 56., y + 67., 21., WHITE);
        c.rect(x + 226., y + 50., 3., 18., FIRE, 1.);
        c.label("NORDISCH", x + 246., y + 67., 19., MINT);
        for (i, col) in [0xeb1437, WHITE, 0xeb1437].into_iter().enumerate() {
            c.rect(x + 494., y + 42. + i as f32 * 10., 47., 10., col, 1.);
        }
        let title = match self.page {
            Page::Home => "BIATHLON",
            Page::Search => "BEITRETEN",
            Page::Lobby => "STARTFELD",
            _ => "ERGEBNIS",
        };
        c.big(title, x - 3., y + 171., 97., WHITE);
        c.big("HOCHFILZEN", x + 3., y + 222., 45., FIRE);
        c.label(
            "TIROL     /     2,1 KM     /     SPRINT",
            x + 247.,
            y + 219.,
            19.,
            ICE,
        );
        let w = 545.;
        match self.page {
            Page::Home => {
                c.label("3 RUNDEN", x + 3., y + 267., 18., MINT);
                c.label("2 × 5 SCHEIBEN", x + 160., y + 267., 18., WHITE);
                c.label("80 m STRAFRUNDE", x + 353., y + 267., 18., WHITE);
                c.rect(x, y + 286., w, 1., ICE, 0.45);
                self.button(
                    c,
                    Key::Enter,
                    [x, y + 310., w, 65.],
                    if self.count > 0 {
                        "MASSENSTART"
                    } else {
                        "ZEITLAUF"
                    },
                    "ENTER",
                );
                self.button(c, Key::ArrowLeft, [x, y + 388., 53., 49.], "<", "");
                c.mid(
                    0,
                    &if self.count == 0 {
                        "Solo".into()
                    } else {
                        format!("{} KI-Gegner", self.count)
                    },
                    x + 140.,
                    y + 420.,
                    21.,
                    WHITE,
                );
                self.button(c, Key::ArrowRight, [x + 221., y + 388., 53., 49.], ">", "");
                self.button(
                    c,
                    Key::KeyK,
                    [x + 292., y + 388., 253., 49.],
                    ["EINSTEIGER", "SPORT", "PROFI"][self.level as usize],
                    "K",
                );
                self.button(c, Key::KeyH, [x, y + 455., 268., 55.], "LAN ERSTELLEN", "H");
                self.button(
                    c,
                    Key::KeyJ,
                    [x + 278., y + 455., 267., 55.],
                    "BEITRETEN",
                    "J",
                );
                for (i, (k, txt)) in [
                    ("A   /   D", "Abwechselnd skaten, die Spur folgt der Loipe"),
                    ("W   /   SHIFT", "Stockschub halten   /   Sprint"),
                    ("S", "Bergab in die Hocke, Kraft zurückholen"),
                    ("LEERTASTE", "Im grünen Ring drücken, Puls beachten"),
                ]
                .into_iter()
                .enumerate()
                {
                    let py = y + 561. + i as f32 * 34.;
                    c.label(k, x + 3., py, 17., MINT);
                    c.fit(txt, x + 122., py, 19., 435., WHITE);
                }
                self.button(c, Key::Escape, [x, y + 696., 245., 49.], "HAUPTMENÜ", "ESC");
                if let Some(t) = self.best {
                    c.right(
                        0,
                        &format!("Bestzeit   {}", stamp(t)),
                        x + w,
                        y + 728.,
                        19.,
                        GOLD,
                    );
                }
            }
            Page::Search => {
                c.label("HOST-IP EINGEBEN ODER RAUM WÄHLEN", x, y + 273., 19., ICE);
                c.rect(x, y + 297., 323., 54., 0x0c2d47, 1.);
                c.label(&format!("{}_", self.address), x + 16., y + 333., 23., WHITE);
                self.button(
                    c,
                    Key::Enter,
                    [x + 336., y + 297., 209., 54.],
                    "LOS",
                    "ENTER",
                );
                let rooms = self
                    .discovery
                    .as_ref()
                    .map(|d| d.rooms.clone())
                    .unwrap_or_default();
                if rooms.is_empty() {
                    c.label("Suche offene Rennen im LAN …", x, y + 404., 22., MINT);
                }
                for (i, (label, ip)) in rooms.iter().take(6).enumerate() {
                    self.button(
                        c,
                        [Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6][i],
                        [x, y + 368. + i as f32 * 49., w, 44.],
                        label,
                        ip,
                    );
                }
                self.button(c, Key::Escape, [x, y + 691., 253., 49.], "ZURÜCK", "ESC");
            }
            Page::Lobby => {
                let n = self.net.as_ref().unwrap();
                let host = n.is_host();
                c.fit(
                    &if host {
                        format!("HOST    /    {}", n.addresses())
                    } else if n.local().is_some() {
                        "VERBUNDEN   /   DER HOST STARTET".into()
                    } else {
                        "VERBINDUNG WIRD HERGESTELLT …".into()
                    },
                    x,
                    y + 267.,
                    19.,
                    w,
                    ICE,
                );
                for (i, p) in self.field().iter().enumerate() {
                    let py = y + 321. + i as f32 * 39.;
                    number(c, p, x, py);
                    c.fit(&p.name, x + 60., py, 22., 320., WHITE);
                    c.right(
                        0,
                        if p.id == self.me() {
                            "DU"
                        } else if p.id == 0 {
                            "HOST"
                        } else {
                            "BEREIT"
                        },
                        x + w,
                        py,
                        17.,
                        MINT,
                    );
                }
                if host {
                    self.button(c, Key::Enter, [x, y + 671., 296., 55.], "STARTEN", "ENTER");
                }
                self.button(
                    c,
                    Key::Escape,
                    [x + 313., y + 671., 232., 55.],
                    "VERLASSEN",
                    "ESC",
                );
            }
            Page::Results => {
                c.label("PL.", x, y + 273., 16., ICE);
                c.label("NAME", x + 50., y + 273., 16., ICE);
                c.label("SCHEIBEN", x + 238., y + 273., 16., ICE);
                c.right(0, "EXTRA", x + 410., y + 273., 16., ICE);
                c.right(0, "ZEIT", x + 544., y + 273., 16., ICE);
                for (i, p) in self.ranking().iter().enumerate() {
                    let py = y + 323. + 44. * i as f32;
                    let r = p.runner;
                    c.plate(
                        x - 6.,
                        py - 29.,
                        554.,
                        39.,
                        if p.id == self.me() { TEAL } else { BLUE },
                        0.96,
                    );
                    c.big(
                        &format!("{:02}", i + 1),
                        x + 6.,
                        py,
                        27.,
                        if i == 0 { GOLD } else { WHITE },
                    );
                    c.fit(&p.name, x + 52., py, 20., 161., WHITE);
                    dots(c, &r, x + 229., py - 7., 11.);
                    c.right(
                        0,
                        &format!("{} m", r.misses() as i32 * PENALTY as i32),
                        x + 412.,
                        py,
                        17.,
                        ICE,
                    );
                    c.right(1, &stamp(r.finish), x + 536., py, 26., WHITE);
                }
                if self.personal {
                    c.label("NEUE PERSÖNLICHE BESTZEIT", x, y + 665., 18., GOLD);
                }
                if self.net.as_ref().is_none_or(|n| n.is_host()) {
                    self.button(
                        c,
                        Key::Enter,
                        [x, y + 688., 295., 53.],
                        if self.net.is_none() {
                            "REVANCHE"
                        } else {
                            "LOBBY"
                        },
                        "ENTER",
                    );
                } else {
                    c.label("Warte auf den Host …", x, y + 718., 19., MINT);
                }
                self.button(
                    c,
                    Key::Escape,
                    [x + 309., y + 688., 235., 53.],
                    "ZURÜCK",
                    "ESC",
                );
            }
            _ => {}
        }
        if !self.error.is_empty() {
            c.fit(&self.error, x, y + 777., 18., 598., GOLD);
        }
        let who = if self.page == Page::Results {
            self.ranking()[0]
        } else {
            self.local()
        };
        let px = c.w * 0.75;
        c.plate(px - 185., y + 675., 370., 85., DARK, 0.92);
        c.plate(px - 185., y + 675., 6., 85., FIRE, 1.);
        c.label(
            if self.page == Page::Results {
                "TAGESSIEG"
            } else {
                "DEIN PROFIL"
            },
            px - 153.,
            y + 703.,
            16.,
            GOLD,
        );
        c.fit(&who.name, px - 153., y + 742., 31., 279., WHITE);
    }
    fn standings(&self, c: &mut Canvas) {
        let order = self.ranking();
        let rank = order.iter().position(|p| p.id == self.me()).unwrap_or(0) + 1;
        c.plate(41., 34., 278., 76., DARK, 0.93);
        c.plate(41., 34., 66., 76., FIRE, 1.);
        c.mid(1, &format!("{rank:02}"), 80., 88., 48., WHITE);
        c.label("HOCHFILZEN", 128., 62., 18., ICE);
        c.big(&stamp(self.local().runner.time), 122., 98., 36., WHITE);
        if order.len() < 2 {
            return;
        }
        for (i, p) in order.iter().enumerate() {
            let y = 148. + i as f32 * 34.;
            let mine = p.id == self.me();
            let r = p.runner;
            c.plate(
                42.,
                y - 24.,
                277.,
                31.,
                if mine { TEAL } else { DARK },
                if mine { 0.98 } else { 0.84 },
            );
            c.plate(42., y - 24., 4., 31., p.look.marker(p.id), 1.);
            c.label(
                &format!("{}", i + 1),
                57.,
                y,
                17.,
                if i == 0 { GOLD } else { WHITE },
            );
            c.fit(&p.name, 79., y, 17., 107., WHITE);
            dots(c, &r, 199., y - 6., 9.);
            c.right(
                1,
                &if r.finished() {
                    "Z".into()
                } else if r.state == STOP {
                    "S".into()
                } else if r.state == EXTRA {
                    format!("+{}", r.loops)
                } else {
                    format!("{}", r.lap + 1)
                },
                313.,
                y,
                17.,
                if r.state == EXTRA { GOLD } else { MINT },
            );
        }
    }
    fn map(&self, c: &mut Canvas) {
        let origin = vec2(c.w - 234., 158.);
        let point = |p: glam::Vec3| origin + vec2(p.x * 0.92, p.z * 0.80);
        let project = |s: f32, penalty: bool| point(pose(s, penalty, 0.).0);
        for (length, penalty, color) in [(LAP, false, WHITE), (PENALTY, true, GOLD)] {
            let mut last = project(0., penalty);
            for i in 1..=140 {
                let next = project(length * i as f32 / 140., penalty);
                c.line(last, next, 6., DARK, 0.85);
                c.line(last, next, 2.4, color, 1.);
                last = next;
            }
        }
        let base = project(0., false);
        let station = point(crate::hochfilzen::mat(self.me()));
        for (u, v) in [(project(ENTRY, false), station), (station, base)] {
            c.line(u, v, 5., DARK, 0.87);
            c.line(u, v, 2.4, MINT, 1.);
        }
        c.rect(station.x - 4., station.y - 4., 8., 8., MINT, 1.);
        c.rect(base.x - 4., base.y - 4., 8., 8., GOLD, 1.);
        for p in self
            .field()
            .iter()
            .filter(|p| p.id != self.me())
            .chain(std::iter::once(self.local()))
        {
            let pos = point(p.runner.position(p.id).0);
            let me = p.id == self.me();
            let r = if me { 8. } else { 5. };
            disc(c, pos, r + 2., DARK);
            disc(c, pos, r, if me { FIRE } else { WHITE });
        }
    }
    fn hud(&self, c: &mut Canvas) {
        let me = self.local();
        let r = me.runner;
        let (w, h) = (c.w, c.h);
        let x = w / 2.;
        self.standings(c);
        if r.state == STOP {
            if r.changing() || (r.complete_set() && r.time - r.cycle_start > 0.91) {
                let info = if r.changing() {
                    format!(
                        "BAHN {:02}   /   {}",
                        me.id + 1,
                        if r.lap == 0 { "LIEGEND" } else { "STEHEND" }
                    )
                } else if r.loops > 0 {
                    format!("{} × 80 m STRAFRUNDE", r.loops)
                } else {
                    "FEHLERFREI   /   WEITER".into()
                };
                c.plate(x - 189., h - 104., 368., 60., DARK, 0.94);
                c.mid(1, &info, x, h - 62., 31., MINT);
            } else {
                self.challenge(c, &r);
            }
            return;
        }
        if r.finished() {
            c.plate(x - 295., h - 170., 590., 114., DARK, 0.95);
            c.mid(
                1,
                &format!("ZIEL   /   {}", stamp(r.finish)),
                x,
                h - 103.,
                64.,
                MINT,
            );
            c.mid(
                0,
                if self.net.is_some() {
                    "Die anderen laufen noch"
                } else {
                    "ENTER    Restliches Feld vorspulen"
                },
                x,
                h - 74.,
                19.,
                WHITE,
            );
            return;
        }
        let extra = r.state == EXTRA;
        let exit = r.state == EXIT;
        let length = r.distance_limit();
        let hue = if extra { GOLD } else { MINT };
        c.plate(x - 213., 33., 414., 68., DARK, 0.92);
        c.big(
            &if extra {
                format!("STRAFRUNDE  × {}", r.loops)
            } else if exit {
                "AUSFAHRT".into()
            } else if r.approaching() {
                format!("BAHN {:02}", me.id + 1)
            } else {
                format!("RUNDE   {} / 3", r.lap + 1)
            },
            x - 181.,
            73.,
            29.,
            hue,
        );
        let label = if extra {
            "übrig"
        } else if exit {
            if r.loops > 0 {
                "bis Strafrunde"
            } else {
                "bis Loipe"
            }
        } else if r.lap == 2 {
            "bis Ziel"
        } else {
            "bis Schießstand"
        };
        c.right(
            0,
            &format!("{:.0} m {label}", length - r.s),
            x + 174.,
            71.,
            19.,
            WHITE,
        );
        c.rect(x - 181., 84., 354., 5., 0x446178, 1.);
        c.rect(x - 181., 84., 354. * r.s / length, 5., hue, 1.);
        self.map(c);
        if self.phase == Phase::Countdown {
            c.plate(x - 279., h - 163., 537., 105., DARK, 0.96);
            c.plate(x - 279., h - 163., 107., 105., FIRE, 1.);
            c.mid(
                1,
                &format!("{:.0}", self.countdown.ceil().max(1.)),
                x - 217.,
                h - 80.,
                87.,
                WHITE,
            );
            c.big(
                if self.field().len() == 1 {
                    "ZEITLAUF"
                } else {
                    "MASSENSTART"
                },
                x - 129.,
                h - 112.,
                48.,
                WHITE,
            );
            c.label("Abwechselnd A und D drücken", x - 128., h - 78., 22., MINT);
            return;
        }
        let g = if exit { 0. } else { grade(r.s, extra) };
        c.plate(41., h - 129., 279., 88., DARK, 0.9);
        c.plate(41., h - 129., 6., 88., hue, 1.);
        c.fit(
            if extra {
                "Strafrunde"
            } else if exit {
                "Stadionausfahrt"
            } else if r.approaching() {
                "Schießstand"
            } else {
                section(r.s)
            },
            70.,
            h - 93.,
            22.,
            238.,
            WHITE,
        );
        c.label(
            &format!("{:+.0} %    /    {:.0} km/h", 100. * g, 3.6 * r.speed),
            70.,
            h - 60.,
            20.,
            ICE,
        );
        c.plate(w - 329., h - 153., 271., 112., DARK, 0.94);
        let pulse = if r.pulse > 166. { FIRE } else { MINT };
        c.big(&format!("{:.0}", r.pulse), w - 293., h - 93., 51., pulse);
        c.label("BPM", w - 211., h - 95., 16., ICE);
        c.right(
            1,
            &format!("{:.0} %", 100. * r.energy),
            w - 75.,
            h - 95.,
            31.,
            WHITE,
        );
        c.rect(w - 297., h - 76., 220., 10., 0x41647b, 1.);
        c.rect(
            w - 297.,
            h - 76.,
            220. * r.energy,
            10.,
            if r.energy < 0.24 { FIRE } else { MINT },
            1.,
        );
        let elapsed = r.time - r.last_push;
        let braking = r.approaching() && r.s > LAP - 16.;
        let text = if braking {
            "AUSGLEITEN   /   PULS SENKEN"
        } else if r.approaching() {
            if r.lap == 0 {
                "SCHIESSSTAND   /   LIEGEND"
            } else {
                "SCHIESSSTAND   /   STEHEND"
            }
        } else if !extra && r.s > LAP - 83. && r.lap < 2 {
            "VOR DEM STOPP   /   PULS SENKEN"
        } else if r.energy < 0.14 {
            "KRAFT SPAREN   /   SHIFT LÖSEN"
        } else if g < -0.035 {
            "S   HALTEN   /   ABFAHRTSHOCKE"
        } else if self.controls.sprint {
            "SPRINT"
        } else if elapsed > 1.3 {
            "A UND D ABWECHSELND DRÜCKEN"
        } else if r.lap == 2 && r.s > LAP - 85. {
            "ZIELSPRINT    /    SHIFT"
        } else if g > 0.042 {
            "W   HALTEN   /   STOCKSCHUB"
        } else {
            "W   STOCKSCHUB     SHIFT   SPRINT"
        };
        c.plate(x - 225., h - 96., 440., 54., DARK, 0.94);
        c.mid(1, text, x, h - 60., 26., if extra { GOLD } else { WHITE });
        let next = if self.controls.right_push { "A" } else { "D" };
        if r.tuck < 0.3 && !braking {
            let beat = (elapsed / 0.53).clamp(0., 1.);
            for (key, off) in [("A", -59.), ("D", 9.)] {
                let active = key == next;
                c.plate(
                    x + off,
                    h - 153.,
                    50.,
                    47.,
                    if active && beat > 0.7 { TEAL } else { DARK },
                    0.95,
                );
                c.mid(
                    1,
                    key,
                    x + off + 29.,
                    h - 119.,
                    32.,
                    if active { MINT } else { ICE },
                );
                if active {
                    c.rect(x + off, h - 109., 50. * beat, 4., MINT, 1.);
                }
            }
        }
        if r.time < 0.98 {
            c.mid(1, "LOS!", x, 209., 78., MINT);
        }
    }
    fn challenge(&self, c: &mut Canvas, r: &Runner) {
        let x = c.w - 245.;
        let y = c.h * 0.50;
        let done = r.complete_set();
        let p = vec2(x, y - 20.);
        let radius = |a: f32| 154. - 126. * a;
        let good = r.in_window(r.beat);
        let start = 5 * r.lap;
        let active = r.attempts.saturating_sub(start);
        c.rect(x - 212., y - 325., 424., 650., DARK, 0.93);
        c.rect(x - 212., y - 325., 424., 6., MINT, 1.);
        c.label(
            &format!(
                "BAHN {:02}    /    {}",
                self.me() + 1,
                if r.lap == 0 { "LIEGEND" } else { "STEHEND" }
            ),
            x - 182.,
            y - 279.,
            19.,
            ICE,
        );
        c.right(
            1,
            &format!("{:.0} BPM", r.pulse),
            x + 182.,
            y - 276.,
            31.,
            if r.pulse > 166. { FIRE } else { MINT },
        );
        for j in 0..5 {
            let pos = vec2(x + (j as f32 - 2.) * 73., y - 219.);
            let hit = r.hits & (1 << (j + start)) != 0;
            let col = if j < active {
                if hit {
                    MINT
                } else {
                    FIRE
                }
            } else if j == active {
                GOLD
            } else {
                ICE
            };
            disc(c, pos, 31., col);
            if j >= active {
                disc(c, pos, 27., 0x0b263e);
            }
            c.mid(
                1,
                if j < active {
                    if hit {
                        "+"
                    } else {
                        "X"
                    }
                } else {
                    ["1", "2", "3", "4", "5"][j as usize]
                },
                pos.x,
                pos.y + 10.,
                31.,
                if j < active { DARK } else { col },
            );
        }
        if done {
            c.mid(1, &format!("{} / 5", 5 - r.loops), x, y - 8., 110., WHITE);
            c.mid(
                1,
                &if r.loops == 0 {
                    "FEHLERFREI".into()
                } else {
                    format!("{} × 80 m STRAFRUNDE", r.loops)
                },
                x,
                y + 50.,
                38.,
                if r.loops == 0 { MINT } else { GOLD },
            );
        } else {
            disc(c, p, 157., 0x102e49);
            arc(c, p, 156., 2., 1., 0x345570);
            let outer = radius(CENTRE - r.window());
            let inner = radius(CENTRE + r.window());
            arc(
                c,
                p,
                outer,
                outer - inner,
                1.,
                if good { 0x19bb91 } else { 0x116360 },
            );
            for rad in [outer, inner] {
                arc(c, p, rad, 1.8, 1., MINT);
            }
            arc(c, p, radius(r.rhythm()), 5., 1., WHITE);
            if let Some((hit, _)) = self.feedback.filter(|(_, t)| self.time - t < 0.38) {
                c.mid(
                    1,
                    if hit { "+" } else { "X" },
                    x,
                    p.y + 13.,
                    45.,
                    if hit { MINT } else { FIRE },
                );
            } else {
                disc(c, p, 5., if good { MINT } else { GOLD });
            }
        }
        c.plate(
            x - 183.,
            y + 162.,
            354.,
            67.,
            if done {
                BLUE
            } else if good {
                TEAL
            } else {
                0x25445d
            },
            1.,
        );
        c.mid(
            1,
            if done {
                "WEITER"
            } else if good {
                "JETZT    LEERTASTE"
            } else {
                "LEERTASTE"
            },
            x,
            y + 209.,
            39.,
            WHITE,
        );
        c.mid(
            0,
            if done {
                "Es geht gleich weiter."
            } else {
                "Drücken, sobald Weiß im grünen Ring ist."
            },
            x,
            y + 263.,
            19.,
            WHITE,
        );
        if !done {
            let remaining = (1. - (r.time - r.cycle_start) / 6.).clamp(0., 1.);
            c.rect(x - 212., y + 319., 424., 6., BLUE, 1.);
            c.rect(
                x - 212.,
                y + 319.,
                424. * remaining,
                6.,
                if remaining > 0.24 { MINT } else { FIRE },
                1.,
            );
        }
        c.mid(
            0,
            &format!(
                "{} Fehler    /    {} m extra    /    6 s pro Scheibe",
                r.loops,
                r.loops as i32 * PENALTY as i32
            ),
            x,
            y + 297.,
            18.,
            ICE,
        );
    }
}
