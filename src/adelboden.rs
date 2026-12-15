//! Chuenisbärgli, Adelboden. Georeferenz und Quellen in art/adelboden/DATEN.txt.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    saslong::place,
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/adelboden/Rennlinie.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/adelboden/Chuenis.dgm"),
    2000,
    1500,
    -1704.,
    -1362.,
    2.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/adelboden/Panorama.dgm"),
    241,
    241,
    -12000.,
    -12000.,
    100.,
);
const LENGTH: f32 = 622.;

pub const INFO: CourseInfo = CourseInfo {
    name: "Chuenisbärgli",
    town: "Adelboden",
    region: "Berner Oberland",
    country: "SUI",
    length: LENGTH,
    start: 1513,
    finish: 1302,
    splits: [232., 484.],
    gates: &crate::slalom::set::<62>(LENGTH, 4, false),
    sections: &[
        (0., "Slalomstart"),
        (95., "Starthang"),
        (189., "Geländekante"),
        (251., "Chäla"),
        (324., "Einfahrt Zielhang"),
        (391., "Giisbrunni"),
        (531., "Skiarena Boden"),
    ],
    ramps: &[
        (115., 0.44, 22.),
        (198., 0.59, 23.),
        (310., 0.37, 21.),
        (404., 0.57, 25.),
        (518., 0.33, 18.),
    ],
    lips: [-1000.; 4],
    turns: &[],
    huts: &[],
    lifts: &[],
    highlights: "Chäla  /  Steiler Zielhang Giisbrunni  /  Skiarena Boden",
    preview: 290.,
    menu: 330.,
};

pub fn town(m: &mut Mesh) {
    // Chaletgruppen am Gegenhang, mit freien Wiesen zwischen den Weilern.
    for (group, (cx, cz)) in [
        (560., -510.),
        (742., -337.),
        (790., -55.),
        (490., -810.),
        (835., -765.),
        (92., -855.),
    ]
    .into_iter()
    .enumerate()
    {
        for i in 0..28 {
            let seed = group * 173 + i * 139 + i * i * 11;
            if seed % 8 == 1 {
                continue;
            }
            let x = cx + ((i % 7) as f32 - 3.) * 32. + (seed % 13) as f32;
            let z = cz + ((i / 7) as f32 - 2.) * 34. + (x - cx) * 0.25 + (seed % 11) as f32;
            let p = vec3(x, crate::streif::lidar(x, z), z);
            let h = 6.5 + (seed % 3) as f32 * 2.7;
            crate::stelvio::building(m, p, 15., h, seed, group < 2);
            // Durchlaufende Holzbalkone mit weißen Schneekanten.
            for j in 0..(h / 3.) as usize {
                let b = p + vec3(0., h - 2.8 - j as f32 * 2.8, 6.65);
                m.block(b, vec3(15.6, 1.05, 1.25), 0x6a3924);
                m.block(b + Vec3::Y * 0.57, vec3(15.8, 0.12, 1.38), 0xe8f5ff);
            }
        }
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if !(start..start + 50.).contains(&275.) {
        return;
    }
    place(m, 275., |m| {
        // Festzelt oberhalb des Zielhangs. Die Stirnseite zeigt zum Start.
        let p = vec3(-35., -3.4, -8.);
        m.block(p - Vec3::Y * 2., vec3(19., 13., 30.), 0xe6ecf1);
        for side in [-1., 1.] {
            m.prism(
                p + vec3(side * 5., 6., 0.),
                vec3(10., -3.1 * side, 0.),
                Vec3::Y * 0.47,
                Vec3::Z * 31.,
                rgb(0xfafcff),
            );
            for i in 0..9 {
                let q = p + vec3(side * 9.52, 2.4, i as f32 * 3.25 - 13.);
                m.block(q, vec3(0.13, 2.65, 2.85), 0x475e72);
                m.block(q + Vec3::Y * 1.35, vec3(0.24, 0.22, 3.25), 0xcc1e31);
            }
        }
        // Videowand an der Chäla mit Schweizerkreuz und Stahlrahmen.
        let q = p + vec3(3., 7.4, 17.);
        for x in [-5., 5.] {
            m.block(q + vec3(x, -4., 0.), vec3(0.46, 15., 0.46), 0x555b66);
        }
        m.block(q, vec3(14., 8., 0.7), 0x152636);
        m.block(q + Vec3::Z * 0.37, vec3(13.45, 7.45, 0.09), 0xc10c20);
        for (x, y) in [(1.48, 5.1), (5.1, 1.48)] {
            m.block(q + Vec3::Z * 0.44, vec3(x, y, 0.08), 0xffffff);
        }
    });
}
