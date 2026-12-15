//! Olympiabakken im Gudbrandsdalen. UTM 32N, Ursprung E 561000 / N 6815500.
use crate::course::CourseInfo;
use crate::geometry::{rgb, Mesh};
use crate::streif::lidar;
use crate::tour::Grid;
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/kvitfjell/Olympiabakken.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/kvitfjell/Olympiabakken.dgm"),
    1600,
    1050,
    -1499.,
    -1099.,
    2.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/kvitfjell/Gudbrandsdalen.dgm"),
    720,
    660,
    -14975.,
    -16475.,
    50.,
);

pub const INFO: CourseInfo = CourseInfo {
    name: "Olympiabakken",
    town: "Kvitfjell",
    region: "Gudbrandsdalen",
    country: "NOR",
    length: 3035.,
    start: 1020,
    finish: 182,
    splits: [1090., 2080.],
    gates: &crate::tour::gates::<30>(3035., 2),
    sections: &[
        (0., "Kvitfjelleggen"),
        (85., "Gaupereksla"),
        (320., "Orresvingen"),
        (460., "Wintherhogget"),
        (600., "Sletten"),
        (1085., "Russispranget"),
        (1310., "Jansrudhoppet"),
        (1405., "Elgtraversen"),
        (1620., "S-svingen"),
        (1855., "Bukkerittet"),
        (2110., "Bøygen"),
        (2290., "Tommy Moe"),
        (2520., "Løftet"),
        (2620., "Klemma"),
        (2720., "Tunnelhoppet"),
        (2800., "Mæhlumsgeilen"),
        (2920., "Målhoppet"),
    ],
    ramps: &[
        (1141., 2.45, 19.5),
        (1387., 1.13, 16.),
        (2767., 1.26, 17.5),
        (2952., 1.05, 16.),
    ],
    lips: [1134., 1381., 2760., 2946.],
    turns: &[
        125., 257., 338., 428., 606., 780., 927., 1030., 1308., 1400., 1524., 1701., 1848., 1997.,
        2142., 2214., 2404., 2520., 2645., 2715.,
    ],
    huts: &[
        (119., 1.),
        (480., -1.),
        (714., 1.),
        (868., -1.),
        (982., -1.),
        (1258., 1.),
        (1339., -1.),
        (1485., 1.),
        (1609., 1.),
        (2038., -1.),
        (2340., 1.),
        (2650., 1.),
    ],
    lifts: &[],
    highlights: "Russispranget   /   Bøygen   /   Målhoppet",
    preview: 1152.,
    menu: 1100.,
};

const SNOW: u32 = 0xf6fbff;
const RED: u32 = 0xb42d27;
const WOOD: u32 = 0x512423;
const IVORY: u32 = 0xffecd0;
const STEEL: u32 = 0x536574;
const NAVY: u32 = 0x152a3a;

// Rote Holzfassaden mit weißen Fensterkreuzen und weit auskragendem Giebel.
fn farm(m: &mut Mesh, x: f32, z: f32, length: f32, width: f32, height: f32) {
    let eaves = vec3(x, lidar(x, z) + height, z);
    let l = length * 0.5;
    let w = width * 0.5;
    let peak = eaves + Vec3::Y * (0.65 * w);
    m.block(
        eaves - Vec3::Y * (height * 0.5 + 2.),
        vec3(length, height + 4., width),
        RED,
    );
    for side in [-1., 1.] {
        let end = Vec3::X * (l * side);
        let edge = Vec3::Z * (w * side);
        let slope = vec3(0., -0.65, side) * (w + 0.92);
        let n = vec3(0., 1., 0.65 * side).normalize();
        for (dy, thickness, color) in [(-0.15, 0.32, WOOD), (0.18, 0.36, SNOW)] {
            m.prism(
                peak + slope * 0.5 + n * dy,
                Vec3::X * (length + 1.8),
                n * thickness,
                slope * side,
                rgb(color),
            );
        }
        let gable = eaves + end;
        m.face(
            [
                gable - edge,
                peak + end - edge * 0.03,
                peak + end + edge * 0.03,
                gable + edge,
            ],
            rgb(RED),
            0.,
        );
        for sign in [-1., 1.] {
            let corner = gable + edge * sign;
            m.block(
                corner - Vec3::Y * (height * 0.5 + 1.),
                vec3(0.23, height + 2., 0.23),
                IVORY,
            );
            m.beam(peak + end, corner, 0.29, IVORY);
        }
        let door = gable - Vec3::Y * (height - 1.72);
        m.block(door, vec3(0.22, 3.75, 3.5), IVORY);
        m.block(door, vec3(0.25, 3.53, 3.18), WOOD);
        for sign in [-1., 1.] {
            let diag = vec3(0., 1.64, 1.45 * sign);
            let front = door + Vec3::X * (0.16 * side);
            m.beam(front - diag, front + diag, 0.14, IVORY);
        }
        let count = (length / 3.2).round() as i32;
        for i in 0..count {
            let px = length * ((i as f32 + 0.5) / count as f32 - 0.5);
            let p = eaves + edge + vec3(px, -2.02, 0.);
            m.block(p, vec3(1.63, 1.91, 0.19), IVORY);
            m.block(p, vec3(1.36, 1.66, 0.21), NAVY);
            m.block(p, vec3(0.09, 1.75, 0.23), IVORY);
            m.block(p, vec3(1.52, 0.09, 0.23), IVORY);
        }
    }
}

// An der letzten Kante quert die Dovrebahn den Hang im Tunnel.
// Die Gleise enden vor beiden Portalen, der Rennkorridor bleibt frei.
fn railway(m: &mut Mesh) {
    for (x, z, side) in [(1119.1, -285., -1.), (1117., -236., 1.)] {
        let level = 188.45 - INFO.start as f32;
        let along = vec3(-0.042, 0., 1.).normalize() * side;
        let across = Vec3::Y.cross(along);
        let at = |d: f32| vec3(x, level, z) + along * d;
        let y = Vec3::Y;
        let mouth = at(0.);
        m.block(mouth + y * 2.71, vec3(7.7, 7.68, 2.2), STEEL);
        m.block(at(1.08) + y * 2.69, vec3(5.93, 5.86, 0.2), NAVY);
        m.block(mouth + y * 6.66, vec3(8.42, 0.35, 2.9), SNOW);
        let center = at(69.);
        m.prism(
            center - y * 1.81,
            across * 4.9,
            y * 3.4,
            along * 138.,
            rgb(STEEL),
        );
        for j in 0..138 {
            m.prism(
                at(j as f32),
                across * 2.9,
                y * 0.22,
                along * 0.35,
                rgb(WOOD),
            );
        }
        for offset in [-0.75, 0.75] {
            let rail = center + across * offset + y * 0.18;
            m.prism(rail, across * 0.117, y * 0.17, along * 138., rgb(0xb7c7cf));
        }
        let wire = y * 5.47;
        m.beam(at(1.) + wire, at(138.) + wire, 0.056, NAVY);
        for d in [12., 54., 96., 137.] {
            let pole = at(d) + across * 3.35;
            m.block(pole + y * 2.4, vec3(0.28, 12.7, 0.28), NAVY);
            m.beam(pole + y * 6., at(d) + wire - across * 0.7, 0.22, STEEL);
            m.beam(pole + y * 7.5, at(d) + wire, 0.14, STEEL);
            m.block(pole + y * 8.41, vec3(0.34, 0.62, 0.34), RED);
        }
    }
}

pub fn valley(m: &mut Mesh) {
    crate::nationale::towers(m);
}

pub fn express(m: &mut Mesh, s: f32, time: f32) {
    crate::nationale::express(m, s, time);
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    if here(1020.) {
        farm(m, -340., 22., 14., 9., 7.);
        farm(m, -300., 5., 10., 8., 6.);
    }
    if here(1375.) {
        farm(m, -22., -10., 17., 10., 7.);
    }
    // Der Hof Mæhlum links der Abfahrt, vor der Dovrebahn.
    if here(2850.) {
        farm(m, 1026., -299., 13., 10., 6.4);
        farm(m, 1023., -326., 13., 15., 7.8);
        farm(m, 1023., -359., 7., 15., 5.2);
        farm(m, 1068., -357., 23., 10., 7.8);
    }
    if here(2945.) {
        railway(m);
    }
}
