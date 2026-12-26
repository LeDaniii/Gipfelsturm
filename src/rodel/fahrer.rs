//! Two-influence skinning of the Blender character. See art/fahrer/build.py for
//! the bind pose, vertex groups, baked occlusion and distance mesh.
#[path = "fahrer/motion.rs"]
mod motion;
#[path = "fahrer/schi.rs"]
pub mod schi;
use super::*;
use crate::{
    geometry::rgb,
    look::{Look, LENSES},
};
use std::sync::OnceLock;

const JOINTS: usize = 15;
#[derive(Clone, Copy)]
struct Joint {
    frame: Frame,
    length: f32,
}
impl Joint {
    fn rigid(frame: Frame) -> Self {
        Self { frame, length: 1. }
    }
    fn limb(p: V, q: V) -> Self {
        let v = sub(q, p);
        Self {
            frame: Frame::new(p, v, X),
            length: dot(v, v).sqrt(),
        }
    }
    // Rotate out of the bind pose. Only the longitudinal axis changes length.
    fn delta(self, bind: Self) -> Transform {
        let src = bind.frame;
        let dst = self.frame;
        let stretch = self.length / bind.length;
        let axis = |i: usize, scale: f32| {
            add(
                add(mul(dst.x, src.x[i]), mul(dst.y, src.y[i] * scale)),
                mul(dst.z, src.z[i]),
            )
        };
        let rot = |s: f32| [axis(0, s), axis(1, s), axis(2, s)];
        let basis = rot(stretch);
        Transform {
            p: sub(dst.p, rotate(basis, src.p)),
            basis,
            normal: rot(stretch.recip()),
        }
    }
}
#[derive(Clone, Copy)]
struct Transform {
    p: V,
    basis: [V; 3],
    normal: [V; 3],
}
fn rotate(basis: [V; 3], p: V) -> V {
    add(
        add(mul(basis[0], p[0]), mul(basis[1], p[1])),
        mul(basis[2], p[2]),
    )
}
impl Transform {
    fn point(self, p: V) -> V {
        add(self.p, rotate(self.basis, p))
    }
}

struct Weighted {
    vertex: Vertex,
    a: u8,
    b: u8,
    blend: f32,
    dye: bool,
}
impl Weighted {
    // Im Blender-Rig hängen Gauntlet und Cinch starr am Unterarm.
    // Die Ärmel selbst sind zwischen Ober- und Unterarm gewichtet.
    fn is_glove(&self) -> bool {
        matches!(self.a, 5 | 11) || (matches!(self.a, 4 | 10) && self.a == self.b)
    }
}
struct Part {
    points: std::ops::Range<usize>,
    triangles: std::ops::Range<usize>,
}
struct Outfit {
    bind: [Joint; JOINTS],
    points: Vec<Weighted>,
    indices: Vec<u32>,
    // Shared body, followed by eight interchangeable race number transfers.
    parts: [Part; 9],
    // Für den Stockgriff ersetzt ein eigenes Netz beide Rodelhandschuhe.
    sleeved_body: Vec<std::ops::Range<usize>>,
}
struct Reader<'a>(&'a [u8]);
impl Reader<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let (v, rest) = self.0.split_at(N);
        self.0 = rest;
        v.try_into().unwrap()
    }
    fn byte(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn int(&mut self) -> usize {
        u32::from_le_bytes(self.take()) as usize
    }
    fn coord(&mut self) -> V {
        std::array::from_fn(|_| f32::from_le_bytes(self.take()))
    }
    fn packed(&mut self, scale: f32) -> V {
        std::array::from_fn(|_| i16::from_le_bytes(self.take()) as f32 / scale)
    }
    fn range(&mut self) -> std::ops::Range<usize> {
        let start = self.int();
        start..start + self.int()
    }
}
impl Outfit {
    fn read(bytes: &[u8]) -> Self {
        let mut r = Reader(bytes);
        assert_eq!(&r.take::<4>(), b"GFR2");
        let nv = r.int();
        let ni = r.int();
        let bind = std::array::from_fn(|_| Joint {
            frame: Frame {
                p: r.coord(),
                x: r.coord(),
                y: r.coord(),
                z: r.coord(),
            },
            length: f32::from_le_bytes(r.take()),
        });
        let parts: [Part; 9] = std::array::from_fn(|_| Part {
            points: r.range(),
            triangles: r.range(),
        });
        let points: Vec<_> = (0..nv)
            .map(|_| {
                let pos = r.packed(20000.);
                let normal = r.packed(32767.);
                let [a, b, t] = r.take();
                let color = r.take::<3>().map(|c| c as f32 / 255.);
                let shine = r.byte() as f32 / 255.;
                let dye = r.byte() != 0;
                let material = r.byte();
                // Die Griffgelenke liefern eine lokale Abwicklung für Nähte.
                // Alle anderen Stoffe behalten die Koordinaten der Ruhepose.
                let (material, uv) = if matches!(a, 5 | 11) {
                    let frame = bind[a as usize].frame;
                    let delta = sub(pos, frame.p);
                    let x = dot(delta, frame.x) * if a == 5 { -1. } else { 1. };
                    let y = dot(delta, frame.y);
                    let z = dot(delta, frame.z);
                    (11, [x + 0.62 * z, y + 0.25 * z])
                } else {
                    (material, [pos[0] + pos[2] * 0.55, pos[1] + pos[2] * 0.67])
                };
                Weighted {
                    vertex: Vertex {
                        pos,
                        uv,
                        normal,
                        color,
                        shine,
                        material,
                        // Hüfte, Rumpf und Kopf verdecken die eigene Helmsicht.
                        upper_body: a <= 2,
                    },
                    a,
                    b,
                    blend: t as f32 / 255.,
                    dye,
                }
            })
            .collect();
        let indices: Vec<_> = (0..ni).map(|_| u32::from_le_bytes(r.take())).collect();
        // Die Handschuhe sind im Blender-Export getrennte, starre Teile.
        // Einmal die Bereiche bis zu den Ärmelenden ermitteln, damit beim
        // Zeichnen keine Dreiecke gefiltert werden müssen.
        let body = parts[0].triangles.clone();
        let mut start = body.start;
        let mut sleeved_body = Vec::new();
        for i in body.clone().step_by(3) {
            if points[indices[i] as usize].is_glove() {
                if start < i {
                    sleeved_body.push(start..i);
                }
                start = i + 3;
            }
        }
        if start < body.end {
            sleeved_body.push(start..body.end);
        }
        assert!(r.0.is_empty());
        Self {
            bind,
            points,
            indices,
            parts,
            sleeved_body,
        }
    }
    // Beim Abwurf bleiben die Segmentlängen des jeweiligen Blender-Rigs erhalten.
    // Auf der Aufprallseite zieht der Fahrer Arm und Bein früher an.
    fn fall_pose(&self, joints: &mut [Joint; JOINTS], t: f32, side: f32) {
        let ease = |a: f32, b: f32| {
            let v = ((t - a) / (b - a)).clamp(0., 1.);
            v * v * (3. - 2. * v)
        };
        let leave = ease(0., 0.19);
        let brace = ease(0.23, 0.57) * (1. - ease(0.65, 1.22));
        let settle = ease(0.86, 1.89);
        let twist = side * (0.26 * brace - 0.17 * (1. - settle) + 0.06);
        let hip = joints[0].frame.p;
        let spine = joints[1].frame;
        let curl = 0.09 + 0.52 * brace - 0.07 * settle;
        joints[1] = Joint::rigid(Frame::new(
            hip,
            mix(spine.y, [twist * 0.52, 1., -curl], leave),
            mix(spine.x, [1., 0., twist], leave),
        ));
        let torso = joints[1].delta(self.bind[1]);
        let rest = |j: usize| self.bind[j].frame.p;
        let head = joints[2].frame;
        joints[2] = Joint::rigid(Frame::new(
            torso.point(rest(2)),
            mix(head.y, [-0.09 * side, 1., -curl - 0.31 * brace], leave),
            mix(head.x, [1., 0., side * (0.18 - 0.55 * settle)], leave),
        ));
        for (i, s) in [-1., 1.].into_iter().enumerate() {
            let j = 3 + 6 * i;
            let near = 0.5 + 0.5 * s * side;
            let delay = 0.075 * (1. - near);
            let block = ease(0.18 + delay, 0.52 + delay) * (1. - ease(0.78 + delay, 1.24 + delay));
            let relax = ease(0.74 + delay, 1.66 + delay);
            // Abstützen, Unterarm vor das Gesicht, dann die Arme seitlich ablegen.
            let shoulder = torso.point(rest(j));
            let upper = mix(
                mix([0.85 * s, -0.36, -0.52], [0.44 * s, 0.38, -0.91], block),
                [s * (0.65 - 0.35 * near), -0.82, 0.02],
                relax,
            );
            let lower = mix(
                mix([0.56 * s, 0.32, -0.85], [-0.64 * s, 0.74, -0.22], block),
                [s * (0.79 - 0.54 * near), -0.84, -0.09],
                relax,
            );
            let link = |idx: usize, base: V, original: Joint, dir: V| {
                let axis = unit(mix(original.frame.y, dir, leave));
                offset(
                    base,
                    axis,
                    original.length + (self.bind[idx].length - original.length) * leave,
                )
            };
            let elbow = link(j, shoulder, joints[j], upper);
            let hand = link(j + 1, elbow, joints[j + 1], lower);
            joints[j] = Joint::limb(shoulder, elbow);
            joints[j + 1] = Joint::limb(elbow, hand);
            let wrist = joints[j + 2].frame;
            joints[j + 2] = Joint::rigid(Frame::new(
                hand,
                mix(wrist.y, [0.25 * s, 1., 0.2 + 0.38 * block], leave),
                X,
            ));
            // Die Beine schwingen beim ersten Bodenkontakt zeitversetzt nach.
            let kick = ease(0.02 + delay, 0.31 + delay) * (1. - ease(0.4 + delay, 0.76 + delay));
            let fold = 1. - ease(0.13 + delay, 0.51 + delay);
            let bend = 0.08
                + 0.26 * near
                + 0.72 * kick
                + 0.68 * block
                + 1.23 * fold
                + 0.22 * (t * 12. + s).sin() * ease(0.4, 0.62) * (1. - settle);
            let seat = joints[j + 3].frame.p;
            let thigh = [s * (0.18 + 0.15 * kick), -bend.cos(), -bend.sin()];
            let shin = [
                s * (0.05 + 0.33 * (1. - near) * kick),
                -1.,
                0.78 * bend - 1.42 * fold - 0.65 * kick * (1. - near),
            ];
            let knee = link(j + 3, seat, joints[j + 3], thigh);
            let ankle = link(j + 4, knee, joints[j + 4], shin);
            joints[j + 3] = Joint::limb(seat, knee);
            joints[j + 4] = Joint::limb(knee, ankle);
            let boot = joints[j + 5].frame;
            joints[j + 5] = Joint::rigid(Frame::new(
                ankle,
                mix(boot.y, [0.05 * s, 1., -0.16 * bend], leave),
                mix(boot.x, [1., 0., s * (0.21 + 0.24 * settle)], leave),
            ));
        }
    }

    fn pose(
        &self,
        joint: [Joint; JOINTS],
        model: &mut Model,
        id: u8,
        look: Look,
        movement: V,
        pole_grip: bool,
    ) {
        // Zwischen Halsgelenk und der in Blender modellierten Brille.
        model.eyes = joint[2].frame.at(0., -0.012, -0.088);
        let [speed, lean, time] = movement;
        let flow = (speed / 34.).clamp(0., 1.);
        let color = rgb(look.paint(id)).to_array();
        let tint = rgb(LENSES[look.lens as usize].1).to_array();
        let t: [Transform; JOINTS] = std::array::from_fn(|j| joint[j].delta(self.bind[j]));
        for section in [0, 1 + (id % 8) as usize] {
            let part = &self.parts[section];
            let base = model.vertices.len() as u32;
            for p in &self.points[part.points.clone()] {
                let mut v = p.vertex;
                let start = t[p.a as usize];
                let pos = start.point(v.pos);
                let normal = rotate(start.normal, v.normal);
                if p.blend > 0. {
                    let end = t[p.b as usize];
                    v.pos = mix(pos, end.point(v.pos), p.blend);
                    v.normal = unit(mix(normal, rotate(end.normal, v.normal), p.blend));
                } else {
                    v.pos = pos;
                    v.normal = unit(normal)
                }
                if v.material == 4 && look.lens > 0 {
                    v.color = tint;
                    v.shine = 0.5;
                }
                if v.material == 10 {
                    // Fade the response towards the roots. Short braids rest on the jacket.
                    let free = ((0.972 - p.vertex.pos[1]) / 0.29).clamp(0., 1.).powi(2);
                    let wave = (time * 8. + p.vertex.pos[1] * 9.).sin();
                    if look.racer == 3 {
                        v.pos[0] += free * (-0.066 * lean + 0.022 * flow * wave);
                        v.pos[1] += free * (0.066 * flow + 0.008 * flow * wave);
                        v.pos[2] += free * (0.126 * flow + 0.014 * wave * flow);
                    } else {
                        v.pos[0] += free * (-0.026 * lean + 0.008 * flow * wave);
                        v.pos[2] -= free * (0.009 * flow * (1. + wave));
                    }
                    v.material = 1;
                }
                if p.dye && v.material == 3 && look.helmet >= 3 {
                    // Bind-space coordinates keep fine paint edges fixed to the helmet.
                    let [x, y, z] = sub(p.vertex.pos, self.bind[2].frame.p);
                    v.color = [0.5 + x, 0.5 + y - z * 0.52, p.vertex.color[0]];
                    v.material = look.helmet + 4;
                } else if p.dye {
                    let dye = match (v.material, look.helmet) {
                        (3, 1) => [0.99, 0.99, 1.],
                        (3, 2) => [0.065, 0.095, 0.14],
                        _ => color,
                    };
                    for (ch, dye) in v.color.iter_mut().zip(dye) {
                        *ch *= dye;
                    }
                }
                model.vertices.push(v);
            }
            let ranges = if section == 0 && pole_grip {
                self.sleeved_body.as_slice()
            } else {
                std::slice::from_ref(&part.triangles)
            };
            for range in ranges {
                model.indices.extend(
                    self.indices[range.clone()]
                        .iter()
                        .map(|&index| base + (index - part.points.start as u32)),
                );
            }
        }
    }
}

fn model_for(racer: u8, detail: bool) -> &'static Outfit {
    static MODELS: [OnceLock<Outfit>; 8] = [const { OnceLock::new() }; 8];
    const DATA: [&[u8]; 8] = [
        include_bytes!("../../assets/fahrer.bin"),
        include_bytes!("../../assets/fahrer_fern.bin"),
        include_bytes!("../../assets/fahrer_lena.bin"),
        include_bytes!("../../assets/fahrer_lena_fern.bin"),
        include_bytes!("../../assets/fahrer_toni.bin"),
        include_bytes!("../../assets/fahrer_toni_fern.bin"),
        include_bytes!("../../assets/fahrer_nora.bin"),
        include_bytes!("../../assets/fahrer_nora_fern.bin"),
    ];
    let variant = racer as usize * 2 + usize::from(!detail);
    MODELS[variant].get_or_init(|| Outfit::read(DATA[variant]))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn rider(
    m: &mut Sculpt,
    id: u8,
    look: Look,
    lean: f32,
    tuck: f32,
    brake: f32,
    time: f32,
    speed: f32,
    fall_side: f32,
) -> [V; 2] {
    let outfit = model_for(look.racer, m.hi);
    let wave = (time * 2.85 + id as f32).sin();
    let pitch = 0.23 + 0.535 * tuck - 0.344 * brake + 0.012 * wave;
    // Animate offsets from the artist's landmarks. Absolute target positions
    // would pull all four athletes back into the same pose on the first frame.
    let rest = |index: usize| outfit.bind[index].frame.p;
    let hip = add(rest(0), [lean * 0.042, 0., 0.017 * brake]);
    let torso = Frame::new(
        hip,
        [0.392 * lean, pitch.cos(), -pitch.sin()],
        [1., 0., 0.19 * lean],
    );
    let mut joints = [Joint::rigid(Frame::new(hip, Y, X)); JOINTS];
    joints[1] = Joint::rigid(torso);
    let spine = joints[1].delta(outfit.bind[1]);
    joints[2] = Joint::rigid(Frame::new(
        spine.point(rest(2)),
        [
            0.19 * lean,
            1.,
            -0.078 - 0.132 * tuck + 0.051 * brake + 0.007 * wave,
        ],
        [1., 0., 0.463 * lean],
    ));
    let mut hands = [[0.; 3]; 2];
    for (i, s) in [-1., 1.].into_iter().enumerate() {
        let j = 3 + 6 * i;
        let shoulder = spine.point(rest(j));
        let elbow = add(
            rest(j + 1),
            [
                (0.048 * tuck - 0.022 * brake) * s + 0.128 * lean,
                -0.107 * tuck - 0.015 * brake - 0.047 * lean * s + 0.004 * wave,
                -0.159 * tuck + 0.128 * brake + 0.047 * lean * s,
            ],
        );
        let hand = add(
            rest(j + 2),
            [
                s * 0.056 * tuck + lean * (0.057 + 0.083 * tuck),
                0.037 * tuck - 0.084 * brake - 0.014 * lean * s + 0.003 * wave,
                -0.153 * tuck + 0.128 * brake + 0.047 * lean * s,
            ],
        );
        hands[i] = hand;
        joints[j] = Joint::limb(shoulder, elbow);
        joints[j + 1] = Joint::limb(elbow, hand);
        joints[j + 2] = Joint::rigid(Frame::new(hand, [0.14 * s, 0.86, 0.37 - 0.3 * tuck], X));
        let seat = add(hip, sub(rest(j + 3), rest(0)));
        let knee = add(
            rest(j + 4),
            [
                0.025 * lean + 0.035 * brake * s,
                0.047 * tuck - 0.046 * brake,
                0.044 * brake,
            ],
        );
        let ankle = add(
            rest(j + 5),
            [
                0.102 * brake * s - 0.025 * lean,
                -0.0554 * brake,
                0.144 * brake + s * 0.031 * lean,
            ],
        );
        joints[j + 3] = Joint::limb(seat, knee);
        joints[j + 4] = Joint::limb(knee, ankle);
        joints[j + 5] = Joint::rigid(Frame::new(
            ankle,
            [0.025 * s, 1., 0.48 - 0.36 * brake],
            [1., 0., 0.14 * s],
        ));
    }
    if fall_side != 0. {
        outfit.fall_pose(&mut joints, time, fall_side);
    }
    outfit.pose(joints, &mut m.m, id, look, [speed, lean, time], false);
    hands
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rolling_preserves_arm_and_leg_lengths_for_all_rigs() {
        for model in 0..4 {
            for detail in [false, true] {
                let rig = model_for(model, detail);
                for side in [-1., 1.] {
                    for i in 0..288 {
                        let mut joints = rig.bind;
                        rig.fall_pose(&mut joints, i as f32 * crate::race::STEP, side);
                        for j in [3, 4, 6, 7, 9, 10, 12, 13] {
                            let end = joints[j].frame.at(0., joints[j].length, 0.);
                            let diff = sub(end, joints[j + 1].frame.p);
                            assert!(dot(diff, diff) < 1e-8);
                            assert!((joints[j].length - rig.bind[j].length).abs() < 0.0001);
                            assert!(
                                (dot(joints[j].frame.x, joints[j].frame.x) - 1.).abs() < 0.0001
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn neutral_pose_preserves_blender_fit_and_grip_for_both_detail_levels() {
        for racer in 0..4 {
            let look = Look {
                racer,
                ..Look::default()
            };
            for hi in [true, false] {
                let profile = model_for(racer, hi);
                let mut sculpt = Sculpt {
                    m: Model::default(),
                    hi,
                };
                let hands = rider(&mut sculpt, 0, look, 0., 0., 0., 0., 0., 0.);
                for (hand, joint) in hands.into_iter().zip([5, 11]) {
                    assert_eq!(hand, model_for(racer, true).bind[joint].frame.p);
                }
                let body = &profile.points[profile.parts[0].points.clone()];
                assert!(sculpt.m.vertices.len() >= body.len());
                for (src, dst) in body.iter().zip(&sculpt.m.vertices) {
                    let delta = sub(src.vertex.pos, dst.pos);
                    assert!(
                        dot(delta, delta) < 1e-8,
                        "Bind pose drift for racer {racer} at {:?}",
                        src.vertex.pos
                    );
                }
            }
        }
    }
}
