//! Rennschi, Bindung und gebogene Abfahrtsstöcke am vorhandenen Blender-Rig.
//! X nach rechts, Y über dem Schnee, die Spitzen zeigen nach -Z.
#[path = "handschuh.rs"]
mod handschuh;
use super::*;
use crate::race::piste::SkiResponse;
use crate::race::{blend, Rider, SkiStance as Stance, SKI_PUSHES, SKI_TOUCHDOWN};
use crate::slalom::{Stride, LAUNCH_END};

#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Racing,
    HelmetLow,
    Display,
    Equipment,
    Falling,
    Loose(f32),
    Pole(f32),
    Awards,
}

const GRAPHITE: V = [0.026, 0.044, 0.079];
const GOLD: V = [1., 0.74, 0.025];
const RED: V = [0.98, 0.077, 0.015];

const TIP_HEIGHT: f32 = 0.118;
const TIP_FRACTION: f32 = 0.57;

fn ski_length(kit: Kit) -> f32 {
    if crate::course::slalom() {
        1.65
    } else {
        [1.84, 1.98, 2.18][kit.sled]
    }
}

#[derive(Clone, Copy, Default)]
struct Flex {
    lift: f32,
    pressure: f32,
    bend: f32,
    flutter: f32,
}

impl Flex {
    // Der Hub teilt sich auf die ganze Lauffläche und die Durchbiegung
    // unter dem Schuh auf. Ihre Summe bestimmt den Federweg des Beins.
    const PLATE_SHARE: f32 = 0.52;

    fn contact(response: SkiResponse) -> Self {
        Self {
            lift: response.lift * Self::PLATE_SHARE,
            bend: response.bend,
            flutter: response.flutter,
            pressure: 0.,
        }
    }

    // Unter der starren Platte folgen beide Backen und der Schuh dem
    // Boden. Auch beim kurzen Slalomski liegt die ganze Platte im Plateau.
    fn height(self, t: f32) -> f32 {
        let plate = blend(0.10, 0.35, t) * (1. - blend(0.71, 0.94, t));
        let shovel = blend(0., 0.055, t) * (1. - blend(0.055, 0.16, t));
        self.lift * plate
            + (0.014 * self.pressure + 0.25 * self.lift) * shovel
            + 0.012 * self.pressure * blend(0.86, 1., t)
    }

    // Unter Last biegen sich die freien Enden quer zum Belag. Auf der
    // Kante entsteht so auch ein seitlicher Bogen in Richtung Kurveninneres.
    // Die kurze Eigenschwingung läuft nur in der Schaufel aus.
    fn camber(self, t: f32) -> f32 {
        let front = (1. - t / 0.35).max(0.);
        let tail = ((t - 0.72) / 0.28).max(0.);
        let nose = (1. - t / 0.16).max(0.);
        self.bend * (front * front + 0.47 * tail * tail) + self.flutter * nose.powi(3)
    }

    fn mount(self, ski: Frame) -> Frame {
        Frame {
            p: offset(ski.p, Y, self.lift),
            ..ski
        }
    }
}

// Mehr Querschnitte am Schaufelradius, weniger auf dem geraden Mittelstück.
// Dieselbe vorderste Mittellinie wie in tips() bleibt für die Torwertung maßgeblich.
fn race_blade(m: &mut Sculpt, ski: Frame, kit: Kit, side: f32, color: V, steel: V, flex: Flex) {
    let len = ski_length(kit);
    let dark = [0.045, 0.079, 0.118];
    let ivory = [0.94, 0.96, 0.975];
    const SECTION: usize = 21;
    for i in 0..=56 {
        let t = match i {
            0..=12 => 0.032 * (1. - (i as f32 * PI / 24.).cos()),
            13..=24 => 0.032 + (i - 12) as f32 * 0.010,
            25..=46 => 0.152 + (i - 24) as f32 * 0.036,
            _ => 0.944 + (i - 46) as f32 * 0.0056,
        };
        let tip = (1. - t / 0.152).max(0.);
        let tail = ((t - 0.944) / 0.056).max(0.);
        let arc = ((0.032 - t) / 0.032).max(0.);
        let taper = (1. - arc * arc).max(0.001).sqrt() * (1. - 0.18 * tail.powi(6));
        let half = (0.036 + [0.004, 0.001, 0.][kit.sled] + 0.022 * (2. * t - 1.08).powi(2)) * taper;
        let rise = TIP_HEIGHT * tip.powi(3) + 0.029 * tail.powi(2) + flex.camber(t);
        let lift = flex.height(t);
        // Die Bodenwelle wirkt vertikal, die Durchbiegung entlang der
        // Belagsnormalen. Beide Steigungen gehen in die Lichtkante ein.
        let dy = (flex.height(t + 0.001) - flex.height(t - 0.001)) / 0.002;
        let arc_slope = 0.058 * tail / 0.056 - 3. * TIP_HEIGHT * tip * tip / 0.152
            + (flex.camber(t + 0.001) - flex.camber(t - 0.001)) / 0.002;
        let tangent = offset(offset(mul(ski.z, len), ski.y, arc_slope), Y, dy);
        let norm = unit(cross(tangent, ski.x));
        let thickness = 0.007 + 0.008 * blend(0., 0.46, t) * (1. - blend(0.64, 1., t));
        let z = len * (t - TIP_FRACTION);
        // Die schmale helle Einlage spitzt sich zum Bug zu, flankiert von zwei
        // spiegelbildlichen Farbkeilen. Die Endkappe hat einen dunklen Saum.
        let inset = 0.08 + 0.48 * blend(0.003, 0.038, t) * (1. - blend(0.038, 0.11, t));
        let mark = if i < 3 || (0.18..0.37).contains(&t) || (0.70..0.84).contains(&t) {
            dark
        } else if (0.105..0.13).contains(&t) || i == 51 || i == 52 {
            ivory
        } else {
            color
        };
        let center = if i < 3 {
            dark
        } else if i < 10 || i == 18 || i == 19 {
            ivory
        } else {
            dark
        };
        let wall = unit(cross(norm, tangent));
        let base = m.start();
        // Lauffläche, geschliffene Kante, Seitenwange, Metalllage und gewölbtes Deck.
        for j in (-10i32..=10).rev() {
            let b = j.signum() as f32;
            let stripe = inset * (1. + b * side * 0.19);
            let edge_n = unit(offset(mul(wall, b), ski.z, -2.5 * arc));
            let (x, y, n, c) = match j.abs() {
                0 => (0., 0., norm, center),
                1 => (stripe, 0., norm, center),
                2 => (stripe + 0.025, -0.0002, norm, mark),
                3 => (0.807, -0.0006, unit(offset(norm, edge_n, 0.08)), mark),
                4 => (0.851, -0.0007, unit(offset(norm, edge_n, 0.14)), ivory),
                5 => (0.927, -0.0009, unit(offset(norm, edge_n, 0.25)), dark),
                6 => (0.985, -0.0017, unit(add(norm, edge_n)), steel),
                7 => (1., -0.0026, edge_n, dark),
                8 => (
                    1.,
                    -thickness + 0.0021,
                    edge_n,
                    if i < 4 { dark } else { color },
                ),
                9 => (1., -thickness, edge_n, steel),
                _ => (0.94, -thickness, mul(norm, -1.), GRAPHITE),
            };
            m.v(
                offset(ski.at(x * half * b, rise + y, z), Y, lift),
                n,
                c,
                0.72,
            );
        }
        // Die Schaufel und das Ende sind an beiden Stirnflächen geschlossen.
        if i > 0 {
            m.join(SECTION, true);
        }
        if i == 0 || i == 56 {
            for j in 1..SECTION as u32 - 1 {
                let mut tri = [base, base + j, base + j + 1];
                if i == 0 {
                    tri.swap(1, 2);
                }
                m.m.indices.extend(tri);
            }
        }
    }
}

fn distant_blade(m: &mut Sculpt, ski: Frame, kit: Kit, side: f32, color: V, steel: V, flex: Flex) {
    let length = ski_length(kit);
    let at = |t: f32, x: f32, y: f32| {
        let tip = ((0.115 - t) / 0.115).max(0.);
        let tail = ((t - 0.965) / 0.035).max(0.);
        let width = (0.037 + 0.026 * (2. * t - 1.08).powi(2) + [0.004, 0.001, 0.][kit.sled])
            * (1. - 0.87 * tip.powi(9) - 0.25 * tail.powi(5));
        let point = ski.at(
            width * x,
            TIP_HEIGHT * tip.powi(2) + 0.029 * tail.powi(2) + flex.camber(t) + y,
            length * (t - TIP_FRACTION),
        );
        offset(point, Y, flex.height(t))
    };
    let n = 22usize;
    for j in 0..n {
        let t = j as f32 / n as f32;
        let u = (j + 1) as f32 / n as f32;
        let top = if !(0.064..=0.962).contains(&t) {
            GRAPHITE
        } else if (0.117..0.15).contains(&t) || (0.8..0.834).contains(&t) {
            SNOW
        } else if (0.19..0.39).contains(&t) || (0.65..0.76).contains(&t) {
            GRAPHITE
        } else {
            color
        };
        let mut face = |points: [V; 4], c: V, normal: V, shine: f32| {
            let k = m.start();
            for p in points {
                m.v(p, normal, c, shine);
            }
            m.quad(k, k + 1, k + 2, k + 3);
        };
        let tangent = sub(at(u, 0., 0.), at(t, 0., 0.));
        let norm = unit(cross(tangent, ski.x));
        let wall = unit(cross(norm, tangent));
        face(
            [at(t, -1., 0.), at(u, -1., 0.), at(u, 1., 0.), at(t, 1., 0.)],
            top,
            norm,
            0.74,
        );
        face(
            [
                at(t, 1., -0.015),
                at(u, 1., -0.015),
                at(u, -1., -0.015),
                at(t, -1., -0.015),
            ],
            GRAPHITE,
            mul(norm, -1.),
            0.22,
        );
        for b in [-1., 1.] {
            face(
                [
                    at(t, b, 0.),
                    at(u, b, 0.),
                    at(u, b, -0.015),
                    at(t, b, -0.015),
                ],
                steel,
                mul(wall, b),
                0.92,
            );
        }
        // Diagonale Streifen über dem dunklen Untergrund.
        if (0.20..0.37).contains(&t) || (0.66..0.74).contains(&t) {
            let span = |q: f32| side * (0.62 - (((q * 12.).fract() - 0.5).abs() * 1.8));
            face(
                [
                    at(t, span(t) - 0.19, 0.001),
                    at(u, span(u) - 0.19, 0.001),
                    at(u, span(u) + 0.19, 0.001),
                    at(t, span(t) + 0.19, 0.001),
                ],
                color,
                norm,
                0.56,
            );
        }
        if (0.84..0.936).contains(&t) || (0.07..0.117).contains(&t) {
            for b in [-1., 1.] {
                face(
                    [
                        at(t, b * 0.52, 0.001),
                        at(u, b * 0.52, 0.001),
                        at(u, b * 0.88, 0.001),
                        at(t, b * 0.88, 0.001),
                    ],
                    GRAPHITE,
                    norm,
                    0.52,
                );
            }
        }
    }
}
fn blade(m: &mut Sculpt, ski: Frame, kit: Kit, side: f32, flex: Flex) {
    let first = m.m.vertices.len();
    let color = [RED, [0.012, 0.59, 0.94], GOLD][kit.sled];
    let steel = [METAL, [0.65, 0.9, 1.], [0.91, 0.71, 0.47]][kit.rail];
    if m.hi {
        race_blade(m, ski, kit, side, color, steel, flex);
    } else {
        distant_blade(m, ski, kit, side, color, steel, flex);
    }
    let ski = flex.mount(ski);
    let mut bar = |y: f32, z: f32, d: f32, w: f32, h: f32, c: V| {
        m.beam(
            ski.at(0., y, z - d),
            ski.at(0., y, z + d),
            ski.x,
            w,
            h,
            c,
            0.61,
        );
    };
    bar(0.013, -0.061, 0.286, 0.038, 0.014, GRAPHITE);
    bar(0.032, -0.067, 0.221, 0.037, 0.007, steel);
    for (z, k) in [(-0.233, -1.), (0.099, 1.)] {
        bar(0.046, z, 0.053, 0.049, 0.018, GRAPHITE);
        bar(0.070, z + 0.018 * k, 0.044, 0.042, 0.011, SNOW);
        bar(0.088, z + 0.022 * k, 0.031, 0.036, 0.008, color);
    }
    bar(0.104, 0.136, 0.038, 0.029, 0.016, GRAPHITE);
    bar(0.13, 0.157, 0.021, 0.031, 0.009, steel);
    if m.hi {
        // Seitliche Backen am Vorderautomaten und eingeklappte Schistopper.
        for b in [-1., 1.] {
            m.pipe(
                &[
                    ski.at(b * 0.027, 0.058, -0.262),
                    ski.at(b * 0.051, 0.077, -0.228),
                    ski.at(b * 0.049, 0.085, -0.188),
                ],
                0.012,
                steel,
                0.84,
                8,
            );
            m.pipe(
                &[
                    ski.at(b * 0.028, 0.071, 0.069),
                    ski.at(b * 0.051, 0.040, 0.099),
                    ski.at(b * 0.048, 0.035, 0.187),
                ],
                0.005,
                steel,
                0.92,
                7,
            );
            m.pipe(
                &[
                    ski.at(b * 0.048, 0.035, 0.171),
                    ski.at(b * 0.048, 0.038, 0.221),
                ],
                0.009,
                INK,
                0.38,
                7,
            );
        }
        m.loft(
            Frame::new(ski.at(0., 0.079, 0.126), ski.x, ski.y),
            10,
            &[(-0.049, 0.016, 0.016, 0.), (0.049, 0.016, 0.016, 0.)],
            steel,
            0.91,
        );
    }
    for v in &mut m.m.vertices[first..] {
        v.material = 3;
    }
}

// Die Startbewegung folgt der Rennuhr. Negative Zeiten bezeichnen den
// Countdown. Lenken und Bremsen lösen die Pose auch beim ersten Schub.
#[derive(Clone, Copy, Default)]
struct Launch {
    time: f32,
    weight: f32,
    ready: f32,
    preload: f32,
    coil: f32,
    lunge: f32,
    press: f32,
    pitch_over: f32,
    carry: f32,
    catch: f32,
    follow: f32,
    drive: f32,
    skate: f32,
    pose: motion::Motion,
    stride: Stride,
}
impl Launch {
    fn new(r: &Rider, countdown: Option<f32>, part: Part) -> Self {
        if part != Part::Racing {
            return Self::default();
        }
        if r.time >= LAUNCH_END || r.s > 32. {
            let mut motion = Self::default();
            if crate::course::slalom() && countdown.is_none() {
                motion.stride = Stride::new(r);
            }
            return motion;
        }
        let t = countdown.map_or(r.time, |n| -n);
        let pose = motion::sample(t);
        let weight = (1. - blend(1.82, LAUNCH_END, t))
            * (1. - r.brake)
            * (1. - 0.64 * r.lean.abs())
            * (1. - blend(22., 32., r.s));
        // Ausholen, dann erst über den Startton hinweg die Beine strecken.
        // Schulterdruck und Rückholbewegung folgen dem Becken zeitversetzt.
        // Der erste Schub beginnt aus dem Stand, die beiden anderen im Gleiten.
        let duration = SKI_TOUCHDOWN;
        let preload = blend(-1.04, -0.54, t) * (1. - blend(0.23, duration + 0.18, t));
        let coil = blend(-0.62, -0.21, t) * (1. - blend(-0.115, 0.135, t));
        let lunge = blend(-0.115, 0.135, t) * (1. - blend(0.19, duration + 0.095, t));
        let press =
            blend(-0.052, duration * 0.44, t) * (1. - blend(duration * 0.56, duration + 0.115, t));
        // Beim ersten Schub stützen die Stöcke das Gewicht. Die Bindungen
        // kommen hoch, sobald der Stab aufschwingt. Beim Nachschieben
        // bleiben die Ski unten, bis der erste Schlittschuhschritt folgt.
        let vault = weight * (1. - blend(2.5, 3.5, r.s));
        let peak = duration * 0.5;
        let pitch_over = 0.40
            * vault
            * blend(crate::start::SKI_RELEASE, peak, t)
            * (1. - blend(peak, duration, t));
        // Die Schaufeln ziehen beim Abflachen unter das Becken. Der
        // Oberkörper bleibt über der Kante, bis die Füße wieder tragen.
        let carry = blend(peak, duration - 0.05, t) * (1. - blend(duration, duration + 0.25, t));
        let catch = vault
            * blend(duration - 0.047, duration + 0.049, t)
            * (1. - blend(duration + 0.049, duration + 0.205, t));
        // Nach dem Lösen fliegen die Griffe noch hinter das Becken,
        // bevor der nächste Doppelstockschub ansetzt.
        let follow = blend(duration - 0.095, duration + 0.11, t)
            * (1. - blend(duration + 0.16, SKI_PUSHES[1].0 - 0.02, t));
        let mut drive = 0.;
        for &(start, duration, _) in &SKI_PUSHES[1..] {
            drive += blend(start - 0.16, start + duration * 0.68, t)
                * (1. - blend(start + duration * 0.68, start + duration + 0.19, t));
        }
        let skate = blend(0.55, 0.84, t) * (1. - blend(2.07, 2.42, t)) * (1. - r.lean.abs());
        Self {
            time: t,
            weight,
            ready: 1. - blend(-0.95, -0.20, t),
            preload,
            coil,
            lunge,
            press,
            pitch_over,
            carry,
            catch,
            follow,
            drive,
            skate,
            pose,
            stride: Stride::default(),
        }
    }

    // Gemeinsamer Drehpunkt am Schaufelansatz. Becken und beide
    // Bindungen kippen zusammen nach vorn, die Beinlänge bleibt erhalten.
    fn pivot(self, kit: Kit, p: V) -> V {
        if self.pitch_over == 0. {
            return p;
        }
        let d = (TIP_FRACTION - 0.074) * ski_length(kit);
        let (s, c) = self.pitch_over.sin_cos();
        let y = p[1] - 0.018;
        let z = p[2] + d;
        [p[0], 0.018 + y * c + z * s, -d + z * c - y * s]
    }

    fn pelvis(self, kit: Kit, p: V) -> V {
        let mut hip = self.pivot(kit, p);
        // Die Knie geben beim Wiederaufsetzen kurz nach, der Kopf bleibt vorne.
        hip[1] -= 0.085 * self.catch;
        hip[2] += 0.044 * self.catch;
        hip
    }

    fn leg(self, side: f32) -> (f32, f32, f32, f32) {
        let stride = self.stride;
        if stride.weight > 0. {
            let u = stride.phase;
            let open = stride.weight * blend(0., 0.58, u) * (1. - blend(0.61, 1., u));
            let push = side * stride.side;
            let lift =
                push.max(0.) * stride.weight * blend(0.61, 0.76, u) * (1. - blend(0.76, 1., u));
            // Beide Schi öffnen sich zum V. Nur das entlastete Bein
            // kommt nach dem Abdruck vom Schnee und wird vorgeholt.
            return (
                0.164 * open,
                0.072 * stride.weight + (0.105 + 0.075 * push) * open,
                0.105 * lift,
                -0.162 * push * open + 0.072 * lift,
            );
        }
        let open = self.weight * self.skate * self.pose.spread;
        let swing = side * (self.time * 8.15 - 1.42).sin();
        let lift = self.weight * self.skate * blend(0.15, 0.95, swing);
        let half = open * 0.107;
        let toe = open * (0.117 - 0.065 * swing);
        (
            half,
            toe,
            lift * 0.069,
            swing * self.weight * self.skate * 0.118,
        )
    }

    // Beim Einstechen bleiben die Spitzen ortsfest. Beim Nachschieben
    // bestimmt das Tempo, wie schnell die Stöcke nach hinten abkippen.
    fn stroke(self, r: &Rider, side: f32) -> (V, V, f32) {
        let t = self.time;
        let idx = if t < 0.585 {
            0
        } else if t < 1.225 {
            1
        } else {
            2
        };
        let (start, duration, _) = SKI_PUSHES[idx];
        let dt = t - start;
        let pressure = blend(-0.02, duration, dt);
        let travel = dt.max(0.) * (r.speed - 2.6 * dt.max(0.)).max(0.);
        let plant = if idx == 0 {
            // Der schnellere Start zieht die Arme früher an den Matten
            // vorbei. Lösen, bevor die Reichweite der Stöcke endet.
            (1. - blend(0.65, 1.24, r.s))
                * (1. - blend(SKI_TOUCHDOWN * 0.86, SKI_TOUCHDOWN + 0.135, dt))
        } else {
            blend(-0.19, 0., dt)
                * (1. - blend(duration * 0.86, duration + 0.135, dt))
                * (1. - blend(0.92, 1.36, travel))
        };
        // Erster Einstich außerhalb beider Zeitmesspfosten. Die Stöcke
        // schwenken außen am Startstab vorbei, danach wieder eng am Schi.
        let tip = if idx == 0 && plant > 0. {
            // Der Einstich bleibt beim Vorbeischieben auf der Rippe,
            // auch wenn sich die Schi bereits in den Hang neigen.
            let (pos, rot) = r.model_transform(r.racing_yaw());
            (rot.transpose() * (crate::start::pole_plant(side) - pos)).to_array()
        } else {
            [side * 0.529, 0.009, travel.min(1.36) - 0.18]
        };
        let angle = if idx == 0 {
            // Die Griffe rollen anfangs mit dem Körper nach vorne. Dann
            // stemmen sich beide Arme gegen die fest verankerten Stöcke.
            -0.084 - 0.145 * self.ready + 0.24 * self.preload - 0.36 * self.coil
                + 0.37 * blend(-0.095, 0.165, t)
                + 0.09 * self.press
                + 0.26 * self.pitch_over
                + 0.19 * pressure
                + 0.10 * side * self.pose.hands * (1. - self.preload)
        } else {
            0.394 + 0.59 * pressure
        };
        // Im Stand greifen die Hände weit außen über den Matten. Erst
        // vor den hohen Messsäulen ziehen sie zum Doppelstockschub ein.
        let spread = 0.382 + 0.069 * self.pose.reach + 0.12 * self.press;
        let spread = spread + (0.632 - spread) * (1. - blend(-0.09, 0.17, t));
        let length = (SHAFT * SHAFT - (tip[0] - side * spread).powi(2))
            .max(0.)
            .sqrt();
        let planted = [
            side * spread,
            tip[1] + length * angle.cos(),
            tip[2] - length * angle.sin(),
        ];
        let back = blend(0.31, 0.56, t) * (1. - blend(1.72, 2.17, t));
        let recover = [
            side * (0.329 + 0.134 * self.pose.reach - 0.051 * self.follow),
            0.79 + 0.18 * self.pose.reach - 0.256 * side * self.pose.hands + 0.21 * self.follow,
            -0.46 + 0.655 * back + 0.09 * side * self.pose.hands + 0.21 * self.follow,
        ];
        (mix(recover, planted, plant), tip, plant * self.weight)
    }

    fn hips(self) -> (f32, f32) {
        let height = 0.997
            - 0.048 * self.ready
            - 0.106 * self.preload
            - 0.118 * self.drive
            - 0.065 * self.skate
            - 0.193 * self.coil
            + 0.118 * self.lunge
            - 0.026 * self.press
            - 0.094 * self.follow;
        let back = 0.108 - 0.102 * self.preload - 0.143 * self.drive
            + 0.106 * self.skate
            + 0.334 * self.coil
            - 0.351 * self.lunge
            - 0.19 * self.carry
            - 0.048 * self.follow;
        (height, back)
    }
}

// Beide Hände schieben bis hinter die Hüfte und schwingen dann vor.
// Bei höherem Tempo pendeln die Arme gegengleich, ohne einzustechen.
fn skate_stroke(stride: Stride, shoulder: V, side: f32) -> (V, V, f32) {
    let u = stride.phase;
    let swing = side * stride.side * (std::f32::consts::PI * u).sin();
    let carry = [
        shoulder[0] + side * 0.177,
        shoulder[1] - 0.307 + 0.095 * swing,
        shoulder[2] - 0.149 - 0.36 * swing,
    ];
    let back = blend(0.11, 0.57, u) * (1. - blend(0.59, 1., u));
    let reach = [
        shoulder[0] + side * (0.13 + 0.07 * back),
        shoulder[1] - 0.123 - 0.27 * back,
        shoulder[2] - 0.50 + 1.06 * back,
    ];
    let tip = [side * 0.515, 0.009, stride.travel.min(1.15) - 0.19];
    let angle = 0.40 + 0.50 * blend(0.11, 0.53, u);
    let length = (SHAFT * SHAFT - 0.135_f32.powi(2)).sqrt();
    let planted = [
        side * 0.38,
        tip[1] + length * angle.cos(),
        tip[2] - length * angle.sin(),
    ];
    let push = mix(reach, planted, stride.contact);
    (
        mix(carry, push, stride.poles),
        tip,
        stride.poles * stride.contact * stride.weight,
    )
}

// Für beide Schi gilt dieselbe Rennuhr wie in der Physik. Die Animation
// des Oberkörpers und die Spielernummer dürfen die Spitzen nicht verschieben.
fn ski_frame(
    r: &Rider,
    stance: &Stance,
    launch: Launch,
    active: f32,
    flow: f32,
    side: f32,
    response: SkiResponse,
) -> (Frame, f32) {
    let (extra, toe, lift, step) = launch.leg(side);
    let mut edge = stance.lean * (0.84 - 0.18 * stance.tuck) + response.edge;
    if side == launch.stride.side {
        edge -= side * extra * 2.1;
    }
    let rake = (0.087 + 0.06 * active) * side * stance.lean
        + 0.008 * side * (r.time * 2.7).sin() * flow
        + step;
    let sole = [
        side * (stance.half_width + extra),
        0.018
            + 0.055 * edge.sin().abs()
            + lift
            + response.lift * (1. - Flex::PLATE_SHARE)
            + response.chatter,
        // Die Schaufeln ziehen beim Lösen der Kante unter dem Körper vor.
        // Auch die Torprüfung verwendet diese beiden Schirahmen.
        -rake - active * r.rebound.ski_lead() - response.advance,
    ];
    // Beim Aufkanten um die Längsachse des ausgestellten Schis drehen,
    // sonst taucht das hintere Ende des Schis in den Schnee ein.
    let along = if launch.stride.weight > 0. {
        side * toe * edge.sin()
    } else {
        0.
    };
    let mut ski = Frame::new(
        sole,
        [edge.sin(), edge.cos(), along - 0.5 * lift],
        [1., 0., side * toe],
    );
    if launch.pitch_over > 0. {
        let (s, c) = launch.pitch_over.sin_cos();
        let tilt = |v: V| [v[0], v[1] * c + v[2] * s, v[2] * c - v[1] * s];
        ski.p = launch.pivot(r.kit, ski.p);
        ski.x = tilt(ski.x);
        ski.y = tilt(ski.y);
        ski.z = tilt(ski.z);
    }
    (ski, extra)
}

// Mittelpunkt der beiden aufgebogenen Schaufeln, genau wie am vordersten
// Querschnitt von blade(). Dafür wird kein Mesh aufgebaut.
pub fn tips(r: &Rider) -> [glam::Vec3; 2] {
    let launch = Launch::new(r, None, Part::Racing);
    let stance = Stance::new(r);
    let active = if crate::course::slalom() {
        1. - launch.weight
    } else {
        0.
    };
    let flow = (r.speed / 11.).min(1.);
    let reach = ski_length(r.kit) * TIP_FRACTION;
    [-1., 1.].map(|side| {
        let response = r.ski_response(side);
        let (ski, _) = ski_frame(r, &stance, launch, active, flow, side, response);
        // t = 0 an der Schaufel. Derselbe Materialpunkt wie im sichtbaren Netz.
        glam::Vec3::from_array(ski.at(0., TIP_HEIGHT + Flex::contact(response).camber(0.), -reach))
    })
}

// Beim beidbeinigen Abstoß zeichnet keine der beiden Kanten eine Spur.
// Im anschließenden Schlittschuhschritt bleibt jeweils ein Ski belastet.
pub fn tracks(r: &Rider) -> (f32, [bool; 2]) {
    let start = Launch::new(r, None, Part::Racing);
    let half = Stance::new(r).half_width + start.leg(1.).0;
    let lift = start.pivot(r.kit, [0., 0.018, 0.])[1] - 0.018;
    (
        half,
        [-1., 1.].map(|side| r.air + lift + start.leg(side).2 < 0.03),
    )
}

const SHAFT: f32 = 1.20;

// Ist der geplante Griff zu weit weg, bleibt die Hand beim Abdruck auf
// dem Schnittkreis von Armreichweite und Stocklänge um die feste Spitze.
fn grip(shoulder: V, goal: V, tip: V, contact: f32, limit: f32) -> V {
    let reach = sub(goal, shoulder);
    let len = dot(reach, reach).sqrt();
    let clamped = offset(shoulder, unit(reach), len.clamp(0.134, limit));
    if contact <= 0. || len <= limit {
        return clamped;
    }
    let axis = sub(tip, shoulder);
    let d = dot(axis, axis).sqrt().max(0.01);
    let along = ((limit * limit + d * d - SHAFT * SHAFT) / (2. * d)).clamp(-limit, limit);
    let axis = unit(axis);
    let radius = (limit * limit - along * along).max(0.).sqrt();
    let radial = unit(offset(reach, axis, -dot(reach, axis)));
    let fixed = offset(offset(shoulder, axis, along), radial, radius);
    mix(clamped, fixed, contact)
}

fn pole(m: &mut Sculpt, hand: V, side: f32, dir: V, tuck: f32, pressure: f32) {
    // Nur die Abfahrtsstöcke haben eine Doppelkröpfung um Unterarm und Hüfte.
    let slalom = crate::course::slalom();
    // Unter Last biegt sich die Mitte des Schafts leicht nach außen.
    // Griff, Teller und die in der Matte steckende Spitze bleiben ortsfest.
    let at = |d: f32, x: f32, y: f32| {
        let u = ((d - 0.13) / (SHAFT - 0.073 - 0.13)).clamp(0., 1.);
        let bow = 0.038 * pressure * 4. * u * (1. - u);
        add(offset(hand, dir, d), [(x + bow) * side, y, 0.])
    };
    let bend = if slalom { 0. } else { 0.066 + 0.127 * tuck };
    let curve = if slalom { 0. } else { 1. };
    let path = [
        hand,
        at(0.13, 0., 0.),
        at(0.28, bend * 0.44, 0.011 * curve),
        at(0.42, bend * 0.94, 0.038 * curve),
        at(0.62, bend * 0.74, 0.041 * curve),
        at(0.85, bend * 0.25, 0.009 * curve),
        at(SHAFT - 0.073, 0., 0.),
        at(SHAFT, 0., 0.),
    ];
    let n = m.n(10, 5);
    if slalom {
        // Bügel schützt die vorn geführte Faust beim Wegdrücken der Kippstange.
        m.pipe(
            &[
                at(-0.09, 0., -0.035),
                at(-0.04, 0.075, -0.09),
                at(0.10, 0.075, -0.09),
                at(0.14, 0., -0.035),
            ],
            0.018,
            GOLD,
            0.5,
            n,
        );
    }
    // Der Stock steckt mittig im gummierten Griff. Erst nach der gelben
    // Hülse beginnt die Kröpfung, auch bei maximaler Hocke.
    let yellow = [0.98, 0.91, 0.065];
    let shaft = if slalom {
        [0.69, 0.99, 0.03]
    } else {
        [0.85, 0.033, 0.111]
    };
    m.pipe(&path, 0.0092, shaft, 0.58, n);
    if !slalom {
        m.pipe(&path[3..6], 0.0097, GRAPHITE, 0.34, n);
        m.pipe(
            &[mix(path[2], path[3], 0.87), path[3]],
            0.0102,
            yellow,
            0.33,
            n,
        );
    }
    if m.hi {
        let grip = Frame::new(hand, dir, X);
        m.loft(
            grip,
            18,
            &[
                (-0.068, 0.006, 0.006, 0.),
                (-0.066, 0.018, 0.018, 0.),
                (-0.062, 0.024, 0.024, 0.),
                (-0.056, 0.024, 0.024, 0.),
                (-0.050, 0.020, 0.020, 0.),
                (0., 0.020, 0.020, 0.),
                (0.046, 0.021, 0.021, 0.),
                (0.061, 0.022, 0.022, 0.),
                (0.071, 0.020, 0.020, 0.),
                (0.088, 0.018, 0.018, 0.),
                (0.091, 0.016, 0.016, 0.),
            ],
            [0.122, 0.133, 0.146],
            0.14,
        );
        m.loft(
            grip,
            18,
            &[
                (0.089, 0.016, 0.016, 0.),
                (0.091, 0.017, 0.017, 0.),
                (0.096, 0.017, 0.017, 0.),
                (0.100, 0.012, 0.012, 0.),
                (0.101, 0.009, 0.009, 0.),
            ],
            yellow,
            0.32,
        );
        for d in [0.057, 0.063, 0.069] {
            m.pipe(
                &[at(d, 0., 0.), at(d + 0.002, 0., 0.)],
                0.0222,
                GRAPHITE,
                0.11,
                18,
            );
        }
    } else {
        m.pipe(
            &[at(-0.066, 0., 0.), at(0.113, 0., 0.)],
            0.021,
            GRAPHITE,
            0.15,
            n,
        );
    }
    m.pipe(&path[6..], 0.0085, METAL, 0.9, n);
    m.loft(
        Frame::new(path[6], dir, X),
        n,
        &[
            (-0.022, 0.013, 0.013, 0.),
            (0., 0.046, 0.046, 0.),
            (0.009, 0.045, 0.045, 0.),
        ],
        GRAPHITE,
        0.18,
    );
}

fn shin_guard(m: &mut Sculpt, ankle: V, knee: V) {
    let leg = sub(knee, ankle);
    let f = Frame::new(ankle, leg, cross(leg, [0., 0., 1.]));
    let end = dot(leg, leg).sqrt() - 0.028;
    let n = m.n(14, 7);
    m.loft(
        f,
        n,
        &[
            (0.092, 0.048, 0.013, -0.084),
            (0.118, 0.066, 0.028, -0.085),
            (0.225, 0.078, 0.039, -0.080),
            (end - 0.054, 0.086, 0.046, -0.078),
            (end - 0.014, 0.080, 0.034, -0.083),
            (end, 0.061, 0.017, -0.087),
        ],
        GRAPHITE,
        0.73,
    );
    m.loft(
        f,
        n,
        &[
            (end - 0.061, 0.087, 0.047, -0.078),
            (end - 0.047, 0.087, 0.047, -0.078),
        ],
        GOLD,
        0.53,
    );
}

#[derive(Clone, Copy, Default)]
struct LegMotion {
    lift: f32,
    compression: f32,
}

// Ein getrenntes Federbein je Schi. Der Schuh fährt mit der Bindung hoch,
// das Knie beugt sich und streckt sich hinter der Rippe etwas langsamer.
// Aus der Fahrspur abgetastet, damit auch Geist und Zeitlupe gleich aussehen.
fn leg_motion(r: &Rider, feel: crate::race::streif::SkiFeedback, ground: f32) -> [LegMotion; 2] {
    if ground <= 0. || r.air > 0. {
        return [LegMotion::default(); 2];
    }
    let previous = |dt: f32| {
        let f = Rider {
            s: r.s - dt * r.speed,
            x: r.x - dt * r.vx,
            ..*r
        }
        .ski_feedback();
        [f.left, f.right]
    };
    let last = previous(0.026);
    let before = previous(0.058);
    std::array::from_fn(|i| {
        let h = [feel.left, feel.right][i];
        let trail = 0.65 * last[i] + 0.35 * before[i];
        // Die Schaufel biegt sich an der Vorderflanke. Am Scheitel bleibt
        // die Bindung an der Schneedecke, danach federt sie kurz nach.
        let lift = (h + 0.28 * (trail - h).max(0.)).clamp(-0.005, 0.065);
        let compression = 0.52 * blend(0., 0.055, h)
            + 0.36 * blend(0., 0.045, trail)
            + 0.12 * feel.impact
            + 0.28 * r.impact
            + 0.32 * feel.compression;
        LegMotion {
            lift: lift * ground,
            compression: compression.min(1.) * ground,
        }
    })
}

// Im kurzen Schwung schießen die Schi unter dem Becken durch. Die Beine
// werden dabei eingezogen, während Brust und Blick schon talwärts zeigen.
// Alle Werte kommen aus der Fahrbewegung, auch bei Geist und Zeitlupe.
#[derive(Clone, Copy, Default)]
struct SlalomFlex {
    press: f32,
    back: f32,
    rebound: f32,
    reach: f32,
    release: f32,
    through: f32,
    counter: f32,
}

impl SlalomFlex {
    fn new(r: &Rider, active: f32) -> Self {
        if active <= 0. || r.out() || r.air > 0. {
            return Self::default();
        }
        let weight =
            active * blend(4., 10., r.speed) * blend(0., 8., crate::course::length() - r.s);
        let pressure = crate::slalom::pressure(r);
        let release = weight * (-pressure.compression).max(0.);
        Self {
            press: weight * pressure.compression.max(0.),
            back: weight * pressure.setback,
            rebound: weight * r.rebound.amount,
            reach: weight * r.rebound.reach,
            release,
            through: release * (r.vx / 3.4).clamp(-1., 1.) * (1. - blend(0.08, 0.56, r.lean.abs())),
            counter: -0.78 * weight * r.racing_yaw().clamp(-0.54, 0.54),
        }
    }

    fn pelvis(self, hip: &mut V, lean: f32, fold: f32) {
        // Außen bleibt das Bein lang. Bei tiefer Lage und in der Hocke
        // ist weniger Federweg übrig, der Druck geht stärker nach hinten.
        let travel = (0.157 - 0.052 * lean * lean - 0.044 * fold) * self.press;
        hip[0] -= 0.164 * self.through + 0.036 * lean * self.press;
        // Beim Rückstoß bleibt das Becken zunächst tief hinter den Schuhen.
        // Vor dem nächsten Schwung kommt die Hüfte wieder über die Bindungen.
        let sink = (0.162 - 0.092 * lean * lean - 0.046 * fold) * self.rebound;
        hip[1] += 0.036 * self.release - 0.176 * self.through.abs() - travel - sink;
        let seated = 0.132 * self.back + 0.031 * self.press;
        hip[2] += seated * (1. - self.rebound) - 0.055 * self.release + 0.176 * self.rebound
            - 0.068 * self.reach;
    }
}

// Mit vorgeschobenen Schi kann das lange Außenbein die gewünschte
// Hüftposition nicht immer erreichen. Die Hüfte gibt in Richtung Schuh
// nach, damit der Schaft an der Bindung bleibt und das Knie beweglich ist.
fn fit_hip_to_skis(rig: &Outfit, pelvis: &mut Frame, bindings: &[Frame; 2]) {
    for (i, ski) in bindings.iter().enumerate() {
        let j = 6 + 6 * i;
        let joint = Joint::rigid(*pelvis).delta(rig.bind[0]);
        let seat = joint.point(rig.bind[j].frame.p);
        let ankle = ski.at(0., 0.149, 0.);
        let delta = sub(ankle, seat);
        let distance = dot(delta, delta).sqrt();
        let reach = rig.bind[j].length + rig.bind[j + 1].length - 0.009;
        if distance > reach {
            pelvis.p = offset(pelvis.p, delta, 1. - reach / distance);
        }
    }
}

// Zweigelenkkette mit vorgegebener Beugerichtung und den Längen der jeweiligen Figur.
fn knee(hip: V, foot: V, bend: V, thigh: f32, shin: f32) -> V {
    let axis = sub(foot, hip);
    let len = dot(axis, axis).sqrt().max(0.01);
    let d = ((len * len + thigh * thigh - shin * shin) / (2. * len)).min(thigh);
    let line = unit(axis);
    let forward = unit(offset(bend, line, -dot(line, bend)));
    offset(
        offset(hip, line, d),
        forward,
        (thigh * thigh - d * d).max(0.).sqrt(),
    )
}

// In der Helmkamera bleiben sämtliche sichtbaren Dreiecke aus dem Nahmodell.
// Nur der im Kamerabild ausgesparte Oberkörper wirft einen vereinfachten
// Schatten. Beide Blender-Exporte haben dieselbe Bindepose. Das gemeinsame
// Netz einmal pro Fahrer zusammensetzen, vor der Animation und dem Upload.
fn helmet_rig(racer: u8) -> &'static Outfit {
    static MODELS: [OnceLock<Outfit>; 4] = [const { OnceLock::new() }; 4];
    MODELS[racer as usize].get_or_init(|| {
        let near = model_for(racer, true);
        let mut points = Vec::new();
        let mut indices = Vec::new();
        for (src, shadow) in [(near, false), (model_for(racer, false), true)] {
            let mut remap = vec![u32::MAX; src.points.len()];
            for range in &src.sleeved_body {
                for tri in src.indices[range.clone()].chunks_exact(3) {
                    // Dieselbe Zuordnung über die erste Ecke wie in View::place_model.
                    if src.points[tri[0] as usize].vertex.upper_body != shadow {
                        continue;
                    }
                    for &idx in tri {
                        let j = idx as usize;
                        if remap[j] == u32::MAX {
                            remap[j] = points.len() as u32;
                            let p = &src.points[j];
                            points.push(Weighted {
                                vertex: p.vertex,
                                a: p.a,
                                b: p.b,
                                blend: p.blend,
                                dye: p.dye,
                            });
                        }
                        indices.push(remap[j]);
                    }
                }
            }
        }
        // Aufgedruckte Startnummern sind verdeckt und ändern die Silhouette nicht.
        let mut parts = std::array::from_fn(|_| super::Part {
            points: 0..0,
            triangles: 0..0,
        });
        parts[0].points = 0..points.len();
        parts[0].triangles = 0..indices.len();
        Outfit {
            bind: near.bind,
            sleeved_body: vec![parts[0].triangles.clone()],
            points,
            indices,
            parts,
        }
    })
}

#[allow(clippy::too_many_arguments)]
pub fn build(
    mut base: Model,
    kit: Kit,
    id: u8,
    look: Look,
    r: &Rider,
    time: f32,
    detail: bool,
    part: Part,
    countdown: Option<f32>,
    reaction: (f32, f32),
) -> Model {
    let compact = part == Part::HelmetLow;
    let part = if compact { Part::Racing } else { part };
    let detail = detail || compact;
    base.vertices.clear();
    base.indices.clear();
    let mut m = Sculpt {
        m: base,
        hi: detail,
    };
    if let Part::Pole(side) = part {
        pole(
            &mut m,
            [0., 0., -0.58],
            side,
            unit([0.11 * side, -0.063, 1.]),
            0.45,
            0.,
        );
        return m.m;
    }
    if let Part::Loose(side) = part {
        blade(
            &mut m,
            Frame::new([0.; 3], Y, X),
            kit,
            side,
            Flex::default(),
        );
        return m.m;
    }
    let rig = if compact {
        helmet_rig(look.racer)
    } else {
        model_for(look.racer, detail)
    };
    let wave = (time * 2.7 + id as f32).sin();
    let launch = Launch::new(r, countdown, part);
    let stride = launch.stride;
    let weight = stride.weight;
    let support = weight * stride.side * (std::f32::consts::PI * (stride.phase + 0.14)).cos();
    let drive = weight * (std::f32::consts::PI * stride.phase).sin().powi(2);
    let racing = matches!(part, Part::Racing | Part::Falling);
    let flow = if racing { (r.speed / 11.).min(1.) } else { 0. };
    let stance = Stance::new(r);
    let Stance {
        jump,
        brake,
        tuck,
        lean,
        ..
    } = stance;
    let slalom = crate::course::slalom() && part == Part::Racing;
    let active = if slalom { 1. - launch.weight } else { 0. };
    let spring = SlalomFlex::new(r, active * (1. - weight));
    let turn = if slalom {
        crate::slalom::turn(r)
    } else {
        Default::default()
    };
    let carve = turn.lean.abs();
    let load = lean.abs();
    let (struck, strength) = reaction;
    let initial = launch.weight;
    let glide = 1. - initial;
    let close = tuck * glide * (1. - 0.52 * jump);
    // Auf der Abfahrt folgen die Füße dem kurzen Bodenprofil. Hüfte,
    // Schultern und Stockführung reagieren nur auf die Fahrhaltung.
    let feel = r.ski_feedback();
    let moving = if part == Part::Racing
        && !r.out()
        && countdown.is_none()
        && crate::race::streif::active_ski()
    {
        glide * blend(24., 44., r.s) * blend(0., 14., crate::course::length() - r.s)
    } else {
        0.
    };
    let ground = moving * (1. - blend(0.01, 0.15, r.air));
    let skid = feel.skid * ground;
    let edge = lean * blend(10., 28., r.speed) * ground;
    // Beim Andriften wandert das Becken tief zur Kurveninnenseite.
    // Die gefilterten Eingaben führen die Pose auch beim Lösen von S
    // zurück. Pistenrillen und Landestöße bewegen weiterhin die Beine.
    let drift = ground * brake * blend(0.15, 0.70, load) * blend(6., 21., r.speed);
    let inward = drift * lean;
    // Beim Aufsetzen gibt das Becken über den fest aufliegenden
    // Schuhen nach. In tiefer Hocke ist weniger Federweg übrig.
    let landing = feel.compression * ground;
    let travel = (0.116 - 0.029 * close - 0.022 * load) * landing;
    let wave = wave * (1. - moving) * (1. - active) * glide;
    let sink = 0.078 * (r.impact * (1. - moving) + jump);
    let brace = (0.50 * edge.powi(2) + 0.66 * skid.abs()).min(1.);
    let fists = close * (1. - 0.89 * brace);
    // Ruhiger Atem am Brustkorb. Der schnelle Druckimpuls an den
    // Kanten hat keinen Einfluss auf die Position von Kopf und Händen.
    let breath = feel.breath * moving * blend(4., 105., r.time);
    // In der Slalomhocke bleiben Kopf und Hände frei. Am Scheitelpunkt
    // braucht das Innenbein Platz, um sich unter dem Körper zu beugen.
    let attack = active * r.tuck * (1. - brake) * (1. - jump) * (1. - weight);
    let fold = attack * (1. - 0.72 * carve);
    let low = active * carve * carve;
    // Bei fixierten Stöcken darf das seitliche Ausholen die kürzere
    // Innenhand nicht über den Messpfosten ziehen.
    let balance = launch.pose.shift * (0.37 - 0.20 * launch.ready) * initial;
    let kick = launch.skate * (8.15 * launch.time - 1.42).sin() * initial;
    let mut height = 0.998 - 0.121 * flow - 0.227 * close - 0.128 * load - 0.075 * brake - sink;
    let (ready, back) = launch.hips();
    height += (ready - height) * initial;
    height -= 0.17 * fold + 0.309 * low;
    height += (0.905 - height) * weight - 0.089 * drive;
    height += 0.042 * close * brace - 0.036 * edge.powi(2);
    height -= (0.267 - 0.15 * close) * drift;
    let sit = 0.07 + 0.101 * flow + 0.143 * close + 0.044 * brake + 0.075 * fold;
    let across_slope = 0.452 * lean + active * (0.826 * turn.lean - 0.452 * lean);
    let mut hip = [
        across_slope + balance - 0.082 * kick - 0.042 * struck * strength
            + 0.175 * support
            + 0.045 * edge
            - 0.038 * skid
            + 0.272 * inward,
        (height - travel).max(0.295) + 0.006 * wave,
        sit * glide - 0.032 * weight - 0.071 * drive + 0.24 * travel + back * initial,
    ];
    hip = launch.pelvis(r.kit, hip);
    if slalom {
        spring.pelvis(&mut hip, turn.lean, fold);
        hip[1] = hip[1].max(0.30);
    }
    let pitch = 0.22 + 0.314 * flow + 0.715 * close - 0.16 * brake + 0.074 * jump;
    // Auf dem waagrechten Startplatz kommt die Vorlage aus dem
    // Hüftgelenk. Beim Abstoß führen die Schultern weit über den Startstab.
    let start_pitch = 0.104
        + 0.235 * launch.ready
        + 0.43 * launch.pose.fold
        + 0.49 * launch.preload
        + 0.065 * launch.coil
        + 0.245 * launch.lunge
        + 0.61 * launch.press
        + 0.184 * launch.follow
        + 0.12 * launch.carry
        + 0.51 * launch.drive
        + 0.36 * blend(0.28, 0.59, launch.time)
        + 0.085 * launch.skate;
    let pitch = pitch
        + (start_pitch - pitch) * initial
        + launch.pitch_over
        + 0.072 * launch.catch
        + 0.012 * wave;
    let pitch = pitch + (0.36 - pitch) * active + 0.55 * fold - 0.075 * low;
    let pitch = pitch + weight * (0.43 - pitch) + (0.14 + 0.27 * stride.poles) * drive;
    let pitch = pitch - (0.084 + 0.24 * close) * brace - 0.006 * breath;
    let pitch = pitch + 0.34 * drift * (1. - close);
    // Die Wirbelsäule richtet sich beim Beugen der Knie etwas auf.
    // So folgen Helm und Schultern dem Becken nur einen Teil des Weges.
    let pitch = pitch - (travel / (0.66 * pitch.sin().max(0.50))).min(0.16);
    // Nach dem ersten Einfedern zieht der Rückstoß die Brust kurz auf.
    // Beim Abfangen führen die Schultern die Bewegung nach vorne an.
    let pitch = pitch + 0.18 * spring.back - 0.095 * spring.press
        + 0.15 * spring.release * (1. - spring.rebound)
        - 0.17 * spring.rebound
        + 0.26 * spring.reach;
    let roll = (0.38 - 0.23 * active - 0.19 * low) * lean
        - (0.245 - 0.14 * active) * struck * strength
        + balance
        - 0.131 * kick
        + 0.112 * support
        - 0.13 * edge
        + 0.23 * inward
        - 0.12 * turn.lean * spring.press
        + 0.15 * spring.through;
    let across = [
        1.,
        -(0.12 + 0.10 * low) * lean - 0.17 * inward + 0.105 * strength * struck,
        (0.24 - 0.12 * active) * lean + 0.195 * struck * strength + 0.085 * kick
            - 0.115 * support * (1. - stride.poles),
    ];
    // Das ganze Modell dreht mit den Schi ein. Die Schultern bleiben zur
    // Fahrlinie ausgerichtet, der Blick löst sich noch etwas weiter vom Schi.
    let (sin, cos) = (0.41 * skid + spring.counter).sin_cos();
    let counter = |v: V| [cos * v[0] + sin * v[2], v[1], cos * v[2] - sin * v[0]];
    let response = if part == Part::Racing && countdown.is_none() && !r.out() {
        [-1., 1.].map(|side| r.ski_response(side))
    } else {
        Default::default()
    };
    let skis: [_; 2] = std::array::from_fn(|i| {
        ski_frame(r, &stance, launch, active, flow, [-1., 1.][i], response[i])
    });
    let mut pelvis = Frame::new(hip, [0.15 * lean, 1., -0.22 * close - 0.15 * fold], across);
    if initial > 0. || (slalom && weight == 0.) {
        let bindings = std::array::from_fn(|i| Flex::contact(response[i]).mount(skis[i].0));
        fit_hip_to_skis(rig, &mut pelvis, &bindings);
    }
    let torso = Frame::new(
        pelvis.p,
        counter([roll, pitch.cos(), -pitch.sin()]),
        counter(across),
    );
    let mut joints = rig.bind;
    joints[0] = Joint::rigid(pelvis);
    joints[1] = Joint::rigid(torso);
    let spine = joints[1].delta(rig.bind[1]);
    joints[2] = Joint::rigid(Frame::new(
        offset(
            spine.point(rig.bind[2].frame.p),
            Y,
            0.043 * close + 0.028 * fold,
        ),
        [
            0.12 * lean,
            1.,
            -0.062 + 0.167 * close + 0.115 * fold
                - 0.23 * launch.preload
                - 0.09 * launch.drive
                - 0.08 * launch.coil
                + 0.16 * launch.lunge
                + 0.09 * launch.press
                - 0.91 * launch.pitch_over,
        ],
        [
            1.,
            0.,
            (0.38 - 0.34 * active) * lean + 0.08 * kick - 0.57 * skid - 1.12 * spring.counter,
        ],
    ));
    let legs = leg_motion(r, feel, ground);
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let j = 3 + i * 6;
        let inside = side * lean;
        let inner = (side * turn.lean).max(0.);
        let outer = (-side * turn.lean).max(0.);
        let (ski, extra) = skis[i];
        // Der Außenschi bleibt belastet, das Innenbein kann weiter einfedern.
        // Ein Schlag auf nur einer Kante wird nur an dieses Knie weitergegeben.
        let outside = (-side * edge).max(0.);
        let inside_edge = (side * edge).max(0.);
        let inner_drift = drift * inside.max(0.);
        // Ein Teil der Rippe hebt den ganzen Schi an, der Rest drückt
        // die Bindung hoch. Nur das betroffene Knie folgt diesem Hub.
        let contact = response[i];
        let mut leg = legs[i];
        leg.compression = (leg.compression + 6. * contact.lift).min(1.);
        let mut flex = Flex::contact(contact);
        flex.lift += leg.lift;
        flex.pressure = (outside * (0.78 + 0.33 * skid.abs())
            + 0.64 * leg.compression
            + (0.34 + 0.66 * outer - 0.24 * inner) * spring.press)
            .min(1.);
        let ankle = flex.mount(ski).at(0., 0.149, 0.);
        if !matches!(part, Part::Falling | Part::Awards) {
            blade(&mut m, ski, kit, side, flex);
        }
        if part == Part::Equipment {
            continue;
        }
        let seat = joints[0].delta(rig.bind[0]).point(rig.bind[j + 3].frame.p);
        let bend = knee(
            seat,
            ankle,
            [
                0.56 * lean
                    + 0.07 * side
                    + 0.16 * side * extra
                    + 0.35 * low * lean
                    + 0.13 * edge
                    + 0.22 * inward
                    + side * (0.115 * inside_edge + 0.045 * leg.compression)
                    + 0.22 * turn.lean * spring.press
                    - 0.24 * spring.through,
                0.59 * low
                    + 0.22 * inside_edge
                    + 0.22 * leg.compression
                    + 0.35 * inner_drift
                    + landing * (0.15 + 0.07 * inside_edge)
                    + (0.18 + 0.38 * inner) * spring.press
                    + 0.17 * spring.through.abs()
                    + 0.22 * spring.rebound,
                -1.,
            ],
            rig.bind[j + 3].length,
            rig.bind[j + 4].length,
        );
        joints[j + 3] = Joint::limb(seat, bend);
        joints[j + 4] = Joint::limb(bend, ankle);
        if slalom {
            shin_guard(&mut m, ankle, bend);
        }
        joints[j + 5] = Joint::rigid(Frame::new(ankle, ski.y, ski.x));
        let shoulder = spine.point(rig.bind[j].frame.p);
        // Außenarm führt nach vorne. Innenhand sinkt zur Piste und der Ellbogen
        // gibt beim Kontakt mit einer Torstange nach.
        // Der Handschutz der Außenhand räumt die kurveninnere Stange.
        let cross = slalom && struck * lean > 0.;
        let hit = strength * (side * if cross { -struck } else { struck }).max(0.);
        let spread = 0.333 + 0.087 * flow + 0.17 * load + 0.21 * brake + 0.155 * jump;
        let free = [
            shoulder[0] + side * (spread - 0.19 + 0.13 * brace) + 0.09 * skid,
            shoulder[1] - 0.408 - 0.196 * inside + 0.17 * jump + 0.145 * brake + 0.14 * outside,
            shoulder[2] - 0.256 - 0.09 * flow + 0.15 * inside + 0.212 * jump - 0.11 * outside
                + 0.10 * inside_edge,
        ];
        // Im Schuss liegen die Fäuste nebeneinander vor dem Kinn.
        let compact = torso.at(0.082 * side, 0.796, -0.211);
        let (push, mut tip, mut contact) = launch.stroke(r, side);
        let mut goal = mix(mix(free, compact, fists), push, initial);
        if inner_drift > 0. {
            // Der Innenhandschuh streicht knapp über dem Schnee. Den Arm
            // in Reichweite halten, damit der Ellbogen beweglich bleibt.
            let low_hand = [shoulder[0] + side * 0.18, 0.11, shoulder[2] - 0.115];
            goal = mix(goal, low_hand, inner_drift);
        }
        if moving > 0. {
            goal[1] = goal[1].max(0.095);
        }
        let block = if outer > 0. { turn.block } else { 0. };
        // Nach dem ersten Schlag knickt der Ellbogen ein, dann führt die
        // Hand wieder nach vorn. Die Stärke klingt mit der Stange ab.
        let recoil = 4. * hit * (1. - hit) * active;
        if active > 0. {
            let mut slalom_hand = [
                shoulder[0]
                    + side
                        * (0.16 - 0.096 * fold
                            + 0.135 * inner
                            + 0.09 * spring.release
                            + 0.092 * spring.rebound),
                shoulder[1] - 0.25 + 0.11 * fold - 0.333 * inner
                    + 0.17 * outer
                    + 0.116 * spring.rebound
                    + 0.06 * spring.reach
                    + 0.074 * spring.press,
                shoulder[2] - 0.43 - 0.08 * fold + 0.31 * inner
                    - 0.07 * outer
                    - 0.126 * spring.back
                    - 0.14 * spring.reach
                    + 0.095 * side * spring.through,
            ];
            if block > 0. {
                // Den Handschutz schon in der Anfahrt auf die Stange ausrichten.
                let z = shoulder[2] - 0.535 - 0.065 * spring.back;
                let (sin, cos) = r.racing_yaw().sin_cos();
                let x = (turn.pole - z * sin) / cos.max(0.6);
                let punch = [
                    x.clamp(shoulder[0] - 0.32, shoulder[0] + 0.32),
                    shoulder[1] + 0.015 + 0.043 * spring.press,
                    z,
                ];
                slalom_hand = mix(slalom_hand, punch, block);
            }
            slalom_hand[1] = slalom_hand[1].max(0.104);
            goal = mix(goal, slalom_hand, active);
        }
        let skate = weight * (1. - turn.block);
        if skate > 0. {
            let (target, pole_tip, planted) = skate_stroke(stride, shoulder, side);
            goal = mix(goal, target, skate);
            tip = pole_tip;
            contact = planted * (1. - turn.block);
        }
        goal[0] -= 0.12 * side * hit * (1. - active) - 0.076 * side * recoil;
        goal[1] += hit * (0.185 - 0.145 * active) + 0.047 * recoil;
        goal[2] += hit * (0.32 - 0.295 * active) + 0.154 * recoil;
        let upper = rig.bind[j].length;
        let lower = rig.bind[j + 1].length;
        let hand = grip(shoulder, goal, tip, contact, upper + lower - 0.003);
        let elbow = knee(
            shoulder,
            hand,
            [
                side * (0.5 - 0.31 * fists - 0.17 * fold
                    + 0.35 * block
                    + 0.32 * recoil
                    + initial * (0.47 * launch.coil + 0.53 * launch.press)),
                -0.25 - 0.86 * fists - 0.58 * fold - 0.23 * block
                    + initial * (0.35 * launch.coil + 0.79 * launch.press),
                0.78 + 0.37 * contact,
            ],
            upper,
            lower,
        );
        joints[j] = Joint::limb(shoulder, elbow);
        joints[j + 1] = Joint::limb(elbow, hand);

        let trail = 0.32 * side * (1. - fists) + 0.148 * side * fists - 0.18 * lean + 0.26 * skid;
        let down = (hand[1] / SHAFT).clamp(0., 0.96);
        let pitch = -down * (1. - flow * 0.59) * (1. - fists)
            + 0.018 * fists
            + initial
                * (0.27
                    + 0.5 * launch.drive
                    + 0.50 * launch.follow
                    + 0.19 * launch.pose.hands * side)
            + 0.23 * hit
            + 0.08 * jump;
        let rear = unit([trail, pitch, (1. - pitch * pitch).max(0.035).sqrt()]);
        let mut dir = unit(mix(rear, unit(sub(tip, hand)), contact));
        if active > 0. {
            // Die Außenhand führt den Stock zur Schneeoberfläche am Schwungwechsel.
            let plant = (1. - load).powi(2) * (-side * lean).max(0.) * 6.7 * (1. - attack);
            let aimed = unit([
                side * (0.27 + carve * 0.24 - 0.10 * fold + 0.5 * block),
                -0.64 - 0.62 * plant + 0.40 * inner + 0.42 * fold + 0.15 * block + 0.20 * recoil,
                0.78 - 0.61 * plant + 0.30 * fold - 0.29 * block + 0.18 * recoil,
            ]);
            dir = unit(mix(dir, aimed, active));
        }
        if skate > 0. {
            let trail = unit([0.14 * side, -0.37 + 0.22 * stride.poles * drive, 1.]);
            dir = unit(mix(dir, trail, skate));
            dir = unit(mix(dir, unit(sub(tip, hand)), contact));
        }
        let floor = ((0.007_f32.min(tip[1]) - hand[1]) / SHAFT).max(-1.);
        if dir[1] < floor {
            let horizontal = unit([dir[0], 0., dir[2]]);
            dir = add(
                mul(horizontal, (1. - floor * floor).max(0.).sqrt()),
                mul(Y, floor),
            );
        }
        joints[j + 2] = Joint::rigid(Frame::new(hand, mul(dir, -1.), X));
        if matches!(part, Part::Racing | Part::Display) {
            pole(&mut m, hand, side, dir, close, launch.press * contact);
        }
    }
    if part == Part::Equipment {
        return m.m;
    }
    if part == Part::Falling {
        rig.fall_pose(&mut joints, time, r.fall.signum() as f32);
    }
    // Hartschale mit Schnallen um die vorhandenen Schuhe.
    for i in [7, 13] {
        let boot = joints[i + 1].frame;
        let shell = Frame::new(boot.p, mul(joints[i].frame.y, -1.), boot.x);
        let n = m.n(18, 8);
        m.loft(
            shell,
            n,
            &[
                (-0.027, 0.068, 0.086, -0.009),
                (0.019, 0.074, 0.084, 0.),
                (0.13, 0.091, 0.092, 0.),
                (0.168, 0.085, 0.085, 0.),
            ],
            GRAPHITE,
            0.5,
        );
        if m.hi {
            let first = m.m.vertices.len();
            let accent = [RED, [0.025, 0.42, 0.75], GOLD][kit.sled];
            let outer = if i == 7 { -1. } else { 1. };
            // Durchgehende Sohle und geformter Rist am starren Fuß. Der Schaft
            // folgt dem Schienbein, die beiden unteren Schnallen dem Schuh.
            m.loft(
                boot,
                14,
                &[
                    (-0.098, 0.057, 0.152, -0.071),
                    (-0.077, 0.063, 0.155, -0.071),
                    (-0.044, 0.068, 0.149, -0.069),
                    (-0.002, 0.066, 0.111, -0.038),
                    (0.037, 0.063, 0.087, -0.014),
                ],
                GRAPHITE,
                0.62,
            );
            m.loft(
                boot,
                14,
                &[
                    (-0.094, 0.060, 0.154, -0.071),
                    (-0.083, 0.062, 0.158, -0.071),
                ],
                SNOW,
                0.56,
            );
            for (toe, h) in [(-0.141, -0.009), (-0.095, 0.022)] {
                m.pipe(
                    &[
                        boot.at(-0.056, h - 0.032, toe),
                        boot.at(-0.032, h, toe),
                        boot.at(0., h + 0.006, toe),
                        boot.at(0.032, h, toe),
                        boot.at(0.056, h - 0.032, toe),
                    ],
                    0.007,
                    METAL,
                    0.85,
                    6,
                );
            }
            for (h, r) in [(0.046, 0.085), (0.094, 0.093)] {
                m.pipe(
                    &[
                        shell.at(-r, h, 0.),
                        shell.at(-0.72 * r, h, -0.72 * r),
                        shell.at(0., h, -r),
                        shell.at(0.72 * r, h, -0.72 * r),
                        shell.at(r, h, 0.),
                    ],
                    0.009,
                    METAL,
                    0.83,
                    6,
                );
                m.beam(
                    shell.at(outer * r, h, -0.036),
                    shell.at(outer * r, h, 0.015),
                    shell.y,
                    0.012,
                    0.009,
                    accent,
                    0.68,
                );
            }
            m.loft(
                shell,
                16,
                &[(0.130, 0.094, 0.095, 0.), (0.159, 0.092, 0.094, 0.)],
                accent,
                0.43,
            );
            for v in &mut m.m.vertices[first..] {
                v.material = 3;
            }
            continue;
        }
        for (h, rad, c) in [
            (0.036, 0.081, RED),
            (0.089, 0.089, METAL),
            (0.137, 0.094, GOLD),
        ] {
            m.loft(
                shell,
                n,
                &[(h, rad, rad, 0.), (h + 0.018, rad, rad, 0.)],
                c,
                0.63,
            );
        }
    }
    let pole_grip = detail && matches!(part, Part::Racing | Part::Display);
    if pole_grip {
        for (j, side) in [(5, -1.), (11, 1.)] {
            handschuh::fit(&mut m, joints[j].frame, joints[j - 1], side);
        }
    }
    rig.pose(joints, &mut m.m, id, look, [r.speed, lean, time], pole_grip);
    m.m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_helmet_preserves_eyes_and_every_visible_triangle() {
        fn visible(m: &Model) -> impl Iterator<Item = &Vertex> {
            m.indices
                .chunks_exact(3)
                .filter(move |tri| !m.vertices[tri[0] as usize].upper_body)
                .flatten()
                .map(move |&i| &m.vertices[i as usize])
        }
        for racer in 0..4 {
            let look = Look {
                racer,
                ..Look::default()
            };
            let r = Rider {
                speed: 36.,
                lean: -0.75,
                tuck: 0.8,
                time: 8.,
                ..Rider::default()
            };
            let draw = |part| {
                build(
                    Model::default(),
                    r.kit,
                    racer,
                    look,
                    &r,
                    r.time,
                    part == Part::Racing,
                    part,
                    None,
                    (0., 0.),
                )
            };
            let full = draw(Part::Racing);
            let low = draw(Part::HelmetLow);
            assert_eq!(low.eyes, full.eyes);
            assert!(low.vertices.len() < full.vertices.len());
            assert!(low.indices.len() < full.indices.len());
            assert!(low.vertices.iter().any(|v| v.upper_body));
            let attributes = |v: &Vertex| (v.pos, v.normal, v.uv, v.color, v.shine, v.material);
            assert!(visible(&low)
                .map(attributes)
                .eq(visible(&full).map(attributes)));
        }
    }

    #[test]
    fn slalom_load_sits_back_and_the_edge_change_draws_the_legs_across() {
        crate::course::Track::Schladming.during(|| {
            crate::sport::Sport::Schi.during(|| {
                let gates = crate::course::gates();
                for side in [-1., 1.] {
                    let r = Rider {
                        s: (gates[24].s + gates[25].s) * 0.5,
                        time: 19.,
                        speed: 14.,
                        lean: side,
                        vx: -3.8 * side,
                        ..Default::default()
                    };
                    let mut loaded = [0.826 * side, 0.44, 0.171];
                    SlalomFlex::new(&r, 1.).pelvis(&mut loaded, side, 0.);
                    assert!(loaded[1] < 0.38 && loaded[2] > 0.25, "{loaded:?}");
                    let crossing = Rider { lean: 0., ..r };
                    let mut released = [0., 0.877, 0.171];
                    SlalomFlex::new(&crossing, 1.).pelvis(&mut released, 0., 0.);
                    assert!(
                        released[0] * side > 0.05 && released[1] < 0.84 && released[2] < 0.17,
                        "{released:?}"
                    );
                    assert_eq!(tracks(&r).1, [true; 2]);
                    assert_eq!(tracks(&crossing).1, [true; 2]);
                }
            });
        });
    }

    #[test]
    fn slalom_rebound_sends_both_tips_ahead_of_the_hips() {
        crate::course::Track::Schladming.during(|| {
            crate::sport::Sport::Schi.during(|| {
                let gates = crate::course::gates();
                let neutral = Rider {
                    s: 0.5 * (gates[24].s + gates[25].s),
                    speed: 14.,
                    time: 20.,
                    vx: 3.8,
                    ..Default::default()
                };
                let mut back = neutral;
                back.rebound.amount = 1.;
                let mut catch = back;
                catch.rebound.amount = 0.4;
                catch.rebound.reach = 1.;
                let hips = |r: &Rider| {
                    let mut hip = [0., 0.877, 0.171];
                    SlalomFlex::new(r, 1.).pelvis(&mut hip, 0., 0.);
                    hip
                };
                for (a, b) in tips(&neutral).into_iter().zip(tips(&back)) {
                    assert!((a.z - b.z - back.rebound.ski_lead()).abs() < 1e-5);
                    assert_eq!((a.x, a.y), (b.x, b.y));
                    let lag = hips(&back)[2] - hips(&neutral)[2] + a.z - b.z;
                    assert!((0.32..0.39).contains(&lag), "{lag}");
                }
                assert!(hips(&back)[1] < hips(&neutral)[1] - 0.13);
                assert!(hips(&catch)[2] < hips(&back)[2] - 0.12);
                assert_eq!(tracks(&back).1, [true; 2]);
                crate::course::Track::Streif.during(|| {
                    assert_eq!(tips(&neutral), tips(&back));
                });
            });
        });
    }

    #[test]
    fn slalom_pole_recoil_moves_the_outer_glove_but_keeps_both_boots_set() {
        crate::course::Track::Schladming.during(|| {
            crate::sport::Sport::Schi.during(|| {
                let gate = &crate::course::gates()[24];
                for (side, hand) in [(1., 5), (-1., 11)] {
                    let r = Rider {
                        s: gate.s - crate::slalom::HAND_LEAD,
                        x: gate.x + side * (gate.half - 0.6),
                        time: 19.,
                        speed: 14.,
                        lean: side,
                        ..Default::default()
                    };
                    assert!(crate::slalom::turn(&r).block > 0.95);
                    let pose = |strength| {
                        build(
                            Model::default(),
                            r.kit,
                            0,
                            Look::default(),
                            &r,
                            r.time,
                            true,
                            Part::Racing,
                            None,
                            (side, strength),
                        )
                    };
                    let hit = pose(1.);
                    let recoil = pose(0.5);
                    let rig = model_for(0, true);
                    let body = &rig.parts[0].points;
                    let tail = body.len() + rig.parts[1].points.len();
                    let mut back = 0f32;
                    let mut boots = [false; 2];
                    for (i, p) in rig.points[body.clone()].iter().enumerate() {
                        let a = hit.vertices[hit.vertices.len() - tail + i].pos;
                        let b = recoil.vertices[recoil.vertices.len() - tail + i].pos;
                        assert!(a.iter().chain(&b).all(|x| x.is_finite()));
                        if p.a == hand {
                            back = back.max(b[2] - a[2]);
                        }
                        if matches!(p.a, 8 | 14) && (p.a == p.b || p.blend == 0.) {
                            boots[usize::from(p.a == 14)] = true;
                            assert_eq!(a, b);
                        }
                    }
                    assert_eq!(boots, [true; 2]);
                    assert!(back > 0.05, "Hand {hand}: {back}");
                }
            });
        });
    }

    #[test]
    fn downhill_drift_lowers_hips_and_inside_glove_on_both_sides() {
        use crate::{course::Track, sport::Sport};

        Sport::Schi.during(|| {
            for racer in 0..4 {
                for (lean, hand) in [(-1., 5), (1., 11)] {
                    let r = Rider {
                        s: 384.,
                        time: 16.,
                        speed: 25.,
                        lean,
                        brake: 1.,
                        ..Default::default()
                    };
                    let heights = |track: Track, brake: f32| {
                        track.during(|| {
                            let r = Rider { brake, ..r };
                            let look = Look {
                                racer,
                                ..Default::default()
                            };
                            let m = build(
                                Model::default(),
                                r.kit,
                                0,
                                look,
                                &r,
                                r.time,
                                true,
                                Part::Racing,
                                None,
                                (0., 0.),
                            );
                            let rig = model_for(racer, true);
                            let body = &rig.parts[0].points;
                            let base = m.vertices.len() - body.len() - rig.parts[1].points.len();
                            // Unterkante von Hose und Handschuh über der lokalen Pistenebene.
                            let mut low = [f32::INFINITY; 15];
                            for (p, v) in rig.points[body.clone()].iter().zip(&m.vertices[base..]) {
                                assert!(v.pos.iter().chain(&v.normal).all(|x| x.is_finite()));
                                if !matches!(p.a, 8 | 14) {
                                    assert!(
                                        v.pos[1] >= -0.005,
                                        "Fahrer {racer}, Gelenk {}, {:?}",
                                        p.a,
                                        v.pos
                                    );
                                }
                                let y = &mut low[p.a as usize];
                                *y = y.min(v.pos[1]);
                            }
                            (low[0], low[hand])
                        })
                    };
                    for track in [Track::Streif, Track::Lauberhorn, Track::Eclipse] {
                        let (hip, glove) = heights(track, 1.);
                        let (high, free) = heights(track, 0.);
                        assert!(
                            high - hip > 0.16,
                            "{track:?}, Fahrer {racer}, Hüfte {high} → {hip}"
                        );
                        assert!(
                            free - glove > 0.20 && glove < 0.14,
                            "{track:?}, Fahrer {racer}, Hand {hand}: {free} → {glove}"
                        );
                    }
                }
            }
        });
    }

    #[test]
    fn streif_shocks_move_the_legs_but_leave_the_upper_body_steady() {
        crate::course::Track::Streif.during(|| {
            crate::sport::Sport::Schi.during(|| {
                let rider = Rider {
                    time: 91.,
                    s: 2573.,
                    speed: 30.,
                    tuck: 0.72,
                    ..Rider::default()
                };
                let figure = |r: &Rider| {
                    build(
                        Model::default(),
                        r.kit,
                        0,
                        Look::default(),
                        r,
                        r.time,
                        true,
                        Part::Racing,
                        None,
                        (0., 0.),
                    )
                };
                // Gleiche Haltung direkt vor einer Welle und am Scheitel.
                let mut trough = (1., rider);
                let mut crest = (-1., rider);
                let mut split = 0f32;
                for k in 0..800 {
                    let r = Rider {
                        s: 2556. + 0.25 * k as f32,
                        ..rider
                    };
                    let [l, right] = leg_motion(&r, r.ski_feedback(), 1.);
                    split = split.max((l.lift - right.lift).abs());
                    let height = l.lift + right.lift;
                    if height > crest.0 {
                        crest = (height, r);
                    }
                    if height < trough.0 {
                        trough = (height, r);
                    }
                }
                let flat = figure(&trough.1);
                let hit = figure(&Rider {
                    impact: 1.,
                    ..crest.1
                });
                let rig = model_for(0, true);
                let body = &rig.parts[0].points;
                let bib = &rig.parts[1].points;
                let base = flat.vertices.len() - body.len() - bib.len();
                assert_eq!(flat.vertices.len(), hit.vertices.len());
                let mut travel = [0f32; 3];
                // Am Knie wirken die Gewichte von Ober- und Unterschenkel
                // zusammen. Die Schuhe haben eigene starre Gelenke.
                for (i, p) in rig.points[body.clone()].iter().enumerate() {
                    let part = match (p.a, p.b) {
                        (6, 7) if p.blend > 0. => 1,
                        (12, 13) if p.blend > 0. => 2,
                        (6..=8 | 12..=14, _) => continue,
                        _ => 0,
                    };
                    let delta = sub(flat.vertices[base + i].pos, hit.vertices[base + i].pos);
                    travel[part] = travel[part].max(dot(delta, delta).sqrt());
                }
                assert!(
                    travel[0] < 0.0001 && travel[1] > 0.02 && travel[2] > 0.02,
                    "{travel:?}"
                );
                assert!(split > 0.015);
            })
        });
    }

    #[test]
    fn binding_follows_bump_without_slipping_sideways_on_edge() {
        let ski = Frame::new([0.16, 0.06, -0.07], [0.7, 0.714, 0.], X);
        for lift in [-0.003, 0., 0.06] {
            let flex = Flex {
                lift,
                pressure: 1.,
                ..Default::default()
            };
            let mount = flex.mount(ski);
            assert_eq!(mount.p, [ski.p[0], ski.p[1] + lift, ski.p[2]]);
            assert_eq!(flex.height(0.), 0.);
            for z in [-0.347, 0., 0.225] {
                assert_eq!(flex.height(TIP_FRACTION + z / 1.84), lift);
            }
        }
    }

    #[test]
    fn loaded_ski_bends_around_the_plate_and_changes_the_snow_normal() {
        let flex = Flex {
            bend: 0.06,
            flutter: -0.022,
            ..Default::default()
        };
        let plate = Frame::new([0.; 3], [0.6, 0.8, 0.], X);
        assert!(flex.camber(0.) > 0.035 && flex.camber(1.) > 0.02);
        for z in [-0.347, 0., 0.225] {
            assert_eq!(flex.camber(TIP_FRACTION + z / 1.65), 0.);
        }
        let mut m = Sculpt {
            m: Model::default(),
            hi: true,
        };
        race_blade(&mut m, plate, Kit::default(), 1., RED, METAL, flex);
        // Mittlere Deckpunkte im gleichmäßig unterteilten vorderen Bogen.
        let mid = |i: usize| &m.m.vertices[21 * i + 10];
        let axis = unit(sub(mid(27).pos, mid(25).pos));
        let n = mid(26).normal;
        assert!(dot(n, axis).abs() < 0.001 && dot(n, plate.y) > 0.9);
        assert!(dot(n, plate.z) > 0.04);
    }

    #[test]
    fn both_live_blades_match_the_gate_tips_under_load() {
        use crate::{course::Track, sport::Sport};
        Sport::Schi.during(|| {
            for course in [Track::Streif, Track::Schladming] {
                course.during(|| {
                    for side in [-1., 1.] {
                        let r = Rider {
                            s: 208.,
                            x: crate::race::racing_line(208.),
                            time: 14.2,
                            speed: if course.is_slalom() { 14. } else { 38. },
                            lean: 0.88 * side,
                            ..Default::default()
                        };
                        let m = build(
                            Model::default(),
                            r.kit,
                            0,
                            Look::default(),
                            &r,
                            r.time,
                            true,
                            Part::Racing,
                            None,
                            (0., 0.),
                        );
                        for tip in tips(&r) {
                            assert!(m.vertices.iter().any(|v| v.material == 3
                                && glam::Vec3::from_array(v.pos).distance(tip) < 0.00001));
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn detailed_blade_keeps_the_scoring_tip_and_fits_the_geometry_budget() {
        for sled in 0..3 {
            let kit = Kit { sled, rail: sled };
            let mut m = Sculpt {
                m: Model::default(),
                hi: true,
            };
            let flex = Flex {
                lift: 0.06,
                pressure: 1.,
                ..Default::default()
            };
            blade(&mut m, Frame::new([0.; 3], Y, X), kit, 1., flex);
            let tip = [0., TIP_HEIGHT, -ski_length(kit) * TIP_FRACTION];
            assert!(m.m.vertices.iter().any(|v| v.pos == tip));
            assert!(m.m.vertices.iter().all(|v| v.pos[2] >= tip[2]));
            assert!(m.m.vertices.len() <= 1900 && m.m.indices.len() <= 9200);
        }
    }

    #[test]
    fn slalom_tuck_lowers_every_racer_and_the_pole_clear_stays_finite() {
        crate::course::Track::Schladming.during(|| {
            crate::sport::Sport::Schi.during(|| {
                let gate = crate::race::gates()[0];
                for racer in 0..4 {
                    for detailed in [false, true] {
                        let pose = |tuck: f32, lean: f32, hit: f32| {
                            let r = Rider {
                                time: 4.,
                                speed: 13.,
                                s: gate.s - crate::slalom::HAND_LEAD,
                                x: gate.x + (gate.half - 0.60) * lean,
                                lean,
                                tuck,
                                ..Rider::default()
                            };
                            let model = build(
                                Model::default(),
                                r.kit,
                                0,
                                Look {
                                    racer,
                                    ..Look::default()
                                },
                                &r,
                                r.time,
                                detailed,
                                Part::Racing,
                                None,
                                (lean, hit),
                            );
                            assert!(model.vertices.iter().all(|v| v
                                .pos
                                .iter()
                                .chain(&v.normal)
                                .all(|x| x.is_finite())));
                            model.vertices.iter().map(|v| v.pos[1]).fold(0., f32::max)
                        };
                        let standing = pose(0., 0., 0.);
                        let halfway = pose(0.5, 0., 0.);
                        let tucked = pose(1., 0., 0.);
                        assert!(standing > halfway && halfway > tucked && standing - tucked > 0.25);
                        for side in [-1., 1.] {
                            assert!(pose(0., side, 1.) < standing - 0.25);
                            assert!(pose(1., side, 0.) < standing - 0.25);
                        }
                    }
                }
            });
        });
    }

    #[test]
    fn start_extends_the_legs_with_the_poles_outside_the_timing_posts() {
        let r = Rider::new(0.);
        let loaded = Launch::new(&r, Some(0.30), Part::Racing).hips();
        let released = Launch::new(&r, None, Part::Racing).hips();
        assert!(released.0 > loaded.0 + 0.08 && released.1 < loaded.1 - 0.24);
        assert_eq!(released, Launch::new(&r, Some(0.), Part::Racing).hips());
        for i in 0..=360 {
            let launch = Launch::new(&r, Some(i as f32 * crate::race::STEP), Part::Racing);
            for side in [-1., 1.] {
                let (hand, tip, contact) = launch.stroke(&r, side);
                assert_eq!(contact, 1.);
                assert!(-tip[2] > crate::start::SKI_EDGE + 0.16);
                // Beim Ausholen zeigen die Griffe kurz bergwärts. Bis zur
                // Pfostenoberkante bleibt der ganze Schaft außen.
                let end = ((0.96 - tip[1]) / (hand[1] - tip[1])).min(1.);
                let p = mix(tip, hand, end);
                assert!(p[0] * side > 0.59 || p[2].max(tip[2]) < -0.33);
                // Gerader Slalomstock auf Höhe des Stabs. Der gebogene
                // Abfahrtsstock verläuft hier noch weiter außen.
                let u = (0.40 - tip[1]) / (hand[1] - tip[1]);
                assert!(mix(tip, hand, u)[0] * side > 0.59);
            }
        }
    }

    #[test]
    fn double_pole_start_drives_past_the_beep_then_follows_through() {
        let pose = |time: f32| {
            let r = Rider {
                time: time.max(0.),
                ..Rider::new(0.)
            };
            Launch::new(&r, (time < 0.).then_some(-time), Part::Racing)
        };
        let loaded = pose(-0.15).hips();
        let signal = pose(0.).hips();
        let extended = pose(0.14).hips();
        // Das Becken kommt erst nach dem Ton voll über die Bindung.
        assert!(loaded.0 < signal.0 && loaded.1 > signal.1);
        assert!(extended.0 > signal.0 + 0.12 && extended.1 < signal.1 - 0.30);
        assert!(extended.0 > loaded.0 + 0.24);
        let pressure = pose(SKI_TOUCHDOWN * 0.5);
        assert!(pressure.press > 0.99 && pressure.lunge > 0.95);
        let finish = pose(0.58);
        for side in [-1., 1.] {
            let (hand, _, contact) = finish.stroke(&Rider::new(0.), side);
            assert_eq!(contact, 0.);
            assert!(hand[2] > finish.hips().1 + 0.15);
        }
    }

    #[test]
    fn first_push_raises_both_bindings_and_tails_over_the_shovels() {
        use crate::{course::Track, sport::Sport};
        Sport::Schi.during(|| {
            for course in [Track::Streif, Track::Schladming] {
                course.during(|| {
                    for sled in 0..3 {
                        let mut r = Rider::new(0.);
                        r.kit.sled = sled;
                        for t in [0., SKI_TOUCHDOWN * 0.5, SKI_TOUCHDOWN] {
                            r.time = t;
                            let launch = Launch::new(&r, None, Part::Racing);
                            let stance = Stance::new(&r);
                            let airborne = t > 0. && t < SKI_TOUCHDOWN;
                            assert_eq!(tracks(&r).1, [!airborne; 2]);
                            for (i, side) in [-1., 1.].into_iter().enumerate() {
                                let (ski, _) = ski_frame(
                                    &r,
                                    &stance,
                                    launch,
                                    0.,
                                    0.,
                                    side,
                                    r.ski_response(side),
                                );
                                let len = ski_length(r.kit);
                                let tip = ski.at(0., TIP_HEIGHT, -len * TIP_FRACTION);
                                assert_eq!(tips(&r)[i].to_array(), tip);
                                if airborne {
                                    assert!(ski.p[1] > 0.32);
                                    assert!(ski.at(0., 0.149, 0.)[1] > 0.46);
                                    assert!(ski.at(0., 0., len * (1. - TIP_FRACTION))[1] > 0.60);
                                    assert!(tip[1] < ski.p[1] - 0.22 && tip[1] > 0.);
                                    let (_, _, contact) = launch.stroke(&r, side);
                                    assert_eq!(contact, 1.);
                                } else {
                                    assert_eq!(ski.p[1], 0.018);
                                    assert_eq!(ski.y, Y);
                                }
                            }
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn first_push_carries_hips_and_bindings_forward_through_touchdown() {
        use crate::{course::Track, race::Input, sport::Sport};
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut r = Rider::new(0.);
                let start = crate::streif::frame(0.);
                let mut last_hip = f32::NEG_INFINITY;
                let mut last_ski = f32::NEG_INFINITY;
                // Im festen Bezugssystem des Starthauses messen, unabhängig von der Kamera.
                loop {
                    let launch = Launch::new(&r, None, Part::Racing);
                    let (height, back) = launch.hips();
                    let (pos, rot) = r.model_transform(r.racing_yaw());
                    let forward =
                        |p| (pos + rot * glam::Vec3::from_array(p) - start.p).dot(start.forward());
                    let hip = forward(launch.pelvis(r.kit, [0., height, back]));
                    let (ski, _) = ski_frame(
                        &r,
                        &Stance::new(&r),
                        launch,
                        0.,
                        (r.speed / 11.).min(1.),
                        1.,
                        r.ski_response(1.),
                    );
                    let binding = forward(ski.p);
                    assert!(hip >= last_hip - 0.0001, "hip at {}", r.time);
                    assert!(binding >= last_ski - 0.0001, "binding at {}", r.time);
                    if r.time >= SKI_TOUCHDOWN {
                        assert!(binding > 1.30 && hip > binding);
                        break;
                    }
                    last_hip = hip;
                    last_ski = binding;
                    r.step(Input {
                        tuck: true,
                        ..Input::default()
                    });
                }
            });
        });
    }

    #[test]
    fn planted_tips_and_skating_follow_the_race_clock() {
        use crate::{
            course::Track,
            race::{Input, STEP},
            sport::Sport,
        };
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut r = Rider::new(0.);
                let mut pressure_count = [0; 3];
                let mut raised = [false; 2];
                for i in -360..330 {
                    let launch = Launch::new(&r, (i < 0).then_some(-STEP * i as f32), Part::Racing);
                    let (_, down) = tracks(&r);
                    if (0.10..=0.35).contains(&launch.time) {
                        assert_eq!(down, [false; 2]);
                    } else if launch.time <= crate::start::SKI_RELEASE
                        || launch.time >= SKI_TOUCHDOWN
                    {
                        assert!(down[0] || down[1]);
                    }
                    for (j, side) in [-1., 1.].into_iter().enumerate() {
                        raised[j] |= !down[j] && down[1 - j];
                        let (hand, tip, contact) = launch.stroke(&r, side);
                        assert!(hand.into_iter().chain(tip).all(f32::is_finite));
                        if contact > 0.99999 {
                            let a = sub(tip, hand);
                            assert!((dot(a, a).sqrt() - SHAFT).abs() < 0.001);
                            if launch.time < 0.44 {
                                let (pos, rot) = r.model_transform(r.racing_yaw());
                                let world = pos + rot * glam::Vec3::from_array(tip);
                                let mat = crate::start::pole_plant(side);
                                assert!(world.distance(mat) < 0.001);
                            }
                            if i >= 0 {
                                let index = SKI_PUSHES
                                    .partition_point(|&(start, _, _)| start <= r.time + 0.001);
                                pressure_count[index - 1] += 1;
                            }
                        }
                    }
                    if i >= 0 {
                        r.step(Input {
                            tuck: true,
                            ..Input::default()
                        });
                    }
                }
                assert!(pressure_count.into_iter().all(|n| n >= 6));
                assert_eq!(raised, [true, true]);
                assert_eq!(Launch::new(&r, None, Part::Racing).weight, 0.);
            })
        });
    }

    #[test]
    fn skating_alternates_feet_and_keeps_the_loaded_ski_flat_along_its_length() {
        crate::course::Track::Schladming.during(|| {
            crate::sport::Sport::Schi.during(|| {
                let mut lifted = [false; 2];
                let mut plants = Vec::new();
                for i in 1..=120 {
                    let r = Rider {
                        time: 10. + i as f32 * crate::race::STEP,
                        speed: 5.,
                        shift: 1.,
                        s: 120.,
                        ..Rider::default()
                    };
                    let pose = Launch::new(&r, None, Part::Racing);
                    let stride = pose.stride;
                    let (_, down) = tracks(&r);
                    assert!(down[0] || down[1]);
                    if stride.planted_since(r.time - crate::race::STEP, r.time) {
                        plants.push(stride.side);
                    }
                    for (j, side) in [-1., 1.].into_iter().enumerate() {
                        lifted[j] |= !down[j];
                        if pose.leg(side).2 == 0. {
                            let (ski, _) = ski_frame(
                                &r,
                                &Stance::new(&r),
                                pose,
                                1.,
                                0.5,
                                side,
                                r.ski_response(side),
                            );
                            assert!(ski.z[1].abs() < 0.0001);
                        }
                        let (hand, tip, contact) =
                            skate_stroke(stride, [0.21 * side, 1.3, -0.23], side);
                        if contact == 1. {
                            let pole = sub(hand, tip);
                            assert!((dot(pole, pole).sqrt() - SHAFT).abs() < 0.001);
                        }
                    }
                }
                assert_eq!(plants, [-1., 1.]);
                assert_eq!(lifted, [true, true]);
            })
        })
    }

    #[test]
    fn arm_reach_keeps_pole_on_surface() {
        let tip = [0.49, 0.009, 0.3];
        let shoulder = [0.2, 1.3, -0.48];
        let hand = grip(shoulder, offset(tip, Y, SHAFT), tip, 1., 0.58);
        let a = sub(hand, tip);
        let b = sub(hand, shoulder);
        assert!((dot(a, a).sqrt() - SHAFT).abs() < 0.001);
        assert!((dot(b, b).sqrt() - 0.58).abs() < 0.001);
    }

    #[test]
    fn all_ski_rigs_and_detached_parts_have_valid_geometry() {
        let mut m = Model::default();
        for racer in 0..4 {
            let look = Look {
                racer,
                ..Look::default()
            };
            for (i, part) in [
                Part::Racing,
                Part::Racing,
                Part::Racing,
                Part::Racing,
                Part::Falling,
                Part::Loose(-1.),
                Part::Pole(1.),
                Part::Awards,
            ]
            .into_iter()
            .enumerate()
            {
                let r = Rider {
                    speed: 40.,
                    lean: if i % 2 == 0 { 1. } else { -1. },
                    tuck: f32::from(i == 0),
                    brake: f32::from(i == 1),
                    air: f32::from(i == 2),
                    fall: if part == Part::Falling { -1 } else { 0 },
                    ..Rider::default()
                };
                m = build(
                    m,
                    Kit {
                        sled: i % 3,
                        rail: i % 3,
                    },
                    0,
                    look,
                    &r,
                    0.36,
                    racer % 2 == 0,
                    part,
                    None,
                    (0., 0.),
                );
                assert!(
                    !m.indices.is_empty()
                        && m.indices.iter().all(|&j| (j as usize) < m.vertices.len())
                );
                assert!(m.vertices.iter().all(|v| v
                    .pos
                    .iter()
                    .chain(v.normal.iter())
                    .all(|x| x.is_finite())));
            }
        }
    }
}
