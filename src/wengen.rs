//! Bauwerke an der Lauberhornabfahrt. Alle Maße in Metern, lokal in Fahrtrichtung.
use crate::{alpen::Alpen, geometry::*, race::*};
use glam::{vec3, Quat, Vec3};

const BRIDGE: f32 = 2347.;
const RED: u32 = 0xd9222d;
const BLUE: u32 = 0x092a48;
const WHITE: u32 = 0xf5f9ff;
const DARK: u32 = 0x233544;
const STEEL: u32 = 0x657580;

fn place(m: &mut Mesh, first: usize, s: f32) {
    let f = frame(s);
    let r = Quat::from_rotation_y(-f.angle);
    for v in &mut m.v[first..] {
        v.p = f.p + r * v.p;
        v.n = r * v.n;
    }
}
fn sign(m: &mut Mesh, p: Vec3, width: f32, height: f32, row: u8, col: u32) {
    let a = Vec3::X * width * 0.5;
    let b = Vec3::Y * height * 0.5;
    let t = row as f32 * 0.25;
    m.quad(
        [p - a + b, p + a + b, p + a - b, p - a - b],
        Vec3::Z,
        rgb(col),
        0.,
        LOGO,
        uvs(0., t, 1., t + 0.25),
    );
}
// Fest montierte Plaketten an der Bahn und den Pfeilern. Das Kreuz
// entspricht dem auf dem Tuch, mit 6 Einheiten Breite und 7 je Arm.
fn plaque(m: &mut Mesh, p: Vec3, h: f32) {
    m.block(p, vec3(h, h, 0.038), RED);
    let center = p + Vec3::Z * 0.022;
    let unit = h / 30.;
    for (x0, x1, y0, y1) in [
        (-10., 10., -3., 3.),
        (-3., 3., 3., 10.),
        (-3., 3., -10., -3.),
    ] {
        let at = |x, y| center + vec3(x, y, 0.) * unit;
        m.face(
            [at(x0, y0), at(x1, y0), at(x1, y1), at(x0, y1)],
            rgb(WHITE),
            0.,
        );
    }
}
fn bridge(m: &mut Mesh) {
    let first = m.v.len();
    // Lichte Weite für die acht Rodeln und die Verfolgerkamera.
    for side in [-1., 1.] {
        let x = 8.24 * side;
        m.block(vec3(x, 0., 0.), vec3(2.24, 9.1, 7.6), 0x6a7074);
        for j in 0..10 {
            for k in 0..4 {
                let p = vec3(x + (k as f32 - 1.5) * 0.55, -0.43 + j as f32 * 0.49, 3.8);
                m.block(
                    p,
                    vec3(0.536, 0.472, 0.09),
                    [0x8e9295, 0xa0a6a9, 0x899096][(j + 5 * k) % 3],
                );
            }
        }
        m.block(vec3(7.43 * side, 0.71, 0.), vec3(0.84, 2.52, 8.48), RED);
        for i in 0..6 {
            m.block(
                vec3(7.43 * side, 0.42 + i as f32 * 0.27, 4.254),
                vec3(0.79, 0.045, 0.028),
                WHITE,
            );
        }
        plaque(m, vec3(x, 3.16, 3.86), 1.46);
        for j in 0..5 {
            let d = j as f32;
            m.block(
                vec3(side * (10.6 + d * 3.), 0.04 - d * 0.5, 0.),
                vec3(3.2, 9.46 + d, 6.35),
                0x6e7478,
            );
            m.block(
                vec3(side * (10.6 + d * 3.), 4.80, 0.),
                vec3(3.15, 0.29, 6.52),
                WHITE,
            );
        }
    }
    m.block(vec3(0., 4.62, 0.), vec3(18.9, 1.20, 7.75), 0x526372);
    m.block(vec3(0., 5.2, 0.), vec3(41., 0.38, 7.97), WHITE);
    m.block(vec3(0., 4.6, 3.91), vec3(18.96, 1.36, 0.14), BLUE);
    sign(m, vec3(0., 4.6, 3.99), 6.4, 1.45, 10, BLUE);
    for side in [-1., 1.] {
        sign(m, vec3(6.32 * side, 4.6, 3.99), 5.14, 1.27, 8, RED);
        for j in 0..9 {
            m.block(
                vec3(-18. + 4.5 * j as f32, 5.91, side * 3.59),
                vec3(0.09, 1.18, 0.09),
                DARK,
            );
        }
        for h in [5.59, 6.02, 6.48] {
            m.block(vec3(0., h, side * 3.59), vec3(37., 0.057, 0.063), STEEL);
        }
        m.block(vec3(0., 5.57, side * 0.41), vec3(42., 0.13, 0.1), DARK);
        for x in [-5., -2.5, 0., 2.5, 5.] {
            m.block(
                vec3(x, 3.955, side * 2.7),
                vec3(1.38, 0.095, 0.21),
                0xffedb5,
            );
        }
        for x in [9.4, 19.5] {
            let foot = vec3(x * side, 5.35, -1.96);
            m.block(foot + Vec3::Y * 2.63, vec3(0.15, 5.38, 0.15), DARK);
            m.block(foot + vec3(0., 5., 1.), vec3(0.09, 0.105, 3.23), STEEL);
            m.beam(
                foot + Vec3::Y * 3.61,
                foot + vec3(0., 4.98, 2.),
                0.055,
                STEEL,
            );
        }
    }
    for i in -28..=28 {
        m.block(
            vec3(i as f32 * 0.71, 5.41, 0.),
            vec3(0.21, 0.145, 1.92),
            0x553d33,
        );
    }
    for h in [9.94, 10.38] {
        m.block(vec3(0., h, 0.), vec3(52., 0.025, 0.025), DARK);
    }
    place(m, first, BRIDGE);
}

// Zwei Wagen der Bergbahn. Das Gestänge bleibt am Fahrdraht.
pub fn train(m: &mut Mesh, s: f32, t: f32) {
    if !(2040. ..=2400.).contains(&s) {
        return;
    }
    let first = m.v.len();
    let x = 9.4 * (t * 0.26).sin();
    for side in [-1., 1.] {
        let o = vec3(x + 5.28 * side, 5.64, 0.);
        let block =
            |m: &mut Mesh, a, b, c, w, h, d, col| m.block(o + vec3(a, b, c), vec3(w, h, d), col);
        block(m, 0., 0.43, 0., 9.48, 0.43, 1.92, DARK);
        block(m, 0., 1.24, 0., 10.29, 1.29, 2.38, 0x168052);
        block(m, 0., 2.30, 0., 10.27, 1.31, 2.36, 0xf5c637);
        block(m, 0., 3.02, 0., 10.38, 0.21, 2.45, 0x566270);
        block(m, 0., 3.165, 0., 10.11, 0.12, 2.36, WHITE);
        for a in [-3.35, 3.35] {
            block(m, a, 0.22, 0., 1.44, 0.43, 1.84, 0x151f28);
        }
        block(m, -2.16, 3.24, 0., 1.62, 0.22, 1.24, STEEL);
        for j in -5..=5 {
            block(
                m,
                -2.16 + j as f32 * 0.117,
                3.35,
                0.,
                0.055,
                0.035,
                0.97,
                DARK,
            );
        }
        sign(m, o + vec3(0., 1.12, 1.21), 1.98, 0.58, 15, 0x126241);
        plaque(m, o + vec3(1.43, 1.12, 1.206), 0.38);
        for dir in [-1., 1.] {
            block(m, 0., 1.55, 1.196 * dir, 10.29, 0.082, 0.02, WHITE);
            for j in -3..=3 {
                let a = j as f32 * 1.04;
                block(m, a, 2.27, 1.19 * dir, 0.956, 1.034, 0.043, DARK);
                block(m, a, 2.27, 1.215 * dir, 0.878, 0.942, 0.025, 0x34607c);
                let pane = o + vec3(a, 2.27, 1.232 * dir);
                let u = Vec3::X * 0.432;
                let v = Vec3::Y * 0.461;
                m.face(
                    [pane - u - v, pane + u - v, pane + u + v, pane - u + v],
                    rgb(0x224357),
                    15.,
                );
                block(m, a, 2.64, 1.24 * dir, 0.88, 0.035, 0.012, 0x84b0c1);
                block(m, a, 1.793, 1.24 * dir, 0.94, 0.042, 0.03, STEEL);
            }
            for a in [-4.33, 4.33] {
                block(m, a, 1.80, 1.21 * dir, 1.09, 2.28, 0.046, 0xf2bc18);
                block(m, a, 2.22, 1.24 * dir, 0.83, 1.08, 0.031, 0x233957);
                block(m, a, 1.08, 1.24 * dir, 0.04, 0.85, 0.03, DARK);
            }
            block(m, 5.15 * dir, 2.19, 0., 0.034, 1.15, 2.11, 0x1b384a);
            block(m, 5.18 * dir, 2.18, 0., 0.026, 1.21, 0.055, DARK);
            for z in [-0.82, 0.82] {
                block(m, 5.18 * dir, 1.27, z, 0.08, 0.27, 0.31, DARK);
                block(m, 5.23 * dir, 1.27, z, 0.04, 0.15, 0.20, 0xffe6a3);
            }
        }
        if side > 0. {
            m.beam(
                o + vec3(0., 3.18, 0.),
                o + vec3(0.82, 3.79, 0.),
                0.047,
                DARK,
            );
            m.beam(
                o + vec3(0.82, 3.79, 0.),
                o + vec3(0., 4.28, 0.),
                0.047,
                DARK,
            );
            block(m, 0., 4.28, 0., 0.12, 0.064, 1.09, STEEL);
        }
    }
    place(m, first, BRIDGE);
}
pub fn landmarks(m: &mut Mesh, start: f32, alps: &Alpen) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    if here(BRIDGE) {
        bridge(m);
    }
    for (s, row) in [(1430., 11), (2042., 12), (3099., 13)] {
        if !here(s) {
            continue;
        }
        let first = m.v.len();
        let d = half_width(s) + 3.36;
        for side in [-1., 1.] {
            let p = vec3(side * d, 0., 0.);
            for dx in [-1.52, 1.52] {
                m.block(p + vec3(dx, 1.3, 0.), vec3(0.13, 4.7, 0.13), STEEL);
            }
            m.block(p + Vec3::Y * 3.12, vec3(4.29, 1.18, 0.21), BLUE);
            m.block(p + Vec3::Y * 3.76, vec3(4.44, 0.14, 0.28), WHITE);
            sign(m, p + vec3(0., 3.12, 0.113), 4.21, 1.12, row, BLUE);
        }
        place(m, first, s);
    }
    // Einzelmasten zwischen den Fanblöcken. An Start und Ziel reichen
    // die Windfahnen der Zuschauer und des Zielbogens.
    for (s, side) in [(1330., 1.), (1956., -1.), (2312., 1.), (4020., -1.)] {
        if here(s) {
            flags::isolated(m, s, side);
        }
    }
    for i in 0..14 {
        let s = 1456. + i as f32 * 5.2;
        if !here(s) {
            continue;
        }
        for side in [-1., 1.] {
            let size = 3.1 + 3.45 * (1. - ((s - 1490.) / 38.).abs());
            let p = track(s, side * (half_width(s) + size * 1.12 + 2.7)) - Vec3::Y * 1.62;
            alps.rock(
                m,
                i % 2,
                p,
                vec3(size * 0.55, size * 1.06, size * 0.59),
                -frame(s).angle + i as f32 * 0.21,
            );
        }
    }
}
