//! Skating in Hochfilzen. Ein Zyklus enthält einen linken und einen rechten Abdruck.
use super::*;

const LENGTH: f32 = 1.51;
const LIME: V = [0.79, 0.975, 0.046];

// Ein starres Sportrequisit mit farbigem Dekor. Beide Ansichten verwenden
// dasselbe Mesh, dessen Bezugssystem vom Rücken zur Stadionpose wandert.
fn equipment(m: &mut Sculpt, torso: Frame, pose: f32, pulse: f32, color: V) -> Frame {
    let accent = mix(color, [1., 0.27, 0.05], 0.35);
    let n = m.n(12, 6);
    let carry = torso.at(0.026, 0.32, 0.215);
    let front = offset(torso.at(0.123, 0.45, 0.), Z, -0.307 + 0.033 * pulse);
    let mut at = mix(carry, front, pose);
    let sweep = (std::f32::consts::PI * pose).sin();
    at[0] += 0.414 * sweep;
    at[1] += 0.126 * sweep + pose * (0.059 + 0.014 * pulse);
    let f = Frame::new(
        at,
        mix(
            offset(torso.y, torso.x, 0.21),
            [0., 0.021 + 0.052 * pulse, -1.],
            pose,
        ),
        mix(torso.x, X, pose),
    );
    for sign in [-1., 1.] {
        let strap = [
            torso.at(0.052 * sign, 0.12, 0.16),
            torso.at(0.141 * sign, 0.36, 0.145),
            torso.at(0.15 * sign, 0.504, 0.075),
            torso.at(0.146 * sign, 0.509, -0.062),
            torso.at(0.135 * sign, 0.42, -0.152),
            torso.at(0.11 * sign, 0.26, -0.158),
        ];
        for pair in strap.windows(2) {
            m.beam(pair[0], pair[1], torso.x, 0.021, 0.008, INK, 0.13);
        }
        if m.hi {
            m.pipe(&strap, 0.009, accent, 0.31, 6);
        }
    }
    let paint = |a: f32, z: f32| f.at(0., a, z);
    m.loft(
        f,
        n,
        &[
            (-0.367, 0.045, 0.076, -0.037),
            (-0.334, 0.046, 0.075, -0.032),
            (-0.212, 0.044, 0.057, -0.006),
            (-0.134, 0.037, 0.032, -0.015),
            (-0.053, 0.037, 0.037, -0.015),
            (0.063, 0.043, 0.055, -0.031),
            (0.287, 0.038, 0.042, -0.033),
            (0.352, 0.029, 0.031, -0.022),
        ],
        [0.51, 0.171, 0.054],
        0.47,
    );
    m.beam(
        paint(-0.37, -0.032),
        paint(-0.339, -0.032),
        f.x,
        0.049,
        0.078,
        INK,
        0.22,
    );
    m.beam(
        paint(-0.17, 0.033),
        paint(0.29, 0.033),
        f.x,
        0.033,
        0.032,
        GRAPHITE,
        0.56,
    );
    m.beam(
        paint(-0.096, -0.012),
        paint(-0.126, -0.144),
        f.x,
        0.032,
        0.026,
        INK,
        0.32,
    );
    m.pipe(
        &[paint(0.245, 0.04), paint(0.79, 0.04)],
        0.022,
        INK,
        0.69,
        n,
    );
    m.pipe(
        &[paint(0.266, -0.011), paint(0.62, -0.011)],
        0.029,
        GRAPHITE,
        0.57,
        n,
    );
    m.beam(
        paint(0.708, 0.049),
        paint(0.775, 0.049),
        f.x,
        0.032,
        0.043,
        INK,
        0.41,
    );
    for sign in [-1., 1.] {
        let stripe = |a, z| f.at(0.043 * sign, a, z);
        m.beam(
            stripe(0.025, -0.05),
            stripe(0.245, -0.023),
            f.x,
            0.004,
            0.019,
            accent,
            0.38,
        );
        m.beam(
            stripe(-0.311, -0.005),
            stripe(-0.232, 0.006),
            f.x,
            0.005,
            0.025,
            SNOW,
            0.36,
        );
    }
    for (a, b, z, w, c) in [
        (0.577, 0.609, -0.011, 0.03, accent),
        (0.69, 0.715, 0.04, 0.025, SNOW),
        (-0.325, -0.305, -0.02, 0.067, accent),
    ] {
        m.pipe(&[paint(a, z), paint(b, z)], w, c, 0.35, n);
    }
    f
}

// Schmaler, fast gerader Belag. Die kurzen Querschnitte an der Schaufel
// lassen die Spitze auch am entfernten Modell sichtbar ansteigen.
fn skating_ski(m: &mut Sculpt, ski: Frame, side: f32, color: V) {
    let first = m.m.vertices.len();
    let sections = [
        (-1.055, 0.094, 0.005, GRAPHITE),
        (-1.039, 0.060, 0.017, LIME),
        (-1.005, 0.026, 0.022, LIME),
        (-0.959, 0.006, 0.023, GRAPHITE),
        (-0.893, 0.000, 0.023, color),
        (-0.803, 0.000, 0.023, SNOW),
        (-0.778, 0.000, 0.023, GRAPHITE),
        (-0.440, 0.000, 0.022, color),
        (0.193, 0.000, 0.022, GRAPHITE),
        (0.512, 0.000, 0.022, color),
        (0.627, 0.000, 0.022, SNOW),
        (0.649, 0.000, 0.022, GRAPHITE),
        (0.759, 0.000, 0.022, LIME),
        (0.793, 0.007, 0.020, LIME),
    ];
    for (index, pair) in sections.windows(2).enumerate() {
        let [(a, h, w, top), (b, k, v, _)] = [pair[0], pair[1]];
        let normal = unit(offset(ski.y, ski.z, (h - k) / (b - a)));
        let mut face = |x: f32, y: f32, u: f32, t: f32, n: V, c: V| {
            let start = m.start();
            for p in [
                ski.at(w * x, h + y, a),
                ski.at(v * x, k + y, b),
                ski.at(v * u, k + t, b),
                ski.at(w * u, h + t, a),
            ] {
                m.v(p, n, c, 0.61);
            }
            m.quad(start, start + 1, start + 2, start + 3);
        };
        face(-1., 0.013, 1., 0.013, normal, top);
        face(1., 0., -1., 0., mul(normal, -1.), GRAPHITE);
        face(1., 0.013, 1., 0., ski.x, LIME);
        face(-1., 0., -1., 0.013, mul(ski.x, -1.), LIME);
        if m.hi && matches!(index, 6 | 8) {
            let stripe = m.start();
            for (x, z) in [(-0.88, a), (0.31, b), (0.80, b), (-0.35, a)] {
                m.v(ski.at(0.022 * side * x, 0.014, z), normal, color, 0.63);
            }
            m.quad(stripe, stripe + 1, stripe + 2, stripe + 3);
        }
    }
    m.beam(
        ski.at(0., 0.021, -0.257),
        ski.at(0., 0.021, 0.089),
        ski.x,
        0.025,
        0.008,
        GRAPHITE,
        0.44,
    );
    m.beam(
        ski.at(0., 0.039, -0.258),
        ski.at(0., 0.039, -0.195),
        ski.x,
        0.033,
        0.015,
        LIME,
        0.47,
    );
    if m.hi {
        for s in [-1., 1.] {
            m.beam(
                ski.at(0.014 * s, 0.030, -0.174),
                ski.at(0.014 * s, 0.030, 0.078),
                ski.x,
                0.003,
                0.003,
                METAL,
                0.67,
            );
        }
    }
    for vertex in &mut m.m.vertices[first..] {
        vertex.material = 3;
    }
}

fn carbon_pole(m: &mut Sculpt, grip: Frame, side: f32, color: V) {
    let n = m.n(10, 5);
    let at = |s: f32| grip.at(0., -s, 0.);
    m.pipe(&[at(0.08), at(LENGTH)], 0.009, LIME, 0.59, n);
    m.pipe(&[at(-0.076), at(0.107)], 0.020, GRAPHITE, 0.23, n);
    m.pipe(&[at(-0.083), at(-0.064)], 0.023, color, 0.45, n);
    if m.hi {
        m.pipe(&[at(0.108), at(0.45)], 0.010, GRAPHITE, 0.57, n);
        m.pipe(&[at(0.345), at(0.399)], 0.011, color, 0.57, n);
        m.pipe(&[at(LENGTH - 0.115), at(LENGTH)], 0.0095, METAL, 0.7, n);
        m.pipe(
            &[
                at(-0.062),
                grip.at(0.039 * side, 0.024, 0.051),
                grip.at(0.046 * side, -0.028, 0.054),
                at(0.063),
            ],
            0.009,
            GRAPHITE,
            0.21,
            6,
        );
    }
    m.loft(
        Frame::new(at(LENGTH - 0.059), grip.y, grip.x),
        n,
        &[
            (0., 0.035, 0.044, 0.016),
            (0.008, 0.035, 0.044, 0.016),
            (0.029, 0.011, 0.011, 0.),
        ],
        GRAPHITE,
        0.29,
    );
}

struct Step {
    ski: Frame,
    boot: Frame,
    forward: V,
}

impl Step {
    fn new(u: f32, side: f32, stride: f32, hill: f32, power: f32, lean: f32) -> Self {
        // Erst gleiten, dann auf die Innenkante rollen. Bis der andere
        // Schi trägt, bleibt die gesamte Lauffläche längs auf dem Schnee.
        let push = stride * blend(0.06, 0.51, u) * (1. - blend(0.55, 0.98, u));
        let swing = stride * blend(0.51, 0.69, u) * (1. - blend(0.69, 0.98, u));
        let kick = stride * blend(0.31, 0.55, u) * (1. - blend(0.55, 0.84, u));
        let spread = 0.129 + (0.043 + 0.051 * hill) * stride + (0.218 + 0.064 * power) * push;
        let yaw = side * ((0.15 + 0.083 * hill) * stride + 0.164 * push - 0.091 * swing);
        let edge = 0.26 * lean - side * (0.074 * stride + 0.41 * push - 0.21 * swing);
        let (sin, cos) = yaw.sin_cos();
        let across = [cos, 0., sin];
        let back = [-sin, 0., cos];
        let up = unit(offset(Y, back, 0.079 * swing));
        let ski = Frame::new(
            [
                side * spread,
                0.023 * edge.sin().abs() + (0.110 + 0.037 * power) * swing,
                -0.141 * stride + (0.331 + 0.081 * power) * push - 0.078 * side * lean,
            ],
            add(mul(up, edge.cos()), mul(across, edge.sin())),
            across,
        );
        // Die Ferse löst sich vor dem Schi. Der Drehpunkt bleibt am Zehenbügel.
        let angle = (0.32 + 0.16 * power) * kick;
        let mut boot = Frame::new(
            ski.at(0., 0.030, -0.193),
            add(mul(ski.y, angle.cos()), mul(ski.z, -angle.sin())),
            ski.x,
        );
        boot.p = boot.at(0., 0.113, 0.193);
        Self {
            ski,
            boot,
            forward: mul(back, -1.),
        }
    }
}

// Der Abdruck endet nach einer festen Strecke. Bei höherem Tempo
// bleibt mehr Zeit für den Rückschwung, die Spitze rutscht nicht mit.
fn stroke(u: f32, hz: f32, speed: f32) -> V {
    let end = (1.42 * hz / speed.max(1.)).min(0.35);
    let release = blend(end, end + 0.104, u);
    let recovery = blend(end + 0.145, 0.967, u);
    let ground = (speed * u / (1.42 * hz)).min(1.);
    let travel = (ground + (1. - ground) * release) * (1. - recovery);
    let fold = blend(0., end + 0.044, u) * (1. - blend(end + 0.06, 0.92, u));
    let contact = 1. - release + blend(0.84, 1., u);
    [travel, fold, contact]
}

fn pole_frame(shoulder: V, goal: V, tip: V, carry: V, contact: f32, reach: f32) -> Frame {
    let hand = grip_for_length(shoulder, goal, tip, contact, reach, LENGTH);
    let mut along = unit(mix(unit(carry), unit(sub(tip, hand)), contact));
    let floor = ((0.004 - hand[1]) / LENGTH).max(-1.);
    if along[1] < floor {
        let horizontal = unit([along[0], 0., along[2]]);
        along = offset(mul(horizontal, (1. - floor * floor).sqrt()), Y, floor);
    }
    Frame::new(hand, mul(along, -1.), X)
}

#[allow(clippy::too_many_arguments)]
pub fn nordic(
    mut scratch: Model,
    id: u8,
    look: Look,
    detailed: bool,
    time: f32,
    phase: f32,
    speed: f32,
    grade: f32,
    lean: f32,
    pole: f32,
    tuck: f32,
    effort: f32,
    mode: u8,
    glide: f32,
    pose: f32,
    prone: bool,
    pulse: f32,
) -> Model {
    scratch.vertices.clear();
    scratch.indices.clear();
    let mut m = Sculpt {
        m: scratch,
        hi: detailed,
    };
    let rig = model_for(look.racer, detailed);
    let mut joints = rig.bind;
    let color = rgb(look.paint(id)).to_array();
    let timing = mode == 2;
    let victory = mode == 3;
    let race = if mode == 0 {
        blend(0., 1.6, speed) * (1. - glide)
    } else {
        0.
    };
    let low = if prone { pose } else { 0. };
    let tuck = tuck * race;
    let lean = lean * race;
    let stride = race - tuck;
    let hill = blend(0., 0.115, grade);
    let u = phase.rem_euclid(1.);
    let rhythm = std::f32::consts::TAU * u;
    let balance = -(rhythm - 0.25).cos() * stride;
    let breath = (time * if timing { 2.85 } else { 2.16 } + 1.83 * id as f32).sin();
    let cheer = (time * 5.41 + id as f32).sin();
    let power = effort.clamp(0., 1.);
    let hz = 0.72 + 0.24 * power + (grade * 1.65).clamp(-0.10, 0.19);
    let extra = blend(0., 0.18, pole) * (1. - blend(0.68, 1., pole));
    let manual = stroke((pole - 0.18).rem_euclid(1.), 1.25, speed);
    let [_, fold, _] = mix(stroke(u, hz, speed), manual, extra);
    let compression = fold * stride;
    let sit = 0.063 + 0.154 * tuck - 0.048 * stride - 0.051 * compression;
    let sway = (0.139 + 0.034 * power) * balance + 0.231 * lean;
    let idle = if victory {
        1.016
    } else if timing {
        0.995
    } else {
        0.953
    };
    let mut hip = [
        sway + 0.009 * breath * (1. - race),
        idle - 0.036 * stride - 0.281 * tuck + 0.008 * breath
            - 0.032 * (2. * rhythm - 0.37).sin() * stride
            - (0.058 + 0.026 * extra) * compression
            - 0.048 * lean.abs(),
        sit,
    ];
    let across = [1., -0.095 * lean, 0.165 * lean + 0.123 * balance];
    hip = mix(hip, [0., 0.188, 0.225], low);
    let mut pelvis = Frame::new(
        hip,
        [0.12 * lean, 1. - 0.75 * low, -0.12 * tuck - low],
        across,
    );
    let steps = [-1., 1.].map(|s| {
        let local = (u + if s < 0. { 0. } else { 0.5 }).fract();
        let mut step = Step::new(local, s, stride, hill, power, lean);
        if low > 0. {
            let p = mix(step.ski.p, [s * 0.235, 0.006, 1.091], low);
            step.ski = Frame::new(p, Y, [1., 0., -s * 0.14 * low]);
            step.boot = Frame::new(step.ski.at(0., 0.132, 0.), [0., 1., -0.8 * low], step.ski.x);
        }
        step
    });
    // Bei maximaler seitlicher Streckung begrenzt das Abdruckbein
    // die Beckenhöhe. Die Segmentlängen stammen aus dem jeweiligen Rig.
    let pelvis_bind = Joint::rigid(pelvis).delta(rig.bind[0]);
    for (i, foot) in steps.iter().enumerate() {
        let j = 6 + 6 * i;
        let delta = sub(pelvis_bind.point(rig.bind[j].frame.p), foot.boot.p);
        let reach = rig.bind[j].length + rig.bind[j + 1].length - 0.006;
        let height = (reach * reach - delta[0].powi(2) - delta[2].powi(2))
            .max(0.)
            .sqrt();
        hip[1] = hip[1].min(pelvis.p[1] + height - delta[1]);
    }
    pelvis.p = hip;
    joints[0] = Joint::rigid(pelvis);
    let root = joints[0].delta(rig.bind[0]);
    let ready = if victory {
        -0.072
    } else if timing {
        0.135
    } else {
        0.316
    };
    let pitch = ready
        + 0.019 * breath
        + 0.893 * tuck
        + (0.034 + 0.082 * hill + 0.056 * power) * stride
        + (0.345 + 0.118 * power + 0.157 * extra) * compression;
    let pitch = pitch * (1. - low) + 1.102 * low;
    let roll = 0.188 * balance + 0.285 * lean;
    let torso = Frame::new(
        hip,
        [roll, pitch.cos(), -pitch.sin()],
        [
            1.,
            -0.18 * balance - 0.13 * lean,
            0.22 * lean - 0.16 * balance,
        ],
    );
    joints[1] = Joint::rigid(torso);
    let spine = joints[1].delta(rig.bind[1]);
    joints[2] = Joint::rigid(Frame::new(
        offset(
            spine.point(rig.bind[2].frame.p),
            Y,
            0.047 * tuck + 0.125 * low,
        ),
        [
            0.081 * balance + 0.11 * lean,
            1.,
            -0.070 + 0.15 * tuck - 0.098 * compression - 0.24 * low
                + if victory { 0.21 } else { 0. },
        ],
        [1., 0., 0.34 * lean + 0.061 * balance],
    ));

    let prop = equipment(&mut m, torso, pose, pulse, color);
    for (i, foot) in steps.into_iter().enumerate() {
        let side = if i == 0 { -1. } else { 1. };
        let j = 3 + i * 6;
        skating_ski(&mut m, foot.ski, side, color);
        let seat = root.point(rig.bind[j + 3].frame.p);
        let knee_pos = knee(
            seat,
            foot.boot.p,
            mix(
                offset(foot.forward, X, 0.075 * side + 0.36 * lean),
                [side, -0.16, 0.],
                low,
            ),
            rig.bind[j + 3].length,
            rig.bind[j + 4].length,
        );
        joints[j + 3] = Joint::limb(seat, knee_pos);
        joints[j + 4] = Joint::limb(knee_pos, foot.boot.p);
        joints[j + 5] = Joint::rigid(foot.boot);

        let shoulder = spine.point(rig.bind[j].frame.p);
        let upper = rig.bind[j].length;
        let lower = rig.bind[j + 1].length;
        let reach = upper + lower - 0.004;
        // Bergauf führt die linke Hand leicht. Beim zusätzlichen
        // Doppelstockschub setzen beide Spitzen gleichzeitig auf.
        let local = (u - (side + 1.) * 0.024 * hill).rem_euclid(1.);
        let [travel, _, contact] = mix(stroke(local, hz, speed), manual, extra);
        let lead = -0.093 * (1. - extra) * stride;
        let plant = [
            0.46 * side + lead + 0.27 * lean,
            0.004,
            -0.152 + 1.42 * travel + 0.096 * side * hill * (1. - extra),
        ];
        let hand_x = shoulder[0] + side * (0.105 + 0.043 * hill);
        let length = (LENGTH * LENGTH - (plant[0] - hand_x).powi(2))
            .max(0.)
            .sqrt();
        let angle = 0.390 + 0.638 * travel;
        let pressing = [
            hand_x,
            plant[1] + length * angle.cos(),
            plant[2] - length * angle.sin(),
        ];
        let back = [
            hand_x + 0.041 * side,
            shoulder[1] - 0.112 - 0.256 * (std::f32::consts::PI * travel).sin() - 0.136 * travel,
            shoulder[2] - 0.501 + (0.998 + 0.055 * power + 0.058 * extra) * travel,
        ];
        let free = [side * 0.151, -0.59 + 0.40 * travel, 0.85];
        let idle_tip = [0.443 * side, 0.004, if timing { 0.851 } else { 0.407 }];
        let idle_dir = unit([-side * 0.082, if timing { 1.05 } else { 1.32 }, -1.]);
        let idle_hand = offset(idle_tip, idle_dir, LENGTH);
        let compact = torso.at(0.102 * side, 0.798, -0.207);
        let goal = mix(
            mix(idle_hand, mix(back, pressing, contact), race),
            compact,
            tuck,
        );
        let carry = mix(free, [side * 0.19 - 0.156 * lean, 0.059, 1.], tuck);
        let grip = if victory {
            let wave = cheer * side;
            let high = add(
                shoulder,
                [side * (0.30 + 0.057 * wave), 0.5 - 0.07 * wave, -0.084],
            );
            pole_frame(
                shoulder,
                high,
                plant,
                [0.74 * side, -0.29, 0.81 + 0.165 * wave],
                0.,
                reach,
            )
        } else {
            pole_frame(
                shoulder,
                goal,
                mix(idle_tip, plant, race),
                carry,
                (1. - race + race * contact) * (1. - tuck),
                reach,
            )
        };
        let drop = blend(0., 0.56, pose);
        let resting = Frame::new(
            mix(grip.p, [side * 0.67, 0.048, -0.72], drop),
            mix(grip.y, [0., 0., -1.], drop),
            X,
        );
        carbon_pole(&mut m, resting, side, color);
        let grip = if pose > 0. {
            let contact = if i == 0 {
                prop.at(-0.023, 0.154, -0.08)
            } else {
                prop.at(0.016, -0.097, -0.073)
            };
            let travel = blend(if i == 0 { 0.36 } else { 0.08 }, 1., pose);
            let point = mix(grip.p, contact, travel);
            let delta = sub(point, shoulder);
            let p = offset(shoulder, unit(delta), dot(delta, delta).sqrt().min(reach));
            Frame::new(p, mix(grip.y, Y, pose), X)
        } else {
            grip
        };
        let elbow = knee(
            shoulder,
            grip.p,
            [
                side * (0.52 - 0.37 * tuck + 0.21 * compression),
                -0.65 - 0.63 * tuck,
                0.93 - 0.66 * pose,
            ],
            upper,
            lower,
        );
        joints[j] = Joint::limb(shoulder, elbow);
        joints[j + 1] = Joint::limb(elbow, grip.p);
        joints[j + 2] = Joint::rigid(grip);
    }
    rig.pose(joints, &mut m.m, id, look, [speed, lean, time]);
    m.m
}
