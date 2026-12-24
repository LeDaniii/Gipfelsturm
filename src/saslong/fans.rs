//! Zuschauer in lokalen Koordinaten. +Z zeigt zur Piste, der Ursprung liegt
//! zwischen den Schuhen. Die fertigen Figuren gehören zum statischen Streckenmesh.
use crate::geometry::{rgb, uvs, Mesh, Vertex};
use glam::{vec2, vec3, Mat3, Quat, Vec3};

const JACKETS: [u32; 18] = [
    0x254058, 0x2d3f50, 0x253243, 0xb93138, 0x9b2736, 0x356b89, 0x515e68, 0xb1bdbe, 0xd88725,
    0x2b5457, 0x1e384d, 0xccd0d4, 0xa4422c, 0x59644c, 0x682f49, 0x275285, 0x2a3640, 0x957958,
];
const WOOL: [u32; 9] = [
    0xe7dfca, 0xa32436, 0x25334a, 0x455765, 0xbfc6cf, 0xda9531, 0x80213b, 0x314654, 0xe5e7e9,
];

// Die Ringe teilen sich Punkte und Normalen. Bei Armen liegt die erste Achse
// quer zur Beugeebene, die zweite dreht sich am Ellbogen mit.
type Ring = (Vec3, f32, f32, Vec3);
fn shape<const N: u32>(m: &mut Mesh, rings: &[Ring], bend: Option<Vec3>, shine: f32) {
    for (j, &(p, width, depth, color)) in rings.iter().enumerate() {
        let start = m.v.len() as u32;
        let last = j + 1 == rings.len();
        let lower = rings[j.saturating_sub(1)];
        let upper = rings[(j + 1).min(rings.len() - 1)];
        let path = upper.0 - lower.0;
        let (x, y) = if let Some(axis) = bend {
            (axis, path.normalize())
        } else {
            (Vec3::X, Vec3::Y)
        };
        let z = x.cross(y);
        let tilt = if j == 0 {
            -0.5
        } else if last {
            0.88
        } else {
            ((lower.1 - upper.1) / path.length()).clamp(-0.55, 0.87)
        };
        let col = color.extend(shine).to_array();
        for k in 0..N {
            let (s, c) = (std::f32::consts::TAU * k as f32 / N as f32).sin_cos();
            let normal = (x * (s * depth) + z * (c * width)).normalize();
            m.v.push(Vertex {
                p: p + x * (s * width) + z * (c * depth),
                n: (normal + y * tilt).normalize(),
                col,
                uv: vec2(0., 0.),
                kind: 0.,
            });
            if j != 0 {
                let a = start + k;
                let b = start + (k + 1) % N;
                m.i.extend([a - N, b - N, b, b, a, a - N]);
            }
        }
        if j == 0 || last {
            for i in 1..N - 1 {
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

fn strip(m: &mut Mesh, first: bool, a: Vertex, b: Vertex) {
    let k = m.v.len() as u32;
    m.v.extend([a, b]);
    if !first {
        m.i.extend([k - 2, k - 1, k, k, k - 1, k + 1]);
    }
}

fn head(m: &mut Mesh, at: Vec3, seed: u32, cap: Vec3, scarf: Vec3) {
    let first = m.v.len();
    let skin = rgb([
        0xb87957, 0xe3aa83, 0xc98d68, 0xd99770, 0x935e46, 0xe3b796, 0xd39b78,
    ][seed as usize % 7]);
    let jaw = if seed % 5 == 1 {
        rgb(0x584339)
    } else {
        skin * 0.78
    };
    let y = Vec3::Y;
    let z = Vec3::Z;
    // Das Kinn ist schmaler und etwas vor dem Hals. Die Wangen treten unter
    // der Brille hervor, der obere Teil des Gesichts liegt im Schatten der Haube.
    shape::<8>(
        m,
        &[
            (at - y * 0.12 + z * 0.027, 0.065, 0.073, jaw),
            (at - y * 0.023, 0.097, 0.113, skin),
            (at + y * 0.074, 0.093, 0.101, skin * 0.74),
        ],
        None,
        0.026,
    );
    let visor = seed % 8 < 5;
    // Eine gebogene Brille mit heller Reflexion am Oberrand. Bei freien
    // Gesichtern zeichnen zwei schmale Bögen die Augenpartie.
    if visor {
        let lens = rgb([0x24465f, 0x243241, 0x784c35][(seed as usize / 5) % 3]);
        for i in -2..=2 {
            let (s, c) = (i as f32 * 0.61).sin_cos();
            let center = at + vec3(0.108 * s, 0.020, 0.126 * c);
            let glass = |h: f32, col: Vec3| Vertex {
                p: center + y * h,
                n: vec3(s, 0., c),
                col: col.extend(0.36).to_array(),
                uv: vec2(0., 0.),
                kind: 0.,
            };
            strip(
                m,
                i == -2,
                glass(-0.027, lens),
                glass(0.030, lens * 1.35 + rgb(0x28303a)),
            );
        }
    } else {
        for sign in [-1., 1.] {
            let a = at + vec3(0.019 * sign, 0.018, 0.109);
            let b = at + vec3(0.055 * sign, 0.025, 0.087);
            let h = y * 0.007;
            m.quad(
                [a + h, b + h, b - h, a - h],
                z,
                rgb(0x533930),
                0.01,
                0.,
                uvs(0., 0., 1., 1.),
            );
        }
    }
    let nose = at + z * 0.111 - y * 0.019;
    m.quad(
        [
            nose + y * 0.027,
            nose - Vec3::X * 0.02 - y * 0.015,
            nose + z * 0.025 - y * 0.019,
            nose + Vec3::X * 0.02 - y * 0.015,
        ],
        z,
        skin * 0.91,
        0.,
        0.,
        uvs(0., 0., 1., 1.),
    );
    let pom = seed % 3 == 1;
    let rim = if seed % 4 == 2 { scarf } else { cap * 0.74 };
    let crown = at + y * if pom { 0.168 } else { 0.159 } - z * 0.023;
    shape::<6>(
        m,
        &[
            (at + y * 0.046, 0.115, 0.124, rim),
            (at + y * 0.085, 0.119, 0.125, rim * 1.25),
            (at + y * 0.124 - z * 0.007, 0.097, 0.111, cap),
            (crown, 0.049, 0.063, cap * 1.05),
        ],
        None,
        0.012,
    );
    if pom {
        shape::<5>(
            m,
            &[
                (crown, 0.027, 0.027, scarf * 0.78),
                (crown + y * 0.042, 0.056, 0.055, scarf),
                (crown + y * 0.093, 0.020, 0.020, scarf),
            ],
            None,
            0.009,
        );
    }
    let rot = Quat::from_rotation_y((seed % 101) as f32 * 0.005 - 0.19)
        * Quat::from_rotation_x(-0.02 - (seed % 19) as f32 * 0.009);
    for v in &mut m.v[first..] {
        v.p = at + rot * (v.p - at);
        v.n = rot * v.n;
    }
}

fn arms(m: &mut Mesh, chest: Vec3, width: f32, jacket: Vec3, gloves: Vec3, seed: u32) {
    let pose = seed % 11;
    let y = Vec3::Y;
    let z = Vec3::Z;
    for sign in [-1., 1.] {
        let side = Vec3::X * sign;
        let joint = chest + side * (width - 0.032);
        let wave = pose == 0 || pose == 1 || (pose == 2 && sign > 0.) || (pose == 3 && sign < 0.);
        let (elbow, wrist) = if wave {
            let open = 0.071 + (seed % 13) as f32 * 0.006;
            let elbow = joint + side * open + y * 0.254 + z * 0.116;
            (elbow, elbow - side * 0.036 + y * 0.265 + z * 0.065)
        } else if pose == 5 {
            // Beide Arme führen das Telefon in Augenhöhe.
            (
                joint + side * 0.020 - y * 0.064 + z * 0.297,
                chest + side * 0.132 + y * 0.179 + z * 0.374,
            )
        } else if pose == 4 {
            // Mit beiden Händen am Mund anfeuern.
            (
                joint + side * 0.047 - y * 0.092 + z * 0.283,
                chest + side * 0.125 + y * 0.146 + z * 0.228,
            )
        } else if pose < 9 {
            // Angewinkelte Arme, Hände vor der Brust zusammen.
            (
                joint + side * 0.062 - y * 0.235 + z * 0.182,
                chest + side * 0.145 - y * 0.043 + z * 0.292,
            )
        } else {
            let elbow = joint + side * 0.059 - y * 0.296 + z * 0.045;
            (elbow, elbow - side * 0.085 - y * 0.246 + z * 0.112)
        };
        let upper = (elbow - joint).normalize();
        let lower = (wrist - elbow).normalize();
        let axis = upper.cross(lower).normalize();
        let first = m.v.len();
        shape::<5>(
            m,
            &[
                (joint - upper * 0.068, 0.081, 0.086, jacket * 0.86),
                (joint + upper * 0.06, 0.102, 0.102, jacket),
                (elbow, 0.089, 0.092, jacket * 0.87),
                (wrist, 0.065, 0.067, jacket * 0.72),
            ],
            Some(axis),
            0.065,
        );
        shape::<5>(
            m,
            &[
                (wrist - lower * 0.035, 0.068, 0.068, gloves * 0.79),
                (wrist + lower * 0.078, 0.060, 0.068, gloves),
                (wrist + lower * 0.149, 0.034, 0.025, gloves * 1.15),
            ],
            Some(axis),
            0.041,
        );
        if wave {
            for v in &mut m.v[first..] {
                v.kind = 38.;
                v.uv = vec2(
                    ((v.p.y - joint.y) / 0.70).clamp(0., 0.87),
                    (seed % 117) as f32 + sign * 0.67,
                );
            }
        }
    }
    if pose == 5 {
        let phone = chest + vec3(0., 0.267, 0.42);
        for (center, width, height, color) in [
            (phone, 0.083, 0.042, 0x18202d),
            (phone + vec3(-0.057, 0.02, 0.003), 0.012, 0.012, 0x6e8799),
        ] {
            let w = Vec3::X * width;
            let h = y * height;
            m.quad(
                [
                    center - w - h,
                    center + w - h,
                    center + w + h,
                    center - w + h,
                ],
                z,
                rgb(color),
                0.18,
                0.,
                uvs(0., 0., 1., 1.),
            );
        }
    }
}

pub(crate) fn spectator(m: &mut Mesh, p: Vec3, side: f32, id: usize) {
    let first = m.v.len();
    // Entkopplung von Sitznummer, Körpermaßen, Farbkombination und Geste.
    let mut seed = (id as u32).wrapping_mul(2654435761).rotate_left(13);
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed >> 8
    };
    let jacket = rgb(JACKETS[next() as usize % JACKETS.len()]);
    let cap = rgb(WOOL[next() as usize % WOOL.len()]);
    let scarf = if next() % 3 == 0 {
        cap
    } else {
        rgb(WOOL[next() as usize % WOOL.len()])
    };
    let pants = rgb([0x1e2732, 0x202633, 0x343e50, 0x3c393a, 0x41494a][next() as usize % 5]);
    let gloves = rgb([0x242630, 0x2c3545, 0x222835, 0x535563][next() as usize % 4]);
    let width = 0.21 + (next() % 42) as f32 * 0.001;
    let height = 0.88 + (next() % 175) as f32 * 0.001;
    let lean = (next() % 62) as f32 * 0.001 + 0.026;
    let offset = (next() % 80) as f32 * 0.001 - 0.04;
    let y = Vec3::Y;
    let z = Vec3::Z;
    let hip = vec3(offset, 0.89, 0.);
    for sign in [-1., 1.] {
        let foot = vec3(sign * 0.139, 0., sign * offset);
        let knee = vec3(sign * 0.124 + offset * 0.65, 0.46, 0.04 + sign * offset);
        shape::<5>(
            m,
            &[
                (foot + z * 0.062, 0.082, 0.151, rgb(0x17212b)),
                (foot + y * 0.16, 0.076, 0.084, pants * 0.7),
                (knee, 0.079, 0.097, pants),
                (hip + Vec3::X * (sign * 0.099), 0.103, 0.129, pants * 0.72),
            ],
            None,
            0.03,
        );
    }
    let chest = hip + y * 0.484 + z * lean;
    let neck = chest + y * 0.114 + z * 0.019;
    let hem = 0.088 + (next() % 11) as f32 * 0.01;
    let shoulders = if next() % 4 == 0 {
        pants * 1.18
    } else {
        jacket
    };
    let coat = [
        (hip - y * hem, width * 0.92, 0.153, jacket * 0.65),
        (hip - y * (hem - 0.058), width * 1.025, 0.167, jacket),
        (
            hip + y * 0.161 + z * lean * 0.34,
            width * 0.934,
            0.147,
            jacket * 0.92,
        ),
        (chest - y * 0.083, width, 0.169, jacket),
        (chest, width * 1.03, 0.147, shoulders),
        (neck, width * 0.58, 0.101, shoulders * 0.68),
    ];
    shape::<8>(m, &coat, None, 0.064);
    for (i, &(center, _, depth, _)) in coat[1..5].iter().enumerate() {
        let zip = |x| Vertex {
            p: center + vec3(x, 0., depth + 0.004),
            n: z,
            col: (pants * 0.84).extend(0.07).to_array(),
            uv: vec2(0., 0.),
            kind: 0.,
        };
        strip(m, i == 0, zip(-0.009), zip(0.009));
    }
    shape::<6>(
        m,
        &[
            (neck - y * 0.078, 0.153, 0.161, scarf * 0.62),
            (neck - y * 0.019, 0.166, 0.172, scarf),
            (neck + y * 0.059, 0.134, 0.131, scarf * 0.83),
        ],
        None,
        0.012,
    );
    head(m, neck + y * 0.139 + z * 0.055, next(), cap, scarf);
    arms(m, chest, width, jacket, gloves, next());
    let angle = (next() % 100) as f32 * 0.008 + 0.035;
    let front = vec3(-side * angle.cos(), 0., angle.sin());
    let rot = Mat3::from_cols(y.cross(front), y, front);
    for v in &mut m.v[first..] {
        v.p = p + rot * v.p * height;
        v.n = rot * v.n;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fans_have_finite_normals_and_fit_the_stadium_buffer() {
        let mut mesh = Mesh::default();
        for id in 0..256 {
            let first = mesh.v.len();
            spectator(
                &mut mesh,
                Vec3::ZERO,
                if id % 2 == 0 { 1. } else { -1. },
                id * 179,
            );
            let added = &mesh.v[first..];
            assert!(added.len() <= 272);
            assert!(added.iter().all(|v| v.p.is_finite() && v.n.is_normalized()));
            assert!(added.iter().any(|v| v.p.y > 1.5));
        }
        assert!(mesh.v.len() <= 256 * 260);
        assert!(mesh.i.iter().all(|&i| i < mesh.v.len() as u32));
    }
}
