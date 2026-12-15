//! Wettkampfbauten auf der Saslong. Lokale Achsen rechts, oben, bergauf.
use crate::{geometry::*, race::*};
use glam::{vec2, vec3, Quat, Vec3};

const RED: u32 = 0xd71f32;
const WHITE: u32 = 0xf5f8ff;
const GREEN: u32 = 0x00835a;
const INK: u32 = 0x0c233c;
const METAL: u32 = 0x596573;
const NATIONAL: [u32; 3] = [GREEN, WHITE, RED];

pub(super) fn place(m: &mut Mesh, s: f32, build: impl FnOnce(&mut Mesh)) {
    let first = m.v.len();
    build(m);
    let f = frame(s);
    let rot = Quat::from_rotation_y(-f.angle);
    for v in &mut m.v[first..] {
        v.p = f.p + rot * v.p;
        v.n = rot * v.n;
    }
}
pub(super) fn panel(m: &mut Mesh, p: Vec3, span: Vec3, h: f32, row: u8, color: u32) {
    let a = span * 0.5;
    let b = Vec3::Y * h * 0.5;
    let t = row as f32 * 0.25;
    m.quad(
        [p - a + b, p + a + b, p + a - b, p - a - b],
        span.cross(Vec3::Y).normalize(),
        rgb(color),
        0.,
        LOGO,
        uvs(0., t, 1., t + 0.25),
    );
}
pub(super) fn flag(m: &mut Mesh, p: Vec3, side: f32, h: f32) {
    if crate::tour::active().is_some() {
        crate::tour::flag(m, p, side, h);
        return;
    }
    if corviglia() || nationale() {
        crate::corviglia::swiss_flag(m, p, side, h);
        return;
    }
    let top = p + Vec3::Y * h;
    m.block(
        p + Vec3::Y * (h - 2.7) * 0.5,
        vec3(0.066, h + 2.7, 0.066),
        METAL,
    );
    m.block(top, Vec3::splat(0.115), WHITE);
    for j in 0..18 {
        let a = j as f32 / 18.;
        let b = (j + 1) as f32 / 18.;
        let point = |u: f32| top + vec3(side * u * 2.08, -0.13, u * 0.28);
        let y = Vec3::Y * 1.35;
        if kandahar() {
            for (row, col) in [0x101524, 0xdb1c2a, 0xffc521].into_iter().enumerate() {
                let upper = y * (row as f32 / 3.);
                let lower = upper + y / 3.;
                m.quad(
                    [
                        point(a) - upper,
                        point(b) - upper,
                        point(b) - lower,
                        point(a) - lower,
                    ],
                    Vec3::Z,
                    rgb(col),
                    0.,
                    37.,
                    [vec2(a, 0.), vec2(b, 0.), vec2(b, 1.), vec2(a, 1.)],
                );
            }
            continue;
        }
        let color = NATIONAL[if side > 0. { j / 6 } else { 2 - j / 6 }];
        m.quad(
            [point(a), point(b), point(b) - y, point(a) - y],
            Vec3::Z,
            rgb(color),
            0.,
            37.,
            [vec2(a, 0.), vec2(b, 0.), vec2(b, 1.), vec2(a, 1.)],
        );
    }
}
// Fachwerkträger mit gepolsterten Stützen vor dem ersten Buckel.
fn arch(m: &mut Mesh, s: f32) {
    let x = half_width(s) + 1.62;
    for side in [-1., 1.] {
        let p = Vec3::X * x * side;
        let color = if side < 0. { GREEN } else { RED };
        for dx in [-0.56, 0.56] {
            for z in [-0.6, 0.6] {
                m.block(p + vec3(dx, 2., z), vec3(0.135, 11., 0.135), METAL);
            }
        }
        m.block(p + Vec3::Y * 0.78, vec3(1.92, 7.6, 1.9), color);
        m.block(p + Vec3::Y * 4.83, vec3(1.65, 0.58, 1.65), INK);
        for i in 0..3 {
            m.block(
                p + vec3(0., 3.55 + i as f32 * 0.285, 0.966),
                vec3(1.93, 0.112, 0.045),
                WHITE,
            );
        }
        for i in 0..4 {
            let y = 5.1 + 0.57 * i as f32;
            let a = if i % 2 == 0 { 0.56 } else { -0.56 };
            m.beam(
                p + vec3(a, y, 0.6),
                p + vec3(-a, y + 0.57, 0.6),
                0.11,
                WHITE,
            );
        }
        flag(m, p + Vec3::Y * 7.4, side, 3.3);
    }
    let beam = x + 1.;
    m.block(Vec3::Y * 6.86, vec3(2. * beam, 2.1, 1.38), INK);
    for y in [5.66, 8.06] {
        m.block(Vec3::Y * y, vec3(2. * beam + 0.33, 0.22, 1.5), METAL);
    }
    m.block(Vec3::Y * 8.26, vec3(2. * beam + 0.38, 0.23, 1.62), WHITE);
    panel(m, vec3(0., 6.86, 0.71), Vec3::X * 10.88, 2.14, 19, INK);
    for (dx, color) in [(-1., GREEN), (1., RED)] {
        let px = dx * (beam + 5.44) * 0.5;
        let width = beam - 5.44;
        panel(m, vec3(px, 6.86, 0.71), Vec3::X * width, 2.14, 16, color);
    }
    for (i, col) in NATIONAL.iter().enumerate() {
        m.block(
            vec3((i as f32 - 1.) * beam * 0.6667, 5.673, 0.768),
            vec3(beam * 0.667, 0.193, 0.041),
            *col,
        );
    }
    // Drei ansteigende Bögen greifen die Silhouette der Kamelbuckel auf.
    for j in -1..=1 {
        let center = j as f32 * 3.35;
        let p = |k: i32| {
            let a = k as f32 * std::f32::consts::PI / 12.;
            vec3(
                center - 1.68 * a.cos(),
                8.28 + (if j == 0 { 1.95 } else { 1.32 }) * a.sin(),
                0.51,
            )
        };
        for k in 0..12 {
            m.beam(p(k), p(k + 1), 0.256, NATIONAL[(j + 1) as usize]);
        }
    }
}
// Runde Querschnitte mit geteilten Kanten halten das gesamte Zielstadion
// innerhalb desselben Grafikpuffers wie die beiden anderen Abfahrten.
fn form(m: &mut Mesh, up: Vec3, rings: &[(Vec3, f32)], color: u32) {
    let axis = up.normalize();
    let across = axis.any_orthonormal_vector();
    let side = axis.cross(across);
    const N: u32 = 8;
    for (j, &(p, r)) in rings.iter().enumerate() {
        let start = m.v.len() as u32;
        let tilt = if j == rings.len() - 1 {
            0.78
        } else if j == 0 {
            -0.41
        } else {
            0.
        };
        for k in 0..N {
            let (s, c) = (k as f32 * std::f32::consts::TAU / N as f32).sin_cos();
            let d = across * s + side * c;
            m.v.push(Vertex {
                p: p + d * r,
                n: (d + axis * tilt).normalize(),
                col: rgb(color).extend(0.028).to_array(),
                uv: vec2(0., 0.),
                kind: 0.,
            });
            if j > 0 {
                let a = start + k;
                let b = start + (k + 1) % N;
                m.i.extend([a - N, a, b, b, b - N, a - N]);
            }
        }
        if j == rings.len() - 1 {
            for k in 1..N - 1 {
                m.i.extend([start, start + k + 1, start + k]);
            }
        }
    }
}
pub(super) fn spectator(m: &mut Mesh, p: Vec3, side: f32, id: usize) {
    let palette = [
        0xd74c20, 0xffb324, 0x293d54, 0x9b192a, 0x275cad, 0x172433, 0x163148, 0x21736f, 0x126e96,
        0xcbcdd1, 0x404552,
    ];
    let color = palette[id % palette.len()];
    let cap = palette[(id / 9 + 3) % palette.len()];
    let skin = [0xc7835b, 0xd4a182, 0x9a583f, 0xe3aa7a, 0xcc9370][(id / 23) % 5];
    let a = (id % 37) as f32 * 0.026;
    let front = vec3(-side * a.cos(), 0., a.sin());
    let right = Vec3::Y.cross(front);
    let coat = p + Vec3::Y * (0.99 + 0.016 * (id % 15) as f32) + front * 0.048;
    let head = coat + Vec3::Y * 0.48 + front * 0.05;
    let y = Vec3::Y;
    for sign in [-1., 1.] {
        let hip = coat - y * 0.24 + right * (sign * 0.094);
        form(
            m,
            y,
            &[(p + right * (sign * 0.142), 0.076), (hip, 0.109)],
            INK,
        );
    }
    form(
        m,
        y,
        &[
            (coat - y * 0.344, 0.231),
            (coat - y * 0.071, 0.213),
            (coat + y * 0.206, 0.246),
            (coat + y * 0.328, 0.149),
        ],
        color,
    );
    form(
        m,
        y,
        &[
            (head - y * 0.13, 0.076),
            (head - y * 0.069, 0.128),
            (head + y * 0.088, 0.125),
        ],
        skin,
    );
    form(
        m,
        y,
        &[
            (head + y * 0.054, 0.149),
            (head + y * 0.137, 0.136),
            (head + y * 0.213, 0.061),
        ],
        cap,
    );
    if id % 3 == 1 {
        form(
            m,
            y,
            &[
                (head + y * 0.185, 0.049),
                (head + y * 0.243, 0.062),
                (head + y * 0.285, 0.022),
            ],
            WHITE,
        );
    }
    if id % 4 != 3 {
        m.prism(
            head + front * 0.11 + y * 0.019,
            right * 0.232,
            y * 0.069,
            front * 0.052,
            rgb(INK),
        );
    }
    form(
        m,
        y,
        &[(head - y * 0.219, 0.189), (head - y * 0.111, 0.162)],
        if id % 5 == 1 { WHITE } else { cap },
    );
    for arm in [-1., 1.] {
        let shoulder = coat + y * 0.191 + right * (0.192 * arm);
        let up = id % 7 == 1 || (id % 3 == 1 && arm > 0.) || (id % 5 == 3 && arm < 0.);
        let elbow =
            shoulder + front * 0.139 + right * (0.117 * arm) + y * if up { 0.217 } else { -0.265 };
        let hand = elbow + front * 0.158 + y * if up { 0.296 } else { -0.097 };
        let first = m.v.len();
        form(
            m,
            hand - shoulder,
            &[(shoulder, 0.111), (elbow, 0.093), (hand, 0.068)],
            color,
        );
        let dir = (hand - elbow).normalize();
        form(
            m,
            dir,
            &[
                (hand - dir * 0.016, 0.078),
                (hand + dir * 0.08, 0.082),
                (hand + dir * 0.144, 0.028),
            ],
            INK,
        );
        if up {
            for v in &mut m.v[first..] {
                v.uv = vec2(
                    ((v.p.y - shoulder.y) / 0.64).clamp(0., 1.),
                    (id % 117) as f32,
                );
                v.kind = 38.;
            }
        }
    }
}
// Verschachtelte Giebeldächer und Balkone hinter dem Auslauf von Ruacia.
fn village(m: &mut Mesh) {
    for (j, (x, z, floors)) in [
        (-40., -69., 4),
        (-21., -61., 3),
        (-10., -87., 4),
        (11., -78., 3),
        (28., -61., 3),
        (46., -73., 4),
        (-20., -107., 6),
        (29., -108., 4),
    ]
    .into_iter()
    .enumerate()
    {
        let wood = [0x623728, 0x462e23, 0x754632][j % 3];
        let wall = [0xe7d1b3, 0xe7e1d6, 0xb99875][j % 3];
        let h = floors as f32 * 3.1 + 1.5;
        let first = m.v.len();
        let p = vec3(x, if f32::abs(x) < 18. { -3.8 } else { -1. }, z);
        m.block(p + Vec3::Y * (0.5 * h - 3.), vec3(15., h + 6., 11.), wall);
        for k in 0..floors {
            let row = p + vec3(0., 2.93 + k as f32 * 3.1, 5.64);
            for f in -2..=2 {
                let b = row + Vec3::X * (f as f32 * 2.85);
                m.block(b, vec3(1.7, 1.8, 0.29), wood);
                m.block(
                    b + Vec3::Z * 0.156,
                    vec3(1.52, 1.6, 0.051),
                    if (j + k + (f + 2) as usize).is_multiple_of(4) {
                        0xffb34d
                    } else {
                        0x2a4357
                    },
                );
                m.block(b + Vec3::Z * 0.2, vec3(0.095, 1.64, 0.058), WHITE);
            }
            if k != 0 {
                m.block(row + vec3(0., -1.08, 0.52), vec3(15.27, 0.256, 1.38), wood);
                m.block(row + vec3(0., -0.64, 1.14), vec3(15.23, 0.64, 0.117), wood);
                m.block(
                    row + vec3(0., -0.234, 1.14),
                    vec3(15.26, 0.119, 0.179),
                    WHITE,
                );
                for i in -13..=13 {
                    m.block(
                        row + vec3(i as f32 * 0.554, -0.63, 1.24),
                        vec3(0.109, 0.886, 0.11),
                        wood,
                    );
                }
            }
        }
        let roof = p + Vec3::Y * h;
        for sign in [-1., 1.] {
            for (dz, col) in [(0., wood), (0.37, WHITE)] {
                m.prism(
                    roof + vec3(4.09 * sign, 1.40 + dz, 0.),
                    vec3(8.35, -3.28 * sign, 0.),
                    vec3(0.095 * sign, 0.43, 0.),
                    Vec3::Z * 13.39,
                    rgb(col),
                );
            }
        }
        let a = roof + vec3(0., 0., 5.503);
        m.face(
            [
                a - Vec3::X * 7.52,
                a + Vec3::X * 7.52,
                a + vec3(0.05, 3., 0.),
                a + vec3(-0.05, 3., 0.),
            ],
            rgb(wood),
            0.,
        );
        m.block(roof + vec3(-3.55, 2.1, 1.), vec3(0.87, 4., 1.02), wall);
        m.block(roof + vec3(-3.55, 4.2, 1.), vec3(1.21, 0.23, 1.27), METAL);
        let turn = Quat::from_rotation_y((j as f32 * 4.59 + 0.7).sin() * 0.54);
        for v in &mut m.v[first..] {
            v.p = p + turn * (v.p - p);
            v.n = turn * v.n;
        }
    }
    for j in 0..88 {
        let n = j as f32;
        let x = 0.98 * n - 42.;
        let z = -52. + (n * 8.371).sin() * 6.2;
        let p = vec3(x, -3.6, z);
        let h = 8.5 + 3.1 * (n * 7.713).sin() + 2.1 * (n * 2.569).sin();
        let u = (j % 4) as f32 * 0.25;
        m.quad(
            [p; 4],
            vec3(h * 0.48, h, 0.),
            Vec3::splat(0.82),
            0.,
            TREE,
            uvs(u + 0.0007, 0., u + 0.2493, 1.),
        );
    }
    for (j, col) in [INK, GREEN, RED, INK, GREEN].iter().enumerate() {
        let p = vec3((j as f32 - 2.) * 7., -1.42, -38.);
        m.block(p, vec3(7.02, 3.8, 0.67), *col);
        panel(
            m,
            p + vec3(0., 0.93, 0.345),
            Vec3::X * 6.93,
            1.83,
            [0, 16, 23, 16, 0][j],
            *col,
        );
        m.block(p + Vec3::Y * 1.93, vec3(7.06, 0.12, 0.79), WHITE);
    }
    for sign in [-1., 1.] {
        for j in 0..4 {
            flag(
                m,
                vec3(sign * (6.35 + 3.05 * j as f32), 0., -39.),
                sign,
                5.1 + 0.61 * j as f32,
            );
        }
    }
}
pub(super) fn stand(m: &mut Mesh, s: f32, side: f32, seed: usize) {
    let x = side * (half_width(s) + 2.81);
    let level = 2.15 + (x * frame(s).bank).max(0.);
    let col = if let Some(v) = crate::tour::active() {
        v.colors[(side > 0.) as usize]
    } else if nationale() {
        if side < 0. {
            0x00394b
        } else {
            0xca1634
        }
    } else if corviglia() {
        if side < 0. {
            0x092e4c
        } else {
            0xd71032
        }
    } else if kandahar() {
        0x0366b4
    } else if stelvio() {
        if side < 0. {
            0x0757ba
        } else {
            0x102e6f
        }
    } else if side < 0. {
        GREEN
    } else {
        RED
    };
    for k in 0..4 {
        let y = level + 0.58 * k as f32;
        let t = vec3(x + side * (k as f32 * 0.96 + 0.56), y, 0.);
        m.block(t - Vec3::Y * 4., vec3(0.964, 8., 11.91), INK);
        m.block(t - Vec3::Y * 0.055, vec3(0.974, 0.11, 11.93), METAL);
        for j in 0..15 {
            let z = j as f32 * 0.771 - 5.39;
            let h = (seed * 301 + k * 15 + j + 1) as u32;
            let hash = h.wrapping_mul(2654435761).rotate_right(14);
            if !hash.is_multiple_of(13) {
                spectator(
                    m,
                    t + vec3(0., 0., z + 0.06 * (h as f32).sin()),
                    side,
                    hash as usize,
                );
            }
        }
    }
    let p = vec3(x, level, 0.);
    m.block(p, vec3(0.25, 1.64, 12.), col);
    for j in [-1., 1.] {
        panel(
            m,
            p + vec3(-side * 0.143, 0., j * 3.),
            Vec3::Z * 5.87 * side,
            1.54,
            if let Some(v) = crate::tour::active() {
                v.sign + u8::from(j > 0.)
            } else if nationale() {
                if j < 0. {
                    48
                } else {
                    49
                }
            } else if corviglia() {
                if j < 0. {
                    40
                } else {
                    41
                }
            } else if kandahar() {
                if j < 0. {
                    32
                } else {
                    33
                }
            } else if stelvio() {
                if j < 0. {
                    24
                } else {
                    25
                }
            } else if j < 0. {
                16
            } else {
                21
            },
            col,
        );
        let edge = p + vec3(side * 2., 0., j * 5.7);
        m.block(edge, vec3(4., 2., 0.13), INK);
    }
    for h in [0.83, 1.19] {
        m.block(p + Vec3::Y * h, vec3(0.081, 0.067, 12.05), METAL);
    }
    for j in -3..=3 {
        m.block(
            p + vec3(0., 0.92, j as f32 * 1.98),
            vec3(0.055, 0.57, 0.073),
            METAL,
        );
    }
    flag(m, p + vec3(side * 3.72, 1.3, 4.7), side, 4.30);
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    if here(3490.) {
        place(m, length(), village);
    }
    let bridge = 1754.;
    if here(bridge) {
        place(m, bridge, |m| arch(m, bridge));
    }
    for (i, s) in [
        1716., 1729., 1780., 1793., 1888., 1901., 3384., 3397., 3410., 3423., 3436., 3455., 3468.,
    ]
    .iter()
    .copied()
    .enumerate()
    {
        if !here(s) {
            continue;
        }
        for side in [-1., 1.] {
            if i < 2 && side > 0. || (4..=5).contains(&i) && side < 0. {
                continue;
            }
            place(m, s, |m| {
                stand(m, s, side, i + if side < 0. { 33 } else { 1 })
            });
        }
    }
    for (s, row) in [
        (385., 23),
        (824., 16),
        (1332., 21),
        (2168., 20),
        (3056., 22),
    ] {
        if !here(s) {
            continue;
        }
        place(m, s, |m| {
            for side in [-1., 1.] {
                let p = vec3(side * (half_width(s) + 3.6), 3.7, 0.);
                let col = if side < 0. { GREEN } else { RED };
                m.block(p, vec3(4.56, 1.226, 0.205), col);
                m.block(p + Vec3::Y * 0.66, vec3(4.69, 0.15, 0.29), WHITE);
                panel(m, p + Vec3::Z * 0.107, Vec3::X * 4.48, 1.17, row, col);
                for k in [-1., 1.] {
                    m.block(
                        p + vec3(k * 1.67, -3.66, 0.),
                        vec3(0.155, 6.12, 0.14),
                        METAL,
                    );
                }
            }
        });
    }
    for s in [
        23., 140., 466., 521., 903., 1033., 1190., 1398., 1540., 1650., 1683., 1702., 1743., 1765.,
        1819., 1840., 1860., 1944., 2075., 2198., 2430., 2580., 2779., 2952., 3120., 3160., 3270.,
        3350., 3372., 3442., 3462.,
    ] {
        if !here(s) {
            continue;
        }
        place(m, s, |m| {
            for side in [-1., 1.] {
                let x = (half_width(s) + 1.06) * side;
                flag(m, vec3(x, x * frame(s).bank, 0.), side, 4.98);
            }
        });
    }
    // Markierungen im Schnee im Zehn-Meter-Abstand ab der zweiten Kante.
    for j in 1..=9 {
        let s = 1812. + j as f32 * 10.;
        if !here(s) {
            continue;
        }
        for side in [-1., 1.] {
            let x = side * (half_width(s) - 0.58);
            let inner = x - side * if j % 2 == 0 { 3.9 } else { 2.1 };
            let p = |ds, dx| track(s + ds, dx) + Vec3::Y * 0.035;
            m.face(
                [p(-0.15, inner), p(-0.15, x), p(0.15, x), p(0.15, inner)],
                rgb(if j == 8 { RED } else { 0x007aac }),
                MARK,
            );
        }
    }
}
