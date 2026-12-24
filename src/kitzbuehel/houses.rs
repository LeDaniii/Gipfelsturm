//! Kleine, dauerhaft sichtbare Gebäude. Nur die Silhouette ist Geometrie.
//! Die Streif-Fassade im Shader übernimmt die Fensterachsen und Holzläden.
use crate::geometry::{rgb, uvs, Mesh};
use glam::{Quat, Vec3};

const FACADE: f32 = 47.;
const ROOF: f32 = 48.;
const TRIM: f32 = 44.;

pub(super) fn house(m: &mut Mesh, p: Vec3, width: f32, height: f32, angle: f32, seed: usize) {
    let stucco = rgb([
        0xe6ccae, 0xebe4d6, 0xd69573, 0xdbb094, 0xe9c87a, 0xbfced0, 0xeddbb3, 0xc98e7e,
    ][seed % 8]);
    let tile = rgb([0x635756, 0x9da6ac, 0x996953, 0x704638, 0x515e6b][(seed / 8) % 5]);
    let style = (seed % 233) as f32 / 233.;
    let axis = Quat::from_rotation_y(angle);
    let up = Vec3::Y;
    let x = axis * Vec3::X;
    let z = axis * Vec3::Z;
    let dx = width * 0.5;
    let dz = width * (0.32 + 0.165 * style);
    let floors = (height / 3.05).round().max(2.);
    let eave = p + up * height;
    let ridge = eave + up * width * (0.165 + 0.11 * style);
    let fascia = rgb(0x51392e);
    for side in [-1., 1.] {
        let n = x * side;
        let edge = eave + n * (dx + 0.79);
        let along = z * (dz + 0.87);
        let slope = up * (dx + 0.79) + n * (ridge.y - eave.y);
        m.quad(
            [edge - along, edge + along, ridge + along, ridge - along],
            slope.normalize(),
            tile,
            style,
            ROOF,
            uvs(0., 0., 1., 1.),
        );
        let lip = up * 0.55;
        m.quad(
            [
                edge - along - lip,
                edge + along - lip,
                edge + along,
                edge - along,
            ],
            n,
            fascia,
            0.,
            TRIM,
            uvs(0., 0., 1., 1.),
        );
        for sign in [-1., 1.] {
            let at = along * sign;
            m.quad(
                [edge + at - lip, ridge + at - lip, ridge + at, edge + at],
                z * sign,
                fascia,
                0.,
                TRIM,
                uvs(0., 0., 1., 1.),
            );
        }

        let gable = eave + z * (side * dz);
        let high = ridge + z * (side * dz);
        m.quad(
            [
                gable - x * dx,
                gable + x * dx,
                high + x * 0.01,
                high - x * 0.01,
            ],
            z * side,
            rgb(0x754836),
            0.,
            TRIM,
            uvs(0., 0., 1., 1.),
        );
        for (normal, offset, half) in [(n, dx, dz), (z * side, dz, dx)] {
            let front = eave + normal * offset;
            let right = up.cross(normal);
            let across = right * half;
            // Sockel bis ins DGM. U zählt Fenster, V zählt Geschosse von oben.
            let drop = up * (height + 11.);
            let cols = (half * 0.63).round().max(3.);
            m.quad(
                [
                    front - across,
                    front + across,
                    front + across - drop,
                    front - across - drop,
                ],
                normal,
                stucco,
                style,
                FACADE,
                uvs(0., 0., cols, floors * (height + 11.) / height),
            );
            if style < 0.38 || normal.dot(Vec3::new(900., p.y, -1850.) - p) <= 0. {
                continue;
            }

            // Dunkle Laubengänge ohne dahinterliegende, koplanare Flächen.
            let rail = front - up * (height / floors) + normal * 1.03;
            let span = across * 0.90;
            let top = up * 1.04;
            let back = normal * 1.08;
            let ends = [rail - span, rail + span];
            m.quad(
                [ends[0], ends[1], ends[1] + top, ends[0] + top],
                normal,
                fascia,
                0.,
                TRIM,
                uvs(0., 0., 1., 1.),
            );
            m.quad(
                [ends[0], ends[1], ends[1] - back, ends[0] - back],
                up,
                rgb(0xb2b9c3),
                0.,
                TRIM,
                uvs(0., 0., 1., 1.),
            );
            for (end, sign) in ends.into_iter().zip([-1., 1.]) {
                m.quad(
                    [end, end - back, end - back + top, end + top],
                    right * sign,
                    fascia,
                    0.,
                    TRIM,
                    uvs(0., 0., 1., 1.),
                );
            }
        }
    }
    if !seed.is_multiple_of(3) {
        let first = m.v.len();
        let top = ridge + z * dz * (1.4 * style - 0.7) + x * dx * 0.42;
        m.prism(
            top - up * 0.65,
            x * 1.28,
            up * 3.88,
            z * 1.15,
            rgb(0x997861),
        );
        for v in &mut m.v[first..] {
            v.kind = TRIM;
        }
    }
}
