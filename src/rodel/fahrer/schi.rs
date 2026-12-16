//! Rennschi, Bindung und gebogene Abfahrtsstöcke am vorhandenen Blender-Rig.
//! X nach rechts, Y über dem Schnee, die Spitzen zeigen nach -Z.
use super::*;
use crate::race::{blend, Rider, SkiStance as Stance, SKI_PUSHES};
use crate::slalom::{Stride, LAUNCH_END};

#[path = "schi/nordic.rs"]
mod langlauf;
pub use langlauf::nordic;
#[path = "schi/sprung.rs"]
mod sprung;
pub use sprung::{jumper, JumpPose};

#[derive(Clone, Copy, PartialEq)]
pub enum Part {
    Racing,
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

// Taillierung, Vorspannung, Schaufel und aufgebogenes Ende.
fn blade(m: &mut Sculpt, ski: Frame, kit: Kit, side: f32) {
    let first = m.m.vertices.len();
    let length = ski_length(kit);
    let color = [RED, [0.012, 0.59, 0.94], GOLD][kit.sled];
    let steel = [METAL, [0.65, 0.9, 1.], [0.91, 0.71, 0.47]][kit.rail];
    let at = |t: f32, x: f32, y: f32| {
        let tip = ((0.115 - t) / 0.115).max(0.);
        let tail = ((t - 0.965) / 0.035).max(0.);
        let width = (0.037 + 0.026 * (2. * t - 1.08).powi(2) + [0.004, 0.001, 0.][kit.sled])
            * (1. - 0.87 * tip.powi(9) - 0.25 * tail.powi(5));
        ski.at(
            width * x,
            TIP_HEIGHT * tip.powi(2) + 0.029 * tail.powi(2) + y,
            length * (t - TIP_FRACTION),
        )
    };
    let n = m.n(60, 22);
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
        let norm = unit(cross(sub(at(u, 0., 0.), at(t, 0., 0.)), ski.x));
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
                mul(ski.x, b),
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
    for v in &mut m.m.vertices[first..] {
        v.material = 3;
    }
}

// Das Rennen läuft auch im LAN auf der gemeinsamen Uhr. Negative Zeiten
// bezeichnen den Countdown. Ab der ersten Kurve steuert wieder der Spieler.
#[derive(Clone, Copy, Default)]
struct Launch {
    time: f32,
    weight: f32,
    preload: f32,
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
        let preload = blend(-1.15, -0.18, t) * (1. - blend(0., 0.43, t));
        let mut drive = 0.;
        for (start, duration, _) in SKI_PUSHES {
            drive += blend(start - 0.16, start + duration * 0.68, t)
                * (1. - blend(start + duration * 0.68, start + duration + 0.19, t));
        }
        let skate = blend(0.55, 0.84, t) * (1. - blend(2.07, 2.42, t)) * (1. - r.lean.abs());
        Self {
            time: t,
            weight,
            preload,
            drive,
            skate,
            pose,
            stride: Stride::default(),
        }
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
        let plant = if idx == 0 { 1. } else { blend(-0.19, 0., dt) };
        let travel = if idx == 0 {
            r.s
        } else {
            dt.max(0.) * (r.speed - 2.6 * dt.max(0.)).max(0.)
        };
        let plant = plant
            * (1. - blend(duration * 0.86, duration + 0.135, dt))
            * (1. - blend(0.92, 1.36, travel));
        let tip = [
            side * if idx == 0 { 0.486 } else { 0.529 },
            0.009,
            travel.min(1.36) - if idx == 0 { 0.04 } else { 0.18 },
        ];
        let angle = if idx == 0 {
            0.32 + 0.265 * self.preload + 0.63 * pressure + 0.10 * side * self.pose.hands
        } else {
            0.394 + 0.59 * pressure
        };
        let spread = 0.382 + 0.069 * self.pose.reach;
        let length = (SHAFT * SHAFT - (tip[0] - side * spread).powi(2)).sqrt();
        let planted = [
            side * spread,
            tip[1] + length * angle.cos(),
            tip[2] - length * angle.sin(),
        ];
        let back = blend(0.31, 0.56, t) * (1. - blend(1.72, 2.17, t));
        let recover = [
            side * (0.329 + 0.134 * self.pose.reach),
            0.79 + 0.18 * self.pose.reach - 0.256 * side * self.pose.hands,
            -0.46 + 0.655 * back + 0.09 * side * self.pose.hands,
        ];
        (mix(recover, planted, plant), tip, plant * self.weight)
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
) -> (Frame, f32) {
    let (extra, toe, lift, step) = launch.leg(side);
    let mut edge = stance.lean * (0.84 - 0.18 * stance.tuck);
    if side == launch.stride.side {
        edge -= side * extra * 2.1;
    }
    let rake = (0.087 + 0.06 * active) * side * stance.lean
        + 0.008 * side * (r.time * 2.7).sin() * flow
        + step;
    let sole = [
        side * (stance.half_width + extra),
        0.018 + 0.055 * edge.sin().abs() + lift,
        -rake,
    ];
    // Beim Aufkanten um die Längsachse des ausgestellten Schis drehen,
    // sonst taucht das hintere Ende des Schis in den Schnee ein.
    let along = if launch.stride.weight > 0. {
        side * toe * edge.sin()
    } else {
        0.
    };
    let ski = Frame::new(
        sole,
        [edge.sin(), edge.cos(), along - 0.5 * lift],
        [1., 0., side * toe],
    );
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
        let (ski, _) = ski_frame(r, &stance, launch, active, flow, side);
        glam::Vec3::from_array(ski.at(0., TIP_HEIGHT, -reach))
    })
}

// Abstand beider Spuren und Bodenkontakt beim Schlittschuhschritt.
pub fn tracks(r: &Rider) -> (f32, [bool; 2]) {
    let start = Launch::new(r, None, Part::Racing);
    let half = Stance::new(r).half_width + start.leg(1.).0;
    (half, [-1., 1.].map(|side| r.air + start.leg(side).2 < 0.03))
}

const SHAFT: f32 = 1.20;

// Ist der geplante Griff zu weit weg, bleibt die Hand beim Abdruck auf
// dem Schnittkreis von Armreichweite und Stocklänge um die feste Spitze.
fn grip(shoulder: V, goal: V, tip: V, contact: f32, limit: f32) -> V {
    grip_for_length(shoulder, goal, tip, contact, limit, SHAFT)
}

fn grip_for_length(shoulder: V, goal: V, tip: V, contact: f32, limit: f32, shaft: f32) -> V {
    let reach = sub(goal, shoulder);
    let len = dot(reach, reach).sqrt();
    let clamped = offset(shoulder, unit(reach), len.clamp(0.134, limit));
    if contact <= 0. || len <= limit {
        return clamped;
    }
    let axis = sub(tip, shoulder);
    let d = dot(axis, axis).sqrt().max(0.01);
    let along = ((limit * limit + d * d - shaft * shaft) / (2. * d)).clamp(-limit, limit);
    let axis = unit(axis);
    let radius = (limit * limit - along * along).max(0.).sqrt();
    let radial = unit(offset(reach, axis, -dot(reach, axis)));
    let fixed = offset(offset(shoulder, axis, along), radial, radius);
    mix(clamped, fixed, contact)
}

fn pole(m: &mut Sculpt, hand: V, side: f32, dir: V, tuck: f32) {
    // Nur die Abfahrtsstöcke haben eine Doppelkröpfung um Unterarm und Hüfte.
    let slalom = crate::course::slalom();
    let at = |d: f32, x: f32, y: f32| add(offset(hand, dir, d), [x * side, y, 0.]);
    let bend = if slalom { 0. } else { 0.066 + 0.127 * tuck };
    let curve = if slalom { 0. } else { 1. };
    let path = [
        hand,
        at(0.13, bend * 0.16, 0.),
        at(0.28, bend * 0.79, 0.014 * curve),
        at(0.42, bend, 0.045 * curve),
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
    let shaft = if slalom { [0.69, 0.99, 0.03] } else { RED };
    m.pipe(&path, 0.0105, shaft, 0.72, n);
    m.pipe(&path[3..5], 0.0114, SNOW, 0.65, n);
    m.pipe(
        &[at(-0.078, 0., 0.), at(0.114, 0., 0.)],
        0.021,
        GRAPHITE,
        0.15,
        n,
    );
    m.pipe(
        &[at(-0.095, 0., 0.), at(-0.071, 0., 0.)],
        0.026,
        GOLD,
        0.24,
        n,
    );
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
        );
        return m.m;
    }
    if let Part::Loose(side) = part {
        blade(&mut m, Frame::new([0.; 3], Y, X), kit, side);
        return m.m;
    }
    let rig = model_for(look.racer, detail);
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
    let turn = if slalom {
        crate::slalom::turn(r)
    } else {
        Default::default()
    };
    let carve = turn.lean.abs();
    let load = lean.abs();
    let (struck, strength) = reaction;
    let sink = 0.078 * r.impact + 0.078 * jump;
    let initial = launch.weight;
    let glide = 1. - initial;
    let close = tuck * glide * (1. - 0.52 * jump);
    // In der Slalomhocke bleiben Kopf und Hände frei. Am Scheitelpunkt
    // braucht das Innenbein Platz, um sich unter dem Körper zu beugen.
    let attack = active * r.tuck * (1. - brake) * (1. - jump) * (1. - weight);
    let fold = attack * (1. - 0.72 * carve);
    let low = active * carve * carve;
    let balance = launch.pose.shift * 0.37 * initial;
    let kick = launch.skate * (8.15 * launch.time - 1.42).sin() * initial;
    let mut height = 0.998 - 0.121 * flow - 0.227 * close - 0.128 * load - 0.075 * brake - sink;
    let ready = 0.997 - 0.057 * launch.preload - 0.118 * launch.drive - 0.065 * launch.skate;
    height += (ready - height) * initial;
    height -= 0.17 * fold + 0.309 * low;
    height += (0.905 - height) * weight - 0.089 * drive;
    let sit = 0.07 + 0.101 * flow + 0.143 * close + 0.044 * brake + 0.075 * fold;
    let across_slope = 0.452 * lean + active * (0.826 * turn.lean - 0.452 * lean);
    let hip = [
        across_slope + balance - 0.082 * kick - 0.042 * struck * strength + 0.175 * support,
        height.max(0.295) + 0.006 * wave,
        sit * glide - 0.032 * weight - 0.071 * drive
            + (0.108 - 0.15 * launch.preload - 0.143 * launch.drive + 0.106 * launch.skate)
                * initial,
    ];
    let pitch = 0.22 + 0.314 * flow + 0.715 * close - 0.16 * brake + 0.074 * jump;
    let start_pitch = 0.104
        + 0.43 * launch.pose.fold
        + 0.54 * launch.preload
        + 0.51 * launch.drive
        + 0.36 * blend(0.06, 0.6, launch.time)
        + 0.085 * launch.skate;
    let pitch = pitch + (start_pitch - pitch) * initial + 0.012 * wave;
    let pitch = pitch + (0.36 - pitch) * active + 0.55 * fold - 0.075 * low;
    let pitch = pitch + weight * (0.43 - pitch) + (0.14 + 0.27 * stride.poles) * drive;
    let roll = (0.38 - 0.23 * active - 0.19 * low) * lean
        - (0.245 - 0.14 * active) * struck * strength
        + balance
        - 0.131 * kick
        + 0.112 * support;
    let across = [
        1.,
        -(0.12 + 0.10 * low) * lean + 0.105 * strength * struck,
        (0.24 - 0.12 * active) * lean + 0.195 * struck * strength + 0.085 * kick
            - 0.115 * support * (1. - stride.poles),
    ];
    let torso = Frame::new(hip, [roll, pitch.cos(), -pitch.sin()], across);
    let mut joints = rig.bind;
    joints[0] = Joint::rigid(Frame::new(
        hip,
        [0.15 * lean, 1., -0.22 * close - 0.15 * fold],
        across,
    ));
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
            -0.062 + 0.167 * close + 0.115 * fold - 0.23 * launch.preload - 0.09 * launch.drive,
        ],
        [1., 0., 0.38 * lean + 0.08 * kick],
    ));
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let j = 3 + i * 6;
        let inside = side * lean;
        let (ski, extra) = ski_frame(r, &stance, launch, active, flow, side);
        let ankle = ski.at(0., 0.149, 0.);
        if !matches!(part, Part::Falling | Part::Awards) {
            blade(&mut m, ski, kit, side);
        }
        if part == Part::Equipment {
            continue;
        }
        let seat = joints[0].delta(rig.bind[0]).point(rig.bind[j + 3].frame.p);
        let bend = knee(
            seat,
            ankle,
            [
                0.56 * lean + 0.07 * side + 0.16 * side * extra + 0.35 * low * lean,
                0.59 * low,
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
            shoulder[0] + side * (spread - 0.19),
            shoulder[1] - 0.408 - 0.196 * inside + 0.17 * jump + 0.145 * brake,
            shoulder[2] - 0.256 - 0.09 * flow + 0.15 * inside + 0.212 * jump,
        ];
        // Im Schuss liegen die Fäuste nebeneinander vor dem Kinn.
        let compact = torso.at(0.082 * side, 0.796, -0.211);
        let (push, mut tip, mut contact) = launch.stroke(r, side);
        let mut goal = mix(mix(free, compact, close), push, initial);
        let inner = (side * turn.lean).max(0.);
        let outer = (-side * turn.lean).max(0.);
        let block = if outer > 0. { turn.block } else { 0. };
        if active > 0. {
            let mut slalom_hand = [
                shoulder[0] + side * (0.16 - 0.096 * fold + 0.135 * inner),
                shoulder[1] - 0.25 + 0.11 * fold - 0.333 * inner + 0.17 * outer,
                shoulder[2] - 0.43 - 0.08 * fold + 0.31 * inner - 0.07 * outer,
            ];
            if block > 0. {
                // Den Handschutz schon in der Anfahrt auf die Stange ausrichten.
                let z = shoulder[2] - 0.48;
                let (sin, cos) = r.racing_yaw().sin_cos();
                let x = (turn.pole - z * sin) / cos.max(0.6);
                let punch = [
                    x.clamp(shoulder[0] - 0.32, shoulder[0] + 0.32),
                    shoulder[1] + 0.015,
                    z,
                ];
                slalom_hand = mix(slalom_hand, punch, block);
            }
            goal = mix(goal, slalom_hand, active);
        }
        let skate = weight * (1. - turn.block);
        if skate > 0. {
            let (target, pole_tip, planted) = skate_stroke(stride, shoulder, side);
            goal = mix(goal, target, skate);
            tip = pole_tip;
            contact = planted * (1. - turn.block);
        }
        goal[0] -= 0.12 * side * hit * (1. - active);
        goal[1] += hit * (0.185 - 0.145 * active);
        goal[2] += hit * (0.32 - 0.23 * active);
        let upper = rig.bind[j].length;
        let lower = rig.bind[j + 1].length;
        let hand = grip(shoulder, goal, tip, contact, upper + lower - 0.003);
        let elbow = knee(
            shoulder,
            hand,
            [
                side * (0.5 - 0.31 * close - 0.17 * fold + 0.35 * block),
                -0.25 - 0.86 * close - 0.58 * fold - 0.23 * block,
                0.78 + 0.37 * contact,
            ],
            upper,
            lower,
        );
        joints[j] = Joint::limb(shoulder, elbow);
        joints[j + 1] = Joint::limb(elbow, hand);

        let trail = 0.32 * side * (1. - close) + 0.148 * side * close - 0.18 * lean;
        let down = (hand[1] / SHAFT).clamp(0., 0.96);
        let pitch = -down * (1. - flow * 0.59) * (1. - close)
            + 0.018 * close
            + initial * (0.27 + 0.5 * launch.drive + 0.19 * launch.pose.hands * side)
            + 0.23 * hit
            + 0.08 * jump;
        let rear = unit([trail, pitch, (1. - pitch * pitch).max(0.035).sqrt()]);
        let mut dir = unit(mix(rear, unit(sub(tip, hand)), contact));
        if active > 0. {
            // Die Außenhand führt den Stock zur Schneeoberfläche am Schwungwechsel.
            let plant = (1. - load).powi(2) * (-side * lean).max(0.) * 6.7 * (1. - attack);
            let aimed = unit([
                side * (0.27 + carve * 0.24 - 0.10 * fold + 0.5 * block),
                -0.64 - 0.62 * plant + 0.40 * inner + 0.42 * fold + 0.15 * block,
                0.78 - 0.61 * plant + 0.30 * fold - 0.29 * block,
            ]);
            dir = unit(mix(dir, aimed, active));
        }
        if skate > 0. {
            let trail = unit([0.14 * side, -0.37 + 0.22 * stride.poles * drive, 1.]);
            dir = unit(mix(dir, trail, skate));
            dir = unit(mix(dir, unit(sub(tip, hand)), contact));
        }
        let floor = ((0.007 - hand[1]) / SHAFT).max(-1.);
        if dir[1] < floor {
            let horizontal = unit([dir[0], 0., dir[2]]);
            dir = add(
                mul(horizontal, (1. - floor * floor).max(0.).sqrt()),
                mul(Y, floor),
            );
        }
        joints[j + 2] = Joint::rigid(Frame::new(hand, mul(dir, -1.), X));
        if matches!(part, Part::Racing | Part::Display) {
            pole(&mut m, hand, side, dir, close);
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
    rig.pose(joints, &mut m.m, id, look, [r.speed, lean, time]);
    m.m
}

#[cfg(test)]
mod tests {
    use super::*;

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
                    assert!(down[0] || down[1]);
                    for (j, side) in [-1., 1.].into_iter().enumerate() {
                        raised[j] |= !down[j];
                        let (hand, tip, contact) = launch.stroke(&r, side);
                        assert!(hand.into_iter().chain(tip).all(f32::is_finite));
                        if contact > 0.99999 {
                            let a = sub(tip, hand);
                            assert!((dot(a, a).sqrt() - SHAFT).abs() < 0.001);
                            if launch.time < 0.44 {
                                assert!((tip[2] - r.s + 0.04).abs() < 0.001);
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
                            let (ski, _) = ski_frame(&r, &Stance::new(&r), pose, 1., 0.5, side);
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
