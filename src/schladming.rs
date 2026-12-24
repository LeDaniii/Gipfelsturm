//! Planai-Zielhang. Das Gelände wird auf die FIS-Eckhöhen bezogen.
use crate::{course::CourseInfo, geometry::Mesh, tour::Grid};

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
        (58., "Oberhang"),
        (126., "Rücken"),
        (195., "Erste Zwischenzeit"),
        (242., "Steilhang"),
        (315., "Zielhang"),
        (395., "Zweite Zwischenzeit"),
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

pub use crate::geometry::planai::landmarks;
