//! Vom Gamskogel über Hot Air und das Kälberloch in die Weltcuparena.
//! Lokaler Ursprung in BMN M31 bei E 458750, N 238250.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    saslong::{panel, place},
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/zauchensee/Kaelberloch.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/zauchensee/Gamskogel.dgm"),
    800,
    800,
    -1999.5,
    -1999.5,
    5.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/zauchensee/Tauern.dgm"),
    680,
    680,
    -10199.5,
    -10199.5,
    30.,
);

pub const INFO: CourseInfo = CourseInfo {
    name: "Kälberloch",
    town: "Zauchensee",
    region: "Salzburg",
    country: "AUT",
    length: 3005.,
    start: 2176,
    finish: 1380,
    splits: [997., 1926.],
    gates: &crate::tour::gates::<40>(3005., 5),
    sections: &[
        (0., "Startschuss"),
        (230., "Gamskogel II"),
        (354., "Gamsfeld"),
        (578., "Schikane"),
        (748., "Hot Air"),
        (1007., "Jägersprung"),
        (1175., "Gamskogelhütte"),
        (1360., "Einfahrt Kälberloch"),
        (1570., "Kälberloch"),
        (1715., "Wasserschloss"),
        (1854., "Kompression"),
        (1954., "Panorama-Kurve"),
        (2078., "Unterbergweg"),
        (2180., "Lerchwald"),
        (2260., "Lercheneck"),
        (2360., "Schmalzleiten-Einfahrt"),
        (2495., "Schmalzleiten"),
        (2736., "Tischboden"),
        (2860., "Zielsprung"),
        (2972., "Weltcuparena"),
    ],
    ramps: &[
        (787., 2.04, 17.),
        (1056., 1.75, 17.),
        (1456., 1.32, 16.),
        (2893., 1.79, 18.),
    ],
    lips: [780., 1049., 1450., 2886.],
    turns: &[
        124., 217., 400., 602., 756., 887., 1016., 1212., 1439., 1538., 1635., 1735., 1826., 1967.,
        2056., 2155., 2276., 2392., 2542., 2660., 2855.,
    ],
    huts: &[
        (340., 1.),
        (1120., -1.),
        (1530., 1.),
        (1730., -1.),
        (2160., 1.),
        (2520., -1.),
        (2780., 1.),
    ],
    lifts: &[(254., 0.29), (2930., -0.48)],
    highlights: "Hot Air   /   Jägersprung   /   Kälberloch",
    preview: 755.,
    menu: 748.,
};

pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s| (start..start + 50.).contains(&s);
    if here(57.) {
        express(m);
    }
    if here(1285.) {
        place(m, 1285., hut);
    }
    if here(INFO.length) {
        place(m, INFO.length, arena);
    }
}

const SNOW: u32 = 0xf6fcff;
const GLASS: u32 = 0x254556;
const RED: u32 = 0xcc2033;
const STEEL: u32 = 0x6c808d;

// Der Schrägaufzug verbindet die Schwarzwandbahn mit dem Startplateau.
fn express(m: &mut Mesh) {
    let bottom = vec3(-197.22, -64.1, 1009.39);
    let top = vec3(-143.92, 3.5, 1095.57);
    let side = Vec3::Y.cross(top - bottom).normalize();
    let back = side.cross(Vec3::Y);
    for sign in [-1., 1.] {
        let shift = side * (sign * 1.12);
        m.beam(bottom + shift, top + shift, 0.34, STEEL);
    }
    for i in 0..=48 {
        let p = bottom.lerp(top, i as f32 / 48.);
        m.beam(p - side * 1.45, p + side * 1.45, 0.21, STEEL);
        if i % 4 == 0 {
            let foot = p.with_y(crate::streif::lidar(p.x, p.z).min(p.y) - 4.);
            m.beam(foot, p, 1., 0x81919b);
        }
    }
    let car = bottom.lerp(top, 0.75) + Vec3::Y * 2.68;
    // Das waagrechte Abteil sitzt über zwei geneigten Fahrwerken.
    let rail = (top - bottom).normalize();
    for sign in [-1., 1.] {
        let bed = car + side * (sign * 1.12);
        for offset in [-1.91, 1.91] {
            let shoe = bed + rail * offset - Vec3::Y * 2.46;
            m.beam(shoe - rail * 0.64, shoe + rail * 0.64, 0.38, 0x323d48);
            m.beam(shoe, shoe.with_y(car.y - 0.42), 0.31, STEEL);
        }
        m.beam(
            bed - back * 2.44 - Vec3::Y * 0.67,
            bed + back * 2.44 - Vec3::Y * 0.67,
            0.26,
            STEEL,
        );
    }
    for (dy, height, color) in [
        (0., 1.2, RED),
        (1.38, 1.56, GLASS),
        (2.31, 0.3, RED),
        (2.6, 0.28, SNOW),
    ] {
        m.prism(
            car + Vec3::Y * dy,
            side * 3.55,
            Vec3::Y * height,
            back * 5.66,
            rgb(color),
        );
    }
    for sign in [-1., 1.] {
        for i in -2..=2 {
            let p = car + side * (sign * 1.76) + back * (1.38 * i as f32);
            m.block(p + Vec3::Y * 1.38, vec3(0.13, 1.58, 0.13), STEEL);
        }
    }
}

// Sonnenterrasse und Holzgiebel an der Gamskogelbahn.
fn hut(m: &mut Mesh) {
    let c = vec3(40., 0., 0.);
    let timber = 0x5e3526;
    m.block(c - Vec3::Y * 4., vec3(21., 21., 24.), 0xe7a454);
    m.block(c + Vec3::Y * 7., vec3(22., 3., 25.), timber);
    let ridge = c + Vec3::Y * 12.5;
    for side in [-1., 1.] {
        let gable = ridge + Vec3::Z * (12.5 * side);
        let foot = gable - Vec3::Y * 4.2;
        let wing = Vec3::X * (11. * side);
        m.face([foot - wing, foot + wing, gable, gable], rgb(timber), 0.);
        let run = vec3(12.5, -4.7 * side, 0.);
        let pos = ridge + run * (0.5 * side);
        m.prism(pos, run, Vec3::Y * 0.56, Vec3::Z * 28., rgb(0x47261c));
        m.prism(
            pos + Vec3::Y * 0.56,
            run,
            Vec3::Y * 0.62,
            Vec3::Z * 28.,
            rgb(SNOW),
        );
    }
    for i in -3..=3 {
        let p = c + vec3(2.92 * i as f32, 3., 12.);
        m.block(p, vec3(2.48, 3.28, 0.22), GLASS);
        m.block(p - Vec3::Y * 1.68, vec3(2.76, 0.16, 0.55), SNOW);
        let bay = c + vec3(-10.49, 3., 3.24 * i as f32);
        m.block(bay, vec3(0.22, 3.28, 2.75), GLASS);
        m.block(bay + vec3(-0.54, 4., 0.), vec3(0.18, 1.95, 1.73), GLASS);
    }
    let deck = c - Vec3::X * 14.5;
    m.block(deck - Vec3::Y * 5., vec3(8.2, 11., 24.), timber);
    m.block(deck + Vec3::Y * 0.5, vec3(8.3, 0.26, 24.2), SNOW);
    for i in -8..=8 {
        m.block(
            deck + vec3(-4., 1.1, 1.46 * i as f32),
            vec3(0.18, 1.26, 0.18),
            timber,
        );
    }
    m.block(deck + vec3(-4., 1.74, 0.), vec3(0.26, 0.17, 24.), timber);
    for i in -1..=1 {
        let p = deck + vec3(0., 3.5, 7. * i as f32);
        m.block(p - Vec3::Y * 1.4, vec3(0.12, 3., 0.12), STEEL);
        for j in 0..10 {
            let edge = |k: i32| {
                let angle = k as f32 * std::f32::consts::TAU / 10.;
                p + vec3(2.9 * angle.sin(), 0., 2.9 * angle.cos())
            };
            let tip = p + Vec3::Y * 0.96;
            m.face(
                [edge(j), edge(j + 1), tip, tip],
                rgb(if j % 2 == 0 { RED } else { SNOW }),
                0.,
            );
        }
    }
    panel(
        m,
        c + vec3(0., 6.95, 12.56),
        Vec3::X * 11.,
        2.,
        79,
        0x0b3246,
    );
}

// Gestaffelte, verglaste Talstation hinter dem Auslauf.
fn arena(m: &mut Mesh) {
    let c = vec3(-71., -14.5, -101.);
    m.block(c - Vec3::Y * 3., vec3(86., 17., 30.), 0x84949d);
    for i in -10..=10 {
        let x = i as f32 * 4.;
        let p = c + vec3(x, 10. - 0.002 * x * x, 14.8 - x * x * 0.003);
        m.block(p - Vec3::Z * 12., vec3(4., 11., 24.), GLASS);
        m.block(p + Vec3::Z * 0.15, vec3(0.21, 11., 0.34), STEEL);
        for y in [-4.6, 0., 4.6] {
            m.block(p + vec3(0., y, 0.3), vec3(4.05, 0.42, 0.63), 0xbecdd5);
        }
        let roof = p + vec3(0., 6., -11.5);
        m.block(roof, vec3(4.12, 1.06, 30.), RED);
        m.block(roof + Vec3::Y * 0.82, vec3(4.12, 0.64, 30.), SNOW);
    }
    let sign = c + vec3(0., 12., 15.54);
    m.block(sign, vec3(23., 4.18, 0.64), 0x0b3246);
    panel(m, sign + Vec3::Z * 0.36, Vec3::X * 22., 4., 77, 0x0b3246);
}
