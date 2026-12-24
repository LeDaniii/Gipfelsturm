//! Aus Blender ausgewertete Netze, in der Szene mehrfach verwendet.
mod fels;

use crate::geometry::{track, Mesh, Vertex};
use glam::{vec2, vec3, Quat, Vec2, Vec3};

pub struct Alpen([Mesh; 5]);

impl Alpen {
    pub fn load() -> Self {
        let mut bytes = include_bytes!("../assets/gebirge.bin").as_slice();
        let data = std::array::from_fn(|_| {
            let mut word = || u32::from_le_bytes(bytes.split_off(..4).unwrap().try_into().unwrap());
            let (nv, ni) = (word(), word());
            let v = (0..nv)
                .map(|_| {
                    let mut value = || f32::from_bits(word());
                    Vertex {
                        p: vec3(value(), value(), value()),
                        n: vec3(value(), value(), value()),
                        col: [value(), value(), value(), value()],
                        kind: value(),
                        uv: Vec2::ZERO,
                    }
                })
                .collect();
            let i = (0..ni).map(|_| word()).collect();
            Mesh {
                v,
                i,
                ..Default::default()
            }
        });
        assert!(bytes.is_empty());
        Self(data)
    }

    fn append(
        &self,
        m: &mut Mesh,
        model: usize,
        pos: Vec3,
        scale: Vec3,
        angle: f32,
        movement: Option<Vec2>,
    ) {
        let src = &self.0[model];
        let rot = Quat::from_rotation_y(angle);
        let id = m.v.len() as u32;
        m.v.extend(src.v.iter().map(|v| Vertex {
            p: pos + rot * (v.p * scale),
            n: (rot * (v.n / scale)).normalize_or_zero(),
            kind: if movement.is_some() {
                if v.kind == 17. {
                    33.
                } else if v.kind == 14. {
                    34.
                } else {
                    32.
                }
            } else {
                v.kind
            },
            uv: movement.unwrap_or_default(),
            ..*v
        }));
        m.i.extend(src.i.iter().map(|idx| id + *idx));
    }
    pub fn rock(&self, m: &mut Mesh, idx: usize, pos: Vec3, scale: Vec3, angle: f32) {
        fels::outcrop(m, idx, pos, scale, angle);
    }

    pub fn lift(&self, m: &mut Mesh, s: f32, angle: f32) {
        let base = track(s, 0.) + Vec3::Y * 15.25;
        let rot = Quat::from_rotation_y(angle);
        let point = |u: f32, side: f32| {
            let t = (u / 64. + 0.5).rem_euclid(1.);
            let sag = 7.6 * t * (1. - t);
            base + rot * vec3(u, 0.038 * u - sag, side * 2.56)
        };
        for u in [-96., -32., 32., 96.] {
            self.append(m, 4, point(u, 0.), Vec3::ONE, angle, None);
        }
        for side in [-1., 1.] {
            for j in -96..96 {
                let a = point(j as f32, side);
                let b = point(j as f32 + 1., side);
                m.beam(a, b, 0.056, 0x353639);
            }
            // Die Kabinen gleiten auf demselben Seilprofil wie die Rollenbatterien.
            for j in 0..4 {
                let t = (j as f32 * 0.25 + if side < 0. { 0.215 } else { 0.08 }) * side;
                self.append(
                    m,
                    3,
                    base + rot * vec3(0., 0., 2.56 * side),
                    Vec3::ONE,
                    angle,
                    Some(vec2(t, angle)),
                );
            }
        }
    }
}
