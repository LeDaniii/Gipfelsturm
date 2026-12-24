//! Zielraum der Streif. In den lokalen Modellen zeigt +Z zum Publikum
//! vor der Fassade bzw. von der Tribüne zur Piste.
use super::{fanblock, OUTRUN};
use crate::{geometry::*, saslong::panel};
use glam::{vec3, Mat3, Vec3};

const RED: u32 = 0xd71735;
const SNOWCAP: u32 = 0xf5f9ff;
const INK: u32 = 0x10253c;
const STEEL: u32 = 0x516171;
const CENTER_STAND: usize = 9;
const LED: f32 = 50.;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;

pub(in crate::geometry) fn place(
    m: &mut Mesh,
    origin: Vec3,
    front: Vec3,
    build: impl FnOnce(&mut Mesh),
) {
    let first = m.v.len();
    build(m);
    let rot = Mat3::from_cols(Y.cross(front), Y, front);
    for v in &mut m.v[first..] {
        v.p = origin + rot * v.p;
        v.n = rot * v.n;
    }
}

pub(in crate::geometry) fn surface(m: &mut Mesh, p: Vec3, w: f32, h: f32, col: u32, kind: f32) {
    let a = X * w * 0.5;
    let b = Y * h * 0.5;
    m.quad(
        [p - a + b, p + a + b, p + a - b, p - a - b],
        Z,
        rgb(col),
        0.,
        kind,
        uvs(0., 0., 1., 1.),
    );
}

// Rot-Weiß-Rot, am Mast fest und zum freien Ende hin im Wind.
fn flag(m: &mut Mesh, base: Vec3, high: f32, size: f32, sign: f32) {
    let top = base + Y * high;
    m.beam(base, top, 0.036 * size, STEEL);
    m.block(top, Vec3::splat(0.06 * size), SNOWCAP);
    let step = 0.22 * size;
    for (j, col) in [RED, SNOWCAP, RED].into_iter().enumerate() {
        let a = top - Y * (0.07 + step * j as f32);
        let point = |u: f32| a + vec3(sign * u, -0.05 * u, 0.18 * u + 0.07 * (u * 7.).sin()) * size;
        for i in 0..10 {
            let u = i as f32 / 10.;
            let v = (i + 1) as f32 / 10.;
            m.quad(
                [point(u), point(v), point(v) - Y * step, point(u) - Y * step],
                Z,
                rgb(col),
                0.,
                37.,
                uvs(u, 0., v, 1.),
            );
        }
    }
}

// Durchbrochene Fachwerkträger. Je zwei Stege teilen sich einen Knoten.
pub(in crate::geometry) fn lattice(
    m: &mut Mesh,
    start: Vec3,
    line: Vec3,
    up: Vec3,
    bays: usize,
    thickness: f32,
) {
    for h in [Vec3::ZERO, up] {
        m.beam(start + h, start + h + line, thickness, STEEL);
    }
    let mut last = start;
    for i in 1..=bays {
        let at = start + line * (i as f32 / bays as f32) + up * (i % 2) as f32;
        m.beam(last, at, thickness * 0.55, 0x8997a2);
        last = at;
    }
}

pub(in crate::geometry) fn finish_arch(m: &mut Mesh) {
    let f = frame(length());
    let support = half_width(length()) + 1.23;
    let span = 2. * (support + 1.15);
    place(m, f.p, -f.forward(), |m| {
        for side in [-1., 1.] {
            let foot = X * (support * side);
            m.block(foot + Y * 3.65, vec3(2.1, 8.4, 1.75), INK);
            m.block(foot + Y * 1.04, vec3(2.26, 3.35, 1.91), RED);
            m.block(foot + Y * 1.65, vec3(2.29, 0.62, 1.94), SNOWCAP);
            m.block(foot + Y * 3.61, vec3(1.86, 1.75, 1.79), RED);
            // Diagonale Streifen führen von den gepolsterten Stützen zur Lichtschranke.
            for j in 0..3 {
                m.prism(
                    foot + vec3(0., 3.12 + 0.43 * j as f32, 0.92),
                    vec3(1.87, side * 0.59, 0.),
                    Y * 0.19,
                    Z * 0.045,
                    rgb(SNOWCAP),
                );
            }
            for z in [-0.71, 0.71] {
                m.beam(
                    foot + vec3(0., 3.22, z),
                    foot + vec3(-side * 2.83, 5.17, z),
                    0.18,
                    STEEL,
                );
            }
            m.block(foot + vec3(0., 8.27, 0.), vec3(2.18, 0.99, 1.93), RED);
            m.block(foot + vec3(0., 8.8, 0.), vec3(2.24, 0.12, 2.01), SNOWCAP);
            flag(m, foot + Y * 8.83, 3.6, 2.61, side);
            for j in 0..4 {
                surface(
                    m,
                    foot + vec3((j as f32 - 1.5) * 0.46, 8.25, 0.99),
                    0.34,
                    0.34,
                    0xffedcb,
                    19.,
                );
            }
        }
        m.block(Y * 6.02, vec3(span, 2.48, 1.87), INK);
        for z in [-0.74, 0.74] {
            lattice(
                m,
                vec3(-support, 7.29, z),
                X * support * 2.,
                Y * 0.89,
                32,
                0.112,
            );
        }
        m.block(Y * 7.26, vec3(span, 0.12, 1.98), SNOWCAP);
        m.block(Y * 4.82, vec3(span, 0.17, 1.97), RED);
        for i in -8..=8 {
            let c = vec3(i as f32 * 1.48, 4.65, 0.47);
            m.block(c, vec3(0.96, 0.18, 0.44), 0x07121b);
            surface(m, c + Z * 0.228, 0.79, 0.075, 0xffdf9c, LED);
        }
        for sign in [-1., 1.] {
            // Auch nach dem Ausschwingen ist der Zielbogen von hinten lesbar.
            place(m, Z * sign * 0.96 + Y * 6.03, Z * sign, |m| {
                for side in [-1., 1.] {
                    panel(
                        m,
                        X * (side * 10.5),
                        X * 9.85,
                        2.22,
                        if side < 0. { 4 } else { 5 },
                        INK,
                    );
                    for i in 0..2 {
                        m.prism(
                            vec3(side * (4.65 + i as f32 * 0.48), 0., 0.04),
                            X * 0.27,
                            vec3(0.71, 2.41, 0.),
                            Z * 0.04,
                            rgb(if i == 0 { SNOWCAP } else { RED }),
                        );
                    }
                }
                m.prism(Z * 0.16, X * 8.36, vec3(0.89, 3.28, 0.), Z * 0.32, rgb(RED));
                // Beim kurzen Wort ZIEL den unbedruckten Rand des Banners aussparen.
                let a = X * 3.68;
                let b = Y * 1.59;
                let p = Z * 0.346;
                m.quad(
                    [p - a + b, p + a + b, p + a - b, p - a - b],
                    Z,
                    rgb(RED),
                    0.,
                    LOGO,
                    uvs(0.218, 0.253, 0.782, 0.491),
                );
                for edge in [-1., 1.] {
                    m.block(
                        vec3(edge * 0.43, edge * 1.63, 0.17),
                        vec3(8.42, 0.072, 0.46),
                        SNOWCAP,
                    );
                }
            });
        }
    });
}

fn floodlight(m: &mut Mesh, base: Vec3, dir: Vec3, h: f32) {
    place(m, base, dir, |m| {
        for sign in [-1., 1.] {
            lattice(
                m,
                vec3(-0.41, -12., sign * 0.39),
                Y * (h + 12.),
                X * 0.82,
                22,
                0.086,
            );
            lattice(
                m,
                vec3(sign * 0.41, -12., -0.39),
                Y * (h + 12.),
                Z * 0.78,
                22,
                0.079,
            );
        }
        let center = Y * h;
        m.block(center - Y * 1.32, vec3(3.35, 0.14, 1.77), STEEL);
        m.block(center, vec3(3.78, 2.08, 0.67), INK);
        m.block(center + Y * 1.07, vec3(3.91, 0.13, 0.93), SNOWCAP);
        for row in -1..=1 {
            for column in -2..=2 {
                let p = center + vec3(column as f32 * 0.722, row as f32 * 0.65, 0.36);
                surface(m, p, 0.67, 0.61, 0x758598, 0.);
                surface(m, p + Z * 0.014, 0.57, 0.55, 0xfff6df, 19.);
            }
        }
    });
}

// Ein gemeinsames Dach aus Holz und Glas über den hinteren Sitzreihen.
// Neben der Schneekante sind auch die Sparren von der Helmkamera aus sichtbar.
pub(in crate::geometry) fn lodge(m: &mut Mesh, base: Vec3, width: f32, town: u8) {
    let wood = 0x663c28;
    let beam = 0xa46943;
    let pane = width / 10.;
    for side in [-1., 1.] {
        let corner = base + X * (width * 0.5 + 0.026) * side;
        place(m, corner - Z * 2.7, X * side, |m| {
            for j in -2..=2 {
                let c = vec3(j as f32, 1.49, 0.);
                surface(
                    m,
                    c,
                    0.91,
                    2.1,
                    if j < 0 { 0x35536d } else { 0xe0a14a },
                    17.,
                );
                m.block(c + X * 0.5, vec3(0.09, 2.49, 0.11), beam);
            }
            for j in 0..15 {
                m.block(
                    vec3(0., -0.18 - j as f32 * 0.41, 0.),
                    vec3(5.41, 0.32, 0.18),
                    beam,
                );
            }
            panel(m, vec3(0., -2.65, 0.11), X * 4.86, 1.45, town, INK);
        });
    }
    m.block(base - vec3(0., 8.5, 2.77), vec3(width, 17., 5.44), wood);
    m.block(base + vec3(0., 1.43, -2.61), vec3(width, 2.86, 5.24), INK);
    for j in 0..10 {
        let at = base + vec3((j as f32 - 4.5) * pane, 1.51, 0.038);
        surface(
            m,
            at,
            pane - 0.09,
            2.26,
            if j % 4 == 0 { 0xe69d55 } else { 0x2a4d6c },
            17.,
        );
        m.block(at - X * pane * 0.5, vec3(0.145, 2.96, 0.32), beam);
        surface(
            m,
            at + vec3(0., 0.88, 0.07),
            pane - 0.2,
            0.066,
            0xffbb68,
            LED,
        );
    }
    for y in [0.65, 2.15] {
        m.block(base + vec3(0., y, 0.13), vec3(width, 0.075, 0.098), wood);
    }
    // Auskragendes Pultdach mit einem schmalen Lichtband unter der Traufe.
    for (offset, depth, col) in [(0., 0.33, wood), (0.24, 0.22, SNOWCAP)] {
        m.prism(
            base + vec3(0., 3.18 + offset, -0.75),
            X * width,
            Y * depth,
            vec3(0., 1.24, 10.48),
            rgb(col),
        );
    }
    for i in 0..=8 {
        let x = (i as f32 - 4.) * (width - 0.31) / 8.;
        m.beam(
            base + vec3(x, 2.84, -0.2),
            base + vec3(x, 3.40, 4.52),
            0.18,
            beam,
        );
        if i % 2 == 0 {
            m.beam(
                base + vec3(x, 0.6, 0.17),
                base + vec3(x, 3.20, 2.95),
                0.15,
                wood,
            );
        }
    }
    m.block(base + vec3(0., 3.51, 4.51), vec3(width, 0.45, 0.20), INK);
    surface(
        m,
        base + vec3(0., 3.35, 4.62),
        width - 0.13,
        0.068,
        0xffd49a,
        LED,
    );
}

// Die geringere Auflösung der oberen Ränge spart vor allem in der Anfahrt
// Dreiecke. Vorn haben die Zuschauer dieselben Details wie an der Piste.
fn stand(m: &mut Mesh, width: f32, rows: usize, seed: usize, covered: bool) {
    let seats = (width / 0.68) as usize - 1;
    let panel_color = if seed.is_multiple_of(3) { RED } else { INK };
    for row in 0..rows {
        let step = vec3(0., 0.56 * row as f32, -0.86 * row as f32);
        m.block(step - vec3(0., 7.5, 0.43), vec3(width, 15., 0.86), INK);
        m.block(
            step - vec3(0., 0.015, 0.43),
            vec3(width, 0.067, 0.87),
            0x92a6b9,
        );
        // Die beiden Randplätze bilden einen Treppengang zwischen den Blöcken.
        for side in [-1., 1.] {
            m.block(
                step + vec3(side * (width * 0.5 - 0.23), 0.14, -0.65),
                vec3(0.46, 0.28, 0.42),
                0xb7c4ce,
            );
        }
        for i in 0..seats {
            let id = seed * 1301 + row * 71 + i;
            if (id * 97).is_multiple_of(47) {
                continue;
            }
            let x = (i as f32 + 0.5 - seats as f32 * 0.5) * 0.68 + 0.09 * (row % 2) as f32;
            let spot = step + vec3(x, 0.02, -0.42 + 0.04 * (id as f32).sin());
            if row == 0 {
                let first = m.v.len();
                crate::saslong::spectator(m, spot, 1., id);
                let rot = glam::Quat::from_rotation_y(1.15);
                for v in &mut m.v[first..] {
                    v.p = spot + rot * (v.p - spot);
                    v.n = rot * v.n;
                }
            } else {
                fanblock::fan(m, spot, Z, id);
            }
        }
    }
    let top = vec3(0., 0.56 * rows as f32, -0.86 * rows as f32);
    let half = width * 0.5;
    for side in [-1., 1.] {
        let tip = vec3(side * (half - 0.08), 1., 0.02);
        m.beam(tip, tip + top, 0.06, STEEL);
        for j in 0..=3 {
            let high = tip + top * (j as f32 / 3.);
            m.beam(high - Y * 1.65, high, 0.069, STEEL);
        }
    }
    m.block(Y * 0.98, vec3(width, 0.08, 0.094), 0x98a7b3);
    m.block(Y * 0.48, vec3(width, 0.054, 0.069), STEEL);
    for i in 0..=8 {
        m.block(
            vec3((i as f32 - 4.) * width / 8., 0.42, 0.),
            vec3(0.055, 1.16, 0.055),
            STEEL,
        );
    }
    // Fantransparente an der Brüstung, mit leichtem Durchhang.
    for side in [-1., 1.] {
        let origin = vec3(side * width * 0.29, 0.96, 0.082);
        for j in 0..12 {
            let at = |i: f32| {
                let t = i / 12.;
                origin
                    + vec3(
                        (t - 0.5) * width * 0.285,
                        -0.13 * (t * std::f32::consts::PI).sin(),
                        (i * 1.42).sin() * 0.03,
                    )
            };
            for (k, col) in [RED, SNOWCAP, RED].into_iter().enumerate() {
                let a = at(j as f32) - Y * (0.374 * k as f32);
                let b = at((j + 1) as f32) - Y * (0.374 * k as f32);
                m.quad(
                    [a, b, b - Y * 0.374, a - Y * 0.374],
                    Z,
                    rgb(col),
                    0.,
                    0.,
                    uvs(0., 0., 1., 1.),
                );
            }
        }
    }
    panel(
        m,
        vec3(0., 0.23, 0.083),
        X * width * 0.28,
        1.37,
        if seed.is_multiple_of(2) { 4 } else { 5 },
        panel_color,
    );
    if covered {
        lodge(m, top, width, 5);
    } else {
        m.block(top - Y * 0.15, vec3(width, 1.89, 0.18), INK);
        m.block(top + Y * 0.82, vec3(width, 0.09, 0.21), SNOWCAP);
    }
    // Hinter der Mitteltribüne bleibt die Sicht auf die Hundertstel frei.
    let upper = if seed == CENTER_STAND || covered {
        rows - 4
    } else {
        rows - 2
    };
    for (row, k, dir) in [(2, -0.32, 1.), (upper, 0.14, -1.)] {
        let mast = vec3(width * k, 0.56 * row as f32, -0.86 * row as f32 - 0.11);
        flag(m, mast, 3.36 + 0.19 * (seed % 3) as f32, 1.34, dir);
    }
}

// Auf den Boden abgestützte Videowand über dem Mittelblock.
const CLOCK_HEIGHT: f32 = 11.31;
const CLOCK_Z: f32 = -9.34;
fn board(m: &mut Mesh) {
    let mid = vec3(0., CLOCK_HEIGHT, CLOCK_Z);
    lattice(
        m,
        mid + vec3(-7.3, -2.62, -0.13),
        X * 14.6,
        Y * 0.52,
        28,
        0.085,
    );
    for side in [-1., 1.] {
        let post = mid + X * side * 5.4 - Z * 0.78;
        m.block(post - Y * 10., vec3(0.54, 21., 0.72), STEEL);
        let point = mid + X * side * 8.98;
        flag(m, point - Y * 5.6, 9.21, 2.56, side);
        m.block(point - Y * 11., vec3(0.105, 13., 0.105), STEEL);
    }
    m.block(mid + Y * 0.68 - Z * 0.42, vec3(14.86, 5.61, 0.78), INK);
    m.block(mid + Y * 3.53 - Z * 0.41, vec3(15.09, 0.16, 1.03), SNOWCAP);
    surface(m, mid, 14.31, 3.55, 0x040d18, 0.);
    m.block(mid + Y * 2.67, vec3(14.82, 1.56, 0.12), RED);
    panel(m, mid + Y * 2.67 + Z * 0.072, X * 7.9, 1.56, 5, RED);
    for s in [-1., 1.] {
        surface(
            m,
            mid + Y * 2.67 + Z * 0.069 + X * s * 5.63,
            3.30,
            0.48,
            SNOWCAP,
            0.,
        );
    }
}

fn clock_frame() -> (Vec3, Vec3) {
    let f = frame(length() + OUTRUN);
    (f.p + f.forward() * 1.55, -f.forward())
}

fn clock_digits(seconds: f32) -> [u32; 6] {
    let ticks = ((seconds * 100.).round() as u32).min(599999);
    [
        ticks / 60000,
        ticks / 6000 % 10,
        ticks / 1000 % 6,
        ticks / 100 % 10,
        ticks / 10 % 10,
        ticks % 10,
    ]
}

// Sechs Ziffern in Weltkoordinaten, damit der Fahrer die Anzeige verdecken
// kann. Nur die leuchtenden Segmente werden pro Bild neu gezeichnet.
pub(crate) fn finish_clock(m: &mut Mesh, seconds: f32) {
    let (base, front) = clock_frame();
    place(m, base, front, |m| {
        digits(m, vec3(0., CLOCK_HEIGHT, CLOCK_Z + 0.07), seconds)
    });
}

pub(in crate::geometry) fn digits(m: &mut Mesh, mid: Vec3, seconds: f32) {
    const DIGITS: [u8; 10] = [0x3f, 0x06, 0x5b, 0x4f, 0x66, 0x6d, 0x7d, 0x07, 0x7f, 0x6f];
    let time = clock_digits(seconds);
    let amber = 0xffbc38;
    for (x, digit) in [-5.10, -3.36, -0.87, 0.87, 3.36, 5.10]
        .into_iter()
        .zip(time)
    {
        let on = DIGITS[digit as usize];
        for (i, (dx, dy)) in [
            (0., 1.),
            (1., 0.5),
            (1., -0.5),
            (0., -1.),
            (-1., -0.5),
            (-1., 0.5),
            (0., 0.),
        ]
        .into_iter()
        .enumerate()
        {
            if on & (1 << i) == 0 {
                continue;
            }
            let (w, h) = if dx == 0. {
                (1.10, 0.225)
            } else {
                (0.225, 1.02)
            };
            surface(
                m,
                mid + vec3(x + dx * 0.63, dy * 1.21, 0.),
                w,
                h,
                amber,
                LED,
            );
        }
    }
    for (x, y) in [(-2.11, -0.65), (-2.11, 0.65), (2.11, -1.15)] {
        surface(m, mid + vec3(x, y, 0.), 0.395, 0.395, amber, LED);
    }
}

// Holzgiebel und verglaste Logen hinter den äußeren Stehplätzen.
fn pavilion(m: &mut Mesh, side: f32) {
    let wall = 0x663822;
    let beam = 0xa46943;
    m.block(-Y * 7., vec3(11.9, 19.5, 6.), wall);
    for j in -4..=4 {
        let p = vec3(1.29 * j as f32, 1.33, 3.04);
        let tint = if j == 0 || j == 1 || j == -3 {
            0xf6a849
        } else {
            0x354e6d
        };
        surface(m, p, 1.2, 2.31, tint, 17.);
        m.block(p - X * 0.645, vec3(0.13, 2.91, 0.22), beam);
        surface(m, p + vec3(0., 0.83, 0.13), 1.08, 0.073, 0xf5c57a, LED);
    }
    for k in 0..8 {
        m.block(
            vec3(0., -0.1 - k as f32 * 0.35, 3.08),
            vec3(12.1, 0.28, 0.23),
            beam,
        );
    }
    let peak = vec3(0., 4.83, 3.04);
    m.face(
        [
            peak + vec3(-6., -2.19, 0.),
            peak + vec3(6., -2.19, 0.),
            peak + X * 0.02,
            peak - X * 0.02,
        ],
        rgb(wall),
        13.,
    );
    m.block(vec3(0., 2.69, 3.15), vec3(12.26, 0.24, 0.42), beam);
    for k in -6..=6 {
        let d = 0.76 * k as f32;
        let h = 2.03 - 0.36 * d.abs();
        m.block(vec3(d, 2.7 + 0.5 * h, 3.16), vec3(0.105, h, 0.23), beam);
    }
    for sign in [-1., 1.] {
        for (height, thick, c) in [(0., 0.32, wall), (0.27, 0.31, SNOWCAP)] {
            m.prism(
                vec3(sign * 3.42, 3.71 + height, 0.),
                vec3(6.88, -2.43 * sign, 0.),
                Y * thick,
                Z * 8.46,
                rgb(c),
            );
        }
        m.beam(
            vec3(0., 4.8, 4.23),
            vec3(sign * 6.92, 2.35, 4.23),
            0.17,
            beam,
        );
    }
    let chimney = vec3(3.21 * side, 4.38, -1.7);
    m.block(chimney, vec3(0.81, 2.56, 0.9), 0x915043);
    m.block(chimney + Y * 1.22, vec3(1.15, 0.16, 1.17), STEEL);
    m.block(chimney + Y * 1.33, vec3(1.18, 0.14, 1.19), SNOWCAP);
}

pub(in crate::geometry) fn finish_area(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    // Kürzere, höhenversetzte Stehbereiche noch vor dem Zielbogen.
    for (j, (s, side)) in [(3140., -1.), (3154., -1.), (3164., 1.), (3178., 1.)]
        .into_iter()
        .enumerate()
    {
        if here(s) {
            let f = frame(s);
            place(
                m,
                f.at(side * (half_width(s) + 4.25)) + Y * 2.85,
                -side * f.right(),
                |m| {
                    stand(m, 13.4, 6, 21 + j, false);
                },
            );
        }
    }
    for side in [-1., 1.] {
        for j in 0..4 {
            let s = length() + 27. + 18. * j as f32;
            if !here(s) {
                continue;
            }
            let f = frame(s);
            let p = f.at(side * (half_width(s) + 2.05));
            let covered = if side > 0. { j == 1 || j == 2 } else { j == 0 };
            let front = -side * f.right();
            place(m, p + Y * 1.79, front, |m| {
                stand(
                    m,
                    17.92,
                    if covered { 8 } else { 10 },
                    j + usize::from(side > 0.) * 4,
                    covered,
                );
            });
            if !covered {
                let face = -f.forward();
                for k in [-1., 1.] {
                    let foot = p + f.forward() * 6.64 * k - front * 9.1;
                    place(m, foot + Y * 6.37, face, |m| {
                        flag(m, Vec3::ZERO, 4.52, 2.38, side)
                    });
                }
            }
        }
        // Die schräg gestellten Endblöcke schließen den Zuschauerbogen.
        if here(length() + 96.) {
            let f = frame(length() + 96.);
            let front = (-f.forward() * 0.54 - side * f.right() * 0.84).normalize();
            place(m, f.at(side * 17.88) + Y * 1.82, front, |m| {
                stand(m, 12.58, 9, if side > 0. { 10 } else { 11 }, false);
            });
        }
        for (d, x, h) in [(-5., 18.7, 14.4), (36., 30.4, 18.), (92., 25.7, 16.9)] {
            if here(length() + d) {
                let f = frame(length() + d);
                let front = (-f.forward() - side * f.right() * 0.68).normalize();
                floodlight(m, f.at(side * x), front, h);
            }
        }
    }
    let end = length() + OUTRUN;
    if here(end) {
        let f = frame(end);
        let width = 2. * (half_width(end) + 0.48);
        place(m, f.p, -f.forward(), |m| {
            m.block(vec3(0., 0.72, -0.31), vec3(width, 1.86, 0.62), INK);
            m.block(vec3(0., 1.66, -0.31), vec3(width, 0.09, 0.69), SNOWCAP);
            for (i, label) in [5, 0, 4, 0, 5].into_iter().enumerate() {
                panel(
                    m,
                    vec3((i as f32 - 2.) * width / 5., 0.81, 0.03),
                    X * width * 0.198,
                    1.56,
                    label,
                    if i == 2 { RED } else { INK },
                );
            }
        });
        for side in [-1., 1.] {
            let at = f.at(side * 15.62) + f.forward() * 15.6 + Y * (7.8 + side * 0.65);
            let dir = (-f.forward() - side * f.right() * 0.32).normalize();
            place(m, at, dir, |m| pavilion(m, side));
        }
        let (origin, front) = clock_frame();
        place(m, origin, front, |m| {
            place(m, Y * 1.81, Z, |m| stand(m, 28.12, 10, CENTER_STAND, false));
            board(m);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Track;

    #[test]
    fn clock_shows_hundredths_and_rounds_up_to_the_next_minute() {
        assert_eq!(clock_digits(59.997), [0, 1, 0, 0, 0, 0]);
        assert_eq!(clock_digits(113.704), [0, 1, 5, 3, 7, 0]);
        assert_eq!(clock_digits(5999.999), [9, 9, 5, 9, 9, 9]);
    }

    #[test]
    fn arch_clears_the_course_and_stadium_fits_the_vertex_budget() {
        Track::Streif.during(|| {
            let mut mesh = Mesh::default();
            finish_arch(&mut mesh);
            let f = frame(length());
            for v in &mesh.v {
                let d = v.p - f.p;
                assert!(d.dot(f.right()).abs() >= half_width(length()) || d.y > 3.);
            }
            for part in -2..=2 {
                finish_area(&mut mesh, length() + 50. * part as f32);
            }
            assert!(mesh.v.len() < 400_000, "{} vertices", mesh.v.len());
            assert!(mesh.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
            assert!(mesh.i.iter().all(|&i| (i as usize) < mesh.v.len()));
        });
    }
}
