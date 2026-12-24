//! Streif. Alle Einbauten folgen dem äußeren Rand der präparierten Piste.
use super::*;
use crate::course::Track;

pub(super) mod fanblock;
pub(super) mod stadium;
pub(crate) use stadium::finish_clock;
pub(super) use stadium::{finish_arch, finish_area};

pub(super) const OUTRUN: f32 = 100.;

pub(super) fn gate_half(s: f32) -> f32 {
    let gates = gates();
    let i = gates.partition_point(|g| g.s < s);
    let a = gates[i.saturating_sub(1)];
    if i == 0 || i == gates.len() {
        return a.half;
    }
    let b = gates[i];
    a.half + (b.half - a.half) * blend(a.s, b.s, s)
}

pub(super) fn crowd_near(s: f32, side: f32) -> bool {
    crate::audience::groups(Track::Streif)
        .iter()
        .any(|g| g.side == side && (g.s - s).abs() < if g.s > 3085. { 13. } else { 8. })
}

// Anfang und Ende jedes Abschnitts liegen auf den Fünfmetermarken der Netze.
pub(super) fn fenced(s: f32) -> bool {
    matches!(s as i32, 75..285 | 330..635 | 700..830 | 1540..1740 | 2440..3195)
        || (length()..length() + OUTRUN).contains(&s)
}

// Die Abfahrt bleibt zwischen den Sprüngen einsehbar. An den Kanten, im
// Kurvenausgang und vor dem Ziel stehen längere, zusammenhängende Polster.
fn padded(s: f32, side: f32) -> bool {
    if s >= length() {
        return s < length() + OUTRUN;
    }
    let metre = s as i32;
    if side < 0. {
        matches!(metre, 110..170 | 215..260 | 340..405 | 480..535 | 725..770
            | 1570..1620 | 1680..1720 | 2465..2540 | 2600..2690 | 2765..2815
            | 2910..2955 | 2995..3060 | 3105..3195)
    } else {
        matches!(metre, 125..205 | 255..280 | 405..490 | 555..605 | 760..820
            | 1590..1650 | 2490..2525 | 2550..2640 | 2715..2790 | 2830..2880
            | 2960..3040 | 3070..3195)
    }
}

fn net_height(s: f32) -> f32 {
    let jump = zone(s, 147., 209., 32.)
        .max(zone(s, 1595., 1640., 29.))
        .max(zone(s, 2495., 2580., 36.))
        .max(zone(s, 3010., 3060., 40.));
    1.65 + 0.84 * jump
}

pub(super) fn fence(m: &mut Mesh, s: f32, side: f32) {
    let y = Vec3::Y;
    let pad = padded(s, side);
    let panel = (s as usize / 5 + usize::from(side > 0.) * 3) % 8;
    // Zeilen des Beschriftungsatlas für Streif, Kitzbühel und Gipfelsturm.
    let (col, row) = match panel {
        0..=2 => (0xc91d31, 1.),
        3 | 4 => (0x12375a, 1.25),
        _ => (0x132844, 0.),
    };
    let at = |t: f32, d: f32| track(t, side * (half_width(t) + d));
    let post = |m: &mut Mesh, t: f32| {
        let p = at(t, 0.52);
        let h = net_height(t) + 0.16;
        m.block(p + y * (0.5 * h), vec3(0.073, h, 0.073), 0xc52b18);
        m.block(p + y * h, vec3(0.083, 0.09, 0.083), 0x203345);
    };
    post(m, s);
    if !fenced(s + 5.) {
        post(m, s + 5.);
    }

    // Auf Kuppen und in der Kompression ist die Sehne zwischen zwei Pfosten
    // zu grob. Meterweise die tatsächliche Linie und die Querneigung abtasten.
    let point = |u: f32| {
        let t = s + u * 5.;
        let sag = 4. * u * (1. - u);
        let foot = at(t, 0.52 + 0.1 * sag);
        let top = foot + y * (net_height(t) - 0.105 * sag);
        let bottom = foot + y * if pad { 1.24 } else { 0.11 };
        (top, bottom, at(t, 0.17), at(t, 0.46))
    };
    let mut a = point(0.);
    for k in 0..5 {
        let u = k as f32 * 0.2;
        let v = (k + 1) as f32 * 0.2;
        let b = point(v);
        let normal = -side * frame(s + k as f32 + 0.5).right();
        m.beam(a.0, b.0, 0.035, 0xff5322);
        m.quad(
            [a.0, b.0, b.1, a.1],
            normal,
            rgb(0xee3416),
            0.,
            NET,
            [
                vec2(u * 42., 0.),
                vec2(v * 42., 0.),
                vec2(v * 42., (b.0.y - b.1.y) * 8.),
                vec2(u * 42., (a.0.y - a.1.y) * 8.),
            ],
        );
        if pad {
            let top = y * 1.34;
            let (left, right) = if side < 0. { (u, v) } else { (1. - u, 1. - v) };
            m.quad(
                [a.2 + top, b.2 + top, b.2 - y * 0.1, a.2 - y * 0.1],
                normal,
                rgb(col),
                0.,
                LOGO,
                uvs(left, row, right, row + 0.25),
            );
            m.quad(
                [a.2 + top, a.3 + top, b.3 + top, b.2 + top],
                y,
                rgb(0xe4eff7),
                0.,
                0.,
                uvs(0., 0., 1., 1.),
            );
            if k == 0 {
                m.beam(a.2, a.2 + top, 0.038, 0x192f4e);
                m.face([a.2, a.3, a.3 + top, a.2 + top], rgb(col), 0.);
            }
            if k == 4 && !padded(s + 5., side) {
                m.face([b.2, b.2 + top, b.3 + top, b.3], rgb(col), 0.);
            }
        }
        a = b;
    }
}

// Die Fahne weht vom Hang weg. Der Mast steht hinter der Zuschauerreihe.
pub(super) fn flag(m: &mut Mesh, s: f32, side: f32) {
    let p = ground(s, side * (half_width(s) + 2.92));
    let top = p + Vec3::Y * (3.45 + 0.32 * (s * 0.33).sin());
    m.beam(p - Vec3::Y * 0.3, top, 0.052, 0x586776);
    let f = frame(s);
    let span = f.right() * side * 1.44 - f.forward() * 0.52;
    for (row, col) in [0xd41b32, 0xf6faff, 0xd41b32].into_iter().enumerate() {
        let origin = top - Vec3::Y * (0.06 + row as f32 * 0.32);
        for i in 0..12 {
            let u = i as f32 / 12.;
            let v = (i + 1) as f32 / 12.;
            let (a, b) = (origin + span * u, origin + span * v);
            let down = Vec3::Y * 0.32;
            m.quad(
                [a, b, b - down, a - down],
                -f.forward(),
                rgb(col),
                0.,
                37.,
                uvs(u, 0., v, 1.),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gate_width_meets_poles_and_stays_constant_beyond_them() {
        for track in crate::course::ALL {
            track.during(|| {
                let gates = gates();
                assert_eq!(gate_half(0.), gates[0].half);
                assert_eq!(gate_half(length()), gates.last().unwrap().half);
                for g in gates {
                    assert!((gate_half(g.s) - g.half).abs() < 0.0001);
                }
            });
        }
    }

    #[test]
    fn finish_area_leaves_the_runout_clear() {
        Track::Streif.during(|| {
            let mut mesh = Mesh::default();
            for start in [length(), length() + 50., length() + 100.] {
                finish_area(&mut mesh, start);
                barriers(&mut mesh, start);
            }
            let f = frame(length());
            assert!(!mesh.v.is_empty());
            for v in &mesh.v {
                let d = v.p - f.p;
                let along = d.dot(f.forward());
                assert!(along > 95. || d.dot(f.right()).abs() > half_width(length()));
            }
            for k in 0..20 {
                assert!(fenced(length() + 5. * k as f32));
            }
            assert!(!fenced(length() + OUTRUN));
        });
    }
}
