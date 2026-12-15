//! Planai-Zielhang. Das Gelände wird auf die FIS-Eckhöhen bezogen.
use crate::{course::CourseInfo, geometry::Mesh, saslong::place, tour::Grid};
use glam::{vec3, Vec3};
pub const LINE: &str = include_str!("../art/schladming/Planai.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/schladming/Planai.dgm"),
    241,
    241,
    -1200.,
    -1200.,
    10.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/schladming/Ennstal.dgm"),
    241,
    241,
    -12000.,
    -12000.,
    100.,
);
pub const INFO: CourseInfo = CourseInfo {
    name: "Planai Nachtslalom",
    town: "Schladming",
    region: "Steiermark",
    country: "AUT",
    length: 596.,
    start: 958,
    finish: 744,
    splits: [195., 395.],
    gates: &crate::slalom::GATES,
    sections: &[
        (0., "Planai-Start"),
        (89., "Erste Vertikale"),
        (126., "Rücken"),
        (195., "Verzögerter Schwung"),
        (242., "Steilhang"),
        (315., "Zielhang"),
        (401., "Zweite Verzögerung"),
        (480., "Planai-Stadion"),
    ],
    ramps: &[],
    lips: [-1000.; 4],
    turns: &[],
    huts: &[],
    lifts: &[],
    highlights: "Planai bei Flutlicht  /  65 Tore  /  63 Richtungswechsel",
    preview: 290.,
    menu: 330.,
};
pub fn town(m: &mut Mesh) {
    let finish = crate::race::frame(INFO.length);
    for row in 0..18 {
        for col in 0..38 {
            let seed = ((row * 38 + col + 1) as u32)
                .wrapping_mul(2654435761)
                .rotate_left(11) as usize;
            if seed.is_multiple_of(4) || seed % 13 < 2 {
                continue;
            }
            // Die Häuserzeilen folgen geschwungenen Gassen im Tal.
            let dx =
                (col as f32 - 19.) * 31. + (seed % 10) as f32 + 13. * (row as f32 * 0.52).sin();
            let dz = 102. + row as f32 * 30. + ((seed >> 8) % 9) as f32 + 17. * (0.013 * dx).sin();
            let mut p = finish.at(dx) + finish.forward() * dz;
            p.y = crate::streif::lidar(p.x, p.z);
            if p.y > -184. {
                continue;
            }
            crate::stelvio::building(
                m,
                p,
                12. + (seed % 6) as f32,
                6. + (seed % 5) as f32 * 2.35,
                seed,
                row < 2 && dx.abs() < 100.,
            );
        }
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if !(start..start + 50.).contains(&596.) {
        return;
    }
    place(m, 596., |m| {
        // Zielhaus mit verglasten Logen, unterleuchtetem Dach und Pistenbanner.
        let x = 38.;
        let z = -24.;
        m.block(vec3(x, 0., z), vec3(23., 31., 55.), 0x192f4a);
        m.block(vec3(x, 16., z), vec3(27., 1., 58.), 0xe8effa);
        for level in 0..3 {
            let h = 4. + level as f32 * 3.9;
            m.block(vec3(x, h + 1.74, z), vec3(24., 0.32, 55.8), 0x8d96ab);
            for col in 0..28 {
                let (center, size) = if col < 20 {
                    (
                        vec3(x - 11.56, h, z - 25.65 + col as f32 * 2.7),
                        vec3(0.1, 2.52, 2.48),
                    )
                } else {
                    (
                        vec3(x - 9.45 + (col - 20) as f32 * 2.7, h, z + 27.56),
                        vec3(2.48, 2.52, 0.1),
                    )
                };
                let color =
                    [0xffc97f, 0x6786ae, 0x426486, 0xecc89d, 0x8ba9ce][(7 * col + level * 3) % 5];
                let first = m.v.len();
                m.block(center, size, color);
                for v in &mut m.v[first..] {
                    v.kind = 40.;
                }
            }
        }
        for s in [-1., 1.] {
            let p = vec3(s * 14., 0., -58.);
            m.block(p - Vec3::Y * 7., vec3(26., 24., 8.), 0x1f314a);
            for col in 0..7 {
                let foot = p + vec3((col as f32 - 3.) * 3.65, -5., 4.15);
                m.block(foot, vec3(0.23, 16., 0.22), 0x466281);
            }
            for row in 0..6 {
                let at = p + vec3(0., 4.7 + row as f32 * 0.64, 4. - row as f32 * 0.95);
                m.block(at - Vec3::Y * 4., vec3(26., 8., 1.), 0x18263a);
                for j in 0..32 {
                    let id = (j + row * 37 + if s < 0. { 1 } else { 200 }) * 173;
                    let seat = at + Vec3::X * (j as f32 - 15.5) * 0.78;
                    let first = m.v.len();
                    crate::saslong::spectator(m, seat, s, id);
                    let toward_finish = glam::Quat::from_rotation_y(s * 1.08);
                    for v in &mut m.v[first..] {
                        v.p = seat + toward_finish * (v.p - seat);
                        v.n = toward_finish * v.n;
                    }
                }
            }
            let panel = p + vec3(0., 4.45, 4.7);
            m.block(panel, vec3(26., 2.2, 0.22), 0x952035);
            for shift in [-6.4, 6.4] {
                crate::saslong::panel(
                    m,
                    panel + vec3(shift, 0., 0.14),
                    Vec3::X * 12.3,
                    1.95,
                    if shift < 0. { 81 } else { 82 },
                    0xd82040,
                );
            }
        }
    });
}
