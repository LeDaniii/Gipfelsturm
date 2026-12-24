//! Hintere Stehplätze. Die Ringe teilen ihre Eckpunkte, so dass auch mit
//! Handschuhen und Haube nur 68 Punkte pro Person hochgeladen werden.
use crate::geometry::{rgb, Mesh, Vertex};
use glam::{vec2, vec3, Mat3, Vec3};

// Mitte, zwei Halbachsen und Farbe des Querschnitts.
type Ring = (Vec3, Vec3, Vec3, Vec3);
const COAT: [(f32, f32); 4] = [(-1., 1.), (1., 1.), (1., -1.), (-1., -1.)];
const SLIM: [(f32, f32); 3] = [(-1., 0.64), (1., 0.64), (0., -1.)];

fn shape(m: &mut Mesh, corners: &[(f32, f32)], rings: &[Ring], wave: Option<f32>) {
    let n = corners.len() as u32;
    for (j, &(p, x, z, color)) in rings.iter().enumerate() {
        let start = m.v.len() as u32;
        let last = j + 1 == rings.len();
        let tilt = if j == 0 {
            -0.32
        } else if last {
            0.74
        } else {
            0.
        };
        let axis = z.cross(x).normalize();
        for (k, &(u, v)) in corners.iter().enumerate() {
            let radial = x * u + z * v;
            m.v.push(Vertex {
                p: p + radial,
                n: (radial.normalize() + axis * tilt).normalize(),
                col: color.extend(0.035).to_array(),
                kind: if wave.is_some() { 38. } else { 0. },
                uv: vec2(j as f32 * 0.26, wave.unwrap_or(0.)),
            });
            if j != 0 {
                let a = start + k as u32;
                let b = start + (k as u32 + 1) % n;
                m.i.extend([a - n, b - n, b, b, a, a - n]);
            }
        }
        if j == 0 || last {
            for i in 1..n - 1 {
                let k = start + i;
                m.i.extend(if last {
                    [start, k, k + 1]
                } else {
                    [start, k + 1, k]
                });
            }
        }
    }
}

pub(in crate::geometry) fn fan(m: &mut Mesh, p: Vec3, front: Vec3, id: usize) {
    const JACKETS: [u32; 14] = [
        0xb51a32, 0x315271, 0xe9e9dc, 0xc83e27, 0x263646, 0xe6a022, 0x277567, 0x83263d, 0x3574a3,
        0xe1e7ea, 0x4c5b62, 0xcc253c, 0x192f4c, 0x836144,
    ];
    const HATS: [u32; 7] = [
        0xe8ecf1, 0xd52636, 0x253751, 0xf3dfbd, 0xcb1c2a, 0xd89635, 0x457193,
    ];
    let mut seed = (id as u32).wrapping_mul(2654435761).rotate_left(11);
    let mut pick = |limit| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as usize % limit
    };
    let jacket = rgb(JACKETS[pick(JACKETS.len())]);
    let cap = rgb(HATS[pick(HATS.len())]);
    let scarf = if pick(2) == 0 { cap } else { rgb(0xf6ece2) };
    let skin = rgb([0xcc966e, 0xf1ba8c, 0x925c45, 0xeab18b, 0xc68161][pick(5)]);
    let pants = rgb([0x1e2836, 0x272737, 0x3e4650, 0x243b52][pick(4)]);
    let height = 0.89 + pick(166) as f32 * 0.001;
    let width = 0.177 + pick(32) as f32 * 0.001;
    let lean = pick(65) as f32 * 0.001 - 0.032;
    let pose = pick(10);
    let first = m.v.len();
    let (x, y, z) = (Vec3::X, Vec3::Y, Vec3::Z);
    let hip = vec3(lean * 0.5, 0.87, 0.);
    let chest = vec3(lean, 1.36, 0.05);
    let neck = chest + vec3(0., 0.115, 0.025);
    for sign in [-1., 1.] {
        shape(
            m,
            &SLIM,
            &[
                (
                    vec3(sign * 0.136, 0., sign * lean),
                    x * 0.078,
                    z * 0.122,
                    pants * 0.72,
                ),
                (hip + x * sign * 0.095, x * 0.10, z * 0.14, pants),
            ],
            None,
        );
    }
    shape(
        m,
        &COAT,
        &[
            (hip - y * 0.09, x * width, z * 0.123, jacket * 0.72),
            (hip + y * 0.19, x * width * 0.95, z * 0.128, jacket),
            (chest, x * width, z * 0.13, jacket),
            (neck, x * 0.117, z * 0.113, scarf),
        ],
        None,
    );
    let face = neck + z * 0.038;
    shape(
        m,
        &COAT,
        &[
            (face - y * 0.015, x * 0.067, z * 0.084, scarf * 0.68),
            (face + y * 0.13, x * 0.086, z * 0.105, skin),
            (face + y * 0.182, x * 0.097, z * 0.114, cap * 0.78),
            (face + y * 0.292 - z * 0.022, x * 0.059, z * 0.066, cap),
        ],
        None,
    );
    for sign in [-1., 1.] {
        let side = x * sign;
        let shoulder = chest + side * (width - 0.026) - y * 0.022;
        let raised = pose < 2 || (pose == 2 && sign > 0.) || (pose == 3 && sign < 0.);
        let (elbow, wrist) = if raised {
            let open = 0.055 + pick(65) as f32 * 0.001;
            let elbow = shoulder + side * open + y * 0.256 + z * 0.085;
            (elbow, elbow - side * 0.034 + y * 0.243 + z * 0.061)
        } else if pose == 4 {
            (
                shoulder + side * 0.056 - y * 0.10 + z * 0.23,
                neck + side * 0.115 + z * 0.208,
            )
        } else if pose < 8 {
            (
                shoulder + side * 0.06 - y * 0.233 + z * 0.126,
                chest + side * 0.095 - y * 0.101 + z * 0.276,
            )
        } else {
            (
                shoulder + side * 0.066 - y * 0.26,
                hip + side * 0.204 + z * 0.111,
            )
        };
        let upper = (elbow - shoulder).normalize();
        let lower = (wrist - elbow).normalize();
        let a = upper.cross(lower).normalize();
        let b = a.cross(lower);
        shape(
            m,
            &SLIM,
            &[
                (
                    shoulder - upper * 0.046,
                    a * 0.087,
                    a.cross(upper) * 0.10,
                    jacket,
                ),
                (
                    elbow,
                    a * 0.085,
                    a.cross((upper + lower).normalize()) * 0.098,
                    jacket * 0.87,
                ),
                (wrist, a * 0.063, b * 0.08, jacket * 0.71),
                (wrist + lower * 0.122, a * 0.047, b * 0.048, pants),
            ],
            raised.then(|| pick(116) as f32 + 0.67 * sign),
        );
    }
    let facing = Mat3::from_cols(y.cross(front), y, front)
        * Mat3::from_rotation_y(pick(500) as f32 * 0.001 - 0.25);
    for v in &mut m.v[first..] {
        v.p = p + facing * v.p * height;
        v.n = facing * v.n;
    }
}
