//! Rennhandschuh in Griffhaltung aus art/fahrer/Rennhandschuh.blend.
//! Die Finger sind an den Stock gebunden, der Bund an den Unterarm.
//! Der Handschuh liest die fertige Pose und bewegt kein Gelenk.
use super::*;

fn read_cut() -> [Model; 2] {
    let mut r = Reader(include_bytes!("../../../assets/rennhandschuh.bin"));
    assert_eq!(&r.take::<4>(), b"GHS1");
    let cuts = std::array::from_fn(|_| {
        let nv = r.int();
        let ni = r.int();
        let vertices = (0..nv)
            .map(|_| Vertex {
                pos: r.packed(100000.),
                normal: unit(r.packed(32767.)),
                color: r.take::<3>().map(|c| c as f32 / 255.),
                shine: r.byte() as f32 / 255.,
                uv: std::array::from_fn(|_| i16::from_le_bytes(r.take()) as f32 / 100000.),
                material: 11,
                upper_body: false,
            })
            .collect();
        let indices = (0..ni)
            .map(|_| u16::from_le_bytes(r.take()) as u32)
            .collect();
        Model {
            vertices,
            indices,
            ..Model::default()
        }
    });
    assert!(r.0.is_empty());
    cuts
}

pub(super) fn fit(m: &mut Sculpt, hand: Frame, arm: Joint, side: f32) {
    static CUT: OnceLock<[Model; 2]> = OnceLock::new();
    let [glove, cuff] = CUT.get_or_init(read_cut);
    for (cut, frame) in [(glove, hand), (cuff, arm.frame)] {
        let base = m.start();
        let axes = [mul(frame.x, side), frame.y, frame.z];
        m.m.vertices.extend(cut.vertices.iter().map(|v| Vertex {
            pos: add(hand.p, rotate(axes, v.pos)),
            normal: rotate(axes, v.normal),
            ..*v
        }));
        for tri in cut.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0] + base, tri[1] + base, tri[2] + base];
            m.m.indices
                .extend(if side > 0. { [a, b, c] } else { [a, c, b] });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_gloves_preserves_every_rig_vertex() {
        for racer in 0..4 {
            let rig = model_for(racer, true);
            let look = Look {
                racer,
                ..Look::default()
            };
            for turn in [-1., 0., 1.] {
                let mut pose = rig.bind;
                for (j, side) in [(3, -1.), (9, 1.)] {
                    let elbow = add(pose[j + 1].frame.p, [side * 0.042, 0.07 * turn, 0.]);
                    let hand = add(pose[j + 2].frame.p, [0.085 * turn, side * 0.025, -0.045]);
                    pose[j] = Joint::limb(pose[j].frame.p, elbow);
                    pose[j + 1] = Joint::limb(elbow, hand);
                    pose[j + 2] = Joint::rigid(Frame::new(hand, [0.15 * side, 0.8, -0.5], X));
                }
                let draw = |grip| {
                    let mut m = Model::default();
                    rig.pose(pose, &mut m, 0, look, [26., turn, 2.], grip);
                    m
                };
                let original = draw(false);
                let changed = draw(true);
                assert_eq!(original.vertices.len(), changed.vertices.len());
                for (a, b) in original.vertices.iter().zip(&changed.vertices) {
                    assert_eq!(a.pos, b.pos);
                    assert_eq!(a.normal, b.normal);
                }
            }
        }
    }

    #[test]
    fn both_grips_replace_only_the_sled_gloves() {
        let glove_len = read_cut()[0].vertices.len();
        for racer in 0..4 {
            let rig = model_for(racer, true);
            let mut count = 0;
            for range in &rig.sleeved_body {
                assert_eq!(range.len() % 3, 0);
                assert!(rig.indices[range.clone()]
                    .iter()
                    .all(|&i| !rig.points[i as usize].is_glove()));
                count += range.len();
            }
            let expected = rig.indices[rig.parts[0].triangles.clone()]
                .iter()
                .filter(|&&i| !rig.points[i as usize].is_glove())
                .count();
            assert_eq!(count, expected);
            assert!(count < rig.parts[0].triangles.len());
            let mut m = Sculpt {
                m: Model::default(),
                hi: true,
            };
            for (joint, sign) in [(5, -1.), (11, 1.)] {
                let grip = rig.bind[joint].frame;
                let start = m.m.vertices.len();
                fit(&mut m, grip, rig.bind[joint - 1], sign);
                let hand = &m.m.vertices[start..];
                assert!(hand.len() < 6500);
                assert!(hand.iter().all(|v| {
                    let d = sub(v.pos, grip.p);
                    dot(d, d) < 0.011
                        && (dot(v.normal, v.normal) - 1.).abs() < 0.001
                        && v.material == 11
                }));
                // Nur die Finger und die Handfläche prüfen. Der Ärmelbund
                // hat eine eigene Achse und ist breiter als die Hand.
                let glove = &hand[..glove_len];
                let mut inside = 0_f32;
                let mut outside = 0_f32;
                for v in glove {
                    let delta = sub(v.pos, grip.p);
                    let x = sign * dot(delta, grip.x);
                    let z = dot(delta, grip.z);
                    // Der gummierte Stockgriff hat einen Radius von 20 mm.
                    // Die Polster dürfen dort leicht zusammenpressen.
                    assert!(x.hypot(z) >= 0.019);
                    inside = inside.max(-x);
                    outside = outside.max(x);
                }
                assert!(inside > outside && outside > 0.030);
                assert!((0.082..0.104).contains(&(inside + outside)));
            }
            assert!(m
                .m
                .indices
                .iter()
                .all(|&i| (i as usize) < m.m.vertices.len()));
        }
    }
}
