//! Aus Blender ausgewertete Netze, in der Szene mehrfach verwendet.
mod fels;
mod gondel;
mod sessel;
mod station;

pub(crate) use sessel::lift_line;
pub(crate) use station::terminal;

use crate::geometry::{rgb, Mesh, Vertex};
use glam::{vec2, vec3, Quat, Vec2, Vec3};

// Das Seil und die Spannklemme benutzen dieselbe Parabel. Die Längsachse der
// Klemme folgt der lokalen Steigung, der darunterliegende Bügel bleibt im Lot.
#[derive(Clone, Copy)]
pub(super) struct Cable {
    pub a: Vec3,
    pub b: Vec3,
    pub sag: f32,
}

impl Cable {
    pub fn at(self, t: f32) -> Vec3 {
        self.a.lerp(self.b, t) - Vec3::Y * (4. * self.sag * t * (1. - t))
    }

    fn tangent(self, t: f32) -> Vec3 {
        (self.b - self.a - Vec3::Y * (4. * self.sag * (1. - 2. * t))).normalize()
    }

    pub fn grip(self, m: &mut Mesh, t: f32) -> Vec3 {
        let p = self.at(t);
        let along = self.tangent(t);
        let right = along.cross(Vec3::Y).normalize();
        let up = right.cross(along);
        m.prism(p, right * 0.28, up * 0.21, -along * 0.94, rgb(0x263344));
        m.prism(
            p - up * 0.11,
            right * 0.35,
            up * 0.13,
            -along * 0.38,
            rgb(0x909aa4),
        );
        p
    }

    pub fn draw(self, m: &mut Mesh) {
        // Höchstens 8 mm zwischen Parabel und Polygonzug, auch auf langen
        // Spannfeldern. Geteilte Ringe vermeiden Lücken zwischen Einzelbalken.
        let steps = (self.sag / 0.008).sqrt().ceil().max(1.) as u32;
        let right = (self.b - self.a).cross(Vec3::Y).normalize();
        let color = rgb(0x202935).extend(0.24).to_array();
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let p = self.at(t);
            let up = right.cross(self.tangent(t));
            let ring = m.v.len() as u32;
            for k in 0..6 {
                let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_3).sin_cos();
                let n = right * c + up * s;
                m.v.push(Vertex {
                    p: p + n * 0.061,
                    n,
                    col: color,
                    uv: Vec2::ZERO,
                    kind: 0.,
                });
                if i > 0 {
                    let a = ring + k;
                    let b = ring + (k + 1) % 6;
                    m.i.extend([a - 6, a, b, a - 6, b, b - 6]);
                }
            }
        }
    }
}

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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lift_cable_matches_the_moving_grip_between_towers() {
        for (len, sag) in [(64., 1.9), (610., 18.), (661., 13.)] {
            let cable = Cable {
                a: vec3(78., 31., -36.),
                b: vec3(78. - len, 31. - 0.31 * len, -36. - len * 0.27),
                sag,
            };
            let mut mesh = Mesh::default();
            cable.draw(&mut mesh);
            assert!(mesh.i.iter().all(|i| (*i as usize) < mesh.v.len()));
            let centers: Vec<_> = mesh
                .v
                .chunks_exact(6)
                .map(|r| (r[0].p + r[3].p) * 0.5)
                .collect();
            for (i, section) in centers.windows(2).enumerate() {
                let u = (i as f32 + 0.5) / (centers.len() - 1) as f32;
                let pin = cable.grip(&mut mesh, u);
                assert!(section[0].lerp(section[1], 0.5).distance(pin) < 0.0082);
            }
        }
    }
}
