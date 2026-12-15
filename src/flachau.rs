//! Hermann-Maier-Weltcupstrecke in Flachau. Georeferenz und Profil siehe art/flachau/DATEN.txt.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    saslong::place,
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/flachau/Linie.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/flachau/Nah.dgm"),
    241,
    241,
    -1200.,
    -1200.,
    10.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/flachau/Fern.dgm"),
    241,
    241,
    -12000.,
    -12000.,
    100.,
);
const LENGTH: f32 = 637.;
pub const INFO: CourseInfo = CourseInfo {
    name: "Hermann-Maier-Weltcupstrecke",
    town: "Flachau",
    region: "Salzburger Land",
    country: "AUT",
    length: LENGTH,
    start: 1146,
    finish: 955,
    splits: [208., 428.],
    gates: &crate::slalom::set::<65>(LENGTH, 6, false),
    sections: &[
        (0., "Maier-Starthaus"),
        (92., "Oberer Wechsel"),
        (166., "Flachstück"),
        (213., "Steilere Einfahrt"),
        (314., "Mittelhang"),
        (430., "Unterer Rücken"),
        (524., "Zielkurve"),
        (593., "Weltcup-Arena"),
    ],
    ramps: &[
        (102., 0.22, 16.),
        (205., 0.35, 22.),
        (404., 0.26, 20.),
        (517., 0.24, 21.),
    ],
    lips: [-1000.; 4],
    turns: &[],
    huts: &[],
    lifts: &[],
    highlights: "Flutlicht im Ennstal  /  Wechselndes Gefälle  /  Lange Zielkurve",
    preview: 228.,
    menu: 414.,
};

pub fn town(m: &mut Mesh) {
    let finish = crate::race::frame(LENGTH);
    // Entlang des Talbodens bleiben zwischen den Höfen breite Wiesen frei.
    for row in 0..14 {
        for col in 0..28 {
            let id = (row * 28 + col + 1) as usize;
            if (id * 71 % 17) < 5 {
                continue;
            }
            let dx = (col as f32 - 13.5) * 35. + 14. * (row as f32 * 0.65).sin();
            let dz = 118. + row as f32 * 34. + 12. * (dx * 0.02).sin();
            let mut p = finish.at(dx) + finish.forward() * dz;
            p.y = crate::streif::lidar(p.x, p.z);
            if p.y > -151. {
                continue;
            }
            let height = 6. + 3. * (id % 3) as f32;
            crate::stelvio::building(
                m,
                p,
                13. + (id * 7 % 6) as f32,
                height,
                id,
                row <= 2 && dx.abs() < 100.,
            );
            if id % 5 == 1 {
                m.block(p + vec3(12., -1., 9.), vec3(7., 10., 11.), 0x663b2a);
                m.block(p + vec3(12., 4.2, 9.), vec3(8.5, 0.65, 12.5), 0xf0f6ff);
            }
        }
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if !(start..start + 50.).contains(&LENGTH) {
        return;
    }
    place(m, LENGTH, |m| {
        // Überdachte Zielterrassen mit rot-weißen Brüstungen und Fachwerkträgern.
        for side in [-1., 1.] {
            let p = vec3(side * 39., 0., -27.);
            m.block(p - Vec3::Y * 5., vec3(22., 16., 43.), 0x283345);
            for floor in 0..2 {
                let y = 4.8 + floor as f32 * 3.65;
                m.block(p + Vec3::Y * y, vec3(18., 3.55, 42.), 0x345775);
                for i in -7..=7 {
                    let post = p + vec3(-side * 9.15, y, i as f32 * 2.9);
                    m.block(post, vec3(0.32, 3.8, 0.23), 0xbbc5c7);
                    let first = m.v.len();
                    m.block(
                        post + vec3(-side * 0.17, 0.74, 0.),
                        vec3(0.18, 0.22, 2.77),
                        0xffdca2,
                    );
                    for v in &mut m.v[first..] {
                        v.kind = 40.;
                    }
                }
                let fascia = p + vec3(-side * 11., y - 1.2, 0.);
                m.block(fascia, vec3(0.42, 1.35, 43.), 0xcd1734);
                m.block(
                    fascia - Vec3::X * side * 0.24,
                    vec3(0.08, 0.45, 43.),
                    0xffffff,
                );
                m.block(p + Vec3::Y * (y - 1.9), vec3(22., 0.24, 43.), 0xc6d4e5);
            }
            m.prism(
                p + Vec3::Y * 11.3,
                vec3(25., -side * 1.6, 0.),
                Vec3::Y * 0.6,
                Vec3::Z * 46.,
                rgb(0xe4efff),
            );
            for i in -5..=5 {
                let joint = p + vec3(-side * 11., 10.4, i as f32 * 4.);
                m.beam(joint, joint + vec3(0., 1.34, 2.), 0.17, 0x899eb4);
                m.beam(joint, joint + vec3(0., 1.34, -2.), 0.17, 0x899eb4);
            }
        }
    });
}
