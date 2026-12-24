//! Die Planai hat zwei getrennte Bögen. An der Zeitnahme steht der rote
//! Zielrahmen, erst dahinter überspannt das Lichtfachwerk den Auslauf.
use super::{
    hahnenkamm::{
        fanblock::fan,
        stadium::{digits, lattice, place, surface},
    },
    *,
};
use crate::{saslong::panel, tour::flag};

const RED: u32 = 0xe31b30;
const DARK: u32 = 0x101f35;
const STEEL: u32 = 0x71819b;
const WHITE: u32 = 0xecf5ff;
const LIGHT: f32 = 39.;
const PLANAI: u8 = 81;
const SCHLADMING: u8 = 82;
const NIGHTRACE: u8 = 102;
const STEIERMARK: u8 = 103;
const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
pub(super) const END: f32 = 52.;
const CLOCK_SECTOR: usize = 109;

pub(super) fn arch(m: &mut Mesh) {
    let edge = half_width(length());
    crate::saslong::place(m, length(), |m| {
        for side in [-1., 1.] {
            let foot = side * X * (edge + 1.14);
            let leg = vec3(2.55 * side, 7.88, 0.);
            m.prism(
                foot + leg * 0.5 - Y * 0.25,
                X * 1.98,
                leg,
                Z * 1.34,
                rgb(RED),
            );
            m.block(foot + Y * 0.46, vec3(2.12, 1.66, 1.57), DARK);
            for sign in [-1., 1.] {
                for (u, col) in [(0.23, WHITE), (0.27, WHITE), (0.63, 0xad112d)] {
                    m.prism(
                        foot + leg * u - Y * 0.25 + Z * sign * 0.691,
                        X * 1.96,
                        Y * 0.128,
                        Z * 0.04,
                        rgb(col),
                    );
                }
            }
        }
        let span = 2. * (edge + 4.65);
        m.block(Y * 6.66, vec3(span, 2.4, 1.42), RED);
        m.block(Y * 7.9, vec3(span + 0.12, 0.12, 1.5), WHITE);
        m.block(Y * 5.42, vec3(span, 0.11, 1.46), 0x810d23);
        for sign in [-1., 1.] {
            place(m, Y * 6.66 + sign * Z * 0.735, Z * sign, |m| {
                panel(m, Vec3::ZERO, X * 11.7, 2.31, SCHLADMING, RED);
                for side in [-1., 1.] {
                    panel(
                        m,
                        X * side * 12.74,
                        X * 7.65,
                        1.84,
                        if side < 0. { NIGHTRACE } else { PLANAI },
                        RED,
                    );
                    surface(m, X * side * 7.2, 0.082, 1.35, WHITE, LIGHT);
                    for i in 0..3 {
                        m.prism(
                            X * (side * (17.24 + 0.47 * i as f32)),
                            X * 0.21,
                            vec3(0.55 * side, 1.06, 0.),
                            Z * 0.023,
                            rgb(WHITE),
                        );
                    }
                }
            });
        }
        for j in -9..=9 {
            m.block(
                vec3(j as f32 * 1.66, 5.34, 0.),
                vec3(1.09, 0.13, 0.71),
                DARK,
            );
            surface(
                m,
                vec3(j as f32 * 1.66, 5.32, 0.37),
                0.93,
                0.085,
                WHITE,
                LIGHT,
            );
        }
    });
}

// Die Querbande schließt exakt an die seitlichen Polster an.
pub(super) fn barrier(m: &mut Mesh, s: f32, side: f32) {
    let edge = |d| track(d, side * (half_width(d) + 0.43));
    let a = edge(s);
    let b = edge((s + 5.).min(length() + END));
    let along = (b - a) * -side;
    let out = frame(s).right() * side;
    let middle = (a + b) * 0.5 + Y * 0.66;
    let k = (s / 5.) as usize + usize::from(side > 0.) * 2;
    let (label, col) = [
        (PLANAI, RED),
        (0, DARK),
        (SCHLADMING, 0x11497e),
        (NIGHTRACE, RED),
        (STEIERMARK, 0x116346),
        (0, DARK),
    ][k % 6];
    m.prism(middle, along, Y * 1.64, out * 0.62, rgb(col));
    m.prism(middle + Y * 0.86, along, Y * 0.087, out * 0.66, rgb(WHITE));
    panel(
        m,
        middle - out * 0.325 + Y * 0.08,
        along * 0.98,
        1.34,
        label,
        col,
    );
    if s < length() - 5. {
        let c = a + out * 0.46;
        let d = b + out * 0.46;
        m.beam(c, c + Y * 2.35, 0.054, RED);
        m.beam(c + Y * 2.22, d + Y * 2.22, 0.028, RED);
        m.quad(
            [c + Y * 2.22, d + Y * 2.22, d + Y * 1.27, c + Y * 1.27],
            -out,
            rgb(0xe63c19),
            0.,
            NET,
            uvs(0., 0., 42., 8.),
        );
    }
}

// Bogen der Flutlichtbrücke, in lokalen Koordinaten zum Zielhang ausgerichtet.
const BRIDGE: f32 = 17.;
const BULBS: [f32; 9] = [-16., -12., -8., -4., 0., 4., 8., 12., 16.];
fn arc(x: f32) -> Vec3 {
    vec3(x, 18.55 - 0.021 * x * x, 0.)
}
fn bridge(m: &mut Mesh) {
    for sign in [-1., 1.] {
        let base = arc(sign * 20.);
        for z in [-0.62, 0.62] {
            lattice(
                m,
                base + vec3(-0.74, -15., z),
                Y * 16.1,
                X * 1.48,
                12,
                0.185,
            );
        }
    }
    for i in -20..20 {
        let a = arc(i as f32);
        let b = arc(i as f32 + 1.);
        for z in [-0.62, 0.62] {
            for y in [0., 1.16] {
                let v = vec3(0., y, z);
                m.beam(a + v, b + v, 0.144, 0xb5c4db);
            }
            let up = Y * 1.16;
            let v = if i % 2 == 0 { up } else { Vec3::ZERO };
            m.beam(a + Z * z + v, b + Z * z + up - v, 0.091, STEEL);
        }
        if i % 2 == 0 {
            m.beam(a - Z * 0.62, a + Z * 0.62, 0.096, STEEL);
        }
    }
    for x in BULBS {
        let p = arc(x) + vec3(0., 1.26, 0.82);
        m.block(p, vec3(1.91, 1.09, 0.48), DARK);
        for sign in [-1., 1.] {
            for j in -1..=1 {
                for y in [-0.237, 0.237] {
                    surface(
                        m,
                        p + vec3(j as f32 * 0.61, y, sign * 0.251),
                        0.53,
                        0.42,
                        WHITE,
                        LIGHT,
                    );
                }
            }
        }
    }
}

fn block(m: &mut Mesh, width: f32, rows: usize, seed: usize) {
    // Diagonalstreben unter den Stehrängen am steilen Zielhang.
    if seed < 26 {
        let start = vec3(-width * 0.49, -4.58, 0.07);
        lattice(m, start, X * width * 0.98, Y * 4.04, 6, 0.076);
        let shade = if seed.is_multiple_of(3) {
            RED
        } else {
            0x234e7e
        };
        surface(m, vec3(0., -0.62, 0.108), width - 0.11, 0.27, shade, 0.);
        for side in [-1., 1.] {
            m.block(
                vec3(side * width * 0.49, -2.61, 0.025),
                vec3(0.11, 4.81, 0.11),
                STEEL,
            );
        }
    }
    let seats = (width / 0.64).floor() as usize - 1;
    let rise = vec3(0., 0.59, -0.83);
    for row in 0..rows {
        let at = rise * row as f32 - Z * 0.415;
        m.block(at - Y * 5.5, vec3(width, 11., 0.83), DARK);
        for sign in [-1., 1.] {
            m.block(
                at + vec3(sign * (width * 0.5 - 0.18), 0.139, -0.21),
                vec3(0.36, 0.28, 0.41),
                STEEL,
            );
        }
        for i in 0..seats {
            let id = seed * 1763 + row * 71 + i;
            let pos = at
                + X * ((i as f32 + 0.5 - seats as f32 * 0.5) * 0.64 + 0.11 * (row % 2) as f32)
                + Z * 0.043 * (id as f32).sin();
            fan(m, pos, Z, id);
            // Einzelne Handydisplays zwischen den dunklen Winterjacken.
            if (id * 47 + seed).is_multiple_of(19) {
                let hand = pos + vec3(0.18, 1.65 + 0.32 * (id as f32).sin(), 0.32);
                surface(m, hand, 0.082, 0.134, 0xceeaff, LIGHT);
            }
        }
    }
    for sign in [-1., 1.] {
        let corner = vec3((width * 0.5 - 0.11) * sign, 1.07, 0.);
        m.beam(corner, corner + rise * rows as f32, 0.058, STEEL);
    }
    for i in 0..=4 {
        let p = X * (width * (i as f32 / 4. - 0.5));
        m.beam(p - Y * 0.14, p + Y * 1.13, 0.054, STEEL);
    }
    m.block(Y * 1.1, vec3(width, 0.066, 0.062), STEEL);
    let banner = vec3(0., 0.33, 0.087);
    let col = if seed.is_multiple_of(3) { RED } else { DARK };
    m.block(banner, vec3(width - 0.14, 1.19, 0.05), col);
    panel(
        m,
        banner + Z * 0.04,
        X * (width * 0.67).min(8.84),
        1.18,
        [NIGHTRACE, PLANAI, SCHLADMING][seed % 3],
        col,
    );
    for sign in [-1., 1.] {
        surface(
            m,
            banner + vec3(sign * width * 0.415, 0., 0.038),
            width * 0.108,
            0.14,
            WHITE,
            LIGHT,
        );
    }
    // Keine Fahne vor der Zeitanzeige.
    if rows > 4 && seed != CLOCK_SECTOR {
        let pole = rise * (rows - 2) as f32
            + X * width * if seed.is_multiple_of(2) { 0.22 } else { -0.21 };
        flag(
            m,
            pole,
            if seed.is_multiple_of(2) { -1. } else { 1. },
            if seed.is_multiple_of(3) { 4.28 } else { 3.71 },
        );
    }
}

// Zielhaus mit drei versetzten Logenbändern. Die schmale Seite blickt
// bergauf, die lange Glasfassade über die seitliche Stehtribüne.
fn house(m: &mut Mesh) {
    m.block(vec3(0., 2., -10.), vec3(48., 27., 20.), DARK);
    for floor in 0..3 {
        let h = 5.1 + floor as f32 * 3.48;
        let edge = vec3(0., h - 1.42, 1.);
        m.block(edge, vec3(49., 0.26, 3.8), STEEL);
        surface(
            m,
            edge + Z * 1.93,
            48.96,
            0.12,
            if floor == 1 { RED } else { WHITE },
            LIGHT,
        );
        for col in 0..20 {
            let at = vec3((col as f32 - 9.5) * 2.38, h, 0.052);
            let tint =
                [0xffdca3, 0x476594, 0xb57b50, 0x769dbd, 0xfab877][(col * 3 + floor * 2) % 5];
            surface(m, at, 2.22, 2.58, tint, 40.);
            if (col + floor) % 3 != 0 {
                fan(m, at + vec3(0., -1.27, 1.9), Z, 10927 + col + floor * 31);
            }
            m.beam(
                at + vec3(0., -1.3, 2.64),
                at + vec3(0., -0.18, 2.64),
                0.05,
                STEEL,
            );
        }
        m.block(vec3(0., h - 0.18, 2.64), vec3(48., 0.056, 0.08), WHITE);
        for j in 0..8 {
            let at = vec3(24.07, h, -1.27 - 2.46 * j as f32);
            place(m, at, X, |m| {
                surface(
                    m,
                    Vec3::ZERO,
                    2.33,
                    2.56,
                    if (j + floor) % 3 == 0 {
                        0xf6b570
                    } else {
                        0x6a94b4
                    },
                    40.,
                )
            });
        }
    }
    let roof = vec3(0., 15.11, -8.1);
    m.block(roof, vec3(52., 1.02, 25.), 0x40516a);
    m.block(roof + Y * 0.57, vec3(52.22, 0.18, 25.15), WHITE);
    surface(m, roof + Z * 12.56, 51.9, 0.27, 0xd1edff, LIGHT);
    panel(m, vec3(0., 13.67, 4.52), X * 15.3, 2.11, SCHLADMING, RED);
    m.block(vec3(0., 13.67, 4.38), vec3(15.52, 2.17, 0.22), RED);
    for side in [-1., 1.] {
        flag(m, vec3(side * 19., 15.77, 3.), side, 4.45);
    }
}

const CLOCK: Vec3 = vec3(0., 11.25, -10.77);
fn wall(m: &mut Mesh) {
    let width = 2. * (half_width(length()) + 0.75);
    m.block(vec3(0., 0.66, -0.34), vec3(width, 1.68, 0.68), DARK);
    m.block(vec3(0., 1.55, -0.34), vec3(width, 0.1, 0.72), WHITE);
    for (i, label) in [STEIERMARK, PLANAI, NIGHTRACE, SCHLADMING, STEIERMARK]
        .into_iter()
        .enumerate()
    {
        let center = vec3((i as f32 - 2.) * width / 5., 0.77, 0.04);
        let col = [0x00614c, DARK, RED, DARK, 0x00614c][i];
        m.block(center, vec3(width / 5., 1.47, 0.06), col);
        panel(
            m,
            center + Z * 0.038,
            X * (width / 5. - 0.02),
            1.42,
            label,
            col,
        );
    }
    for k in -1..=1 {
        place(m, vec3(k as f32 * 11.7, 1.84, -1.44), Z, |m| {
            block(m, 11.63, 10, (CLOCK_SECTOR as i32 + k) as usize)
        });
    }
    let mid = CLOCK;
    m.block(mid - Y * 6.6 - Z * 0.77, vec3(19., 20., 1.41), DARK);
    m.block(mid + Y * 2.83, vec3(18.9, 1.82, 0.18), RED);
    panel(
        m,
        mid + Y * 2.83 + Z * 0.111,
        X * 10.31,
        1.76,
        NIGHTRACE,
        RED,
    );
    surface(m, mid, 18.36, 3.62, 0x030916, 0.);
    for side in [-1., 1.] {
        surface(m, mid + X * side * 8.01, 0.092, 3.33, 0x9deaff, LIGHT);
        surface(
            m,
            mid + vec3(side * 7.31, 2.83, 0.12),
            3.22,
            0.43,
            WHITE,
            LIGHT,
        );
        flag(m, mid + vec3(10.43 * side, -4., 0.), side, 8.35);
        m.block(
            mid + vec3(10.43 * side, -10., 0.),
            vec3(0.17, 13., 0.18),
            STEEL,
        );
    }
    lattice(
        m,
        mid + vec3(-9.51, 3.84, 0.),
        X * 19.02,
        Y * 0.65,
        34,
        0.109,
    );
    for i in -5..=5 {
        let p = mid + vec3(1.76 * i as f32, 4.58, 0.);
        m.block(p, vec3(0.76, 0.35, 0.48), STEEL);
        surface(m, p + Z * 0.248, 0.65, 0.23, WHITE, LIGHT);
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    // Auf dem Steilhang kurze, in der Höhe versetzte Blöcke.
    for side in [-1., 1.] {
        for j in 0..13 {
            let s = 456. + j as f32 * 10.;
            if !here(s) {
                continue;
            }
            let f = frame(s);
            let rows = if j < 4 {
                3
            } else if j < 9 {
                5
            } else {
                8
            };
            let foot = f.at(side * (half_width(s) + 3.27)) + Y * (1.31 + 2.45 * f.grade.abs());
            place(m, foot, -f.right() * side, |m| {
                block(m, 9.52, rows, 2 * j + usize::from(side > 0.))
            });
        }
        for j in 0..5 {
            let s = length() - 2. + 11. * j as f32;
            if !here(s) {
                continue;
            }
            let f = frame(s);
            let foot = f.at(side * 16.87) + Y * 2.16;
            place(m, foot, -f.right() * side, |m| {
                block(
                    m,
                    10.87,
                    if side < 0. { 11 } else { 7 },
                    60 + 2 * j + usize::from(side > 0.),
                )
            });
        }
        let last = length() + 48.5;
        if here(last) {
            let f = frame(last);
            let front = (-f.forward() * 0.49 - side * f.right() * 0.87).normalize();
            place(m, f.at(19.52 * side) + Y * 2.04, front, |m| {
                block(m, 10.22, 10, if side < 0. { 85 } else { 86 })
            });
        }
    }
    // Niedrige Kameratribüne gegenüber dem großen Zielhaus.
    let tv = length() + 28.;
    if here(tv) {
        let f = frame(tv);
        place(m, f.at(-28.45), f.right(), |m| {
            m.block(vec3(0., 0., -3.78), vec3(25., 19.6, 7.44), DARK);
            for j in -5..=5 {
                surface(
                    m,
                    vec3(j as f32 * 2.17, 8.35, 0.),
                    2.03,
                    1.71,
                    if j % 3 == 0 { 0xffc984 } else { 0x456288 },
                    40.,
                );
            }
            m.block(vec3(0., 9.85, -3.18), vec3(26., 0.33, 9.41), STEEL);
            surface(m, vec3(0., 9.91, 1.54), 25.95, 0.12, WHITE, LIGHT);
            for j in -6..=6 {
                let p = vec3(j as f32 * 1.83, 10.02, -0.65);
                fan(m, p, Z, (181 + j) as usize);
                m.beam(p + Z * 1.51, p + Z * 1.51 + Y * 1.05, 0.05, STEEL);
            }
            m.block(vec3(0., 11.04, 0.86), vec3(24., 0.07, 0.07), STEEL);
            for side in [-1., 1.] {
                flag(m, vec3(side * 11.54, 10.03, -1.21), side, 4.08);
            }
        });
    }
    let end = length() + END;
    if here(end) {
        crate::saslong::place(m, end, wall);
    }
    if here(length() + BRIDGE) {
        crate::saslong::place(m, length() + BRIDGE, bridge);
    }
    if here(length() + 23.) {
        let f = frame(length() + 23.);
        place(m, f.at(26.99), -f.right(), house);
    }
}

// Nur die Zeit und die kleinen Streulichter sind abhängig vom aktuellen Bild.
pub(crate) fn display(m: &mut Mesh, seconds: f32, eye: Vec3, night: bool) {
    crate::saslong::place(m, length() + END, |m| digits(m, CLOCK + Z * 0.053, seconds));
    if night {
        let f = frame(length() + BRIDGE);
        for x in BULBS {
            let bulb = f.at(x) + Y * (arc(x).y + 1.26) - f.forward() * 0.82;
            let ray = eye - bulb;
            let d = ray.length();
            if (1.1..228.).contains(&d) {
                m.mist(
                    bulb + ray / d * 0.92,
                    vec2(4.6, 4.3) * (1. + 0.004 * d),
                    vec3(0.83, 0.9, 1.04),
                    0.88 * (1. - d / 240.),
                    -21.,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::Track;
    #[test]
    fn folded_pole_reaches_the_slope_but_a_graze_stays_up() {
        Track::Schladming.during(|| {
            for s in [110., 320., 530.] {
                let f = frame(s);
                let above = |angle| {
                    let bend = GateBend {
                        angle: vec2(angle, 0.),
                        velocity: Vec2::ZERO,
                    };
                    let tip = bent_pole(f.p, bend, 1.8, f, true) - f.p;
                    tip.y - tip.dot(f.forward()) * f.grade
                };
                assert!((0.0..0.06).contains(&above(1.4)));
                assert!(above(0.35) > 1.5);
            }
        });
    }

    #[test]
    fn finish_has_clearance_and_room_to_stop() {
        Track::Schladming.during(|| {
            let mut m = Mesh::default();
            arch(&mut m);
            let f = frame(length());
            for start in [450., 500., 550., 600., 650.] {
                landmarks(&mut m, start);
            }
            assert!(m.v.len() < 455_000, "{} vertices", m.v.len());
            assert!(m.i.iter().all(|&i| (i as usize) < m.v.len()));
            for v in &m.v {
                assert!(v.p.is_finite() && v.n.is_finite());
                let d = v.p - f.p;
                let along = d.dot(f.forward());
                if (-2.0..46.).contains(&along) {
                    assert!(
                        d.dot(f.right()).abs() >= half_width(length()) || d.y > 3.,
                        "{:?}",
                        v.p
                    );
                }
            }
        });
    }
}
