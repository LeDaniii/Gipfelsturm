//! Sprunglauf: gebundene Zehen, freie Fersen und ein durchgehender V-Stil.
use super::*;

#[derive(Default, Clone, Copy)]
pub struct JumpPose {
    pub time: f32,
    pub seated: f32,
    pub tuck: f32,
    pub stretch: f32,
    pub flight: f32,
    pub pitch: f32,
    pub lean: f32,
    pub landing: f32,
    pub telemark: f32,
    pub brake: f32,
    pub crash: f32,
    pub cheer: f32,
}

fn jumping_ski(m: &mut Sculpt, f: Frame, color: V) {
    let first = m.m.vertices.len();
    let sections = [
        (-1.68, 0.15, 0.025),
        (-1.62, 0.09, 0.055),
        (-1.48, 0.025, 0.058),
        (-1.30, 0., 0.058),
        (0.80, 0., 0.058),
        (1.00, 0.015, 0.052),
    ];
    for (i, p) in sections.windows(2).enumerate() {
        let [(a, h, w), (b, k, v)] = [p[0], p[1]];
        let normal = unit(offset(f.y, f.z, (h - k) / (b - a)));
        for (y, n, c) in [
            (0.017, normal, if i % 2 == 0 { color } else { SNOW }),
            (0., mul(normal, -1.), GRAPHITE),
        ] {
            let start = m.start();
            for point in [
                f.at(-w, h + y, a),
                f.at(-v, k + y, b),
                f.at(v, k + y, b),
                f.at(w, h + y, a),
            ] {
                m.v(point, n, c, 0.65);
            }
            m.quad(start, start + 1, start + 2, start + 3);
        }
        for side in [-1., 1.] {
            m.beam(
                f.at(side * w, h + 0.008, a),
                f.at(side * v, k + 0.008, b),
                f.x,
                0.003,
                0.008,
                GRAPHITE,
                0.7,
            );
        }
    }
    for (a, b, c) in [
        (-1.25, -0.65, GRAPHITE),
        (-0.57, -0.49, SNOW),
        (0.42, 0.72, GRAPHITE),
    ] {
        m.beam(
            f.at(0., 0.021, a),
            f.at(0., 0.021, b),
            f.x,
            0.035,
            0.002,
            c,
            0.5,
        );
    }
    m.beam(
        f.at(0., 0.038, -0.22),
        f.at(0., 0.038, -0.12),
        f.x,
        0.045,
        0.022,
        GRAPHITE,
        0.65,
    );
    for vertex in &mut m.m.vertices[first..] {
        vertex.material = 3;
    }
}

pub fn jumper(mut scratch: Model, id: u8, look: Look, detailed: bool, p: JumpPose) -> Model {
    scratch.vertices.clear();
    scratch.indices.clear();
    let mut m = Sculpt {
        m: scratch,
        hi: detailed,
    };
    let rig = model_for(look.racer, detailed);
    let mut joints = rig.bind;
    let color = rgb(look.paint(id)).to_array();
    let fly = p.flight * (1. - p.landing);
    let tuck = p.tuck * (1. - p.stretch) * (1. - fly);
    let breath = (p.time * 2.7 + id as f32).sin() * 0.004;
    let tele = p.telemark * p.landing;
    let hip = mix(
        [
            p.lean * 0.12,
            0.94 - 0.39 * tuck - 0.17 * p.landing + breath,
            0.12 + 0.16 * tuck,
        ],
        [p.lean * 0.09, 0.58, -0.91],
        fly,
    );
    let hip = mix(hip, [0., 0.64, 0.30], p.seated);
    let hip = mix(hip, [p.lean * 0.3, 0.19, 0.2], p.crash);
    let angle =
        0.16 + 1.00 * tuck + 1.00 * fly + 0.12 * p.pitch * fly + 0.19 * p.landing - 0.24 * p.cheer;
    let torso = Frame::new(
        hip,
        [0.12 * p.lean, angle.cos(), -angle.sin()],
        [1., -0.12 * p.lean, 0.],
    );
    joints[0] = Joint::rigid(Frame::new(hip, mix(Y, torso.y, fly), X));
    joints[1] = Joint::rigid(torso);
    let root = joints[0].delta(rig.bind[0]);
    let spine = joints[1].delta(rig.bind[1]);
    joints[2] = Joint::rigid(Frame::new(
        spine.point(rig.bind[2].frame.p),
        [0.06 * p.lean, 1., -0.10 - 0.45 * fly],
        X,
    ));
    for (i, side) in [-1., 1.].into_iter().enumerate() {
        let j = 3 + 6 * i;
        let yaw = side * (0.235 * fly + 0.18 * p.brake);
        let (s, c) = yaw.sin_cos();
        let ski = Frame::new(
            [
                side * (0.16 + 0.14 * fly + 0.12 * p.brake),
                0.018,
                side * 0.28 * tele,
            ],
            Y,
            [c, 0., s],
        );
        jumping_ski(&mut m, ski, color);
        let heel = 1.02 * fly + 0.15 * p.stretch;
        let mut boot = Frame::new(
            ski.at(0., 0.033, -0.16),
            [0., heel.cos(), -heel.sin()],
            ski.x,
        );
        boot.p = boot.at(0., 0.11, 0.16);
        let seat = root.point(rig.bind[j + 3].frame.p);
        let knee_pos = knee(
            seat,
            boot.p,
            [side * 0.10, -0.08, -1.],
            rig.bind[j + 3].length,
            rig.bind[j + 4].length,
        );
        let knee_pos = mix(knee_pos, mix(seat, boot.p, 0.51), fly * 0.92);
        joints[j + 3] = Joint::limb(seat, knee_pos);
        joints[j + 4] = Joint::limb(knee_pos, boot.p);
        joints[j + 5] = Joint::rigid(boot);
        let shoulder = spine.point(rig.bind[j].frame.p);
        let upper = rig.bind[j].length;
        let lower = rig.bind[j + 1].length;
        let trailing = torso.at(side * 0.25, -0.36, 0.06 + 0.21 * tuck);
        let land = offset(shoulder, [side * 0.88, -0.36, 0.12], 0.56);
        let goal = mix(trailing, land, p.landing.max(p.brake));
        let goal = mix(goal, [side * 0.25, 0.68, 0.04], p.seated);
        let goal = mix(
            goal,
            offset(
                shoulder,
                [side * 0.45, 0.85, 0.04 * (p.time * 5.).sin()],
                0.56,
            ),
            p.cheer,
        );
        let goal = mix(goal, [side * 0.60, 0.14, -0.4], p.crash);
        let delta = sub(goal, shoulder);
        let hand = offset(
            shoulder,
            unit(delta),
            dot(delta, delta).sqrt().min(upper + lower - 0.004),
        );
        let elbow = knee(shoulder, hand, [side, -0.4, 0.3], upper, lower);
        joints[j] = Joint::limb(shoulder, elbow);
        joints[j + 1] = Joint::limb(elbow, hand);
        joints[j + 2] = Joint::rigid(Frame::new(hand, sub(elbow, hand), X));
    }
    rig.pose(joints, &mut m.m, id, look, [0., p.lean, p.time]);
    m.m
}
