//! TV-Kamera am Start. Stativ und Schwenkkopf bleiben aufrecht,
//! die optische Achse (+Z) neigt sich zum Fahrer.
use crate::geometry::{rgb, Mesh};
use glam::{vec3, Mat3, Vec3};

const BLACK: u32 = 0x090d12;
const CARBON: u32 = 0x1b222a;
const STEEL: u32 = 0x5c6872;
const SILVER: u32 = 0x95a3b0;

fn mm(x: i16, y: i16, z: i16) -> Vec3 {
    vec3(x as f32, y as f32, z as f32) * 0.001
}

fn tripod(m: &mut Mesh) {
    for k in 0..3 {
        let leg = Mat3::from_rotation_y(k as f32 * std::f32::consts::TAU / 3.);
        let at = |x, y, z| leg * mm(x, y, z);
        let shoe = at(0, 15, 350);
        m.block(shoe, mm(56, 30, 56), BLACK);
        m.beam(shoe, at(0, 664, 186), 0.024, STEEL);
        m.beam(at(0, 232, 296), mm(0, 232, 0), 0.015, CARBON);
        for side in [-1, 1] {
            m.beam(
                at(side * 20, 574, 208),
                at(side * 20, 1165, 58),
                0.023,
                CARBON,
            );
        }
        m.beam(at(0, 562, 211), at(0, 615, 198), 0.063, BLACK);
        m.beam(at(0, 615, 198), at(0, 624, 196), 0.064, SILVER);
    }
    m.block(mm(0, 1168, 0), mm(142, 65, 143), BLACK);
    m.block(mm(0, 1206, 0), mm(126, 14, 131), STEEL);
    m.block(mm(0, 1266, 0), mm(136, 110, 150), CARBON);
    m.beam(mm(-60, 1270, 0), mm(-106, 1150, -246), 0.022, STEEL);
    m.beam(mm(-106, 1150, -246), mm(-127, 1095, -358), 0.038, BLACK);
}

fn lens(m: &mut Mesh) {
    let point = |angle: i32, radius: i16, z: i16| {
        let (s, c) = (angle as f32 * std::f32::consts::TAU / 16.).sin_cos();
        vec3(c * radius as f32, s * radius as f32, z as f32) * 0.001
    };
    // Zoomring, Fokus, Metallfassung und zurückgesetztes Frontglas.
    let mut previous = (60, 72);
    for (r, z, color) in [
        (60, 117, STEEL),
        (63, 117, CARBON),
        (63, 162, BLACK),
        (63, 170, SILVER),
        (69, 183, STEEL),
        (69, 227, CARBON),
        (70, 234, 0xbc311f),
        (70, 253, BLACK),
        (58, 253, STEEL),
        (53, 246, BLACK),
    ] {
        let (r0, z0) = previous;
        for i in 0..16 {
            m.face(
                [
                    point(i, r0, z0),
                    point(i + 1, r0, z0),
                    point(i + 1, r, z),
                    point(i, r, z),
                ],
                rgb(color),
                0.,
            );
        }
        previous = (r, z);
    }
    for i in (0..16).step_by(2) {
        m.face(
            [
                mm(0, 0, 246),
                point(i, 53, 246),
                point(i + 1, 53, 246),
                point(i + 2, 53, 246),
            ],
            rgb(0x11314e),
            15.,
        );
    }
    // Rechteckige, nach vorn aufgeweitete Sonnenblende.
    let corners = [(-1, -1), (1, -1), (1, 1), (-1, 1), (-1, -1)];
    for edge in corners.windows(2) {
        let [(x, y), (u, v)] = [edge[0], edge[1]];
        m.face(
            [
                mm(71 * x, 71 * y, 222),
                mm(71 * u, 71 * v, 222),
                mm(113 * u, 83 * v, 318),
                mm(113 * x, 83 * y, 318),
            ],
            rgb(CARBON),
            0.,
        );
    }
}

pub(super) fn camera(m: &mut Mesh, feet: Vec3, target: Vec3) {
    let first = m.v.len();
    tripod(m);
    let pivot = mm(0, 1310, 0);
    let optical = mm(0, 1430, 0);
    let head = m.v.len();
    m.block(mm(0, -105, 0), mm(131, 36, 255), BLACK);
    m.block(mm(0, -4, -38), mm(156, 174, 248), CARBON);
    m.block(mm(0, -8, -192), mm(132, 148, 65), BLACK);
    for side in [-1, 1] {
        for j in 0..5 {
            m.block(mm(side * 79, 45, -123 + j * 13), mm(5, 50, 6), BLACK);
        }
        m.block(mm(side * 79, -53, -5), mm(6, 23, 56), STEEL);
    }
    lens(m);
    // Tragegriff, Monitor mit Lichtschacht und rote Sendekontrolle.
    for z in [-93, 46] {
        m.block(mm(0, 111, z), mm(28, 64, 26), BLACK);
    }
    m.block(mm(0, 142, -26), mm(32, 26, 174), CARBON);
    m.block(mm(0, 156, -135), mm(184, 118, 46), BLACK);
    m.block(mm(0, 156, -159), mm(159, 92, 5), 0x416782);
    m.block(mm(0, 211, -185), mm(185, 8, 66), CARBON);
    for side in [-1, 1] {
        m.block(mm(side * 88, 156, -185), mm(8, 108, 66), CARBON);
    }
    let light = m.v.len();
    m.block(mm(0, 214, -128), mm(88, 19, 32), 0xff1606);
    for v in &mut m.v[light..] {
        v.kind = 50.;
    }
    let aim = target - feet - optical;
    let forward = vec3(aim.x, 0., aim.z)
        .try_normalize()
        .unwrap_or(Vec3::NEG_Z);
    let yaw = Mat3::from_cols(Vec3::Y.cross(forward), Vec3::Y, forward);
    let tilt = Mat3::from_rotation_x(-aim.y.atan2(aim.dot(forward)));
    for v in &mut m.v[head..] {
        v.p = pivot + tilt * (v.p + optical - pivot);
        v.n = tilt * v.n;
    }
    // Entlastungsschlaufe vom Akku zum feststehenden Kopf und am Bein entlang.
    let lead = [
        pivot + tilt * mm(31, 83, -219),
        mm(56, 1290, -273),
        mm(89, 1154, -250),
        mm(98, 1092, -168),
        mm(79, 1105, -55),
        mm(181, 572, -107),
        mm(308, 9, -177),
    ];
    for pair in lead.windows(2) {
        m.beam(pair[0], pair[1], 0.012, BLACK);
    }
    for v in &mut m.v[first..] {
        v.p = feet + yaw * v.p;
        v.n = yaw * v.n;
    }
}
