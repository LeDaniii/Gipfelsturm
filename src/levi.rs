//! Levi Black in Levi. Georeferenz und Profil siehe art/levi/DATEN.txt.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    saslong::place,
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/levi/Linie.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/levi/Nah.dgm"),
    241,
    241,
    -1200.,
    -1200.,
    10.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/levi/Fern.dgm"),
    241,
    241,
    -12000.,
    -12000.,
    100.,
);
const LENGTH: f32 = 652.;
pub const INFO: CourseInfo = CourseInfo {
    name: "Levi Black",
    town: "Levi",
    region: "Lappland",
    country: "FIN",
    length: LENGTH,
    start: 438,
    finish: 258,
    splits: [219., 434.],
    gates: &crate::slalom::set::<69>(LENGTH, 3, false),
    sections: &[
        (0., "Levitunturi"),
        (86., "Oberer Rücken"),
        (166., "Gleitstück"),
        (262., "Einfahrt zur Kante"),
        (320., "Black-Steilhang"),
        (459., "Untere Traverse"),
        (550., "Ausfahrt"),
        (600., "Gondoli-Ziel"),
    ],
    ramps: &[(117., 0.18, 21.), (298., 0.39, 26.), (494., 0.27, 19.)],
    lips: [-1000.; 4],
    turns: &[],
    huts: &[],
    lifts: &[],
    highlights: "Lappland  /  Flacher Auftakt  /  Steile Geländekante",
    preview: 305.,
    menu: 353.,
};

pub fn town(m: &mut Mesh) {
    let finish = crate::race::frame(LENGTH);
    // Kleine Gruppen von Blockhäusern an der Gondelbahn.
    for (group, dx, dz) in [(-1., -120., 145.), (1., 139., 193.), (1., -41., 325.)] {
        for n in 0..16 {
            let mut p = finish.at(dx + group * (n % 4) as f32 * 25.)
                + finish.forward() * (dz + (n / 4) as f32 * 28. + 7. * (n as f32).sin());
            p.y = crate::streif::lidar(p.x, p.z);
            let wood = [0x773734, 0x44332f, 0x704939][n % 3];
            m.block(p - Vec3::Y, vec3(12., 10., 8.), wood);
            for side in [-1., 1.] {
                m.prism(
                    p + vec3(side * 3.45, 5.1, 0.),
                    vec3(6.9, -side * 2.7, 0.),
                    Vec3::Y * 0.72,
                    Vec3::Z * 9.8,
                    rgb(0xdfeeff),
                );
                m.block(
                    p + vec3(side * 6.05, 2., 0.),
                    vec3(0.19, 1.55, 4.6),
                    0xffb665,
                );
                m.block(p + vec3(side * 6.16, 2., 0.), vec3(0.15, 1.7, 0.2), wood);
            }
            m.block(p + vec3(2., 5., 1.), vec3(0.9, 4.8, 0.9), 0x372c32);
        }
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if !(start..start + 50.).contains(&LENGTH) {
        return;
    }
    place(m, LENGTH, |m| {
        // Station mit blauer Glasfront und vorgeschobenen Gondeln.
        let station = vec3(43., 0., -33.);
        m.block(station - Vec3::Y * 5., vec3(27., 19., 33.), 0x283348);
        m.block(station + Vec3::Y * 6.8, vec3(28., 4.7, 34.), 0x1b6290);
        m.block(station + Vec3::Y * 9.3, vec3(30., 0.7, 36.), 0xe6f5ff);
        for col in -6..=6 {
            m.block(
                station + vec3(-14.1, 6.8, col as f32 * 2.5),
                vec3(0.3, 4.7, 0.17),
                0xbac7d3,
            );
        }
        let tower = vec3(53.5, 42., 112.);
        m.block(tower - Vec3::Y * 26., vec3(1.35, 52., 1.35), 0x485464);
        m.block(tower, vec3(16., 0.72, 0.83), 0x566272);
        for x in [36., 49.] {
            let a = vec3(x, 8., -16.);
            let b = vec3(x + 11., 42., 112.);
            m.beam(tower - Vec3::Y * 5., b, 0.42, 0x566272);
            m.beam(a, b, 0.11, 0x1a2532);
            for t in [0.08, 0.41, 0.74] {
                let hook = a.lerp(b, t);
                m.beam(hook, hook - Vec3::Y * 2., 0.16, 0x31343d);
                let cabin = hook - Vec3::Y * 3.;
                m.block(cabin, vec3(2.6, 2.5, 2.3), 0x1265bf);
                m.block(cabin + Vec3::Y * 0.3, vec3(2.66, 1.4, 2.36), 0x162b42);
                m.block(cabin + Vec3::Y * 1.3, vec3(2.73, 0.2, 2.44), 0xe2f3ff);
            }
        }
        // A-förmige Holzkonstruktion mit beleuchteter Giebelfront.
        let lodge = vec3(-39., 0., -33.);
        m.block(lodge - Vec3::Y * 4., vec3(20., 17., 20.), 0x5c3329);
        for side in [-1., 1.] {
            m.prism(
                lodge + vec3(side * 5.7, 8., 0.),
                vec3(11.4, -side * 10., 0.),
                Vec3::Y * 0.85,
                Vec3::Z * 23.,
                rgb(0xe2f2ff),
            );
        }
        for i in -5..=5 {
            let h = 11.6 - (i as f32).abs() * 1.48;
            let first = m.v.len();
            m.block(
                lodge + vec3(i as f32 * 1.68, h * 0.5, 10.1),
                vec3(1.47, h, 0.26),
                0xffb461,
            );
            for v in &mut m.v[first..] {
                v.kind = 40.;
            }
        }
    });
}
