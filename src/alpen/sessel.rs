//! Ortsfeste Seillinien mit den Stationsbauten aus den einzelnen Skigebieten.
use super::{terminal, Cable};
use crate::geometry::Mesh;
use glam::Vec3;

/// Das Profil gibt pro Stütze die Entfernung von der ersten Station und
/// die Seilhöhe über dem Gelände an. Der letzte Punkt liegt im Gegenbahnhof.
pub(crate) fn lift_line(
    m: &mut Mesh,
    start: Vec3,
    direction: Vec3,
    gauge: f32,
    profile: &[(f32, f32)],
    vehicle: fn(&mut Mesh, Vec3, Vec3, bool),
) {
    let right = direction.cross(Vec3::Y);
    let mut previous = start;
    let mut travel = 0.0_f32;
    let spacing = 42.;
    for (i, &(along, height)) in profile.iter().enumerate() {
        let p = start + direction * along;
        let foot = p.with_y(crate::streif::lidar(p.x, p.z));
        let top = foot + Vec3::Y * height;
        let last = i + 1 == profile.len();
        if last {
            terminal(m, top, direction, gauge, foot.y);
        } else {
            let beam = top - Vec3::Y * 0.53;
            m.beam(foot - Vec3::Y * 4., beam, 0.86, 0x67777e);
            let arm = right * (gauge + 0.4);
            m.beam(beam - arm, beam + arm, 0.66, 0x455664);
        }
        let length = previous.distance(top);
        for side in [-1., 1.] {
            let offset = right * (side * gauge);
            if !last {
                let bearing = top + offset - Vec3::Y * 0.2;
                m.beam(top - Vec3::Y * 3.5, bearing, 0.28, 0x455664);
                m.beam(bearing - direction, bearing + direction, 0.36, 0x273440);
            }
            let rope = Cable {
                a: previous + offset,
                b: top + offset,
                sag: length * 0.016,
            };
            rope.draw(m);
            // Abstand über Feldgrenzen hinweg halten, die Einfahrt frei lassen.
            let mut s = (24. + side * 9. - travel).rem_euclid(spacing);
            while s < length {
                if !last || s < length - 6. {
                    let hook = rope.grip(m, s / length);
                    vehicle(m, hook, right * side, side < 0.);
                }
                s += spacing;
            }
        }
        previous = top;
        travel += length;
    }
}
