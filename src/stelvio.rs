//! Die Stelvio bei Flutlicht. Alle Positionen sind relativ zum Start am Praimont.
use crate::{
    geometry::*,
    race::*,
    saslong::{flag, panel, place, stand},
};
use glam::{vec2, vec3, Vec3, Vec4};

const NAVY: u32 = 0x10234a;
const BLUE: u32 = 0x154db3;
const STEEL: u32 = 0x7d8d9f;
const SNOWCAP: u32 = 0xeaf0ff;
const AMBER: u32 = 0xff9949;
const ICE: u32 = 0x65dfff;
const SPACING: f32 = 36.;
const LIGHT: f32 = 39.;
const WINDOW: f32 = 40.;
const BLOCK: f32 = 42.;

fn lit(m: &mut Mesh, p: Vec3, size: Vec3, col: u32) {
    let start = m.v.len();
    m.block(p, size, col);
    for v in &mut m.v[start..] {
        v.kind = LIGHT;
    }
}
fn lamp(i: i32) -> (f32, f32, f32) {
    let s = i as f32 * SPACING + 14.;
    let side = if i.rem_euclid(2) == 0 { 1. } else { -1. };
    let d = if s >= length() - 100. { 7.7 } else { 2.6 };
    (s, side, side * (half_width(s) + d))
}
pub fn near_light(s: f32, side: f32) -> bool {
    let (a, b, _) = lamp(((s - 14.) / SPACING).round() as i32);
    (s - a).abs() < 4.3 && b == side
}
fn anchor(i: i32) -> Vec3 {
    let (s, side, x) = lamp(i);
    track(s, x - side * 1.72) + Vec3::Y * 12.7
}
// Die Leuchten behalten beim Wechsel des Kameraabschnitts dieselbe Weltposition.
pub fn lighting(s: f32, eye: Vec3, m: &mut Mesh) -> [Vec4; 12] {
    let first = (s / SPACING).floor() as i32 - 3;
    std::array::from_fn(|j| {
        let i = first + j as i32;
        if i < 0 || lamp(i).0 > length() + 80. {
            return Vec4::ZERO;
        }
        let p = anchor(i);
        // Auf der Stelvio gehören die Masten bereits zur fest eingebauten Geometrie.
        if !stelvio() {
            mast(m, i);
        }
        let d = p.distance(eye);
        if d < 240. {
            m.mist(
                p + (eye - p).normalize() * 0.99,
                vec2(4.66, 3.8) * (1. + d * 0.003),
                vec3(0.79, 0.895, 1.08),
                0.84 * (1. - d / 255.),
                -21.,
            );
        }
        p.extend(if lamp(i).0 >= length() - 110. {
            1.48
        } else {
            1.19
        })
    })
}

fn mast(m: &mut Mesh, i: i32) {
    let (s, side, x) = lamp(i);
    let point = track(s, x);
    let top = point + Vec3::Y * 12.6;
    let f = frame(s);
    let across = f.forward();
    let inward = -side * f.right();
    m.block(point + Vec3::Y * 3.1, vec3(0.235, 19., 0.235), STEEL);
    m.block(point, vec3(0.85, 4.7, 0.85), BLUE);
    m.beam(top, top + inward * 2.35, 0.18, STEEL);
    m.beam(top - Vec3::Y * 1.96, top + inward * 1.48, 0.116, STEEL);
    let p = anchor(i);
    let normal = (inward - Vec3::Y * 0.64 - across * 0.38).normalize();
    let long = normal.cross(Vec3::Y).normalize();
    let up = long.cross(normal);
    m.prism(p, long * 2.92, up * 1.49, normal * 0.36, rgb(NAVY));
    for k in -2..=2 {
        for y in [-0.326, 0.326] {
            let center = p + long * (k as f32 * 0.54) + up * y + normal * 0.21;
            let a = long * 0.235;
            let b = up * 0.266;
            m.quad(
                [
                    center - a - b,
                    center - a + b,
                    center + a + b,
                    center + a - b,
                ],
                normal,
                Vec3::splat(1.6),
                0.,
                LIGHT,
                uvs(0., 0., 1., 1.),
            );
        }
    }
    lit(
        m,
        p + up * 0.67 + normal * 0.192,
        vec3(0.16, 0.08, 0.16),
        ICE,
    );
    lit(m, point + Vec3::Y * 1.66, vec3(0.87, 0.10, 0.87), ICE);
}
fn window(m: &mut Mesh, p: Vec3, w: Vec3, h: f32, col: u32) {
    let y = Vec3::Y * h * 0.5;
    let a = w * 0.5;
    m.face(
        [p - a - y, p + a - y, p + a + y, p - a + y],
        rgb(col),
        WINDOW,
    );
}
pub(crate) fn building(m: &mut Mesh, p: Vec3, width: f32, h: f32, seed: usize, detail: bool) {
    let start = m.v.len();
    let stone = [0xdbbf99, 0xf3dbba, 0xb98973, 0xc3b7a5, 0xd4a180][seed % 5];
    let span = width * 0.82;
    let eave = p + Vec3::Y * h;
    m.block(
        p + Vec3::Y * (0.5 * h - 5.),
        vec3(width, h + 10., span),
        stone,
    );
    let rise = width * (0.157 + (seed % 7) as f32 * 0.024);
    for side in [-1., 1.] {
        let dx = 0.5 * width + 0.63;
        m.prism(
            eave + vec3(side * dx * 0.5, rise * 0.5, 0.),
            vec3(dx, -side * rise, 0.),
            vec3(0., 0.58, 0.),
            Vec3::Z * (span + 1.25),
            rgb(SNOWCAP),
        );
        if detail {
            // Überstehender verschneiter Dachstuhl mit dunkler Traufe.
            m.prism(
                eave + vec3(side * dx * 0.5, rise * 0.5 - 0.42, 0.),
                vec3(dx, -side * rise, 0.),
                vec3(0., 0.38, 0.),
                Vec3::Z * (span + 1.),
                rgb(0x653c32),
            );
            m.block(
                eave + vec3(side * (width * 0.5 - 0.27), -h * 0.5, 0.),
                vec3(0.48, h, span + 0.29),
                0xebe0cb,
            );
            m.block(
                eave + vec3(0., -0.3, side * span * 0.5),
                vec3(width + 0.49, 0.35, 0.47),
                0x794634,
            );
        }
        let pt = eave + Vec3::Z * side * (span * 0.5);
        let b = Vec3::X * width * 0.5;
        m.face(
            [
                pt - b,
                pt + b,
                pt + Vec3::Y * rise + Vec3::X * 0.01,
                pt + Vec3::Y * rise,
            ],
            rgb(0x754836),
            BLOCK,
        );
    }
    if detail {
        m.block(eave + vec3(2.4, 1.67, -1.), vec3(1., 4.7, 1.26), stone);
        m.block(eave + vec3(2.4, 4., -1.), vec3(1.36, 0.28, 1.54), NAVY);
    }
    for v in &mut m.v[start..] {
        v.kind = BLOCK;
    }
    for j in 0..(h / 3.) as usize {
        let c = eave - Vec3::Y * (1.9 + 3.0 * j as f32);
        for side in [-1., 1.] {
            for k in 0..4 {
                let b = (k as f32 - 1.5) * width * 0.219;
                let id = (seed * 177 + j * 29 + k * 13 + if side < 0. { 11 } else { 0 }) % 19;
                let color = [0xffbd62, 0xffdca5, 0xe68c47, 0xffe7be][id % 4];
                let front = c + vec3(b, 0., side * (span * 0.5 + 0.036));
                if detail {
                    let i = m.v.len();
                    m.block(front, vec3(1.68, 1.96, 0.105), 0x2a2633);
                    let shutter = [0x773627, 0x235341, 0x345268, 0x75463a][seed % 4];
                    for sign in [-1., 1.] {
                        m.block(
                            front + vec3(1.09 * sign, 0., 0.),
                            vec3(0.52, 1.88, 0.14),
                            shutter,
                        );
                    }
                    m.block(front + vec3(0., -1., 0.), vec3(1.92, 0.135, 0.43), SNOWCAP);
                    for v in &mut m.v[i..] {
                        v.kind = BLOCK;
                    }
                }
                if id % 5 < 3 {
                    window(
                        m,
                        front + Vec3::Z * side * 0.074,
                        Vec3::X * 1.19,
                        1.58,
                        color,
                    );
                }
                if (id + 5) % 7 < 3 {
                    window(
                        m,
                        c + vec3(side * (width * 0.5 + 0.05), 0., b * 0.82),
                        Vec3::Z * 1.04,
                        1.44,
                        color,
                    );
                }
            }
        }
        if detail && (j + seed) % 2 == 1 {
            for b in 0..=23 {
                m.block(
                    c + vec3((b as f32 / 23. - 0.5) * width, -0.73, span * 0.5 + 1.35),
                    vec3(0.19, 0.74, 0.22),
                    0x6a483d,
                );
            }
            m.block(
                c + vec3(0., -1.12, span * 0.5 + 0.65),
                vec3(width + 0.1, 0.24, 1.45),
                0x482e2b,
            );
            m.block(
                c + vec3(0., -0.77, span * 0.5 + 1.32),
                vec3(width + 0.1, 0.14, 0.16),
                0x654332,
            );
            m.block(
                c + vec3(0., -0.43, span * 0.5 + 1.32),
                vec3(width + 0.16, 0.13, 0.205),
                SNOWCAP,
            );
        }
    }
    let angle = if detail { 0.037 } else { 0.104 } * ((seed % 15) as f32 - 7.);
    let rot = glam::Quat::from_rotation_y(angle);
    for v in &mut m.v[start..] {
        v.p = p + rot * (v.p - p);
        v.n = rot * v.n;
    }
}
// Vereinfachte Häuser auf dem Talboden, dauerhaft sichtbar bis zum Ziel.
pub fn town(m: &mut Mesh) {
    for j in 0..25 {
        for k in 0..52 {
            let seed = ((j * 52 + k + 1) as u32)
                .wrapping_mul(2654435761)
                .rotate_left(14) as usize;
            if seed.is_multiple_of(3) {
                continue;
            }
            let x = -1900. + k as f32 * 35. + (seed % 19) as f32;
            let z = -1870. + j as f32 * 32. + (seed % 17) as f32;
            let y = crate::streif::lidar(x, z);
            if crate::geometry::downhill::in_runout(vec3(x, y, z), 16.)
                || y > -984.
                || (x + 750.).hypot(z + 1046.) < 159.
                || (x > -758. && z > -1140.)
            {
                continue;
            }
            building(
                m,
                vec3(x, y, z),
                13. + (seed % 7) as f32,
                6. + (seed % 8) as f32 * 1.74,
                seed,
                false,
            );
        }
    }
}
fn clock_tower(m: &mut Mesh) {
    let p = vec3(14., -8., -78.);
    let stone = 0xbbaa8f;
    m.block(p + Vec3::Y * 15., vec3(7.7, 35., 7.7), stone);
    for x in [-3.61, 3.61] {
        for z in [-3.61, 3.61] {
            m.block(p + vec3(x, 16., z), vec3(0.62, 32., 0.62), 0xeedbc9);
        }
    }
    for y in [7.6, 12.6, 17.6] {
        for x in [-0.74, 0.74] {
            window(m, p + vec3(x, y, 3.89), Vec3::X * 0.48, 1.9, 0xffcb66);
        }
    }
    for level in [5.1, 15.2, 19.9, 25.9, 31.9] {
        m.block(p + Vec3::Y * level, vec3(8.15, 0.44, 8.15), 0x534038);
        m.block(
            p + Vec3::Y * (level + 0.26),
            vec3(8.17, 0.13, 8.17),
            SNOWCAP,
        );
    }
    for side in [-1., 1.] {
        for x in [-1.52, 0., 1.52] {
            let b = p + vec3(x, 28.96, side * 3.87);
            window(m, b, Vec3::X * 0.82, 3.48, 0xffba57);
            window(
                m,
                p + vec3(side * 3.87, 28.96, x),
                Vec3::Z * 0.82,
                3.48,
                AMBER,
            );
        }
    }
    let clock = p + vec3(0., 22.93, 3.94);
    for i in 0..32 {
        let at = |j: i32| {
            let a = j as f32 * std::f32::consts::TAU / 32.;
            clock + vec3(a.cos(), a.sin(), 0.) * 2.38
        };
        m.face([at(i), at(i + 1), clock, clock], rgb(0xffdf8d), LIGHT);
    }
    for i in 0..12 {
        let a = i as f32 * std::f32::consts::TAU / 12.;
        let ray = vec3(a.cos(), a.sin(), 0.);
        let at = clock + Vec3::Z * 0.067;
        m.beam(at + ray * 1.86, at + ray * 2.23, 0.124, NAVY);
    }
    m.beam(
        clock + Vec3::Z * 0.13,
        clock + vec3(0.79, 1.63, 0.13),
        0.196,
        NAVY,
    );
    m.beam(
        clock + Vec3::Z * 0.13,
        clock + vec3(-1.05, 0.5, 0.13),
        0.228,
        NAVY,
    );
    let roof = p + Vec3::Y * 32.25;
    for i in 0..4 {
        let point = |j: usize| {
            roof + [
                vec3(4.55, 0., 4.55),
                vec3(-4.55, 0., 4.55),
                vec3(-4.55, 0., -4.55),
                vec3(4.55, 0., -4.55),
            ][j % 4]
        };
        let tip = roof + Vec3::Y * 13.;
        m.face(
            [point(i), point(i + 1), tip, tip],
            rgb(if i % 2 == 0 { 0x406474 } else { 0xbecfe0 }),
            BLOCK,
        );
        m.beam(point(i), tip, 0.14, SNOWCAP);
    }
    lit(m, roof + Vec3::Y * 13.4, vec3(0.24, 1.8, 0.24), AMBER);
}
fn square(m: &mut Mesh) {
    for (i, (x, z, h)) in [
        (-44., -52., 11.),
        (-25., -63., 14.),
        (-10., -88., 17.),
        (4., -58., 9.),
        (24., -62., 12.),
        (41., -49., 15.),
        (-29., -95., 16.),
        (31., -102., 19.),
    ]
    .iter()
    .copied()
    .enumerate()
    {
        building(m, vec3(x, -4., z), 13.8, h, i + 31, true);
    }
    clock_tower(m);
    for i in -3..=3 {
        let p = vec3(i as f32 * 5.68, -3.3, -32.);
        m.block(p, vec3(5.7, 6., 0.43), NAVY);
        panel(
            m,
            p + vec3(0., 2.14, 0.236),
            Vec3::X * 5.61,
            1.42,
            if i % 2 == 0 { 25 } else { 0 },
            BLUE,
        );
        lit(m, p + Vec3::Y * 3.05, vec3(5.7, 0.09, 0.39), ICE);
    }
}
fn arch(m: &mut Mesh, s: f32) {
    let x = half_width(s) + 1.4;
    for side in [-1., 1.] {
        let a = Vec3::X * side * x;
        m.block(a + Vec3::Y * 0.6, vec3(1.73, 9.3, 1.75), NAVY);
        for j in 0..4 {
            let y = 1.6 + j as f32 * 0.74;
            lit(
                m,
                a + vec3(0., y, 0.89),
                vec3(1.74, 0.187, 0.053),
                if j == 0 { AMBER } else { ICE },
            );
        }
        flag(m, a + Vec3::Y * 6.8, side, 3.4);
    }
    m.block(Vec3::Y * 6.16, vec3(x * 2. + 2.11, 2.1, 1.55), NAVY);
    panel(m, vec3(0., 6.16, 0.785), Vec3::X * 9.24, 2.09, 27, BLUE);
    for side in [-1., 1.] {
        panel(
            m,
            vec3(side * (x + 5.68) * 0.5, 6.16, 0.789),
            Vec3::X * (x - 3.63),
            2.08,
            25,
            NAVY,
        );
    }
    for y in [5.052, 7.27] {
        lit(m, Vec3::Y * y, vec3(2. * x + 2.17, 0.105, 1.65), ICE);
    }
}
pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    for i in 0..=92 {
        if here(lamp(i).0) {
            mast(m, i);
        }
    }
    if here(1989.) {
        place(m, 1989., |m| arch(m, 1989.));
    }
    // Die Ortskulisse beginnt hinter der Rückwand des Zielauslaufs.
    let backdrop = length() + 72.;
    if here(backdrop) {
        place(m, backdrop, square);
    }
    for (i, s) in [
        1864., 1931., 2014., 2027., 3170., 3183., 3196., 3209., 3222., 3235., 3259., 3272.,
    ]
    .iter()
    .copied()
    .enumerate()
    {
        if !here(s) {
            continue;
        }
        for side in [-1., 1.] {
            if (i < 2 && side > 0.) || ((2..4).contains(&i) && side < 0.) {
                continue;
            }
            place(m, s, |m| {
                stand(m, s, side, i + if side > 0. { 100 } else { 51 })
            });
        }
    }
    for (s, row) in [(180., 29), (1435., 28), (1841., 30), (2601., 31)] {
        if !here(s) {
            continue;
        }
        place(m, s, |m| {
            for side in [-1., 1.] {
                let p = vec3(side * (half_width(s) + 3.62), 3.7, 0.);
                m.block(p, vec3(4.75, 1.3, 0.244), NAVY);
                panel(m, p + Vec3::Z * 0.133, Vec3::X * 4.68, 1.25, row, BLUE);
                lit(m, p + Vec3::Y * 0.69, vec3(4.81, 0.07, 0.28), ICE);
                for k in [-1., 1.] {
                    m.block(p + vec3(k * 1.69, -3.71, 0.), vec3(0.16, 6.2, 0.155), STEEL);
                }
            }
        });
    }
    for s in [
        26., 122., 215., 428., 773., 961., 1213., 1560., 1799., 1915., 1973., 2002., 2175., 2278.,
        2403., 2580., 2711., 2918., 3081., 3116., 3157., 3245.,
    ] {
        if here(s) {
            place(m, s, |m| {
                for side in [-1., 1.] {
                    let x = (half_width(s) + 1.06) * side;
                    flag(m, vec3(x, x * frame(s).bank, 0.), side, 4.57);
                }
            });
        }
    }
}
