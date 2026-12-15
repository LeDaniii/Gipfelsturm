use super::*;
use crate::look::{COUNTS, HELMETS, LENSES, RACERS, SUITS};
use std::collections::HashMap;
use std::path::PathBuf;

pub(super) struct Wardrobe {
    pub dir: Option<PathBuf>,
    cache: HashMap<String, Look>,
    pub draft: Look,
    row: usize,
    pub angle: f32,
    pub goal: f32,
    pub zoom: bool,
    pub drag: Option<f32>,
}
impl Wardrobe {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self {
            dir,
            cache: HashMap::new(),
            draft: Look::default(),
            row: 0,
            angle: 0.,
            goal: 0.,
            zoom: false,
            drag: None,
        }
    }
    pub fn open(&mut self, look: Look) {
        self.draft = look;
        self.row = 0;
        self.angle = 2.61;
        self.goal = self.angle;
        self.zoom = false;
    }
    pub fn load(&mut self, name: &str) -> Look {
        *self
            .cache
            .entry(name.to_lowercase())
            .or_insert_with(|| Look::load(self.dir.as_deref(), name))
    }
    pub fn save(&mut self, name: &str, look: Look) -> std::io::Result<()> {
        self.cache.insert(name.to_lowercase(), look);
        if let Some(dir) = &self.dir {
            look.save(dir, name)?;
        }
        Ok(())
    }
    pub fn set(&mut self, row: usize, value: u8) {
        let mut bytes = self.draft.bytes();
        bytes[row] = value;
        self.draft = Look::read(bytes).expect("Gültige Auswahl");
        self.row = row;
    }
}

impl Game {
    pub(super) fn outfit_key(&mut self, key: Key) -> bool {
        use Key::*;
        let row = self.outfits.row;
        let action = match key {
            ArrowUp | ArrowDown | Tab => {
                self.outfits.row = (row + if key == ArrowUp { 3 } else { 1 }) % 4;
                self.sound(Cue::Click);
                return true;
            }
            ArrowLeft | ArrowRight => {
                let n = COUNTS[row];
                let index = self.outfits.draft.bytes()[row] as usize;
                Act::Choose(
                    row,
                    ((index + if key == ArrowLeft { n - 1 } else { 1 }) % n) as u8,
                )
            }
            KeyA => Act::Turn(-1),
            KeyD => Act::Turn(1),
            KeyC => Act::Zoom,
            Enter | NumpadEnter | Space => Act::Wear,
            _ => return false,
        };
        self.act(action);
        true
    }

    fn option(&mut self, act: Act, x: f32, y: f32, w: f32, h: f32) -> bool {
        let button = Button {
            act,
            pos: vec2(x + 0.09 * h, y),
            size: vec2(w, h),
        };
        let hit = button.hit(self.cursor);
        self.buttons.push(button);
        hit
    }

    pub(super) fn outfit_screen(&mut self, c: &mut Canvas) {
        let y = (c.h - 810.) * 0.5;
        let x = 70.;
        let w = 514.;
        let look = self.outfits.draft;
        c.grad(0., 0., 626., c.h, 0x04172a, 0.99, 0.92);
        c.grad(626., 0., 302., c.h, 0x04172a, 0.92, 0.);
        c.peak(x, y + 38., 29.);
        c.label("GIPFELSTURM", x + 56., y + 61., 18., WHITE);
        c.rect(x + 191., y + 46., 2., 16., FIRE, 1.);
        c.fit(&self.name, x + 208., y + 61., 19., 280., ICE);
        c.big("FAHRER & OUTFIT", x - 2., y + 140., 80., WHITE);
        let labels = ["FIGUR", "JACKE", "HELM", "SKIBRILLE"];
        let names = [
            look.name(),
            SUITS[look.suit as usize],
            HELMETS[look.helmet as usize],
            LENSES[look.lens as usize].0,
        ];
        let choices = look.bytes();
        for row in 0..4 {
            let yy = y + 196. + row as f32 * 117.;
            let current = self.outfits.row == row;
            let value = choices[row] as usize;
            c.plate(
                x,
                yy - 17.,
                5.,
                19.,
                if current { FIRE } else { 0x557792 },
                1.,
            );
            c.label(
                labels[row],
                x + 16.,
                yy,
                20.,
                if current { WHITE } else { ICE },
            );
            c.right(0, names[row], x + w - 5., yy, 20., WHITE);
            let n = COUNTS[row];
            let gap = if row == 1 { 7. } else { 10. };
            let width = (w + gap) / n as f32 - gap;
            for i in 0..n {
                let selected = value == i;
                let px = x + (width + gap) * i as f32;
                let py = yy + 15.;
                let over = self.option(Act::Choose(row, i as u8), px, py, width, 61.);
                let edge = if selected {
                    if current {
                        FIRE
                    } else {
                        WHITE
                    }
                } else if over {
                    ICE
                } else {
                    0x36516a
                };
                let fill = if selected {
                    0x213f5b
                } else if over {
                    0x27425d
                } else {
                    0x0d243c
                };
                c.plate(px, py, width, 61., edge, 1.);
                let pad = if selected { 3. } else { 1. };
                c.plate(
                    px + pad,
                    py + pad,
                    width - pad * 2.,
                    61. - pad * 2.,
                    fill,
                    1.,
                );
                let center = vec2(px + width * 0.5, py + 30.5);
                match row {
                    0 => {
                        if selected {
                            c.plate(px, py, width, 61., FIRE, 1.);
                        }
                        c.mid(
                            1,
                            &RACERS[i].to_uppercase(),
                            center.x,
                            center.y + 11.,
                            33.,
                            WHITE,
                        );
                    }
                    1 => {
                        if i == 0 {
                            for j in 0..3 {
                                c.plate(
                                    px + 9. + j as f32 * 9.,
                                    py + 10.,
                                    9.,
                                    41.,
                                    [FIRE, WHITE, 0x0e94fa][j],
                                    1.,
                                );
                            }
                        } else {
                            let color = Look {
                                suit: i as u8,
                                ..look
                            }
                            .paint(0);
                            c.plate(px + 7., py + 8., width - 14., 45., color, 1.);
                            c.plate(px + 7., py + 8., width - 14., 7., WHITE, 0.13);
                        }
                    }
                    2 => helmet_icon(c, center, i, look.paint(0)),
                    _ => goggle_icon(c, center, LENSES[i].1),
                }
            }
        }
        let yb = y + 670.;
        let apply = self.option(Act::Wear, x, yb, 324., 61.);
        c.plate(x, yb, 324., 61., if apply { 0xff6a32 } else { FIRE }, 1.);
        c.big("ÜBERNEHMEN", x + 22., yb + 43., 36., WHITE);
        c.right(0, "ENTER", x + 305., yb + 38., 16., WHITE);
        let cancel = self.option(Act::Back, x + 340., yb, w - 340., 61.);
        c.plate(
            x + 340.,
            yb,
            w - 340.,
            61.,
            if cancel { 0x396080 } else { 0x1b354f },
            1.,
        );
        c.mid(0, "Esc   Zurück", x + 426., yb + 38., 20., WHITE);
        for (dx, vertical, txt) in [(0., true, "Kategorie"), (164., false, "Auswahl")] {
            let start = vec2(x + dx + 10., y + 764.);
            for dir in [-1., 1.] {
                let axis = if vertical {
                    vec2(0., dir)
                } else {
                    vec2(-dir, 0.)
                };
                let normal = vec2(-axis.y, axis.x);
                let a = start + vec2(dir * 15., 0.);
                c.line(a - axis * 7., a + axis * 7., 2., ICE, 1.);
                for side in [-1., 1.] {
                    c.line(a - axis * 7., a - axis + normal * side * 5., 2., ICE, 1.);
                }
            }
            c.label(txt, x + dx + 42., y + 770., 18., ICE);
        }
        c.label("Maus ziehen zum Drehen", x + 315., y + 770., 18., ICE);
        let pos = c.w * 0.72;
        let bottom = y + 717.;
        for (offset, width, act, txt) in [
            (-247., 121., Act::Turn(-1), "A   Links"),
            (
                -116.,
                232.,
                Act::Zoom,
                if self.outfits.zoom {
                    "C    Gesamtansicht"
                } else {
                    "C    Nahansicht"
                },
            ),
            (126., 121., Act::Turn(1), "D   Rechts"),
        ] {
            let hover = self.option(act, pos + offset, bottom, width, 47.);
            c.plate(
                pos + offset,
                bottom,
                width,
                47.,
                if hover { FIRE } else { DARK },
                0.92,
            );
            c.mid(0, txt, pos + offset + width * 0.5, bottom + 31., 20., WHITE);
        }
    }
}

fn helmet_icon(c: &mut Canvas, p: Vec2, style: usize, suit: u32) {
    let paint = [suit, 0xf4f8fc, 0x475161, 0x202231, 0xf8fafc, 0xed2531][style];
    // Silhouette des Skihelms mit Ohrschutz, Band und Visier.
    for j in 0..35 {
        let dx = j as f32 - 17.;
        let h = (18. * 18. - dx * dx).sqrt();
        let top = p.y - h;
        let col = match style {
            3 if (2. ..=6.).contains(&dx.abs()) => 0xffb91b,
            5 if dx.abs() < 5. => WHITE,
            _ => paint,
        };
        c.rect(p.x + dx, top, 1., h + 4., col, 1.);
        if style == 4 {
            for k in 0..4 {
                let a = -18. + k as f32 * 5.;
                if (j / 5 + k) % 2 == 0 && a + 5. > -h {
                    c.rect(
                        p.x + dx,
                        p.y + a.max(-h),
                        1.,
                        (a + 5.).min(2.) - a.max(-h),
                        0x132031,
                        1.,
                    );
                }
            }
        }
    }
    c.plate(p.x - 17., p.y + 1., 34., 12., paint, 1.);
    c.plate(p.x - 15., p.y + 8., 10., 10., paint, 1.);
    c.plate(p.x - 18., p.y - 2., 35., 5., 0x121e2c, 1.);
    c.plate(p.x + 5., p.y - 4., 14., 11., 0x91c1eb, 1.);
    c.plate(p.x + 6., p.y - 3., 12., 5., 0x256499, 1.);
}

fn goggle_icon(c: &mut Canvas, p: Vec2, color: u32) {
    c.rect(p.x - 35., p.y - 6., 70., 12., 0x58718b, 1.);
    for side in [-1., 1.] {
        let v = |x: f32, y: f32| p + vec2(x * side, y);
        c.polygon(
            [v(-1., -14.), v(31., -11.), v(26., 15.), v(5., 15.)],
            0x020e19,
            1.,
        );
        c.polygon(
            [v(0., -13.), v(28., -10.), v(24., 12.), v(8., 12.)],
            color,
            1.,
        );
        c.polygon(
            [v(0., -13.), v(28., -10.), v(26., -1.), v(2., 2.)],
            0x141634,
            0.36,
        );
        c.line(v(3., -10.), v(22., -8.), 1.8, WHITE, 0.62);
    }
    c.polygon(
        [
            p + vec2(-7., -11.),
            p + vec2(7., -11.),
            p + vec2(8., 3.),
            p + vec2(-8., 3.),
        ],
        color,
        1.,
    );
    c.line(p + vec2(-16., 4.), p + vec2(-9., -8.), 2., WHITE, 0.65);
}
