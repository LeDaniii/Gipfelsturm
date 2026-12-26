//! Kandahar 2 am Kreuzjoch. Blaue Rauten, Zuschauer und die Kreuzeckbahn.
use crate::{
    geometry::*,
    race::*,
    saslong::{panel, place, stand},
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
        flags::mast(m, a + Vec3::Y * 6.97, 3.8);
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

// Durchgehende Achse vom Plateau zur Talstation. Die beiden mittleren
// Stützen sind kartiert, die Anfahrten an das Kreuzjoch-DGM angepasst.
const AXIS: [Vec3; 7] = [
    Vec3::new(-192., -38., 1000.),
    Vec3::new(-198., -43., 955.),
    Vec3::new(-256., -331., 545.),
    Vec3::new(-311., -436., 153.),
    Vec3::new(-398., -695., -465.),
    Vec3::new(-487., -910., -1065.),
    Vec3::new(-498., -919., -1140.),
];
const SAG: [f32; AXIS.len() - 1] = [0.5, 8., 6., 18., 13., 0.7];
const GAUGE: f32 = 3.86;

fn right(i: usize) -> Vec3 {
    let dir = AXIS[(i + 1).min(AXIS.len() - 1)] - AXIS[i.saturating_sub(1)];
    dir.cross(Vec3::Y).normalize()
}

fn rope(field: usize, side: f32) -> crate::alpen::Cable {
    let pin = |i: usize| AXIS[i] + right(i) * (side * GAUGE);
    crate::alpen::Cable {
        a: pin(field),
        b: pin(field + 1),
        sag: SAG[field],
    }
}
fn tower(m: &mut Mesh, i: usize) {
    let top = AXIS[i];
    let across = right(i);
    let back = across.cross(Vec3::Y);
    for s in [-1., 1.] {
        for t in [-1., 1.] {
            let at = |y: f32, side: f32| {
                top + across * (s * (1.16 + y * 0.061) * side) - Vec3::Y * y
                    + back * (t * (1.21 + y * 0.041))
            };
            m.beam(at(0., 1.), at(34., 1.), 0.32, STEEL);
            for k in 0..8 {
                let y = k as f32 * 4.;
                m.beam(at(y, 1.), at(y + 4., -1.), 0.131, SILVER);
                m.beam(at(y, 1.), at(y, -1.), 0.16, STEEL);
            }
            let foot = at(34., 1.);
            let base = foot.with_y(crate::streif::lidar(foot.x, foot.z));
            if base.y < foot.y + 1. {
                m.beam(foot + Vec3::Y, base - Vec3::Y * 4., 0.37, STEEL);
            }
            m.block(base - Vec3::Y * 2., vec3(1.55, 5.4, 1.43), SILVER);
        }
        let hub = top + across * (s * GAUGE);
        m.beam(top - Vec3::Y * 5., hub - Vec3::Y * 0.8, 0.455, STEEL);
        m.prism(
            hub - Vec3::Y * 0.36,
            across * 1.16,
            Vec3::Y * 0.58,
            back * 3.16,
            rgb(STEEL),
        );
    }
    m.prism(
        top - Vec3::Y * 0.75,
        across * 10.,
        Vec3::Y * 0.6,
        back * 2.,
        rgb(STEEL),
    );
    m.prism(
        top - Vec3::Y * 0.37,
        across * 10.06,
        Vec3::Y * 0.18,
        back * 2.09,
        rgb(WHITE),
    );
    panel(
        m,
        top - Vec3::Y * 1.48 + back * 1.18,
        across * 6.19,
        1.47,
        38,
        BLUE,
    );
}

fn gondola(m: &mut Mesh, p: Vec3, side: f32, t: f32, detailed: bool) {
    let first = m.v.len();
    let paint = if side > 0. { 0xd5232b } else { 0x0075c9 };
    if detailed {
        let elbow = p + vec3(side * 1.39, -0.07, 0.);
        let joint = elbow - Vec3::Y * 1.32;
        m.beam(p, elbow, 0.19, INK);
        m.beam(elbow, joint, 0.20, STEEL);
        for z in [-0.94, 0.94] {
            m.beam(joint, p + vec3(0., -2.40, z), 0.15, STEEL);
            m.block(p + vec3(0., -2.33, z), vec3(0.64, 0.19, 0.38), INK);
        }
    } else {
        m.beam(p, p - Vec3::Y * 2.5, 0.24, STEEL);
    }
    let c = p - Vec3::Y * 3.59;
    m.block(c - Vec3::Y * 0.81, vec3(2.94, 0.88, 3.57), paint);
    m.block(c - Vec3::Y * 1.26, vec3(2.76, 0.18, 3.42), INK);
    let glass = m.v.len();
    m.block(c + Vec3::Y * 0.26, vec3(2.86, 1.36, 3.46), 0x204269);
    for v in &mut m.v[glass..] {
        v.kind = 25.;
        v.col[3] = 0.91;
    }
    if detailed {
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

// Feste Abstände in Metern über alle Spannfelder hinweg. Die Gegenrichtung
// ist um einen halben Kabinenabstand versetzt, die Wende liegt in der Haube.
fn cabins(time: f32, mut place: impl FnMut(crate::alpen::Cable, f32, f32)) {
    const COUNT: usize = 16;
    let lengths: [f32; SAG.len()] = std::array::from_fn(|i| AXIS[i].distance(AXIS[i + 1]));
    let spacing = lengths.iter().sum::<f32>() / COUNT as f32;
    for side in [-1., 1.] {
        let phase = (0.25 + side * time * 6.4 / spacing).rem_euclid(1.);
        let mut field = 0;
        let mut start = 0.;
        for i in 0..COUNT {
            let at = (i as f32 + phase) * spacing;
            while field + 1 < lengths.len() && at >= start + lengths[field] {
                start += lengths[field];
                field += 1;
            }
            place(
                rope(field, side),
                ((at - start) / lengths[field]).min(1.),
                side,
            );
        }
    }
}

pub fn cableway(m: &mut Mesh, s: f32, time: f32) {
    let eye = track(s, 0.);
    cabins(time, |cable, along, side| {
        // Auch jenseits der Querung bleibt die komplette Bahn in Bewegung.
        let p = cable.grip(m, along);
        gondola(m, p, side, time, p.distance_squared(eye) < 340. * 340.);
    });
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
        if i % 4 == 0 {
            flags::mast(m, p + vec3(0., 5.49, -1.18), 4.13);
        }
    }
    m.block(base + vec3(0., 4.55, 7.16), vec3(38.45, 0.68, 0.47), WHITE);
    diamonds(m, base + vec3(0., 4.55, 7.41), 38.4, 0.65, 46);
}

pub const PANORAMA: &[u8; 640 * 520 * 2] = include_bytes!("../art/kandahar/Werdenfels.dgm");

// Aus den Grundrissen abgeleitete Häuser im Tal. Das Fernmodell bleibt auch
// außerhalb der aktuell geladenen Pistenabschnitte im Blick.
pub fn valley(m: &mut Mesh) {
    // Die Bahn bleibt als Ganzes sichtbar, auch außerhalb der Pistenabschnitte.
    for (i, next) in [(0, 1), (AXIS.len() - 1, AXIS.len() - 2)] {
        let center = AXIS[i];
        let outward = (center - AXIS[next]).with_y(0.).normalize();
        crate::alpen::terminal(
            m,
            center,
            outward,
            GAUGE,
            crate::streif::lidar(center.x, center.z),
        );
    }
    for i in 1..AXIS.len() - 1 {
        tower(m, i);
    }
    for field in 0..SAG.len() {
        for side in [-1., 1.] {
            rope(field, side).draw(m);
        }
    }
    let data = include_str!("../art/kandahar/Tal.csv");
    for (i, line) in data.lines().skip(1).enumerate() {
        // Der Grundriss der Talstation ist durch das Stationsmodell ersetzt.
        if line.ends_with(",36781976") {
            continue;
        }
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kreuzeckbahn_reaches_both_stations_and_clears_the_mountain() {
        crate::course::Track::Kandahar.during(|| {
            for side in [-1., 1.] {
                for field in 0..SAG.len() {
                    let span = rope(field, side);
                    if field > 0 {
                        assert_eq!(span.a, rope(field - 1, side).b);
                    }
                    for step in 0..=700 {
                        let p = span.at(step as f32 / 700.);
                        assert!(p.y - crate::streif::lidar(p.x, p.z) > 8., "{field} {p:?}");
                    }
                }
            }
        });
    }

    #[test]
    fn kreuzeckbahn_has_no_missing_cabins_on_either_strand() {
        for t in 0..=420 {
            let mut count = [0; 2];
            cabins(t as f32, |_, along, side| {
                assert!((0. ..=1.).contains(&along));
                count[usize::from(side > 0.)] += 1;
            });
            assert_eq!(count, [16, 16]);
        }
    }
}
