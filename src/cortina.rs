//! Von Pomedes über die Felsrinne des Schuss hinunter nach Rumerlo.
//! Lokaler Ursprung in der Italy zone bei E 7007000, N 5148000.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    race::{frame, half_width},
    saslong::place,
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/cortina/Olympia.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/cortina/Tofane.dgm"),
    800,
    800,
    -1997.5,
    -1997.5,
    5.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/cortina/Dolomiten.dgm"),
    680,
    680,
    -10197.5,
    -10197.5,
    30.,
);

pub const INFO: CourseInfo = CourseInfo {
    name: "Olympia delle Tofane",
    town: "Cortina d'Ampezzo",
    region: "Venetien",
    country: "ITA",
    length: 2660.,
    start: 2320,
    finish: 1560,
    splits: [791., 1715.],
    gates: &crate::tour::gates::<37>(2660., 3),
    sections: &[
        (0., "Pomedes"),
        (156., "Prima traversa"),
        (297., "Bivio Caprioli"),
        (419., "Tofana Schuss"),
        (750., "Duca d'Aosta"),
        (1010., "Gobba del Delta"),
        (1150., "Diagonale"),
        (1320., "Gran Curvone"),
        (1530., "Scarpadon"),
        (1654., "Festis"),
        (1760., "Pale di Rumerlo"),
        (2012., "Van de Rumerlo"),
        (2160., "Variante di Rumerlo"),
        (2410., "Diagonale finale"),
        (2530., "Salto di arrivo"),
        (2628., "Rumerlo"),
    ],
    ramps: &[
        (540., 1.56, 16.),
        (876., 2.08, 18.),
        (2120., 1.78, 17.),
        (2592., 1.86, 17.),
    ],
    lips: [534., 869., 2113., 2585.],
    turns: &[
        114., 195., 312., 456., 548., 710., 810., 938., 1096., 1354., 1518., 1710., 1833., 2160.,
        2300., 2424., 2506.,
    ],
    huts: &[
        (181., 1.),
        (970., -1.),
        (1170., 1.),
        (1440., 1.),
        (1620., -1.),
        (1928., 1.),
        (2185., -1.),
        (2402., 1.),
    ],
    lifts: &[(218., -0.22), (1830., 0.26)],
    highlights: "Tofana Schuss   /   Gran Curvone   /   Rumerlo",
    preview: 495.,
    menu: 463.,
};

// Über den geglätteten Pistenrand hinausragende Dolomitbänke. Die rechte
// Wand überragt die linke, die Felssporne enden vor der Duca-d'Aosta-Wiese.
fn wall(s: f32, side: f32) -> [Vec3; 11] {
    let f = frame(s);
    let u = (s - 480.) / 200.;
    let taper = (4. * u * (1. - u)).max(0.);
    let rib = (s * 0.32 - 1.7 * side).sin();
    let gap = (s * 0.131 + side).cos().max(0.).powi(5);
    let relief = if side > 0. { 48. } else { 29. };
    let height = taper * (relief + 5.2 * rib - 9. * gap + 3.8 * (s * 0.87).sin());
    let foot = half_width(s) + 5.8 + 1.4 * rib + 3.9 * gap;
    let at = |x: f32, h: f32| f.p + f.right() * (side * (foot + x)) + Vec3::Y * (-9. + height * h);
    [
        at(0., 0.),
        at(1.7, 0.28),
        at(1.6 + rib, 0.48),
        at(3.9 + rib, 0.5),
        at(3.1 + 1.6 * rib, 0.65),
        at(4.5 + gap, 0.79),
        at(6.7 + gap, 0.8),
        at(7.5 - rib, 0.97),
        at(10.2, 1.),
        at(16.7, 0.88),
        at(25., 0.),
    ]
}

fn schuss(m: &mut Mesh, start: f32) {
    for side in [-1., 1.] {
        for i in 0..80 {
            let s = 480. + i as f32 * 2.5;
            if !(start..start + 50.).contains(&s) {
                continue;
            }
            let a = wall(s, side);
            let b = wall(s + 2.5, side);
            for j in 0..a.len() - 1 {
                let mut p = [a[j], a[j + 1], b[j + 1], b[j]];
                if side < 0. {
                    p.reverse();
                }
                let stone = [0x776963, 0x978275, 0xab9581, 0x887468][j % 4];
                // Das Felsmaterial lässt Schnee auf den geneigten Simsen liegen.
                m.face(p, rgb(stone), 16.);
            }
        }
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if start < 680. && start + 50. > 480. {
        schuss(m, start);
    }
    if (start..start + 50.).contains(&814.) {
        place(m, 814., rifugio);
    }
}

// Helle Putzfassade, dunkler Holzgiebel und die überdachte Sonnenterrasse.
fn rifugio(m: &mut Mesh) {
    let wall = 0xffe6bc;
    let wood = 0x5b3425;
    let trim = 0xa22728;
    let snow = 0xf6faff;
    let c = vec3(-34., 0., 0.);
    m.block(c - Vec3::Y * 4., vec3(16., 21., 21.), wall);
    m.block(c + Vec3::Y * 7.6, vec3(16.3, 2.35, 21.3), wood);
    let ridge = c + Vec3::Y * 12.2;
    for side in [-1., 1.] {
        let gable = ridge + Vec3::Z * (10.63 * side);
        let eave = gable - Vec3::Y * 3.6;
        let span = Vec3::X * (8.14 * side);
        m.face([eave - span, eave + span, gable, gable], rgb(wood), 0.);
        let x = vec3(9.6, -4.25 * side, 0.);
        let middle = ridge + x * (0.5 * side);
        m.prism(middle, x, Vec3::Y * 0.44, Vec3::Z * 23.8, rgb(wood));
        m.prism(
            middle + Vec3::Y * 0.52,
            x,
            Vec3::Y * 0.62,
            Vec3::Z * 24.,
            rgb(snow),
        );
    }
    for y in [2., 5., 7.63] {
        for i in -2..=2 {
            let w = c + vec3(3.06 * i as f32, y, 10.69);
            m.block(w, vec3(1.32, 1.79, 0.18), 0x203646);
            for side in [-1., 1.] {
                m.block(w + Vec3::X * (0.98 * side), vec3(0.55, 1.78, 0.22), trim);
            }
            m.block(w - Vec3::Y * 0.92, vec3(2.64, 0.15, 0.37), snow);
        }
        for i in -3..=3 {
            m.block(
                c + vec3(8.15, y, i as f32 * 2.94),
                vec3(0.19, 1.78, 1.86),
                0x253948,
            );
        }
    }
    let deck = c + Vec3::X * 11.;
    m.block(deck - Vec3::Y * 4., vec3(6., 8., 21.), wood);
    m.block(deck, vec3(6.23, 0.26, 21.4), snow);
    for i in -3..=3 {
        let p = deck + vec3(2.64, 1.66, i as f32 * 3.36);
        m.block(p, vec3(0.24, 3.42, 0.24), wood);
    }
    for i in -10..=10 {
        let roof = deck + vec3(0., 3.64, i as f32);
        m.prism(
            roof,
            vec3(6.42, -0.92, 0.),
            Vec3::Y * 0.33,
            Vec3::Z,
            rgb(if i % 2 == 0 { trim } else { snow }),
        );
    }
}
