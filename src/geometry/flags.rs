//! Freie Landesfahnen. Die Torpanels bleiben an beiden Stangen gespannt.
//! Im statischen Netz liegt das Tuch an der Mastkante. Erst der Shader
//! entfaltet es nach allen Ortsdrehungen in der gemeinsamen Windrichtung.
use super::{ground, half_width, Mesh, Vertex};
use crate::{audience::Group, course::Track};
use glam::{vec2, Vec3};

const FABRIC: f32 = 37.;
const COLUMNS: u32 = 16;
const ROWS: u32 = 5;

// Die vorherrschende Strömung verläuft quer zum Tal. Sie bleibt in
// Weltkoordinaten stabil, auch wenn die Abfahrt eine Kurve beschreibt.
pub(crate) fn wind(t: f32) -> Vec3 {
    let valley = super::frame(crate::course::length()).p - super::frame(0.).p;
    let yaw = valley.x.atan2(-valley.z)
        + 0.22 * (1.71 * crate::course::active() as u8 as f32).sin()
        + 0.085 * (0.61 * t).sin();
    Vec3::new(yaw.cos(), 0., yaw.sin())
}

pub(super) fn roadside(m: &mut Mesh, group: &Group, shift: f32) {
    let foot = ground(group.s, group.side * (half_width(group.s) + 2.94 + shift));
    let height = 3.78 + 0.26 * (group.s * 0.33).sin();
    raise(m, foot - Vec3::Y * 0.45, height + 0.45, 1.83);
}

// Einzelmast ohne Zuschauergruppe, hinter der letzten Fangnetzreihe.
pub(crate) fn isolated(m: &mut Mesh, s: f32, side: f32) {
    let shift = super::catch_nets::setback(s, side, 2.);
    let foot = ground(s, side * (half_width(s) + 2.94 + shift));
    raise(m, foot - Vec3::Y * 0.55, 4.85, 1.85);
}

// Masten an Bauwerken reichen durch die Verkleidung bis in den Unterbau.
pub(crate) fn mast(m: &mut Mesh, foot: Vec3, height: f32) {
    raise(m, foot - Vec3::Y * 2.7, height + 2.7, 2.12);
}

pub(crate) fn raise(m: &mut Mesh, base: Vec3, height: f32, size: f32) {
    let top = base + Vec3::Y * height;
    let (width, drop) = match crate::course::active() {
        Track::Lauberhorn
        | Track::Corviglia
        | Track::Nationale
        | Track::Adelboden
        | Track::WengenSlalom => (size * 0.80, size * 0.80),
        Track::Beaver => (size, size / 1.9),
        Track::Kandahar => (size, size * 0.6),
        Track::Kvitfjell => (size, size * 16. / 22.),
        Track::Levi => (size, size * 11. / 18.),
        _ => (size, size * 2. / 3.),
    };
    let diameter = 0.032 * size;
    m.beam(base, top, diameter, 0x637687);
    m.block(top, Vec3::splat(diameter * 1.68), 0xe7eef6);
    let hoist = top - Vec3::Y * 0.10;
    for ring in [hoist, hoist - Vec3::Y * drop] {
        m.block(ring, Vec3::splat(diameter * 1.26), 0xbec9d2);
    }
    // Gemeinsame Punkte über das ganze Tuch, auch über die Farbgrenzen.
    // col.xy trägt die Stoffmaße in Metern, uv die Position auf dem Stoff.
    let first = m.v.len() as u32;
    let stride = COLUMNS + 1;
    for row in 0..=ROWS {
        let v = row as f32 / ROWS as f32;
        for column in 0..=COLUMNS {
            m.v.push(Vertex {
                p: hoist - Vec3::Y * (v * drop),
                n: Vec3::Z,
                col: [width, drop, 0., 0.],
                uv: vec2(column as f32 / COLUMNS as f32, v),
                kind: FABRIC,
            });
            if row < ROWS && column < COLUMNS {
                let a = first + row * stride + column;
                let b = a + stride;
                m.i.extend([a, a + 1, b + 1, a, b + 1, b]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{ALL, SLALOMS};

    #[test]
    fn cloth_is_one_grid_with_the_same_hoist_on_both_sides() {
        for course in ALL.into_iter().chain(SLALOMS) {
            course.during(|| {
                let mut m = Mesh::default();
                for side in [-1., 1.] {
                    let foot = Vec3::X * (side * 12.);
                    let start = m.v.len();
                    mast(&mut m, foot, 4.);
                    let cloth = &m.v[start..];
                    let points: Vec<_> = cloth.iter().filter(|v| v.kind == FABRIC).collect();
                    assert_eq!(points.len(), ((COLUMNS + 1) * (ROWS + 1)) as usize);
                    for row in points.chunks_exact((COLUMNS + 1) as usize) {
                        let edge = row[0];
                        assert_eq!(edge.uv.x, 0.);
                        assert_eq!(row[COLUMNS as usize].uv.x, 1.);
                        assert_eq!(edge.p.x, foot.x);
                        assert_eq!(edge.p.z, foot.z);
                        assert!(row.iter().all(|v| v.p == edge.p && v.col == edge.col));
                        if matches!(course, Track::Lauberhorn | Track::Nationale) {
                            assert_eq!(edge.col[0], edge.col[1]);
                        }
                    }
                }
                assert!(m.i.iter().all(|&index| (index as usize) < m.v.len()));
            });
        }
    }
}
