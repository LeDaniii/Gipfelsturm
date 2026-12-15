//! Die Nahfichten verwenden die Astpositionen der Blender-Modelle.
//! Jede Astgruppe trägt dieselbe Ansicht von oben und von der Seite
//! wie in art/wald/fichten.py, frei um den Stamm gedreht.
use crate::geometry::{rgb, uvs, Mesh};
use glam::{vec3, Quat, Vec3};
use std::f32::consts::TAU;

const AST: f32 = 12.;
const WALD: &[u8] = include_bytes!("../assets/wald.bin");
const STRIDE: usize = 1 + 5 * 4;

fn branches(variant: usize) -> &'static [u8] {
    let mut bytes = WALD;
    for i in 0..4 {
        let count = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
        let (tree, rest) = bytes[2..].split_at(count * STRIDE);
        if i == variant % 4 {
            return tree;
        }
        bytes = rest;
    }
    unreachable!()
}

fn trunk(m: &mut Mesh, p: Vec3, height: f32, angle: f32) {
    let point = |j: usize, t: f32| {
        let a = angle + TAU * j as f32 / 10.;
        let radius = if t <= 0. { 0.021 } else { 0.014 * (1.025 - t) };
        p + vec3(a.cos() * radius, t, -a.sin() * radius) * height
    };
    for j in 0..10 {
        let bark = rgb([0x4c392d, 0x563e31, 0x3e3027, 0x44332a][j % 4]);
        for (lo, hi) in [(-0.02, 0.058), (0.058, 0.35), (0.35, 1.)] {
            m.face(
                [
                    point(j, lo),
                    point(j + 1, lo),
                    point(j + 1, hi),
                    point(j, hi),
                ],
                bark,
                0.,
            );
        }
    }
}

pub fn tree(m: &mut Mesh, p: Vec3, variant: usize, height: f32, angle: f32) {
    // Der 14 m hohe Baum füllt im Fernatlas einen 14,4 m hohen Ausschnitt.
    let p = p + Vec3::Y * (height * 0.14 / 14.4);
    let h = height * 14. / 14.4;
    trunk(m, p, h, angle);
    for chunk in branches(variant).chunks_exact(STRIDE) {
        let id = chunk[0] as usize;
        let mut values = chunk[1..].chunks_exact(4);
        let [z, size, roll, pitch, yaw]: [f32; 5] =
            std::array::from_fn(|_| f32::from_le_bytes(values.next().unwrap().try_into().unwrap()));
        // Blender (x,y,z) entspricht im Spiel (x,z,-y).
        let rotation = Quat::from_rotation_y(angle + yaw)
            * Quat::from_rotation_z(-pitch)
            * Quat::from_rotation_x(roll);
        let origin = p + Vec3::Y * (z * h);
        let scale = size * h;
        let x = rotation * Vec3::X * scale;
        let up = rotation * Vec3::Y * scale;
        let side = rotation * Vec3::NEG_Z * scale;
        let root = origin - x * 0.11;
        let tip = origin + x * 2.88;
        let u = id as f32 * 0.25;
        let right = u + 2.99 / 12.8;
        // Transparente Ränder der 3,2 m großen Ansichten abschneiden.
        // Die schmale Seitenansicht sitzt in der unteren Hälfte des Atlas.
        let color = Vec3::splat((0.71 + 0.29 * z - 0.095 * (angle + yaw).cos()).min(1.));
        m.quad(
            [
                root + up * 0.46,
                tip + up * 0.46,
                tip - up * 1.29,
                root - up * 1.29,
            ],
            rotation * Vec3::Z,
            color,
            0.,
            AST,
            uvs(u + 0.0004, 0.75 - 0.46 / 6.4, right, 0.75 + 1.29 / 6.4),
        );
        // Die zweite Fläche folgt der Biegung unter der Schneelast.
        let crown = tip - up * [0.43, 0.21, 0.5, 0.29][id];
        m.quad(
            [
                root + side * 1.16,
                crown + side * 1.16,
                crown - side * 1.16,
                root - side * 1.16,
            ],
            rotation * Vec3::Y,
            color,
            0.,
            AST,
            uvs(u + 0.0004, 0.25 - 1.16 / 6.4, right, 0.25 + 1.16 / 6.4),
        );
    }
}

#[test]
fn alle_fichten_bleiben_im_dreiecksbudget() {
    for i in 0..4 {
        let mut m = Mesh::default();
        tree(&mut m, Vec3::ZERO, i, 14.4, 0.);
        assert!((700..1500).contains(&(m.i.len() / 3)));
        assert!(m
            .v
            .iter()
            .all(|v| v.p.is_finite() && v.uv.min_element() >= 0. && v.uv.max_element() <= 1.));
        assert!(m.v.iter().any(|v| v.p.y > 13.9));
    }
}
