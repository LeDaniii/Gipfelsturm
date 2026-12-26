//! TV-Kräne an Geländekanten und kurze Begleitflüge im äußeren Pistendrittel.
//! Die Wegkoordinate steuert die Fahrt, die Uhr nur Rotoren und Schwebebewegung.
//! Damit stimmen auch Vorschau, Neustart und Zeitlupe ohne gespeicherten Zustand.
use super::hahnenkamm::stadium::{lattice, surface};
use super::*;
use crate::course::{self, Track};
use glam::Mat3;

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const CARBON: u32 = 0x18202b;
const STEEL: u32 = 0x455b70;
const WHITE: u32 = 0xe9f2f7;
const RED: u32 = 0xe7311b;

type Sites = &'static [(f32, f32)];

// (Streckenmeter, Seite). Erst Kranfüße an Sprüngen und Steilhängen,
// dann die Mitte jedes Fluges. Die Flugkorridore lassen Portale und Lifte frei.
fn sites() -> (Sites, Sites) {
    use Track::*;
    match course::active() {
        Streif => (
            &[(158., -1.), (2520., -1.), (3025., 1.)],
            &[(305., -1.), (1588., 1.), (2800., -1.)],
        ),
        Lauberhorn => (&[(1490., 1.), (3788., 1.)], &[(206., 1.), (3099., -1.)]),
        Saslong => (&[(1818., -1.), (3123., 1.)], &[(887., -1.), (1496., 1.)]),
        Stelvio => (&[(237., 1.), (2059., -1.)], &[(1127., 1.), (2791., -1.)]),
        Kandahar => (&[(2146., -1.), (2794., -1.)], &[(967., 1.), (2951., -1.)]),
        Corviglia => (&[(1402., 1.), (2700., 1.)], &[(852., 1.), (1954., -1.)]),
        Nationale => (&[(1097., -1.), (3028., 1.)], &[(830., 1.), (2316., -1.)]),
        Beaver => (&[(1950., -1.), (853., 1.)], &[(1267., 1.), (2438., -1.)]),
        Kvitfjell => (&[(1138., -1.), (2765., -1.)], &[(1372., 1.), (2161., -1.)]),
        Cortina => (&[(878., -1.), (2118., -1.)], &[(536., -1.), (2476., 1.)]),
        Eclipse => (&[(1289., 1.), (2649., -1.)], &[(220., -1.), (1622., 1.)]),
        Zauchensee => (&[(787., 1.), (1456., -1.)], &[(1048., -1.), (2520., 1.)]),
        Schladming => (&[(317., 1.)], &[(126., -1.)]),
        Ganslern => (&[(256., 1.)], &[(116., -1.)]),
        Campiglio => (&[(245., -1.)], &[(110., 1.)]),
        Levi => (&[(319., 1.)], &[(159., -1.)]),
        Adelboden => (&[(322., 1.)], &[(180., -1.)]),
        WengenSlalom => (&[(310., 1.)], &[(138., -1.)]),
        Flachau => (&[(420., 1.)], &[(200., -1.)]),
    }
}

pub(super) fn near_crane(s: f32, side: f32) -> bool {
    sites()
        .0
        .iter()
        .any(|&(at, sign)| side == sign && (s - at).abs() < 5.)
}

fn mount(at: f32, side: f32) -> Vec3 {
    track(at, side * half_width(at) * 0.59) + Y * 7.95
}

pub(super) fn area(m: &mut Mesh, start: f32) {
    for &(at, side) in sites().0 {
        if !(start..start + 50.).contains(&at) {
            continue;
        }
        let f = frame(at);
        let edge = half_width(at);
        let foot = ground(at, side * (edge + 5.15));
        let tip = mount(at, side);
        let pivot = foot.with_y((f.at(side * edge).y + 5.5).max(foot.y + 3.35));
        let across = f.forward();
        let inward = f.right() * -side;
        // Breite Stützfüße hinter den Fangnetzen und hydraulischer Drehkranz.
        m.beam(foot - Y, pivot, 0.36, STEEL);
        for sign in [-1., 1.] {
            for dx in [-0.74, 0.74] {
                let p = foot + across * (sign * 1.18) + inward * dx;
                m.beam(p - Y * 1.55, pivot - Y * 0.47, 0.16, CARBON);
            }
            m.beam(
                foot + Y * 0.83 + across * sign * 0.94,
                foot + Y * 0.83,
                0.12,
                STEEL,
            );
        }
        m.block(pivot, vec3(0.8, 0.68, 0.8), RED);
        m.block(pivot - Y * 0.37, vec3(0.86, 0.12, 0.86), CARBON);

        // Gitterausleger mit seitlichen Zugseilen und Gegengewicht.
        let arm = tip - pivot;
        let rear = pivot - arm * 0.235;
        let king = pivot + Y * 1.87;
        m.beam(pivot, king, 0.13, CARBON);
        for sign in [-1., 1.] {
            let d = across * (sign * 0.19);
            lattice(m, rear + d, tip - rear, Y * 0.42, 18, 0.105);
            m.beam(rear + d, king, 0.047, CARBON);
            m.beam(king, tip + d + Y * 0.42, 0.047, CARBON);
        }
        for u in [0., 0.23, 0.48, 0.72, 1.] {
            let p = rear.lerp(tip, u);
            m.beam(p - across * 0.24, p + across * 0.24, 0.14, CARBON);
        }
        for i in 0..4 {
            m.block(
                rear + Y * (i as f32 * 0.25 - 0.29),
                vec3(0.89, 0.23, 0.87),
                CARBON,
            );
        }
        m.block(rear + Y * 0.59, vec3(0.91, 0.07, 0.89), RED);
        m.block(tip + Y * 0.19, vec3(0.52, 0.5, 0.52), RED);
        m.block(tip + Y * 0.45, vec3(0.53, 0.08, 0.53), WHITE);
    }
}

// Kardanaufhängung bleibt lotrecht. Die Kamera im Bügel neigt sich unabhängig
// vom Fluggerät und schwenkt auch beim Vorbeifahren weiter mit dem Läufer.
fn camera(m: &mut Mesh, top: Vec3, target: Vec3, size: f32) {
    let center = top - Y * (0.32 * size);
    let lens = (target - center).normalize();
    let right = Y.cross(lens).try_normalize().unwrap_or(X);
    let up = lens.cross(right);
    let bar = right * (size * 0.187);
    for side in [-1., 1.] {
        m.beam(top, top + side * bar, 0.085 * size, STEEL);
        m.beam(top + side * bar, center + side * bar, 0.064 * size, STEEL);
        m.beam(
            center + side * bar * 0.67,
            center + side * bar * 1.22,
            0.118 * size,
            CARBON,
        );
    }
    let first = m.v.len();
    m.block(-Z * 0.044, vec3(0.292, 0.257, 0.356), CARBON);
    m.block(-Z * 0.213, vec3(0.237, 0.213, 0.116), STEEL);
    m.block(Y * 0.123, vec3(0.31, 0.048, 0.368), WHITE);
    m.block(Y * 0.174, vec3(0.159, 0.063, 0.163), CARBON);
    surface(m, vec3(0., 0.174, 0.085), 0.136, 0.052, 0xff180a, 50.);

    // Achteckiger Zoomring, rote Fassung und leicht zurückgesetztes Frontglas.
    for i in 0..8 {
        let spoke = |k: i32| {
            let (s, c) = (k as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
            vec3(c, s, 0.)
        };
        let a = spoke(i);
        let b = spoke(i + 1);
        let mut last = (0.10, 0.127);
        for (r, z, col) in [
            (0.114, 0.216, STEEL),
            (0.114, 0.245, RED),
            (0.127, 0.319, CARBON),
            (0.102, 0.319, STEEL),
            (0.097, 0.295, CARBON),
        ] {
            let (r0, z0) = last;
            m.face(
                [
                    a * r0 + Z * z0,
                    b * r0 + Z * z0,
                    b * r + Z * z,
                    a * r + Z * z,
                ],
                rgb(col),
                0.,
            );
            last = (r, z);
        }
        if i % 2 == 0 {
            let p = Z * 0.295;
            m.face(
                [p, p + a * 0.097, p + b * 0.097, p + spoke(i + 2) * 0.097],
                rgb(0x103953),
                15.,
            );
        }
    }
    let rot = Mat3::from_cols(right, up, lens);
    for v in &mut m.v[first..] {
        v.p = center + rot * (v.p * size);
        v.n = rot * v.n;
    }
}

// Integral einer glatten Geschwindigkeitsrampe. Vor -r hält die Drohne
// Position, ab +r fliegt sie mit Renntempo. Zwei Rampen begrenzen den Flug.
fn ramp(x: f32, r: f32) -> f32 {
    let u = (0.5 + 0.5 * x / r).clamp(0., 1.);
    (x - r).max(0.) + r * u.powi(3) * (2. - u)
}

fn flight(s: f32, mid: f32, side: f32, t: f32) -> (f32, Vec3, Mat3) {
    let (run, r) = if course::slalom() {
        (34., 25.)
    } else {
        (62., 46.)
    };
    let d = s - mid;
    let at = mid + 16. - run + ramp(d + run, r) - ramp(d - run, r);
    let active = zone(d, -run * 0.52, run * 0.42, run);
    let phase = 1.68 * t + side;
    let x = side * (half_width(at) * (0.83 - 0.24 * active) + 0.25 * phase.sin());
    let p = track(at, x) + Y * (12.2 - 6.85 * active + 0.136 * (phase * 1.52).cos());
    let f = frame(at);
    let bank = (frame(at + 7.).angle - f.angle).sin().clamp(-0.25, 0.25);
    let rot = Mat3::from_rotation_y(-f.angle)
        * Mat3::from_rotation_z(-bank * active + 0.035 * phase.cos())
        * Mat3::from_rotation_x(-0.24 * active);
    (at, p, rot)
}

fn drone(m: &mut Mesh, p: Vec3, rot: Mat3, target: Vec3, t: f32) {
    let first = m.v.len();
    // Helle Oberschale und dunkler Akku über der entkoppelten Aufhängung.
    m.block(Vec3::ZERO, vec3(0.39, 0.18, 0.54), CARBON);
    m.block(Y * 0.09, vec3(0.43, 0.086, 0.57), WHITE);
    m.block(Y * 0.143, vec3(0.26, 0.063, 0.42), RED);
    m.block(-Y * 0.101, vec3(0.29, 0.08, 0.28), STEEL);
    for side in [-1., 1.] {
        let skid = X * side * 0.43 - Y * 0.55;
        m.beam(skid - Z * 0.29, skid + Z * 0.32, 0.045, CARBON);
        for end in [-1., 1.] {
            let root = X * side * 0.146 + Z * end * 0.15;
            m.beam(root, skid + Z * end * 0.147, 0.043, CARBON);
            let hub = vec3(side * 0.564, 0.12, end * 0.403);
            m.beam(root, hub, 0.086, CARBON);
            m.block(hub, vec3(0.122, 0.15, 0.122), STEEL);
            let light = m.v.len();
            m.block(
                hub - Y * 0.083,
                vec3(0.132, 0.047, 0.132),
                if side > 0. { 0x13d99b } else { 0xff3218 },
            );
            for v in &mut m.v[light..] {
                v.kind = 50.;
            }
            // Benachbarte Rotoren laufen gegensinnig.
            let (sin, cos) = (t * 53. * side * end + side + 0.4 * end).sin_cos();
            let blade = vec3(cos, 0., sin);
            let rotor = hub + Y * 0.081;
            m.beam(rotor - 0.341 * blade, rotor + 0.341 * blade, 0.04, CARBON);
            for sign in [-1., 1.] {
                m.beam(
                    rotor + sign * 0.341 * blade,
                    rotor + sign * 0.394 * blade,
                    0.042,
                    RED,
                );
            }
        }
    }
    for v in &mut m.v[first..] {
        v.p = p + rot * v.p;
        v.n = rot * v.n;
    }
    camera(m, p - rot * Y * 0.135, target, 0.78);
}

pub(crate) fn draw(m: &mut Mesh, s: f32, t: f32, rider_x: f32) {
    let (cranes, flights) = sites();
    for &(at, side) in cranes {
        if (s - 44. ..s + 290.).contains(&at) {
            let target = track(s.clamp(at - 36., at + 36.), rider_x) + Y * 1.1;
            camera(m, mount(at, side), target, 1.87);
        }
    }
    for &(mid, side) in flights {
        if !(s - 170. ..s + 360.).contains(&mid) {
            continue;
        }
        let (at, p, rot) = flight(s, mid, side, t);
        // Abblenden nur in großer Entfernung oder weit hinter dem Fahrer.
        let visibility = zone(at - s, -32., 220., 54.);
        if visibility > 0. {
            let first = m.v.len();
            let target = track(s.clamp(at - 39., at + 39.), rider_x) + Y * 1.14;
            drone(m, p, rot, target, t);
            if visibility < 1. {
                for v in &mut m.v[first..] {
                    v.p = p + visibility * (v.p - p);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{ALL, SLALOMS};

    #[test]
    fn cranes_clear_the_course_and_spectators() {
        for course in ALL.into_iter().chain(SLALOMS) {
            course.during(|| {
                assert!(!sites().0.is_empty());
                for &(at, side) in sites().0 {
                    assert!(near_crane(at, side));
                    assert!(!crate::stelvio::near_light(at, side), "{course:?} {at}");
                    for group in crate::audience::groups(course) {
                        let space = if group.stand { 32. } else { 12. };
                        assert!(
                            group.side != side || (group.s - at).abs() >= space,
                            "{course:?} {at}"
                        );
                    }
                    let mut m = Mesh::default();
                    area(&mut m, (at / 50.).floor() * 50.);
                    let f = frame(at);
                    camera(&mut m, mount(at, side), f.p + Y, 1.87);
                    assert!(!m.v.is_empty());
                    for v in m.v {
                        let x = (v.p - f.p).dot(f.right());
                        assert!(
                            x.abs() > half_width(at) || v.p.y > f.at(x).y + 5.5,
                            "{course:?} {at}: {:?}",
                            v.p
                        );
                    }
                }
            });
        }
    }

    #[test]
    fn drones_join_the_rider_then_fall_behind() {
        for course in ALL.into_iter().chain(SLALOMS) {
            course.during(|| {
                assert!(!sites().1.is_empty());
                for &(mid, side) in sites().1 {
                    let mut previous = flight(mid - 125., mid, side, 0.).0;
                    for i in -499..=500 {
                        let s = mid + 0.25 * i as f32;
                        let (at, p, rot) = flight(s, mid, side, s / 25.);
                        assert!((0. ..length()).contains(&at));
                        assert!(
                            (-0.001..=0.251).contains(&(at - previous)),
                            "{course:?} {s}"
                        );
                        let f = frame(at);
                        let x = (p - f.p).dot(f.right());
                        assert!(x * side > 0.5 * half_width(at) && p.y > f.at(x).y + 5.);
                        assert!(rot.is_finite());
                        if i == 0 {
                            assert!((at - s - 16.).abs() < 0.01);
                        }
                        previous = at;
                    }
                    assert!(previous < mid + 100.);
                }
            });
        }
    }

    #[test]
    fn camera_meshes_are_finite_and_bounded() {
        for course in ALL.into_iter().chain(SLALOMS) {
            course.during(|| {
                let (cranes, flights) = sites();
                for &(s, _) in cranes.iter().chain(flights) {
                    let mut m = Mesh::default();
                    draw(&mut m, s, 1., 0.);
                    assert!(!m.v.is_empty() && m.v.len() < 4000);
                    assert!(m.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
                    assert!(m.i.iter().all(|&id| (id as usize) < m.v.len()));
                }
            });
        }
    }
}
