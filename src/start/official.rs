//! Starter am Funk. Die Profile sind in Millimetern modelliert, Blickrichtung lokal +Z.
use crate::geometry::{rgb, Mesh, Vertex};
use glam::{vec3, Mat3, Vec2, Vec3};

const BLACK: u32 = 0x101822;
const INK: u32 = 0x1a2c42;
const BLUE: u32 = 0x29435e;
const SHELL: u32 = 0xd3381b;
const YOKE: u32 = 0xf55327;
const TAPE: u32 = 0xe7eff2;

fn mm(x: i16, y: i16, z: i16) -> Vec3 {
    vec3(x as f32, y as f32, z as f32) * 0.001
}

// Elliptische Schnitte (Höhe, Versatz, Halbachsen, Farbe). Die Längstangente
// berücksichtigt den Versatz der Schnitte, etwa an Knie, Nase und Schuhspitze.
fn loft(m: &mut Mesh, origin: Vec3, basis: Mat3, rows: &[(i16, i16, i16, i16, u32)]) {
    const N: u32 = 16;
    let base = m.v.len() as u32;
    for k in 0..N {
        let (s, c) = (std::f32::consts::TAU * k as f32 / N as f32).sin_cos();
        let point = |j: usize| {
            let (y, z, w, d, _) = rows[j];
            vec3(c * w as f32, y as f32, z as f32 + s * d as f32)
        };
        for (j, &(_, _, w, d, color)) in rows.iter().enumerate() {
            let along = point((j + 1).min(rows.len() - 1)) - point(j.saturating_sub(1));
            let around = vec3(-s * w as f32, 0., c * d as f32);
            m.v.push(Vertex {
                p: origin + basis * point(j) * 0.001,
                n: basis * along.cross(around).normalize(),
                col: rgb(color).extend(0.06).to_array(),
                uv: Vec2::ZERO,
                kind: 0.,
            });
            let a = base + k * rows.len() as u32 + j as u32;
            let b = base + ((k + 1) % N) * rows.len() as u32 + j as u32;
            if j + 1 < rows.len() {
                m.i.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
            if k > 0 && k + 1 < N {
                if j == 0 {
                    m.i.extend([base, a, b]);
                } else if j + 1 == rows.len() {
                    m.i.extend([base + j as u32, b, a]);
                }
            }
        }
    }
}

fn oval(m: &mut Mesh, center: Vec3, w: i16, h: i16, d: i16, color: u32) {
    let rows = [-90_f32, -60., -30., 0., 30., 60., 90.].map(|angle| {
        let (s, c) = angle.to_radians().sin_cos();
        let r = |a| ((a as f32 * c).round() as i16).max(1);
        ((s * h as f32).round() as i16, 0, r(w), r(d), color)
    });
    loft(m, center, Mat3::IDENTITY, &rows);
}

fn leg(m: &mut Mesh, side: i16) {
    let foot = mm(side * 166, 0, -side * 58);
    let toe = Mat3::from_rotation_y(side as f32 * 0.21);
    loft(
        m,
        foot,
        toe,
        &[
            (0, 53, 65, 156, BLACK),
            (29, 55, 74, 164, BLACK),
            (36, 55, 74, 163, BLUE),
            (44, 55, 70, 160, BLACK),
            (79, 58, 68, 153, INK),
            (99, 46, 65, 129, INK),
            (142, 1, 62, 86, BLACK),
        ],
    );
    for i in 0..3 {
        let lace = |x| foot + toe * mm(x, 101 + i * 10, 159 - i * 21);
        m.beam(lace(-35), lace(35), 0.007, BLUE);
    }
    let up = Mat3::from_rotation_z(side as f32 * 0.073);
    loft(
        m,
        foot,
        up,
        &[
            (89, 0, 81, 102, BLACK),
            (104, 0, 87, 108, INK),
            (166, 1, 73, 92, INK),
            (186, 12, 86, 97, BLUE),
            (217, 8, 78, 92, INK),
            (395, 14, 86, 96, INK),
            (458, 35, 83, 106, BLUE),
            (483, 26, 82, 98, INK),
            (517, 33, 88, 106, BLUE),
            (677, 16 + side * 31, 98, 119, INK),
            (843, side * 53, 114, 132, INK),
            (936, side * 58, 95, 119, BLACK),
        ],
    );
}

fn sleeve(m: &mut Mesh, from: Vec3, to: Vec3, forearm: bool) {
    let y = (to - from).normalize();
    let z = Vec3::X.cross(y).normalize();
    let pose = Mat3::from_cols(y.cross(z), y, z);
    let length = ((to - from).length() * 1000.) as i16;
    let (a, b) = if forearm { (INK, BLACK) } else { (SHELL, YOKE) };
    loft(
        m,
        from,
        pose,
        &[
            (-46, 0, 43, 42, INK),
            (-18, 0, 79, 73, INK),
            (28, 0, 85, 82, a),
            (51, 0, 74, 77, a),
            (74, 3, 80, 82, a),
            (length / 2, 0, 74, 76, a),
            (length / 2 + 3, 0, 74, 76, TAPE),
            (length / 2 + 24, 0, 75, 77, TAPE),
            (length / 2 + 27, 0, 75, 77, a),
            (length - 35, 0, if forearm { 65 } else { 93 }, 80, a),
            (length - 22, 0, if forearm { 50 } else { 94 }, 70, b),
            (length + 8, 0, 50, 49, b),
        ],
    );
}

fn head(m: &mut Mesh) {
    let origin = mm(0, 0, 66);
    loft(
        m,
        origin,
        Mat3::IDENTITY,
        &[
            (1524, 33, 37, 46, 0x9e5942),
            (1550, 19, 62, 87, 0xc07b58),
            (1599, 3, 82, 102, 0xd89168),
            (1632, 0, 86, 103, 0xe6a57a),
            (1692, 0, 84, 99, 0xd7956d),
        ],
    );
    // Schlauchtuch bis unter die Wangen, Sportbrille und Wollmütze.
    loft(
        m,
        origin,
        Mat3::IDENTITY,
        &[
            (1474, 0, 98, 103, INK),
            (1542, 8, 103, 116, BLUE),
            (1563, 17, 88, 108, INK),
            (1583, 15, 85, 108, BLACK),
        ],
    );
    oval(m, mm(0, 1594, 165), 17, 27, 22, 0xd6875d);
    for side in [-1, 1] {
        let first = m.v.len();
        let pivot = mm(side * 42, 1629, 154);
        oval(m, pivot, 49, 33, 21, BLACK);
        oval(m, pivot + mm(0, 1, 6), 45, 28, 18, 0x236181);
        for v in &mut m.v[first..] {
            let r = Mat3::from_rotation_y(side as f32 * 0.49);
            v.p = pivot + r * (v.p - pivot);
            v.n = r * v.n;
        }
        m.beam(
            mm(side * 76, 1639, 133),
            mm(side * 92, 1638, 55),
            0.018,
            BLACK,
        );
    }
    loft(
        m,
        origin,
        Mat3::IDENTITY,
        &[
            (1654, 0, 92, 110, BLACK),
            (1661, 0, 103, 120, INK),
            (1682, 0, 102, 119, INK),
            (1685, 0, 102, 119, TAPE),
            (1696, 0, 102, 119, TAPE),
            (1698, 0, 102, 119, SHELL),
            (1713, 0, 102, 119, SHELL),
            (1716, 0, 98, 116, INK),
            (1754, -5, 93, 110, INK),
            (1788, -14, 78, 92, BLUE),
            (1813, -18, 45, 54, INK),
            (1820, -20, 12, 14, INK),
        ],
    );
    for s in [-1, 1] {
        oval(m, mm(s * 104, 1620, 50), 32, 72, 53, BLACK);
        oval(m, mm(s * 124, 1620, 48), 20, 54, 43, 0x405063);
        let mut last = mm(s * 117, 1655, 47);
        for p in [
            mm(s * 115, 1749, 47),
            mm(s * 90, 1794, 47),
            mm(s * 51, 1820, 47),
            mm(0, 1830, 47),
        ] {
            m.beam(last, p, 0.021, BLACK);
            last = p;
        }
    }
    m.beam(mm(-132, 1601, 53), mm(-104, 1565, 162), 0.009, BLACK);
    m.beam(mm(-104, 1565, 162), mm(-31, 1562, 207), 0.009, BLACK);
    oval(m, mm(-29, 1562, 207), 23, 14, 14, BLACK);
}

pub(super) fn place(m: &mut Mesh, feet: Vec3, facing: Vec3) {
    let first = m.v.len();
    leg(m, -1);
    leg(m, 1);
    loft(
        m,
        Vec3::ZERO,
        Mat3::IDENTITY,
        &[
            (815, -3, 205, 143, BLACK),
            (832, -3, 225, 160, INK),
            (974, -7, 209, 147, INK),
            (1011, -3, 220, 159, BLUE),
            (1055, 1, 211, 147, INK),
            (1101, 4, 211, 153, INK),
            (1104, 4, 211, 153, SHELL),
            (1290, 23, 235, 169, SHELL),
            (1293, 23, 235, 169, TAPE),
            (1318, 25, 238, 167, TAPE),
            (1321, 25, 238, 167, YOKE),
            (1393, 28, 249, 149, YOKE),
            (1441, 33, 222, 129, SHELL),
            (1474, 37, 140, 113, SHELL),
            (1486, 41, 136, 122, INK),
            (1530, 46, 130, 116, BLACK),
        ],
    );
    m.beam(mm(0, 839, 157), mm(0, 1060, 154), 0.014, BLACK);
    m.beam(mm(0, 1060, 154), mm(0, 1320, 196), 0.014, INK);
    m.beam(mm(0, 1320, 196), mm(0, 1480, 164), 0.014, INK);
    for s in [-1, 1] {
        m.beam(mm(s * 129, 923, 126), mm(s * 178, 1072, 84), 0.015, BLACK);
        m.beam(mm(s * 97, 1460, 139), mm(s * 46, 1300, 193), 0.012, INK);
        m.beam(mm(s * 46, 1300, 193), mm(0, 1197, 193), 0.012, INK);
    }
    // Akkreditierung und Handfunkgerät.
    m.block(mm(0, 1147, 194), mm(78, 106, 6), TAPE);
    m.block(mm(0, 1184, 198), mm(78, 24, 4), BLUE);
    m.block(mm(-14, 1144, 198), mm(31, 38, 4), 0x748ba1);
    m.block(mm(0, 1114, 198), mm(59, 9, 4), SHELL);
    head(m);
    let raised = mm(352, 1285, 236);
    sleeve(m, raised, mm(202, 1395, 39), false);
    sleeve(m, raised, mm(192, 1542, 97), true);
    oval(m, mm(159, 1599, 65), 48, 85, 56, BLACK);
    oval(m, mm(165, 1586, 114), 28, 44, 29, INK);
    let low = mm(-297, 1077, 71);
    sleeve(m, low, mm(-209, 1395, 31), false);
    sleeve(m, low, mm(-141, 1220, 292), true);
    m.block(mm(-121, 1308, 254), mm(68, 161, 52), BLACK);
    m.block(mm(-121, 1358, 282), mm(48, 26, 5), 0x77a6a7);
    m.beam(mm(-146, 1382, 251), mm(-157, 1517, 253), 0.011, BLACK);
    oval(m, mm(-129, 1262, 303), 64, 69, 46, BLACK);
    oval(m, mm(-81, 1289, 271), 23, 43, 32, INK);

    let z = (facing * vec3(1., 0., 1.))
        .try_normalize()
        .unwrap_or(Vec3::NEG_Z);
    let rotation = Mat3::from_cols(Vec3::Y.cross(z), Vec3::Y, z);
    for v in &mut m.v[first..] {
        v.p = feet + rotation * v.p;
        v.n = rotation * v.n;
    }
}
