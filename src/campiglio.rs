//! Canalone Miramonti in Madonna di Campiglio. Georeferenz und Profil siehe art/campiglio/DATEN.txt.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    saslong::place,
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/campiglio/Linie.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/campiglio/Nah.dgm"),
    241,
    241,
    -1200.,
    -1200.,
    10.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/campiglio/Fern.dgm"),
    241,
    241,
    -12000.,
    -12000.,
    100.,
);
const LENGTH: f32 = 470.;
pub const INFO: CourseInfo = CourseInfo {
    name: "Canalone Miramonti",
    town: "Madonna di Campiglio",
    region: "Trentino",
    country: "ITA",
    length: LENGTH,
    start: 1730,
    finish: 1550,
    splits: [151., 317.],
    gates: &crate::slalom::set::<50>(LENGTH, 2, false),
    sections: &[
        (0., "Mini Centrale"),
        (68., "Secondo cambio"),
        (126., "Diagonale"),
        (192., "Ginocchio"),
        (243., "Muro del Miramonti"),
        (351., "Fine muro"),
        (405., "Dossi"),
        (442., "Magazzino"),
    ],
    ramps: &[
        (83., 0.27, 19.),
        (191., 0.34, 23.),
        (384., 0.36, 17.),
        (416., 0.41, 16.),
        (444., 0.19, 14.),
    ],
    lips: [-1000.; 4],
    turns: &[],
    huts: &[],
    lifts: &[],
    highlights: "3Tre  /  Hängende Diagonale  /  Zwei Wellen vor dem Ziel",
    preview: 238.,
    menu: 301.,
};

pub fn town(m: &mut Mesh) {
    let finish = crate::race::frame(LENGTH);
    for row in 0..11 {
        for col in 0..24 {
            let id = (row * 24 + col + 1) as usize;
            let x = (col as f32 - 11.5) * 26. + 9. * (row as f32 * 0.52).sin();
            let z = 101. + row as f32 * 28. + 12. * (x * 0.024).cos();
            let mut p = finish.at(x) + finish.forward() * z;
            p.y = crate::streif::lidar(p.x, p.z);
            if p.y > -138. || id % 11 < 2 {
                continue;
            }
            crate::stelvio::building(
                m,
                p,
                14. + (id * 7 % 5) as f32,
                9. + (id * 13 % 4) as f32 * 3.,
                id,
                row < 2 && x.abs() < 114.,
            );
        }
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if !(start..start + 50.).contains(&LENGTH) {
        return;
    }
    place(m, LENGTH, |m| {
        // Loggien am Zielplatz mit umlaufenden Holzbalkonen.
        for (x, z, levels) in [(-37., -18., 4), (39., -29., 5), (-40., -51., 3)] {
            let p = vec3(x, 0., z);
            let h = levels as f32 * 3.25 + 1.;
            m.block(
                p + Vec3::Y * (h * 0.5 - 6.),
                vec3(18., h + 12., 24.),
                0xe3c4a0,
            );
            for level in 0..levels {
                let y = level as f32 * 3.25 + 1.6;
                let corner = p + vec3(-x.signum() * 9.06, y, 0.);
                for col in -3..=3 {
                    let pane = corner + Vec3::Z * col as f32 * 3.15;
                    m.block(pane, vec3(0.16, 2.4, 2.2), 0x56352a);
                    let first = m.v.len();
                    m.block(
                        pane - Vec3::X * x.signum() * 0.1,
                        vec3(0.09, 2.1, 1.48),
                        if (col + level) % 3 == 0 {
                            0x486385
                        } else {
                            0xffcd83
                        },
                    );
                    for v in &mut m.v[first..] {
                        v.kind = 40.;
                    }
                }
                m.block(
                    corner + vec3(-x.signum() * 0.8, -1.18, 0.),
                    vec3(2., 0.22, 24.5),
                    0x543329,
                );
                m.block(
                    corner + vec3(-x.signum() * 1.7, -0.65, 0.),
                    vec3(0.2, 0.94, 24.5),
                    0x793f2a,
                );
                m.block(
                    corner + vec3(-x.signum() * 1.7, -0.14, 0.),
                    vec3(0.29, 0.12, 24.6),
                    0xf1f5ff,
                );
            }
            for side in [-1., 1.] {
                m.prism(
                    p + vec3(side * 5.2, h + 1.4, 0.),
                    vec3(10.4, -side * 3.2, 0.),
                    Vec3::Y * 0.63,
                    Vec3::Z * 26.,
                    rgb(0xe4efff),
                );
            }
        }
        // Beleuchtete Trikolore am Vordach der Zeitnahme.
        for (i, c) in [0x009859, 0xffffff, 0xdf2735].into_iter().enumerate() {
            m.block(
                vec3(-25.9, 3.8, -25. + 8. * i as f32),
                vec3(0.55, 0.8, 8.),
                c,
            );
        }
    });
}
