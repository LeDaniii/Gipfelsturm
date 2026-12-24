//! Zielräume der Abfahrten außerhalb von Kitzbühel. Die Bahn bis zur
//! Zeitnahme bleibt frei. Alle Ortskulissen stehen hinter dem Auslauf.
use super::hahnenkamm::{
    fanblock::fan,
    stadium::{digits, lattice, lodge, place, surface},
};
use super::*;
use crate::{
    audience::OUTRUN_STANDS,
    course::{active, Track},
    saslong::panel,
};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const SNOWCAP: u32 = 0xf3f8ff;
const STEEL: u32 = 0x455b70;
pub(super) const FENCE_END: f32 = 96.;
const SCREEN: f32 = 93.;
const MID: Vec3 = vec3(0., 6.85, 0.);

// Die ersten zwei Zeilen jedes örtlichen Banners nennen Strecke und Ort.
#[derive(Clone, Copy)]
struct Finish {
    row: u8,
    base: u32,
    accent: u32,
}
fn finish() -> Finish {
    let (row, [base, accent]) = match active() {
        Track::Lauberhorn => (8, [0x142c4c, 0xde1634]),
        Track::Saslong => (16, [0x075546, 0xbc1738]),
        Track::Stelvio => (24, [0x101f49, 0x036598]),
        Track::Kandahar => (32, [0x0b355a, 0x0071b8]),
        Track::Corviglia => (40, [0x142852, 0xd83232]),
        Track::Nationale => (48, [0x075653, 0xc01842]),
        _ => {
            let v = crate::tour::active().expect("Abfahrt mit Ortsbanner");
            (v.sign, v.colors)
        }
    };
    Finish { row, base, accent }
}

fn flag(m: &mut Mesh, p: Vec3, side: f32, h: f32) {
    if active() == Track::Lauberhorn {
        crate::corviglia::swiss_flag(m, p, side, h);
    } else {
        crate::saslong::flag(m, p, side, h);
    }
}

// Einige importierte Ortspläne enthalten Gebäude auf dem verlängerten
// Zielhang. Der freie Streifen umfasst auch die beiden Tribünenreihen.
pub(crate) fn in_runout(p: Vec3, radius: f32) -> bool {
    let f = frame(length());
    let delta = p - f.p;
    let along = delta.dot(f.forward());
    along > -radius
        && along < FENCE_END + 4. + radius
        && delta.dot(f.right()).abs() < half_width(length()) + 10. + radius
}

pub(super) fn arch(m: &mut Mesh) {
    let Finish { row, base, accent } = finish();
    let f = frame(length());
    let width = half_width(length()) + 1.15;
    place(m, f.p, -f.forward(), |m| {
        for side in [-1., 1.] {
            let foot = X * side * width;
            m.block(foot + Y * 2.7, vec3(1.46, 10.6, 1.52), base);
            m.block(foot + Y * 1.13, vec3(1.79, 3.8, 1.87), accent);
            m.block(foot + Y * 7.95, vec3(1.98, 0.93, 1.82), accent);
            m.block(foot + Y * 8.46, vec3(2.07, 0.14, 1.91), SNOWCAP);
            flag(m, foot + Y * 8.5, side, 3.4);
            for k in 0..3 {
                m.prism(
                    foot + vec3(0., 3.38 + 0.46 * k as f32, 0.79),
                    X * 1.47,
                    Y * 0.17,
                    Z * 0.04,
                    rgb(SNOWCAP),
                );
            }
            for z in [-0.56, 0.56] {
                m.beam(
                    foot + vec3(0., 3.32, z),
                    foot + vec3(-side * 2.6, 5.51, z),
                    0.17,
                    STEEL,
                );
            }
            for j in -1..=1 {
                surface(
                    m,
                    foot + vec3(j as f32 * 0.51, 7.99, 0.94),
                    0.4,
                    0.4,
                    0xfff0d7,
                    19.,
                );
            }
        }
        let span = 2. * width + 1.6;
        m.block(Y * 6.28, vec3(span, 2.52, 1.48), base);
        m.block(Y * 5.04, vec3(span, 0.16, 1.58), accent);
        m.block(Y * 7.56, vec3(span + 0.08, 0.14, 1.58), SNOWCAP);
        lattice(m, vec3(-width, 7.64, 0.), 2. * width * X, Y * 0.75, 32, 0.1);
        // Von der Piste und aus der Gegenperspektive lesbar.
        for sign in [-1., 1.] {
            place(m, Y * 6.28 + Z * (sign * 0.77), Z * sign, |m| {
                for side in [-1., 1.] {
                    let span = width - 5.26;
                    panel(
                        m,
                        X * (side * (5.11 + 0.5 * span)),
                        X * span,
                        2.23,
                        row + u8::from(side > 0.),
                        base,
                    );
                    for i in [0., 1.] {
                        m.prism(
                            vec3(side * (4.32 + 0.49 * i), 0., 0.07),
                            X * 0.26,
                            vec3(0.65, 2.43, 0.),
                            Z * 0.09,
                            rgb(if i == 0. { SNOWCAP } else { accent }),
                        );
                    }
                }
                m.prism(
                    Z * 0.14,
                    X * 7.85,
                    vec3(0.81, 3.05, 0.),
                    Z * 0.28,
                    rgb(accent),
                );
                let (p, a, b) = (Z * 0.305, X * 3.35, Y * 1.44);
                m.quad(
                    [p - a + b, p + a + b, p + a - b, p - a - b],
                    Z,
                    rgb(accent),
                    0.,
                    LOGO,
                    uvs(0.218, 0.253, 0.782, 0.491),
                );
            });
        }
    });
}

fn stand(m: &mut Mesh, i: usize, style: Finish) {
    let Finish { row, base, accent } = style;
    let covered = match active() {
        Track::Lauberhorn | Track::Kandahar | Track::Zauchensee => i == 2 || i == 3,
        Track::Kvitfjell | Track::Saslong | Track::Cortina => i == 1 || i == 4,
        _ => i % 3 == 0 || i == 5,
    };
    let rows = if covered { 7 } else { 5 + i % 2 };
    let seed = active() as usize * 9137 + i * 271;
    for r in 0..rows {
        let step = vec3(0., r as f32 * 0.55, -0.87 * r as f32 - 0.435);
        m.block(step - Y * 4., vec3(16.74, 8., 0.87), base);
        m.block(step, vec3(16.74, 0.067, 0.87), 0xb2c5d5);
        // In der Mitte eine Treppe, versetzte Plätze in den beiden Blöcken.
        m.block(
            step + vec3(0., 0.13, -0.215),
            vec3(0.94, 0.28, 0.43),
            0xd6e0e9,
        );
        for k in 0..22 {
            let id = seed + r * 31 + k;
            if id.is_multiple_of(37) {
                continue;
            }
            let side = if k < 11 { -1. } else { 1. };
            let x = (k as f32 - 10.5) * 0.685 + side * 0.49 + 0.11 * (r % 2) as f32;
            let spot = step + vec3(x, 0.03, 0.052 * (id as f32).sin());
            fan(m, spot, Z, id);
        }
    }
    for side in [-1., 1.] {
        let post = X * 8.06 * side;
        m.block(post + Y * 0.53, vec3(0.08, 1.15, 0.08), STEEL);
        m.beam(post + Y * 1.09, Y * 1.09 + side * X * 0.5, 0.068, STEEL);
        m.block(
            vec3(side * 4.12, -0.24, 0.065),
            vec3(8.22, 1.96, 0.18),
            base,
        );
        panel(
            m,
            vec3(side * 4.12, -0.21, 0.17),
            X * 7.88,
            1.74,
            row + u8::from(side > 0.),
            if i % 2 == 0 { base } else { accent },
        );
        if covered {
            let pillar = post - Z * 5.68;
            m.block(pillar + Y * 2., vec3(0.22, 10., 0.23), STEEL);
            m.beam(pillar + Y * 4.22, post + Y * 6.82, 0.17, STEEL);
            m.beam(pillar + Y * 6.83, post + Y * 6.83, 0.18, STEEL);
        } else {
            flag(m, post - Z * 3.8 + Y * 2.12, -side, 4.55);
        }
    }
    if covered {
        m.block(vec3(0., 7.03, -3.04), vec3(16.9, 0.29, 6.45), base);
        m.block(vec3(0., 7.24, -3.04), vec3(16.96, 0.17, 6.51), SNOWCAP);
        lattice(m, vec3(-8.3, 6.18, 0.), X * 16.6, Y * 0.64, 24, 0.085);
        m.block(vec3(0., 6.97, 0.18), vec3(16.87, 0.34, 0.14), accent);
        for j in -3..=3 {
            surface(
                m,
                vec3(2.29 * j as f32, 6.18, 0.09),
                1.48,
                0.135,
                0xfff3df,
                19.,
            );
        }
    }
}

// Blickachse hinter der Stoppuhr. In Bormio, Gröden und Garmisch
// schließen die separat modellierten Ortsgebäude das Stadion ab.
fn backdrop(m: &mut Mesh, style: Finish) {
    let town = style.row + 1;
    match active() {
        Track::Lauberhorn | Track::Zauchensee => {
            let side = if active() == Track::Lauberhorn {
                -1.
            } else {
                1.
            };
            crate::huette::chalet(m, vec3(side * 14.5, 0.2, -17.), side, town as usize / 8);
            lodge(m, vec3(-side * 13.4, 3.54, -13.6), 10.4, town);
        }
        Track::Cortina | Track::Kvitfjell => {
            let side = if active() == Track::Cortina { 1. } else { -1. };
            lodge(m, vec3(side * 12.44, 4.55, -12.15), 11.7, town);
            // Platz für das Bergpanorama auf der gegenüberliegenden Seite.
            for j in 0..3 {
                flag(
                    m,
                    vec3(-side * (13. + 2.67 * j as f32), 0., -8.6),
                    -side,
                    8.48 - j as f32 * 0.86,
                );
            }
        }
        Track::Corviglia | Track::Nationale => {
            let high = active() == Track::Corviglia;
            for side in [-1., 1.] {
                let b = vec3(side * 12.6, if high { 6.4 } else { 3.8 }, -13.35);
                lodge(m, b, 12.5, town);
                let deck = b + vec3(0., 0., 1.4);
                m.block(deck, vec3(12.54, 0.24, 2.95), STEEL);
                m.block(
                    deck + vec3(0., 0.39, 1.51),
                    vec3(12.54, 0.82, 0.12),
                    style.base,
                );
                panel(
                    m,
                    deck + vec3(0., 0.39, 1.59),
                    X * 4.85,
                    0.82,
                    town,
                    style.base,
                );
                for i in 0..15 {
                    fan(
                        m,
                        deck + vec3((i as f32 - 7.) * 0.75, 0.12, 0.55),
                        Z,
                        802 + i + 50 * (side > 0.) as usize,
                    );
                }
            }
        }
        Track::Eclipse | Track::Beaver => {
            for i in 0..2 {
                let side = if i == 0 { -1. } else { 1. };
                let p = vec3(side * 9.15, 1.68, -7.7);
                place(m, p, Z, |m| stand(m, 6 + i, style));
            }
        }
        _ => {}
    }
}

fn board(m: &mut Mesh, style: Finish) {
    backdrop(m, style);
    let Finish { row, base, accent } = style;
    let width = half_width(length() + SCREEN);
    // Durchgehende gepolsterte Rückwand vor den Stützen der Anzeigetafel.
    m.block(vec3(0., 0.25, -3.), vec3(width * 2. + 1.2, 3.2, 0.8), base);
    m.block(
        vec3(0., 1.81, -3.),
        vec3(width * 2. + 1.26, 0.15, 0.84),
        SNOWCAP,
    );
    for j in -2..=2 {
        panel(
            m,
            vec3(j as f32 * width * 0.4, 0.92, -2.57),
            X * width * 0.395,
            1.53,
            if j == 0 {
                0
            } else {
                row + u8::from(j % 2 == 0)
            },
            if j % 2 == 0 { accent } else { base },
        );
    }
    for side in [-1., 1.] {
        m.block(vec3(side * 5.36, 2.64, -3.78), vec3(0.66, 9.3, 0.71), STEEL);
        m.block(vec3(side * 5.36, 5.78, -1.89), vec3(0.56, 0.48, 3.4), STEEL);
        m.beam(
            vec3(side * 5.36, 2.16, -3.78),
            MID + vec3(side * 5.36, -1., -0.37),
            0.33,
            STEEL,
        );
        flag(m, vec3(side * 10., 0., -3.79), side, 9.72);
    }
    lattice(
        m,
        MID + vec3(-7.35, -2.55, -0.3),
        X * 14.7,
        Y * 0.64,
        24,
        0.09,
    );
    m.block(MID + vec3(0., 0.63, -0.46), vec3(15.05, 5.36, 0.84), base);
    m.block(
        MID + vec3(0., 3.39, -0.45),
        vec3(15.18, 0.19, 1.04),
        SNOWCAP,
    );
    m.block(MID + Y * 2.56, vec3(15.04, 1.48, 0.12), accent);
    panel(
        m,
        MID + Y * 2.56 + Z * 0.073,
        X * 8.25,
        1.48,
        row + 1,
        accent,
    );
    surface(m, MID, 14.31, 3.55, 0x040d18, 0.);
}

pub(super) fn area(m: &mut Mesh, start: f32) {
    let here = |offset| (start..start + 50.).contains(&(length() + offset));
    for (i, (offset, side)) in OUTRUN_STANDS.into_iter().enumerate() {
        if here(offset) {
            let at = length() + offset;
            let f = frame(at);
            let p = f.at(side * (half_width(at) + 2.16)) + Y * 1.67;
            place(m, p, -side * f.right(), |m| stand(m, i, finish()));
        }
    }
    if here(SCREEN) {
        let f = frame(length() + SCREEN);
        place(m, f.p, -f.forward(), |m| board(m, finish()));
    }
}
pub(crate) fn clock(m: &mut Mesh, seconds: f32) {
    let f = frame(length() + SCREEN);
    place(m, f.p, -f.forward(), |m| {
        digits(m, MID + Z * 0.065, seconds)
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_finish_has_a_clear_runout_and_matching_clock() {
        for t in crate::course::ALL.into_iter().skip(1) {
            t.during(|| {
                let mut m = Mesh::default();
                let f = frame(length());
                let w = half_width(length());
                arch(&mut m);
                for v in &m.v {
                    let d = v.p - f.p;
                    assert!(d.dot(f.right()).abs() >= w || d.y > 3., "{t:?} {:?}", v.p);
                }
                let first = m.v.len();
                for i in 0..=2 {
                    area(&mut m, length() + i as f32 * 50.);
                }
                for v in &m.v[first..] {
                    let d = v.p - f.p;
                    assert!(
                        d.dot(f.right()).abs() >= w || d.dot(f.forward()) > 84.,
                        "{t:?} {:?}",
                        v.p
                    );
                }
                assert!(
                    m.v.len() > 40000 && m.v.len() < 150000,
                    "{t:?} {} vertices",
                    m.v.len()
                );
                assert!(m.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
                assert!(m.i.iter().all(|&id| (id as usize) < m.v.len()));
                let frame = frame(length() + SCREEN);
                let mut display = Mesh::default();
                clock(&mut display, 68.89);
                assert!(!display.v.is_empty());
                for v in &display.v {
                    let d = v.p - frame.p - MID;
                    assert!(
                        (d.dot(-frame.forward()) - 0.065).abs() < 0.005
                            && d.y.abs() < 1.78
                            && d.dot(frame.right()).abs() < 7.155,
                        "{t:?} {d:?}"
                    );
                }
            });
        }
    }
}
