//! Ganslern, Kitzbühel. Georeferenz und Quellen in art/ganslern/DATEN.txt.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    saslong::place,
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/ganslern/Rennlinie.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/ganslern/Ganslern.dgm"),
    481,
    481,
    -1200.,
    -1200.,
    5.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/ganslern/Panorama.dgm"),
    241,
    241,
    -12000.,
    -12000.,
    100.,
);
const LENGTH: f32 = 590.;

pub const INFO: CourseInfo = CourseInfo {
    name: "Ganslern",
    town: "Kitzbühel",
    region: "Tirol",
    country: "AUT",
    length: LENGTH,
    start: 1004,
    finish: 811,
    splits: [195., 390.],
    gates: &crate::slalom::set::<59>(LENGTH, 1, false),
    sections: &[
        (0., "Starthang"),
        (73., "Goasweg"),
        (106., "Hinterganslern"),
        (169., "Steilhang"),
        (221., "Höhenweg"),
        (255., "Doppelwelle"),
        (299., "Querfahrt Hohenegg"),
        (340., "Stadl-Kurve"),
        (426., "Talei"),
        (521., "Zielkuppe"),
    ],
    ramps: &[
        (81., 0.35, 17.),
        (181., 1.32, 22.),
        (202., -1.12, 23.),
        (229., 0.65, 19.),
        (262., 0.75, 17.),
        (292., 0.83, 18.),
        (373., -0.6, 22.),
        (518., 0.48, 18.),
    ],
    lips: [-1000.; 4],
    turns: &[],
    huts: &[],
    lifts: &[],
    highlights: "Goasweg  /  Doppelwelle  /  Stadl-Kurve",
    preview: 290.,
    menu: 330.,
};

pub fn town(m: &mut Mesh) {
    // Die Altstadt liegt jenseits der Bahnstrecke am Fuß des Hahnenkamms.
    for row in 0..15 {
        for col in 0..16 {
            let seed = (row * 3571 + col * 2269 + row * col * 17) as usize;
            if seed % 9 < 2 {
                continue;
            }
            let x = 225. + col as f32 * 26. + row as f32 * 12. + (seed % 7) as f32;
            let z = -690. + row as f32 * 28. + (seed % 11) as f32;
            if (x - 481.).abs() < 38. && (z + 524.).abs() < 40. {
                continue;
            }
            crate::stelvio::building(
                m,
                vec3(x, crate::streif::lidar(x, z), z),
                14. + (seed % 6) as f32,
                9. + (seed % 4) as f32 * 2.7,
                seed,
                false,
            );
        }
    }
    // Heller Glockenturm und steiler kupfergrüner Helm über den Stadtdächern.
    let p = vec3(481., crate::streif::lidar(481., -524.), -524.);
    m.block(p + Vec3::Y * 10., vec3(12., 38., 12.), 0xffe6bc);
    m.block(p + Vec3::Y * 29., vec3(14., 1., 14.), 0x57483c);
    for side in [-1., 1.] {
        for axis in [Vec3::X, Vec3::Z] {
            let q = p + axis * side * 6.05 + Vec3::Y * 23.;
            m.block(q, vec3(3.2, 5., 3.2) - axis * 3., 0x383531);
            let normal = axis * side;
            let span = Vec3::Y.cross(normal);
            let a = p + normal * 6.8 + Vec3::Y * 29.5;
            let b = p + normal * 0.18 + Vec3::Y * 48.5;
            m.face(
                [
                    a - span * 6.8,
                    a + span * 6.8,
                    b + span * 0.18,
                    b - span * 0.18,
                ],
                rgb(0x356866),
                0.,
            );
        }
    }
    m.beam(p + Vec3::Y * 48., p + Vec3::Y * 53., 0.17, 0xe2bf74);
    m.beam(
        p + vec3(-1.3, 51., 0.),
        p + vec3(1.3, 51., 0.),
        0.15,
        0xe2bf74,
    );
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if !(start..start + 50.).contains(&348.) {
        return;
    }
    place(m, 348., |m| {
        // Heustadel an der Innenseite der Linkskurve, mit Brettertor und Holzstapel.
        let p = vec3(-28., 1.8, 0.);
        m.block(p, vec3(11., 13., 17.), 0x573925);
        for i in 0..23 {
            m.block(
                p + vec3(5.51, 3., i as f32 * 0.73 - 8.),
                vec3(0.13, 7., 0.65),
                [0x815135, 0x956447, 0x69402c][i % 3],
            );
        }
        for side in [-1., 1.] {
            let q = p + vec3(side * 3.35, 8., 0.);
            let slope = vec3(6.7, -side * 3., 0.);
            m.prism(q, slope, Vec3::Y * 0.55, Vec3::Z * 19., rgb(0x38291e));
            m.prism(
                q + Vec3::Y * 0.45,
                slope,
                Vec3::Y * 0.55,
                Vec3::Z * 19.4,
                rgb(0xf6faff),
            );
            m.beam(
                p + vec3(-4. * side, 0., 8.55),
                p + vec3(4. * side, 6., 8.55),
                0.17,
                0xc09766,
            );
            m.beam(
                p + vec3(side * 5., 6., 8.5),
                p + vec3(0., 9., 8.5),
                0.24,
                0x50321e,
            );
        }
        for i in 0..6 {
            m.beam(
                p + vec3(6., 0.32 * i as f32, 2.),
                p + vec3(6., 0.32 * i as f32, 7.),
                0.18,
                0xc29567,
            );
        }
    });
}
