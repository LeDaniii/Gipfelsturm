//! Pistenrettung an ausgewählten Landungen und Kurvenausgängen.
//! Die Posten gehören zum jeweiligen 50-m-Abschnitt der statischen Kulisse.
use super::{frame, ground, half_width, rgb, Mesh, Vertex};
use crate::course::{self, Track};
use glam::{vec3, Mat3, Quat, Vec2, Vec3};
use std::f32::consts::TAU;

// Rennmeter und Seite aus Fahrersicht. Jeweils auf dem Schneewall hinter
// einem Netzfeld, neben den verstärkten Abschnitten und abseits der Fans.
fn posts() -> &'static [(f32, f32)] {
    use Track::*;
    match course::active() {
        Streif => &[(257.5, -1.), (1722.5, 1.), (2732.5, -1.)],
        Lauberhorn => &[(332.5, 1.), (1682.5, -1.), (2227.5, 1.), (3892.5, -1.)],
        Saslong => &[(327.5, -1.), (987.5, 1.), (2037.5, 1.), (2957.5, -1.)],
        Stelvio => &[(352.5, 1.), (1292.5, -1.), (2177.5, -1.), (2802.5, 1.)],
        Kandahar => &[(442.5, -1.), (1107.5, 1.), (1857.5, -1.), (2597.5, 1.)],
        Corviglia => &[(552.5, 1.), (1582.5, -1.), (2262.5, 1.)],
        Nationale => &[(712.5, -1.), (1477.5, 1.), (2442.5, -1.), (3177.5, -1.)],
        Beaver => &[(242.5, -1.), (972.5, 1.), (1612.5, -1.), (2172.5, -1.)],
        Kvitfjell => &[(442.5, -1.), (1257.5, -1.), (1872.5, 1.), (2602.5, -1.)],
        Cortina => &[(647.5, -1.), (1467.5, 1.), (2227.5, -1.)],
        Eclipse => &[(327.5, -1.), (1392.5, -1.), (2037.5, 1.), (2732.5, -1.)],
        Zauchensee => &[(462.5, -1.), (887.5, 1.), (1602.5, -1.), (2327.5, 1.)],
        Schladming => &[(127.5, 1.), (327.5, -1.)],
        Ganslern => &[(172.5, 1.), (332.5, 1.)],
        Campiglio => &[(217.5, 1.)],
        Levi => &[(257.5, -1.), (442.5, -1.)],
        Adelboden => &[(152.5, -1.), (422.5, 1.)],
        WengenSlalom => &[(222.5, 1.), (392.5, 1.)],
        Flachau => &[(172.5, 1.), (442.5, -1.)],
    }
}

const NAVY: u32 = 0x182940;
const BOOT: u32 = 0x101924;
const SHELL: u32 = 0xf11a23;
const TAPE: u32 = 0xf0f6ea;
const STEEL: u32 = 0x92a6b5;
const PACK: u32 = 0xb20f1e;

// Elliptische Schnitte entlang der lokalen Hochachse, mit weichen
// Übergängen an den Nähten und geschlossenen Enden an den Gelenken.
fn shape(m: &mut Mesh, p: Vec3, basis: Mat3, rows: &[(f32, f32, f32, u32)]) {
    const N: u32 = 8;
    let base = m.v.len() as u32;
    for k in 0..N {
        let (s, c) = (TAU * k as f32 / N as f32).sin_cos();
        let point = |j: usize| {
            let (y, w, d, _) = rows[j];
            vec3(c * w, y, s * d)
        };
        for (j, &(_, w, d, color)) in rows.iter().enumerate() {
            let tangent = point((j + 1).min(rows.len() - 1)) - point(j.saturating_sub(1));
            let normal = tangent.cross(vec3(-s * w, 0., c * d)).normalize();
            m.v.push(Vertex {
                p: p + basis * point(j),
                n: basis * normal,
                col: rgb(color).extend(0.055).to_array(),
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

fn oval(m: &mut Mesh, p: Vec3, basis: Mat3, radii: Vec3, color: u32) {
    let rows = [-1.5_f32, -0.95, -0.45, 0., 0.45, 0.95, 1.5].map(|a| {
        let (s, c) = a.sin_cos();
        (radii.y * s, radii.x * c, radii.z * c, color)
    });
    shape(m, p, basis, &rows);
}

fn limb(m: &mut Mesh, a: Vec3, b: Vec3, r: f32, color: u32, band: u32) {
    let len = a.distance(b);
    let basis = Mat3::from_quat(Quat::from_rotation_arc(Vec3::Y, (b - a) / len));
    shape(
        m,
        a,
        basis,
        &[
            (-0.55 * r, 0.62 * r, 0.62 * r, color),
            (0., r, r, color),
            (0.32 * len, 1.03 * r, 1.03 * r, color),
            (0.50 * len, 0.96 * r, 0.96 * r, color),
            (0.52 * len, 0.97 * r, 0.97 * r, band),
            (0.62 * len, 0.97 * r, 0.97 * r, band),
            (0.64 * len, 0.96 * r, 0.96 * r, color),
            (0.92 * len, 0.90 * r, 0.90 * r, color),
            (len + 0.46 * r, 0.60 * r, 0.60 * r, color),
        ],
    );
}

// Knie und Ellbogen zwischen zwei festen Endpunkten ausrichten.
fn joint(a: Vec3, b: Vec3, bend: Vec3, length: f32) -> Vec3 {
    let axis = b - a;
    let offset = (length * length - 0.25 * axis.length_squared())
        .max(0.)
        .sqrt();
    (a + b) * 0.5 + bend.reject_from(axis).normalize_or_zero() * offset
}

fn jacket(m: &mut Mesh, hip: Vec3, body: Mat3, head: Mat3, radio: bool) {
    shape(
        m,
        hip,
        body,
        &[
            (-0.095, 0.210, 0.155, NAVY),
            (-0.035, 0.231, 0.170, NAVY),
            (0.050, 0.216, 0.159, NAVY),
            (0.058, 0.214, 0.160, SHELL),
            (0.138, 0.217, 0.158, SHELL),
            (0.145, 0.217, 0.159, TAPE),
            (0.189, 0.218, 0.161, TAPE),
            (0.196, 0.217, 0.161, SHELL),
            (0.363, 0.241, 0.171, SHELL),
            (0.438, 0.254, 0.158, SHELL),
            (0.447, 0.250, 0.157, 0xfe3942),
            (0.490, 0.215, 0.141, 0xfe3942),
            (0.537, 0.141, 0.116, NAVY),
            (0.582, 0.135, 0.117, BOOT),
        ],
    );
    let at = |x, y, z| hip + body * vec3(x, y, z);
    m.beam(at(0., -0.025, 0.17), at(0., 0.375, 0.176), 0.015, NAVY);
    m.beam(at(0., 0.375, 0.176), at(0., 0.53, 0.12), 0.015, NAVY);
    // Reflektorstreifen über den Schultern, Funkgerät am Brustgurt.
    for sign in [-1., 1.] {
        let x = sign * 0.137;
        for side in [-1., 1.] {
            m.beam(
                at(x, 0.408, side * 0.137),
                at(x, 0.44, side * 0.138),
                0.032,
                TAPE,
            );
            m.beam(at(x, 0.44, side * 0.138), at(x, 0.531, 0.), 0.032, TAPE);
        }
    }
    m.prism(
        at(0.137, 0.334, 0.155),
        body.x_axis * 0.079,
        body.y_axis * 0.128,
        body.z_axis * 0.05,
        rgb(BOOT),
    );
    m.beam(at(0.161, 0.381, 0.16), at(0.167, 0.516, 0.167), 0.012, BOOT);
    for y in [0.348, 0.363, 0.378] {
        m.beam(at(0.11, y, 0.181), at(0.161, y, 0.181), 0.006, STEEL);
    }
    // Weißes Rettungszeichen auf dem roten Brustfeld.
    cross(
        m,
        at(-0.093, 0.299, 0.161),
        body * Mat3::from_rotation_y(-0.33),
        0.157,
    );
    // Gepolsterte Kapuze, Sturmhaube, Helm und verspiegelte Schneebrille.
    oval(m, at(0., 0.46, -0.125), body, vec3(0.167, 0.12, 0.10), NAVY);
    let crown = at(0., 0.655, 0.024);
    let helmet = if radio { 0xff4a14 } else { TAPE };
    shape(
        m,
        crown,
        head,
        &[
            (-0.146, 0.093, 0.092, BOOT),
            (-0.091, 0.096, 0.106, NAVY),
            (-0.037, 0.101, 0.125, NAVY),
            (0., 0.106, 0.12, BOOT),
            (0.045, 0.109, 0.129, BOOT),
            (0.052, 0.123, 0.148, TAPE),
            (0.082, 0.119, 0.137, helmet),
            (0.110, 0.101, 0.118, helmet),
            (0.136, 0.071, 0.083, helmet),
            (0.147, 0.026, 0.035, helmet),
        ],
    );
    for sign in [-1., 1.] {
        oval(
            m,
            crown + head.x_axis * (0.105 * sign),
            head,
            vec3(0.024, 0.067, 0.050),
            BOOT,
        );
        let lens = head * Mat3::from_rotation_y(sign * 0.54);
        let center = crown + head * vec3(sign * 0.048, 0.007, 0.109);
        oval(m, center, lens, vec3(0.071, 0.054, 0.026), BOOT);
        oval(
            m,
            center + lens.z_axis * 0.009,
            lens,
            vec3(0.064, 0.045, 0.024),
            if radio { 0xe59a38 } else { 0x2988a6 },
        );
        m.beam(
            center + lens * vec3(-0.027, 0.021, 0.029),
            center + lens * vec3(0.022, 0.021, 0.029),
            0.007,
            0xade7ec,
        );
    }
}

fn cross(m: &mut Mesh, center: Vec3, axes: Mat3, size: f32) {
    for (w, h) in [(1., 0.34), (0.34, 1.)] {
        m.prism(
            center,
            axes.x_axis * (size * w),
            axes.y_axis * (size * h),
            axes.z_axis * 0.014,
            rgb(TAPE),
        );
    }
}

// Aufgesetzter Rettungsrucksack mit umlaufendem Gurt, Seitentaschen
// und weißem Kreuz auf der Rückseite.
fn pack(m: &mut Mesh, hip: Vec3, body: Mat3) {
    let at = |x, y, z| hip + body * vec3(x, y, z);
    shape(
        m,
        at(0., 0., -0.218),
        body,
        &[
            (-0.015, 0.114, 0.055, NAVY),
            (0.026, 0.194, 0.112, NAVY),
            (0.083, 0.202, 0.120, PACK),
            (0.13, 0.206, 0.124, PACK),
            (0.134, 0.206, 0.124, 0xeff446),
            (0.17, 0.206, 0.124, 0xeff446),
            (0.176, 0.206, 0.124, SHELL),
            (0.438, 0.205, 0.124, SHELL),
            (0.489, 0.19, 0.11, PACK),
            (0.514, 0.148, 0.085, NAVY),
        ],
    );
    cross(m, at(0., 0.294, -0.346), body, 0.18);
    for sign in [-1., 1.] {
        let pocket = at(sign * 0.195, 0.21, -0.212);
        oval(m, pocket, body, vec3(0.062, 0.168, 0.098), PACK);
        m.beam(
            pocket - body.z_axis * 0.08 + body.x_axis * (0.047 * sign),
            pocket + body.z_axis * 0.08 + body.x_axis * (0.047 * sign),
            0.028,
            TAPE,
        );
    }
}

fn medic(m: &mut Mesh, s: f32, side: f32, radio: bool) {
    let f = frame(s);
    let up = Vec3::Y;
    let across = f.right();
    let uphill = -f.forward();
    let axes = Mat3::from_cols(across, up, uphill);
    // Einer beobachtet die Anfahrt, der andere steht quer zum Hang
    // und hält den Handschuh am Funkgerät.
    let facing = axes * Mat3::from_rotation_y(-side * if radio { 1.18 } else { 0.65 });
    let body = facing * Mat3::from_rotation_x(if radio { 0.06 } else { 0.16 });
    let head = axes
        * Mat3::from_rotation_y(-side * if radio { 1.12 } else { 0.46 })
        * Mat3::from_rotation_x(-0.19);
    let mid = side * (half_width(s) + 1.88);
    let feet = [-1., 1.].map(|sign| {
        let offset = facing.x_axis * (sign * 0.195) + facing.z_axis * (sign * 0.043);
        let station = s - offset.dot(uphill);
        let at = mid + offset.dot(across);
        (station, at, ground(station, at) - up * 0.035)
    });
    let hip = f
        .at(mid)
        .with_y(feet[0].2.y.min(feet[1].2.y) + if radio { 0.982 } else { 0.949 })
        - facing.z_axis * 0.038;
    jacket(m, hip, body, head, radio);
    pack(m, hip, body);
    for (side, (station, at, foot)) in [-1., 1.].into_iter().zip(feet) {
        let across = ground(station, at + 0.1) - ground(station, at - 0.1);
        let uphill = ground(station - 0.1, at) - ground(station + 0.1, at);
        let normal = uphill.cross(across).normalize();
        let shoe = Mat3::from_quat(Quat::from_rotation_arc(up, normal))
            * facing
            * Mat3::from_rotation_y(0.23 * side);
        shape(
            m,
            foot + shoe.z_axis * 0.055,
            shoe,
            &[
                (0., 0.069, 0.158, BOOT),
                (0.028, 0.078, 0.167, BOOT),
                (0.035, 0.078, 0.165, STEEL),
                (0.043, 0.076, 0.163, NAVY),
                (0.091, 0.074, 0.150, BOOT),
                (0.131, 0.072, 0.097, BOOT),
            ],
        );
        let ankle = foot + up * 0.116;
        let top = hip + facing.x_axis * (0.113 * side);
        let knee = joint(top, ankle, facing.z_axis, 0.45);
        limb(m, top, knee, 0.110, NAVY, NAVY);
        limb(m, knee, ankle, 0.092, NAVY, STEEL);
    }
    for sign in [-1., 1.] {
        let hand = hip
            + body
                * if radio && sign > 0. {
                    vec3(0.138, 0.351, 0.226)
                } else if radio {
                    vec3(-0.218, -0.035, 0.109)
                } else {
                    vec3(0.115 * sign, 0.085, 0.231)
                };
        let shoulder = hip + body * vec3(0.202 * sign, 0.423, 0.);
        let elbow = joint(
            shoulder,
            hand,
            facing.x_axis * (0.52 * sign) - up - facing.z_axis * 0.42,
            0.308,
        );
        limb(m, shoulder, elbow, 0.092, SHELL, TAPE);
        limb(m, elbow, hand, 0.081, SHELL, NAVY);
        oval(m, hand, body, vec3(0.072, 0.084, 0.066), BOOT);
    }
}

pub(super) fn area(m: &mut Mesh, start: f32) {
    if !crate::sport::ski() {
        return;
    }
    for (index, &(at, side)) in posts().iter().enumerate() {
        if !(start..start + 50.).contains(&at) {
            continue;
        }
        if index % 2 == 0 {
            medic(m, at - 0.63, side, false);
            medic(m, at + 0.63, side, true);
        } else {
            medic(m, at, side, false);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        audience,
        geometry::{broadcast, catch_nets},
        sport::Sport,
    };

    #[test]
    fn start_and_sled_track_stay_clear() {
        for track in course::ALL.into_iter().chain(course::SLALOMS) {
            track.during(|| {
                let mut m = Mesh::default();
                Sport::Schi.during(|| {
                    for s in [-50., 0., 50.] {
                        area(&mut m, s);
                    }
                });
                Sport::Rodel.during(|| {
                    for &(at, _) in posts() {
                        area(&mut m, (at / 50.).floor() * 50.);
                    }
                });
                assert!(m.v.is_empty() && m.i.is_empty(), "{track:?}");
            });
        }
    }

    #[test]
    fn posts_leave_room_for_equipment_and_fans() {
        Sport::Schi.during(|| {
            for track in course::ALL.into_iter().chain(course::SLALOMS) {
                track.during(|| {
                    assert!(!posts().is_empty());
                    let mut last = 0.;
                    for &(s, side) in posts() {
                        assert!(
                            s - last > 100. && s < course::length() - 60.,
                            "{track:?} {s}"
                        );
                        last = s;
                        assert!(
                            !broadcast::near_crane(s, side) && !crate::stelvio::near_light(s, side),
                            "{track:?} {s}"
                        );
                        assert_eq!(catch_nets::setback(s, side, 2.), 0., "{track:?} {s}");
                        assert!(
                            audience::groups(track).iter().all(|g| g.side != side
                                || (s - g.s).abs() >= if g.stand { 36. } else { 10. }),
                            "{track:?} {s}"
                        );
                        assert!(
                            course::splits().iter().all(|&x| (s - x).abs() > 5.),
                            "{track:?} {s}"
                        );
                    }
                });
            }
        });
    }

    #[test]
    fn rescue_teams_stay_behind_the_fence() {
        Sport::Schi.during(|| {
            for track in course::ALL.into_iter().chain(course::SLALOMS) {
                track.during(|| {
                    for &(s, side) in posts() {
                        let mut m = Mesh::default();
                        area(&mut m, (s / 50.).floor() * 50.);
                        assert!(!m.v.is_empty() && m.v.len() < 7000);
                        assert!(m.i.iter().all(|&i| (i as usize) < m.v.len()));
                        let f = frame(s);
                        for v in m.v {
                            assert!(v.p.is_finite() && v.n.is_normalized());
                            let x = side * (v.p - f.p).dot(f.right());
                            assert!(x > half_width(s) + 0.85, "{track:?} {s} {x}");
                        }
                    }
                });
            }
        });
    }
}
