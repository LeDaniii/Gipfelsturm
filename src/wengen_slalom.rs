//! Lauberhorn Slalom, Wengen. Georeferenz und Quellen in art/wengen_slalom/DATEN.txt.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    saslong::place,
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/wengen_slalom/Rennlinie.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/wengen/Wengen.dgm"),
    1800,
    1750,
    -1799.,
    -2199.,
    2.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/wengen/Panorama.dgm"),
    650,
    550,
    -4990.,
    -4990.,
    20.,
);
const LENGTH: f32 = 644.;

pub const INFO: CourseInfo = CourseInfo {
    name: "Lauberhorn Slalom",
    town: "Wengen",
    region: "Berner Oberland",
    country: "SUI",
    length: LENGTH,
    start: 1475,
    finish: 1285,
    splits: [215., 440.],
    gates: &crate::slalom::set::<64>(LENGTH, 5, false),
    sections: &[
        (0., "Allmend"),
        (70., "Starthang"),
        (188., "Wengenseite"),
        (258., "Einfahrt Steilhang"),
        (302., "Steilhang"),
        (402., "Geländeschulter"),
        (506., "Zielhang"),
        (588., "Innerwengen"),
    ],
    ramps: &[
        (112., 0.38, 23.),
        (279., 0.46, 22.),
        (315., 0.61, 20.),
        (466., 0.49, 20.),
        (548., 0.36, 20.),
    ],
    lips: [-1000.; 4],
    turns: &[],
    huts: &[],
    lifts: &[],
    highlights: "Allmend  /  Steilhang  /  Zieleinfahrt Innerwengen",
    preview: 290.,
    menu: 330.,
};

pub fn town(m: &mut Mesh) {
    // Locker verstreute Höfe auf der Terrasse von Innerwengen.
    for (group, (cx, cz)) in [
        (-902., -1550.),
        (-1035., -1294.),
        (-1200., -1434.),
        (-886., -1740.),
        (-658., -1965.),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..15 {
            let seed = group * 263 + i * 47 + i * i * 83;
            if seed % 5 < 2 {
                continue;
            }
            let x = cx + ((i % 5) as f32 - 2.) * 37. + (seed % 13) as f32;
            let z = cz + ((i / 5) as f32 - 1.) * 39. + (seed % 17) as f32;
            let p = vec3(x, crate::streif::lidar(x, z), z);
            let h = 5. + (seed % 3) as f32 * 2.7;
            crate::stelvio::building(m, p, 12. + (seed % 5) as f32, h, seed, group < 2);
            m.block(p + vec3(3., h + 2., 2.), vec3(0.95, 4., 0.9), 0x6a5751);
            m.block(p + vec3(3., h + 4., 2.), vec3(1.3, 0.27, 1.3), 0xf3faff);
        }
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if !(start..start + 50.).contains(&18.) {
        return;
    }
    place(m, 18., |m| {
        // Überdachte Umlenkung der Sesselbahn an der Allmend.
        let p = vec3(-30., 0., 0.);
        for z in [-6., 6.] {
            m.block(p + vec3(0., -1., z), vec3(2., 16., 2.), 0x747e85);
            m.block(p + vec3(0., 6., z), vec3(10., 1.2, 1.7), 0x48515b);
        }
        m.block(p + Vec3::Y * 7.7, vec3(11., 2.8, 20.), 0x9e2331);
        m.block(p + Vec3::Y * 9.25, vec3(11.6, 0.55, 20.6), 0xf8fdff);
        for side in [-1., 1.] {
            m.block(
                p + vec3(side * 5.52, 7.85, 0.),
                vec3(0.09, 1.48, 18.3),
                0x254058,
            );
            let a = p + vec3(side * 3.5, 6.1, -7.);
            let b = a + vec3(-41., -34., -55.);
            m.beam(a, b, 0.075, 0x293848);
            for t in [0.13, 0.51, 0.89] {
                let top = a.lerp(b, t);
                let seat = top - Vec3::Y * 3.;
                m.beam(top, seat, 0.09, 0x3e484f);
                m.block(seat, vec3(2.95, 0.23, 1.2), 0x1d2c37);
                m.block(
                    seat + vec3(0., 0.55, side * 0.52),
                    vec3(2.95, 1., 0.22),
                    0xb1262b,
                );
            }
        }
        let tower = p + vec3(-41., -28., -62.);
        m.block(tower - Vec3::Y * 14., vec3(1., 28., 1.), 0x67777e);
        m.prism(
            tower,
            Vec3::X * 9.,
            Vec3::Y * 0.7,
            Vec3::Z * 0.9,
            rgb(0x474f5b),
        );
    });
}
