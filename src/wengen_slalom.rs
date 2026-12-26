//! Lauberhorn Slalom, Wengen. Georeferenz und Quellen in art/wengen_slalom/DATEN.txt.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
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
    allmend(m);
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

// Die Seile und beide Stationen bleiben über die gesamte Abfahrt sichtbar.
fn allmend(m: &mut Mesh) {
    let d = vec3(-1., 0., 0.31).normalize();
    let right = d.cross(Vec3::Y);
    let start = vec3(-361., crate::streif::lidar(-361., -1415.) + 10., -1415.);
    let center = start - d * 7.;
    // Überdachte Umlenkung der Sesselbahn an der Allmend.
    let mut part = |at, w: f32, h: f32, depth: f32, c| {
        m.prism(at, right * w, Vec3::Y * h, -d * depth, rgb(c));
    };
    for z in [-6., 6.] {
        let at = center + d * z;
        let height = at.y - crate::streif::lidar(at.x, at.z) + 4.;
        part(at - Vec3::Y * (0.5 * height), 2., height, 2., 0x747e85);
        part(at - Vec3::Y * 0.14, 10., 1.2, 1.7, 0x48515b);
    }
    part(center + Vec3::Y * 1.6, 11., 2.8, 20., 0x9e2331);
    part(center + Vec3::Y * 3.15, 11.6, 0.55, 20.6, 0xf8fdff);
    for side in [-1., 1.] {
        part(
            center + right * (side * 5.52) + Vec3::Y * 1.75,
            0.09,
            1.48,
            18.3,
            0x254058,
        );
    }
    crate::alpen::lift_line(
        m,
        start,
        d,
        3.5,
        &[
            (75., 21.),
            (155., 15.),
            (235., 15.),
            (317., 17.),
            (384., 17.),
            (452., 10.),
        ],
        crate::nationale::chair,
    );
}

// Keine weiteren abschnittsweise eingeblendeten Bauten.
pub fn landmarks(_: &mut Mesh, _: f32) {}
