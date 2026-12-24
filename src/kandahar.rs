//! Kandahar 2 am Kreuzjoch. Blaue Rauten, Zuschauer und die Kreuzeckbahn.
use crate::{
    geometry::*,
    race::*,
    saslong::{flag, panel, place, stand},
};
use glam::{vec3, Quat, Vec3};

const SKY: u32 = 0x008cd7;
const BLUE: u32 = 0x03569d;
const INK: u32 = 0x0b2542;
const SILVER: u32 = 0x93a4b5;
const STEEL: u32 = 0x4c5a68;
const WHITE: u32 = 0xf5faff;
const GOLD: u32 = 0xffbc26;

fn diamonds(m: &mut Mesh, origin: Vec3, w: f32, h: f32, n: usize) {
    let a = w / n as f32;
    for j in 0..n {
        let c = origin + Vec3::X * ((j as f32 + 0.5) * a - w * 0.5);
        let p = vec3(-a * 0.21, h * 0.5, 0.);
        let q = Vec3::X * (a * 0.48);
        m.face([c - q, c - p, c + q, c + p], rgb(SKY), 0.);
    }
}

// Das Portal sitzt vor der Geländekante. Die Durchfahrt bleibt über die volle Pistenbreite frei.
fn arch(m: &mut Mesh, s: f32) {
    let x = half_width(s) + 1.55;
    for side in [-1., 1.] {
        let a = Vec3::X * side * x;
        for sign in [-1., 1.] {
            m.block(a + vec3(sign * 0.64, 1.3, 0.), vec3(0.23, 11., 1.16), STEEL);
        }
        m.block(a + Vec3::Y * 0.57, vec3(1.86, 8.36, 1.81), BLUE);
        for (i, c) in [0x11151c, 0xdc1530, 0xffcb22].into_iter().enumerate() {
            m.block(
                a + vec3(0., 3.85 - i as f32 * 0.24, 0.),
                vec3(1.91, 0.235, 1.84),
                c,
            );
        }
        flag(m, a + Vec3::Y * 6.97, side, 3.8);
        for k in 0..6 {
            let u = k as f32;
            let p = a + vec3(side * 0.74, 2.1 - u * 0.17, 0.4);
            m.beam(p, p + vec3(side * 1.94, -4.32, 2.53 - u), 0.11, STEEL);
        }
    }
    let beam = Vec3::Y * 6.14;
    m.block(beam, vec3(x * 2. + 2.06, 2.58, 1.52), INK);
    for side in [-1., 1.] {
        let d = side * (x + 5.33) * 0.5;
        panel(
            m,
            beam + vec3(d, 0., 0.776),
            Vec3::X * (x - 3.45),
            2.28,
            36,
            BLUE,
        );
    }
    panel(m, beam + Vec3::Z * 0.79, Vec3::X * 9.1, 2.37, 35, INK);
    m.block(beam + Vec3::Y * 1.41, vec3(x * 2. + 2.15, 0.4, 1.66), WHITE);
    diamonds(m, beam + vec3(0., 1.41, 0.842), x * 2. + 2., 0.4, 44);
    m.block(
        beam - Vec3::Y * 1.33,
        vec3(x * 2. + 2.14, 0.135, 1.72),
        GOLD,
    );
}

// Die beiden unteren Seilfelder folgen den kartierten Stützen. Höhen und Durchhang sind für das Spiel gesetzt.
const POLES: [Vec3; 3] = [
    Vec3::new(-311., -436., 153.),
    Vec3::new(-398., -695., -465.),
    Vec3::new(-496., -921., -1129.),
];
fn rope(u: f32, side: f32) -> Vec3 {
    let j = if u < 1. { 0 } else { 1 };
    let t = u - j as f32;
    let sag = if j == 0 { 18. } else { 13. };
    POLES[j].lerp(POLES[j + 1], t) + vec3(side * 3.86, -4. * sag * t * (1. - t), 0.)
}
fn tower(m: &mut Mesh, top: Vec3) {
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let at = |y: f32, side: f32| {
                top + vec3(s * (1.16 + y * 0.061) * side, -y, t * (1.21 + y * 0.041))
            };
            m.beam(at(0., 1.), at(34., 1.), 0.32, STEEL);
            for k in 0..8 {
                let y = k as f32 * 4.;
                m.beam(at(y, 1.), at(y + 4., -1.), 0.131, SILVER);
                m.beam(at(y, 1.), at(y, -1.), 0.16, STEEL);
            }
            m.block(at(29., 1.), vec3(1.55, 9., 1.43), SILVER);
        }
        m.beam(
            top + vec3(0., -5., 0.),
            top + vec3(s * 4., -0.8, 0.),
            0.455,
            STEEL,
        );
        m.block(
            top + vec3(s * 3.86, -0.36, 0.),
            vec3(1.16, 0.58, 3.16),
            STEEL,
        );
    }
    m.block(top - Vec3::Y * 0.75, vec3(10., 0.6, 2.), STEEL);
    m.block(top - Vec3::Y * 0.37, vec3(10.06, 0.18, 2.09), WHITE);
    panel(
        m,
        top + vec3(0., -1.48, 1.18),
        Vec3::X * 6.19,
        1.47,
        38,
        BLUE,
    );
}

fn gondola(m: &mut Mesh, p: Vec3, side: f32, t: f32) {
    let first = m.v.len();
    let paint = if side > 0. { 0xd5232b } else { 0x0075c9 };
    m.block(p, vec3(0.45, 0.32, 1.69), INK);
    m.beam(p, p + vec3(0.18, -2.36, 0.), 0.18, STEEL);
    m.beam(
        p + vec3(0., -1.56, 0.),
        p + vec3(0.14, -2.36, 1.06),
        0.09,
        STEEL,
    );
    let c = p - Vec3::Y * 3.59;
    m.block(c - Vec3::Y * 0.81, vec3(2.94, 0.88, 3.57), paint);
    m.block(c - Vec3::Y * 1.26, vec3(2.76, 0.18, 3.42), INK);
    let glass = m.v.len();
    m.block(c + Vec3::Y * 0.26, vec3(2.86, 1.36, 3.46), 0x204269);
    for v in &mut m.v[glass..] {
        v.kind = 25.;
        v.col[3] = 0.91;
    }
    for s in [-1., 1.] {
        for z in [-1.72, 0., 1.72] {
            m.block(c + vec3(s * 1.43, 0.31, z), vec3(0.084, 1.42, 0.082), INK);
        }
        m.block(c + vec3(0., 0.31, s * 1.74), vec3(0.092, 1.42, 0.08), INK);
        panel(
            m,
            c + vec3(0., -0.81, s * 1.806),
            Vec3::X * s * 2.83,
            0.69,
            33,
            paint,
        );
        panel(
            m,
            c + vec3(s * 1.48, -0.81, 0.),
            -Vec3::Z * s * 3.22,
            0.72,
            32,
            paint,
        );
    }
    m.block(c + Vec3::Y * 1., vec3(3.02, 0.23, 3.68), WHITE);
    m.block(c + Vec3::Y * 1.15, vec3(2.3, 0.2, 2.74), paint);
    let rot =
        Quat::from_rotation_y(0.143) * Quat::from_rotation_z(0.036 * (t * 1.7 + p.z * 0.01).sin());
    for v in &mut m.v[first..] {
        v.p = p + rot * (v.p - p);
        v.n = rot * v.n;
    }
}
pub fn cableway(m: &mut Mesh, s: f32, time: f32) {
    if !(1710. ..=3330.).contains(&s) {
        return;
    }
    let eye = track(s, 0.);
    for side in [-1., 1.] {
        for i in 0..72 {
            let a = rope(i as f32 / 36., side);
            let b = rope((i + 1) as f32 / 36., side);
            if a.distance(eye) < 330. {
                m.beam(a, b, 0.093, INK);
            }
        }
        for i in 0..9 {
            let u = (i as f32 * 0.23 + side * time * 0.0095).rem_euclid(2.07);
            if u > 2. {
                continue;
            }
            let p = rope(u, side);
            if p.distance(eye) < 282. {
                gondola(m, p, side, time);
            }
        }
    }
}

// Holzbalkone und Regieraum der Zeitnahme hinter der Ziellinie.
fn stadium(m: &mut Mesh) {
    let base = vec3(0., -1.6, -53.);
    m.block(base, vec3(36., 9., 10.), 0x83624c);
    m.block(base + Vec3::Y * 4.4, vec3(37.4, 0.54, 11.8), INK);
    for i in -8..=8 {
        let p = base + vec3(i as f32 * 2., 6.2, 0.);
        let first = m.v.len();
        m.block(p, vec3(1.95, 2.95, 9.12), 0x183554);
        for v in &mut m.v[first..] {
            v.kind = 25.;
        }
        m.block(p + vec3(1., 0., 4.67), vec3(0.13, 3.21, 0.34), 0x584232);
    }
    for side in [-1., 1.] {
        m.block(
            base + vec3(side * 9.15, 8.27, 0.),
            vec3(18.45, 0.62, 12.51),
            0x533d33,
        );
        m.block(
            base + vec3(side * 9.15, 8.78, 0.),
            vec3(18.55, 0.46, 12.6),
            WHITE,
        );
        panel(
            m,
            base + vec3(side * 11.87, 7.8, 6.32),
            Vec3::X * 12.02,
            2.28,
            33,
            BLUE,
        );
    }
    panel(
        m,
        base + vec3(0., 7.8, 6.32),
        Vec3::X * 11.68,
        2.28,
        32,
        INK,
    );
    for i in -5..=5 {
        let p = base + vec3(i as f32 * 3.47, 3., 6.8);
        m.block(p, vec3(3.49, 2.17, 0.58), BLUE);
        if i % 2 != 0 {
            flag(m, p + Vec3::Y * 5.49, 1., 4.13);
        }
    }
    m.block(base + vec3(0., 4.55, 7.16), vec3(38.45, 0.68, 0.47), WHITE);
    diamonds(m, base + vec3(0., 4.55, 7.41), 38.4, 0.65, 46);
}

pub const PANORAMA: &[u8; 640 * 520 * 2] = include_bytes!("../art/kandahar/Werdenfels.dgm");

// Aus den Grundrissen abgeleitete Häuser im Tal. Das Fernmodell bleibt auch
// außerhalb der aktuell geladenen Pistenabschnitte im Blick.
pub fn valley(m: &mut Mesh) {
    let data = include_str!("../art/kandahar/Tal.csv");
    for (i, line) in data.lines().skip(1).enumerate() {
        let mut fields = line.split(',');
        let mut next = || fields.next().unwrap().parse::<f32>().unwrap();
        let (x, z, w, d, angle) = (next(), next(), next(), next(), next());
        let index = 2 * ((((z + 9500.) / 25.) as usize) * 640 + ((x + 8000.) / 25.) as usize);
        let y = if x.abs() < 1470. && z.abs() < 1470. {
            crate::streif::lidar(x, z)
        } else {
            u16::from_le_bytes([PANORAMA[index], PANORAMA[index + 1]]) as f32 * 0.1 - 1690.
        };
        let height = (w.min(d) * 0.46 + (i % 5) as f32).clamp(4.5, 13.);
        let first = m.v.len();
        let center = vec3(x, y + height, z);
        if crate::geometry::downhill::in_runout(center, w.hypot(d) * 0.5 + 1.) {
            continue;
        }
        let along = vec3(angle.cos(), 0., -angle.sin());
        let cross = vec3(angle.sin(), 0., angle.cos());
        let wall = rgb([0x957e70, 0xb7aa96, 0x714939, 0x9a8b7b, 0x72594d][i % 5]);
        m.prism(
            center - Vec3::Y * (0.5 * height + 4.),
            along * w,
            Vec3::Y * (height + 8.),
            cross * d,
            wall,
        );
        let rise = Vec3::Y * (d * 0.18).min(4.6);
        for side in [-1., 1.] {
            let b = cross * (d * 0.5 + 0.65) * side;
            let a = along * (w * 0.5 + 0.6);
            let edge = center + b;
            let ridge = center + rise;
            m.quad(
                [edge - a, edge + a, ridge + a, ridge - a],
                (Vec3::Y + cross * side * 0.38).normalize(),
                rgb(WHITE),
                0.,
                43.,
                uvs(0., 0., 1., 1.),
            );
            let gable = center + along * side * (w * 0.5);
            m.face(
                [gable - b, gable + b, gable + rise, gable + rise],
                wall * 0.64,
                43.,
            );
        }
        for v in &mut m.v[first..] {
            v.kind = 43.;
        }
    }
}
pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    for (i, s) in [2190., 2654.].into_iter().enumerate() {
        if here(s) {
            tower(m, POLES[i]);
        }
    }
    if here(2770.) {
        place(m, 2770., |m| arch(m, 2770.));
    }
    // Die Ortskulisse beginnt hinter der Rückwand des Zielauslaufs.
    let backdrop = length() + 60.;
    if here(backdrop) {
        place(m, backdrop, stadium);
    }
    for (i, s) in [
        2103., 2116., 2129., 2701., 2714., 2727., 2740., 2793., 2806., 3193., 3206., 3219., 3232.,
        3245., 3258., 3271., 3284., 3297., 3310., 3323., 3337.,
    ]
    .into_iter()
    .enumerate()
    {
        if !here(s) {
            continue;
        }
        for side in [-1., 1.] {
            if (i < 3 && side < 0.)
                || ((3..7).contains(&i) && side > 0.)
                || ((7..9).contains(&i) && side < 0.)
            {
                continue;
            }
            place(m, s, |m| {
                stand(m, s, side, i + if side < 0. { 71 } else { 117 })
            });
        }
    }
    for (s, row) in [(52., 39), (953., 32), (1943., 37), (2089., 38), (3198., 33)] {
        if !here(s) {
            continue;
        }
        place(m, s, |m| {
            for side in [-1., 1.] {
                let p = vec3(side * (half_width(s) + 3.62), 3.46, 0.);
                m.block(p, vec3(5.1, 1.52, 0.38), INK);
                panel(m, p + Vec3::Z * 0.208, Vec3::X * 4.9, 1.34, row, BLUE);
                for k in [-1., 1.] {
                    m.block(p + vec3(k * 1.94, -4.04, 0.), vec3(0.16, 7.2, 0.155), STEEL);
                }
            }
        });
    }
    for s in [
        24., 84., 135., 287., 345., 533., 715., 836., 995., 1162., 1418., 1582., 1780., 1912.,
        2074., 2176., 2226., 2305., 2526., 2668., 2781., 2852., 2922., 3076., 3164., 3261., 3314.,
    ] {
        if here(s) {
            place(m, s, |m| {
                for side in [-1., 1.] {
                    let x = (half_width(s) + 1.2) * side;
                    flag(m, vec3(x, x * frame(s).bank, 0.), side, 4.59);
                }
            });
        }
    }
}
