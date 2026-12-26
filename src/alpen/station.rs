//! Gemeinsame Endstation der Gondel- und Sesselbahnen.
use crate::geometry::{rgb, Mesh};
use glam::Vec3;

const STEEL: u32 = 0x344452;
const GLASS: u32 = 0x183048;
const RED: u32 = 0xc52c36;
const SNOW: u32 = 0xf3f8ff;

/// Die Seilachse läuft in +Z in die Station. Beide Klemmen enden bei
/// z = 0, bereits hinter der im Schatten liegenden Einfahrt.
pub(crate) fn terminal(m: &mut Mesh, center: Vec3, outward: Vec3, gauge: f32, ground: f32) {
    let up = Vec3::Y;
    let across = up.cross(outward);
    let at = |x: f32, y: f32, z: f32| center + x * across + y * up + z * outward;
    let part = |m: &mut Mesh, p, w: f32, h: f32, d: f32, col| {
        m.prism(p, w * across, h * up, d * outward, rgb(col));
    };
    let wide = gauge > 3.;
    let floor = if wide { -7. } else { -5.8 };
    let half = gauge + 2.64;

    // Die Stützen greifen auch am talseitigen Rand unter die Geländeoberfläche.
    // In der Mitte sitzt ein geschlossener Treppen- und Versorgungskern.
    let deck = floor - 0.62;
    let foot = (ground - center.y - 5.).min(deck - 0.1);
    part(
        m,
        at(0., (foot + deck) * 0.5, 1.8),
        3.8,
        deck - foot,
        5.2,
        0x929ca2,
    );
    for side in [-1., 1.] {
        let x = side * (half - 1.58);
        for z in [-1., 4.12] {
            let p = at(x, deck, z);
            let low = (crate::streif::lidar(p.x, p.z) - 5.).min(p.y - 0.1);
            let h = p.y - low;
            part(m, p - up * (0.5 * h), 1.12, h, 1.22, 0xa2abb1);
            m.beam(p - up * 2.65, at(x * 0.47, deck, z), 0.43, STEEL);
        }
    }
    part(m, at(0., floor - 0.39, 1.15), 2. * half, 0.46, 7.7, STEEL);
    part(
        m,
        at(0., floor - 0.08, 1.15),
        2. * half + 0.12,
        0.16,
        7.82,
        SNOW,
    );

    // Hinter der zurückgesetzten Mündung verschwindet auch die längere
    // Pendelkabine vollständig, bevor sie den letzten Seilpunkt erreicht.
    let height = 2.35 - floor;
    let middle = floor + height * 0.5;
    part(
        m,
        at(0., middle, 1.24),
        2. * half - 0.68,
        height,
        7.08,
        0x0b1520,
    );
    part(
        m,
        at(0., middle, -2.75),
        (2. * gauge - 4.38).clamp(0.38, 2.6),
        height,
        0.98,
        STEEL,
    );
    for side in [-1., 1.] {
        let x = side * (half - 0.28);
        part(m, at(x, middle, 1.04), 0.48, height, 7.54, 0xd8e1e6);
        part(m, at(x, middle, -2.80), 0.54, height, 0.16, RED);

        // Glasband auf der Seite der Einstiegsplattform.
        for i in 0..4 {
            let p = at(side * (half - 0.028), floor + 2.74, -1.60 + i as f32 * 1.76);
            let u = -side * outward * 0.83;
            let v = up * 1.48;
            m.face(
                [p - u - v, p + u - v, p + u + v, p - u + v],
                rgb(GLASS),
                17.,
            );
        }
    }

    // Verrundete Haube mit umlaufendem Fensterband, Schürze und Schneekappe.
    // Vier Punkte pro Viertelkreis genügen für die Silhouette aus der Ferne.
    let ring = |y: f32, radius: f32| -> [Vec3; 16] {
        std::array::from_fn(|i| {
            let turns = (i / 4) as f32 + (i % 4) as f32 / 3.;
            let (s, c) = (turns * std::f32::consts::FRAC_PI_2).sin_cos();
            let sx = if !(4..12).contains(&i) { 1. } else { -1. };
            let sz = if i < 8 { 1. } else { -1. };
            at(
                sx * (half - 1.45) + radius * c,
                y,
                0.9 + sz * 3.02 + radius * s,
            )
        })
    };
    let base = ring(2.35, 1.77);
    let mut rim = base;
    for (y, radius, col, kind) in [
        (2.61, 1.91, RED, 0.),
        (2.93, 1.94, RED, 0.),
        (3.85, 1.81, GLASS, 17.),
        (4.11, 1.66, 0xc2cdd5, 0.),
        (4.39, 1.39, SNOW, 0.),
    ] {
        let next = ring(y, radius);
        for i in 0..rim.len() {
            let j = (i + 1) % rim.len();
            m.face([rim[i], next[i], next[j], rim[j]], rgb(col), kind);
        }
        rim = next;
    }
    for i in 0..7 {
        let a = (12 + i) % 16;
        let b = 11 - i;
        let c = (a + 1) % 16;
        m.face([rim[a], rim[b], rim[b - 1], rim[c]], rgb(SNOW), 0.);
        m.face([base[a], base[c], base[b - 1], base[b]], rgb(STEEL), 0.);
    }
}
