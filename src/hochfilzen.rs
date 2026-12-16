//! Verkürzte Stadionrunde im Pillerseetal. Alle Abstände sind Meter entlang der Mittellinie.
use crate::geometry::{rgb, uvs, Mesh, Vertex, LOGO, MARK, SNOW, TREE};
use glam::{vec2, vec3, Vec2, Vec3};
use std::f32::consts::TAU;
use std::sync::OnceLock;

mod arena;
mod landschaft;
mod strecke;

const RED: u32 = 0xd80d29;
const NAVY: u32 = 0x09224a;
const BLUE: u32 = 0x0053a1;
const ICE: u32 = 0xf5faff;
const STEEL: u32 = 0x304359;

fn logo(m: &mut Mesh, center: Vec3, axis: Vec3, height: f32, row: u32, col: u32) {
    let up = UP * height * 0.5;
    let a = axis * 0.5;
    let v = row as f32 * 0.25;
    m.quad(
        [
            center - a + up,
            center + a + up,
            center + a - up,
            center - a - up,
        ],
        axis.cross(UP).normalize(),
        rgb(col),
        0.,
        LOGO,
        uvs(0.002, v + 0.001, 0.998, v + 0.249),
    );
}

pub const LAP: f32 = 700.;
pub const PENALTY: f32 = 80.;
const RADIUS: f32 = PENALTY / TAU;
const UP: Vec3 = Vec3::Y;

pub const DISC_RADIUS: f32 = 0.162;

pub fn mat(id: u8) -> Vec3 {
    vec3(15., 0.02, 23. + 2.6 * id as f32)
}

pub fn disc(id: u8, j: u8) -> Vec3 {
    vec3(26., 1.6, mat(id).z + (j as f32 - 2.) * 0.435)
}

const COURSE: [Vec3; 21] = [
    vec3(0., 0., 0.),
    vec3(0., 0., -38.),
    vec3(0., 0., -78.),
    vec3(17., 2., -109.),
    vec3(59., 7., -115.),
    vec3(91., 12., -82.),
    vec3(133., 15., -75.),
    vec3(162., 18., -116.),
    vec3(204., 21., -108.),
    vec3(225., 20., -72.),
    vec3(203., 17., -36.),
    vec3(150., 13., -24.),
    vec3(133., 9., 10.),
    vec3(163., 6., 47.),
    vec3(181., 4., 91.),
    vec3(143., 4., 124.),
    vec3(94., 10., 106.),
    vec3(58., 7., 128.),
    vec3(14., 2., 111.),
    vec3(0., 0., 78.),
    vec3(0., 0., 38.),
];

// Periodischer kubischer B-Spline mit stetiger Krümmung am Rundenwechsel.
fn spline(t: f32) -> Vec3 {
    let n = COURSE.len();
    let i = t as usize;
    let u = t.fract();
    let v = 1. - u;
    let w = u * v;
    (COURSE[(i + n - 1) % n] * v.powi(3)
        + COURSE[i % n] * (1. + 3. * v + 3. * w * v)
        + COURSE[(i + 1) % n] * (1. + 3. * u + 3. * w * u)
        + COURSE[(i + 2) % n] * u.powi(3))
        / 6.
}

const SAMPLES: usize = LAP as usize * 4;
fn centre(s: f32) -> Vec3 {
    static TABLE: OnceLock<Vec<Vec3>> = OnceLock::new();
    let samples = TABLE.get_or_init(|| {
        // Nach Bogenlänge abtasten, damit ein Meter Vortrieb auch in den Kehren gilt.
        let mut path = vec![(0., spline(0.))];
        for i in 1..=128 * COURSE.len() {
            let p = spline(i as f32 / 128.);
            let &(s, last) = path.last().unwrap();
            path.push((s + p.distance(last), p));
        }
        let scale = LAP / path.last().unwrap().0;
        let mut i = 1;
        (0..=SAMPLES)
            .map(|k| {
                let at = k as f32 * 0.25 / scale;
                while i + 1 < path.len() && path[i].0 < at {
                    i += 1;
                }
                let (a, p) = path[i - 1];
                let (b, q) = path[i];
                p.lerp(q, (at - a) / (b - a)) * scale
            })
            .collect()
    });
    let t = s.rem_euclid(LAP) * 4.;
    let i = t as usize % SAMPLES;
    samples[i].lerp(samples[i + 1], t.fract())
}

fn smooth(t: f32) -> f32 {
    let u = t.clamp(0., 1.);
    u * u * (3. - 2. * u)
}

fn tangent(s: f32) -> Vec3 {
    (centre(s + 0.4) - centre(s - 0.4)).normalize()
}

fn offset(s: f32, lateral: f32) -> Vec3 {
    let f = tangent(s);
    let right = f.cross(UP).normalize();
    let bend = (tangent(s + 2.) - tangent(s - 2.)).dot(right) * 0.25;
    let side = right - UP * (bend * 1.65).clamp(-0.063, 0.063);
    centre(s) + side * lateral
}

pub fn pose(s: f32, penalty: bool, lateral: f32) -> (Vec3, Vec3) {
    if penalty {
        let (sin, cos) = (s.rem_euclid(PENALTY) / RADIUS).sin_cos();
        return (
            vec3(
                RADIUS - (RADIUS - lateral) * cos,
                0.,
                -(RADIUS - lateral) * sin,
            ),
            vec3(sin, 0., -cos),
        );
    }
    let dir = if lateral == 0. {
        tangent(s)
    } else {
        (offset(s + 0.24, lateral) - offset(s - 0.24, lateral)).normalize()
    };
    (offset(s, lateral), dir)
}

pub fn grade(s: f32, penalty: bool) -> f32 {
    if penalty {
        0.
    } else {
        tangent(s).y
    }
}

pub fn section(s: f32) -> &'static str {
    match s.rem_euclid(LAP) as i32 {
        0..=54 => "Stadionausfahrt",
        55..=174 => "Waldanstieg",
        175..=249 => "Panoramaterrasse",
        250..=322 => "Steinbergkurve",
        323..=419 => "Waldabfahrt",
        420..=492 => "Dorfkehre",
        493..=549 => "Schlussanstieg",
        550..=629 => "Stadionkurve",
        _ => "Zielgerade",
    }
}

fn stadium_distance(s: f32) -> f32 {
    ((s + LAP * 0.5).rem_euclid(LAP) - LAP * 0.5).abs()
}
fn width(s: f32) -> f32 {
    5.55 + 1.95 * smooth((77. - stadium_distance(s)) / 24.)
}

fn snow(s: f32, x: f32) -> Vec3 {
    let mut p = offset(s, x);
    let d = (x.abs() - width(s)).max(0.);
    let outside = smooth((stadium_distance(s) - 44.) * 0.06);
    let drift = 0.36 + 0.14 * (s * 0.27 + x).sin() + 0.057 * (s * 0.93 - x).cos();
    p.y += smooth(d / 1.65) * outside * drift;
    // Nach der letzten Kurve geht die rechte Schulter in den ebenen Stadionvorplatz über.
    p.y *= 1. - smooth((p.x + 5.) / 5.) * smooth((58. - p.z.abs()) / 9.) * smooth(p.z / 8.);
    p.y -= smooth((d - 2.25) / 3.3) * 2.6;
    p
}

fn join_grid(m: &mut Mesh, id: u32, stride: u32) {
    let b = id - stride;
    m.i.extend([b - 1, b, id, b - 1, id, id - 1]);
}

fn trail(m: &mut Mesh) {
    let shoulders = [0., 0.38, 0.83, 1.3, 1.85, 2.52, 3.55, 5.55];
    let row = 2 * shoulders.len() + 11;
    for k in 0..=LAP as usize * 2 {
        let s = k as f32 * 0.5;
        let w = width(s);
        let xs = shoulders
            .iter()
            .rev()
            .map(|d| -w - d)
            .chain((-5..=5).map(|i| w * i as f32 / 6.))
            .chain(shoulders.iter().map(|d| w + d));
        for (i, x) in xs.enumerate() {
            let p = snow(s, x);
            let across = snow(s, x + 0.12) - snow(s, x - 0.12);
            let along = snow(s + 0.24, x) - snow(s - 0.24, x);
            // Die Strafrunde liegt auf derselben planierten Fläche wie die Zielgerade.
            let junction = smooth((24. - s.min(LAP - s - 29.)) / 5.) * smooth(x / w);
            let id = m.v.len() as u32;
            m.v.push(Vertex {
                p,
                n: across.cross(along).normalize(),
                col: [0., 0.07, 1., w + 1.08 + 3. * junction],
                uv: vec2(x, s),
                kind: SNOW,
            });
            if i > 0 && k > 0 {
                join_grid(m, id, row as u32);
            }
        }
    }
    // Identische Stützpunkte an der Naht, getrennte Texturkoordinaten am Rundenschluss.
    for (start, rows) in [(LAP - 53., 106), (0., 48)] {
        for i in 0..=rows {
            let s = start + i as f32 * 0.5;
            let x = width(s) + 1.85;
            let seam = snow(s, x);
            for j in 0..=12 {
                let dx = j as f32 * 2.;
                let boundary = j == 12 || s == LAP - 53. || s == 24.;
                let p = if j == 0 {
                    seam
                } else {
                    vec3(seam.x + dx, if boundary { -0.33 } else { 0. }, seam.z)
                };
                let id = m.v.len() as u32;
                m.v.push(Vertex {
                    p,
                    n: UP,
                    col: [0., 0.07, 1., 60.],
                    uv: vec2(x + dx, s),
                    kind: SNOW,
                });
                if i > 0 && j > 0 {
                    join_grid(m, id, 13);
                }
            }
        }
    }
}

struct Rand(u32);
impl Rand {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16777216.
    }
}

pub fn build(m: &mut Mesh) {
    landschaft::build(m);
    trail(m);
    strecke::build(m);
    arena::build(m);
}
