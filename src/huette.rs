//! Blender-Modelle mit direkt in die Eckfarben eingerechneter Umgebungsverdeckung.
use crate::geometry::{Mesh, Vertex};
use glam::{vec2, vec3, Mat3, Vec3};

const MODELS: [&[u8]; 2] = [
    include_bytes!("../assets/huette-0.bin"),
    include_bytes!("../assets/huette-1.bin"),
];
const STRIDE: usize = 18;

fn orientation(sign: f32, variant: usize) -> Mat3 {
    let yaw = [-0.07, 0.045, -0.18, 0.12][variant % 4];
    Mat3::from_rotation_y(sign * yaw) * Mat3::from_diagonal(vec3(sign, 1., 1.))
}
pub fn chimney(side: f32, variant: usize) -> Vec3 {
    let vent = if variant.is_multiple_of(2) {
        vec3(-1.84, 10.16, -0.22)
    } else {
        vec3(2., 10.16, 2.)
    };
    orientation(side, variant) * vent
}
pub fn chalet(m: &mut Mesh, p: Vec3, side: f32, variant: usize) {
    let weather = [Vec3::ONE, vec3(0.82, 0.87, 0.93), vec3(1.09, 1.06, 0.97)][variant / 2 % 3];
    model(
        m,
        p,
        orientation(side, variant),
        weather,
        MODELS[variant % MODELS.len()],
    );
}

pub fn model(m: &mut Mesh, p: Vec3, basis: Mat3, weather: Vec3, bytes: &[u8]) {
    let count = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    let index_count = u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
    let (vertices, indices) = bytes[8..].split_at(STRIDE * count);
    debug_assert_eq!(indices.len(), 2 * index_count);
    let base = m.v.len() as u32;
    m.v.reserve(count);
    m.i.reserve(index_count);

    let mirror = basis.determinant() < 0.;
    for v in vertices.chunks_exact(STRIDE) {
        let short = |at: usize| i16::from_le_bytes([v[at], v[at + 1]]) as f32;
        let pos = vec3(short(0), short(2), short(4)) * 0.001;
        let normal = vec3(v[6] as i8 as f32, v[7] as i8 as f32, v[8] as i8 as f32);
        let mut color = vec3(v[9] as f32, v[10] as f32, v[11] as f32) / 255.;
        let (kind, gloss) = match v[12] {
            1 => {
                color *= weather;
                (13., 0.035)
            }
            2 => (14., 0.08),
            3 | 6 => (15., 0.55),
            4 => (13., 0.085),
            5 => (0., 0.26),
            _ => (0., 0.025),
        };
        m.v.push(Vertex {
            p: p + basis * pos,
            n: basis * normal.normalize_or_zero(),
            col: color.extend(gloss).to_array(),
            uv: vec2(short(14), short(16)) / 2048.,
            kind,
        });
    }
    for tri in indices.chunks_exact(6) {
        let at = |i: usize| base + u16::from_le_bytes([tri[i], tri[i + 1]]) as u32;
        let (a, b, c) = (at(0), at(2), at(4));
        m.i.extend(if mirror { [a, c, b] } else { [a, b, c] });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn varianten_und_spiegelung() {
        for variant in 0..4 {
            let mut m = Mesh::default();
            chalet(&mut m, Vec3::ZERO, 1., variant);
            let count = m.v.len();
            assert!((1..=60000).contains(&count));
            assert!(m.v.iter().any(|v| v.p.y <= -7.));
            assert!(m.v.iter().all(|v| v.n.is_normalized() && v.uv.is_finite()));
            chalet(&mut m, Vec3::ZERO, -1., variant);
            for (a, b) in m.v[..count].iter().zip(&m.v[count..]) {
                assert_eq!(a.p * vec3(-1., 1., 1.), b.p);
                assert_eq!(a.n * vec3(-1., 1., 1.), b.n);
            }
            let half = m.i.len() / 2;
            assert!(m.i[..half].iter().all(|&i| (i as usize) < count));
            assert!(m.i[half..]
                .iter()
                .all(|&i| (count..2 * count).contains(&(i as usize))));
        }
    }
}
