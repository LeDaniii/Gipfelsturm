//! Zielräume der sechs Slaloms neben der Planai. Start- und Zielbanner
//! verwenden dieselben Ortsnamen. Alle Maße sind relativ zur Zeitnahme.
use super::{
    hahnenkamm::{
        fanblock::fan,
        stadium::{digits, lattice, lodge, place, surface},
    },
    *,
};
use crate::{
    course::{active, Track},
    saslong::panel,
    tour::Venue,
};

const X: Vec3 = Vec3::X;
const Y: Vec3 = Vec3::Y;
const Z: Vec3 = Vec3::Z;
const SNOWCAP: u32 = 0xf6faff;
const STEEL: u32 = 0x5d7180;
const TIMBER: u32 = 0x77412b;
const LIGHT: f32 = 39.;
pub(super) const END: f32 = 53.;

pub(crate) fn active_here() -> bool {
    active().is_slalom() && active() != Track::Schladming
}

fn venue() -> &'static Venue {
    crate::tour::active().expect("Slalom mit Ortsbanner")
}

// Flachau ist mit Ort und Bundesland, die anderen mit Piste und Ort beschriftet.
fn town() -> u8 {
    venue().sign + u8::from(active() != Track::Flachau)
}

pub(super) fn barrier(m: &mut Mesh, s: f32, side: f32) {
    let edge = |d| track(d, side * (half_width(d) + 0.43));
    let a = edge(s);
    let b = edge((s + 5.).min(length() + END));
    let along = (b - a) * -side;
    let out = frame(s).right() * side;
    let center = (a + b) * 0.5 + Y * 0.68;
    let k = (s / 5.) as usize + usize::from(side > 0.);
    let [base, accent] = venue().colors;
    let (row, color) = [
        (town(), base),
        (0, accent),
        (venue().sign, base),
        (0, 0x132339),
    ][k % 4];
    m.prism(center, along, Y * 1.72, out * 0.62, rgb(color));
    m.prism(center + Y * 0.9, along, Y * 0.09, out * 0.66, rgb(SNOWCAP));
    // Das letzte Teilstück darf auch kürzer als ein Banner sein.
    if along.length_squared() > 5. {
        panel(
            m,
            center - out * 0.322 + Y * 0.1,
            along * 0.97,
            1.3,
            row,
            color,
        );
    }
    if s < length() - 3. {
        let c = a + out * 0.48;
        let d = b + out * 0.48;
        m.beam(c, c + Y * 2.35, 0.07, 0xdd271f);
        m.beam(c + Y * 2.24, d + Y * 2.24, 0.032, 0xdd271f);
        m.quad(
            [c + Y * 2.24, d + Y * 2.24, d + Y * 1.38, c + Y * 1.38],
            -out,
            rgb(0xe83e21),
            0.,
            NET,
            uvs(0., 0., 42., 8.),
        );
    }
}

// Je ein schmales Modul folgt dem Gelände. So stehen die Zuschauer an der
// Chäla wie auf dem Miramonti auch am oberen Ende über der Schneedecke.
pub(crate) fn stand(m: &mut Mesh, s: f32, side: f32, index: usize) {
    let [base, accent] = venue().colors;
    let (rows, covered) = match active() {
        Track::Ganslern => (5, index % 4 == 2),
        Track::Campiglio => (6, index % 3 == 0),
        Track::Levi => (4, side > 0.),
        Track::Adelboden => (7, side < 0.),
        Track::WengenSlalom => (4, index % 4 == 0),
        Track::Flachau => (6, true),
        _ => unreachable!(),
    };
    for block in 0..3 {
        let at = s + (block as f32 - 1.) * 7.7;
        let f = frame(at);
        let x = half_width(at) + 2.67;
        let level = 1.86 + 3.75 * f.drop.abs();
        let p = f.at(x * side) + Y * level;
        place(m, p, -side * f.right(), |m| {
            // Ein freier Treppengang je Zuschauerblock.
            for row in 0..rows {
                let step = vec3(0., row as f32 * 0.52, -0.41 - row as f32 * 0.82);
                m.block(step - Y * 4.4, vec3(7.5, 8.8, 0.82), base);
                m.block(step, vec3(7.5, 0.08, 0.82), 0xb4bfcb);
                m.block(
                    step + vec3(0., 0.14, -0.21),
                    vec3(0.82, 0.28, 0.41),
                    0xe2eaf5,
                );
                for i in 0..10 {
                    let seed = 127 * index + block * 173 + row * 13 + i;
                    let shift = if i < 5 { -0.42 } else { 0.42 };
                    let seat = step
                        + vec3(
                            (i as f32 - 4.5) * 0.65 + shift,
                            0.04,
                            0.06 * (seed as f32).sin(),
                        );
                    fan(m, seat, Z, seed);
                }
            }
            let color = if block == 1 { accent } else { base };
            m.block(vec3(0., -0.8, 0.085), vec3(7.5, 1.68, 0.17), color);
            panel(
                m,
                vec3(0., -0.76, 0.186),
                X * 7.26,
                1.52,
                if block == 1 { town() } else { venue().sign },
                color,
            );
            let roof = rows as f32 * 0.52 + 3.03;
            let back = rows as f32 * 0.82 - 0.24;
            for x in [-3.61, 3.61] {
                m.block(vec3(x, 0.56, 0.07), vec3(0.08, 1.16, 0.08), STEEL);
                m.beam(
                    vec3(x, 1.10, 0.07),
                    vec3(x.signum() * 0.43, 1.10, 0.07),
                    0.065,
                    STEEL,
                );
                if covered {
                    let post = vec3(x, 0., -back);
                    m.block(post + Y * (roof * 0.5), vec3(0.2, roof, 0.19), STEEL);
                    m.beam(
                        post + Y * (roof - 2.1),
                        vec3(x, roof - 0.12, 0.),
                        0.17,
                        STEEL,
                    );
                }
            }
            if covered {
                let center = vec3(0., roof, -back * 0.5);
                m.block(center, vec3(7.55, 0.31, back + 1.23), base);
                m.block(center + Y * 0.23, vec3(7.61, 0.18, back + 1.32), SNOWCAP);
                lattice(
                    m,
                    vec3(-3.62, roof - 0.7, 0.12),
                    X * 7.24,
                    Y * 0.59,
                    12,
                    0.07,
                );
                if active().floodlit() {
                    surface(m, vec3(0., roof, 0.63), 7.37, 0.128, 0xffddb4, LIGHT);
                }
            }
        });
    }
}

// Firste und Leuchtbänder sitzen über dem Tor, nicht im Fahrkorridor.
fn gable(m: &mut Mesh, base: Vec3, span: f32, rise: f32, timber: u32) {
    for side in [-1., 1.] {
        let run = vec3(span * 0.5, -side * rise, 0.);
        let at = base + vec3(side * span * 0.25, 0.5 * rise, 0.);
        m.prism(at, run, Y * 0.37, Z * 2.35, rgb(timber));
        m.prism(at + Y * 0.25, run, Y * 0.2, Z * 2.43, rgb(SNOWCAP));
        m.beam(
            base + X * side * span * 0.47,
            base + Y * (rise - 0.18),
            0.17,
            timber,
        );
    }
    m.block(base + Y * rise * 0.5, vec3(0.26, rise, 0.32), timber);
}

fn crown(m: &mut Mesh, width: f32) {
    match active() {
        Track::WengenSlalom => {
            gable(m, Vec3::ZERO, 2. * width + 1., 2.85, TIMBER);
            for x in [-12_f32, -8., -4., 4., 8., 12.] {
                let h = 2.85 * (1. - x.abs() / (width + 0.5));
                m.block(vec3(x, 0.5 * h, 0.), vec3(0.19, h, 0.32), TIMBER);
            }
        }
        Track::Levi => {
            // Leuchtender, versetzter Gebirgskamm in den Farben der Levi Black.
            for (x, w, h) in [(-8.6, 14., 2.65), (1.6, 15., 4.8), (10.9, 9., 2.)] {
                for side in [-1., 1.] {
                    let a = vec3(x + w * side * 0.5, 0., 0.);
                    let b = vec3(x, h, 0.);
                    m.beam(a, b, 0.34, 0x027b91);
                    let strip = m.v.len();
                    m.beam(a + Z * 0.2, b + Z * 0.2, 0.105, 0x7afff9);
                    for v in &mut m.v[strip..] {
                        v.kind = LIGHT;
                    }
                }
            }
        }
        Track::Campiglio | Track::Flachau => {
            let at = |i: i32| {
                let t = i as f32 / 12.;
                vec3(
                    t * width,
                    if active() == Track::Campiglio {
                        2.35 * (1. - t * t)
                    } else {
                        1.95 * t * t
                    },
                    0.,
                )
            };
            for i in -12..12 {
                let a = at(i);
                let b = at(i + 1);
                lattice(m, a, b - a, Y * 0.84, 2, 0.116);
                if i % 2 == 0 {
                    m.block(a + Y * 0.41, vec3(0.96, 0.54, 0.48), STEEL);
                    surface(m, a + vec3(0., 0.41, 0.25), 0.88, 0.42, 0xfff1d0, LIGHT);
                }
            }
        }
        Track::Ganslern | Track::Adelboden => {
            lattice(m, -X * width, X * width * 2., Y * 0.93, 34, 0.12);
            for side in [-1., 1.] {
                let p = X * side * (width - 1.6);
                if active() == Track::Ganslern {
                    gable(m, p + Y * 0.94, 5.75, 2., TIMBER);
                    m.block(p + Y * 0.47, vec3(4.5, 0.94, 1.42), TIMBER);
                } else {
                    m.block(p + Y * 1.14, vec3(2.74, 2.77, 1.6), 0xdb0d27);
                    let q = p + vec3(0., 1.14, 0.82);
                    surface(m, q, 1.87, 0.54, SNOWCAP, 0.);
                    surface(m, q + Z * 0.012, 0.54, 1.87, SNOWCAP, 0.);
                }
            }
        }
        _ => unreachable!(),
    }
}

pub(super) fn arch(m: &mut Mesh) {
    let [base, accent] = venue().colors;
    let width = half_width(length()) + 1.18;
    let night = active().floodlit();
    let height = if night { 6.65 } else { 6.12 };
    let beam = 2. * width + 1.66;
    let f = frame(length());
    place(m, f.p, -f.forward(), |m| {
        for side in [-1., 1.] {
            let foot = side * X * width;
            m.block(
                foot + Y * (height * 0.5 - 0.73),
                vec3(1.54, height + 1.56, 1.46),
                base,
            );
            m.block(foot + Y * 0.77, vec3(1.91, 3.98, 1.91), accent);
            for i in 0..3 {
                m.block(
                    foot + Y * (3.08 + 0.39 * i as f32),
                    vec3(1.59, 0.15, 1.51),
                    SNOWCAP,
                );
            }
            // Schräge Streben und Lichtschranke.
            for z in [-0.5, 0.5] {
                m.beam(
                    foot + vec3(0., 3.25, z),
                    foot + vec3(-side * 2.57, height - 0.92, z),
                    0.16,
                    STEEL,
                );
            }
            m.block(
                foot + vec3(-side, 0.62, 0.),
                vec3(0.16, 0.25, 0.4),
                0x111f2a,
            );
        }
        let center = Y * height;
        m.block(center, vec3(beam, 2.33, 1.58), base);
        m.block(center - Y * 1.22, vec3(beam, 0.15, 1.67), accent);
        m.block(center + Y * 1.215, vec3(beam + 0.1, 0.14, 1.67), SNOWCAP);
        for sign in [-1., 1.] {
            place(m, center + Z * (sign * 0.82), Z * sign, |m| {
                m.block(Z * 0.07, vec3(12.04, 2.75, 0.23), accent);
                panel(m, Z * 0.201, X * 11.52, 2.6, town(), accent);
                for side in [-1., 1.] {
                    let q = X * side * (width + 6.65) * 0.5;
                    panel(
                        m,
                        q,
                        X * (width - 7.91),
                        1.92,
                        if active() == Track::Flachau {
                            venue().sign + 1
                        } else {
                            venue().sign
                        },
                        base,
                    );
                    if night {
                        surface(m, q - Y * 1.105, width - 7.6, 0.08, 0xedfaff, LIGHT);
                    }
                    for j in 0..3 {
                        m.prism(
                            X * (side * (6.35 + j as f32 * 0.32)),
                            X * 0.18,
                            vec3(side * 0.38, 2.23, 0.),
                            Z * 0.044,
                            rgb(if active() == Track::Campiglio {
                                [0x009660, SNOWCAP, 0xd91331][j]
                            } else {
                                SNOWCAP
                            }),
                        );
                    }
                }
            });
        }
        place(m, center + Y * 1.28, Z, |m| crown(m, width));
    });
}
const MID: Vec3 = vec3(0., 5.18, -1.23);

fn wall(m: &mut Mesh) {
    let [base, accent] = venue().colors;
    let width = 2. * (half_width(length() + END) + 0.76);
    m.block(vec3(0., 0.24, -0.36), vec3(width, 2.63, 0.72), base);
    m.block(
        vec3(0., 1.61, -0.36),
        vec3(width + 0.07, 0.13, 0.77),
        SNOWCAP,
    );
    for j in -2..=2 {
        let q = vec3(j as f32 * width * 0.2, 0.76, 0.05);
        let col = if j % 2 == 0 { base } else { accent };
        m.block(q, vec3(width * 0.2, 1.53, 0.08), col);
        panel(
            m,
            q + Z * 0.05,
            X * (width * 0.2 - 0.18),
            1.41,
            if j % 2 == 0 { town() } else { 0 },
            col,
        );
    }
    // Ein offener Blick zur Talstation in Levi, Schweizer Holzbauten in Wengen.
    for side in [-1., 1.] {
        let post = MID + vec3(side * 5.7, -3.36, -0.93);
        m.block(post, vec3(0.58, 8.48, 0.64), STEEL);
        m.beam(post - Y * 1.6, post + vec3(0., 1.26, -2.36), 0.23, STEEL);
        let roof = match active() {
            Track::Ganslern => side < 0.,
            Track::WengenSlalom => true,
            Track::Adelboden => side > 0.,
            _ => false,
        };
        if roof {
            lodge(m, vec3(side * 12.7, 3.8, -10.9), 10.2, town());
        }
        let rows = match active() {
            Track::Campiglio | Track::Flachau => 8,
            Track::Levi | Track::WengenSlalom => 4,
            _ => 6,
        };
        for j in 0..rows {
            let at = vec3(
                side * 11.41,
                1.82 + j as f32 * 0.51,
                -1.48 - j as f32 * 0.82,
            );
            m.block(at - Y * 4., vec3(7.21, 8., 0.82), base);
            for k in -4..=4 {
                fan(
                    m,
                    at + X * (k as f32 * 0.72),
                    Z,
                    398 + (k + 4) as usize + j * 13 + usize::from(side > 0.) * 251,
                );
            }
        }
        let mast = vec3(14.86 * side, -0.65, -4.32);
        flags::mast(m, mast, 10.7);
    }
    lattice(
        m,
        MID + vec3(-7., -2.54, -0.57),
        X * 14.,
        Y * 0.83,
        20,
        0.12,
    );
    m.block(MID + vec3(0., 0.64, -0.44), vec3(14.72, 4.96, 0.82), base);
    surface(m, MID, 14.01, 3.31, 0x020814, 0.);
    m.block(MID + Y * 2.39, vec3(14.74, 1.43, 0.094), accent);
    panel(
        m,
        MID + vec3(0., 2.39, 0.06),
        X * 7.65,
        1.38,
        town(),
        accent,
    );
    m.block(
        MID + vec3(0., 3.18, -0.39),
        vec3(14.83, 0.16, 1.08),
        SNOWCAP,
    );
    if active().floodlit() {
        for side in [-1., 1.] {
            surface(m, MID + X * side * 7.16, 0.105, 3.23, 0xaef8ff, LIGHT);
        }
    }
}

pub(super) fn area(m: &mut Mesh, start: f32) {
    let end = length() + END;
    if (start..start + 50.).contains(&end) {
        crate::saslong::place(m, end, wall);
    }
}

pub(crate) fn clock(m: &mut Mesh, seconds: f32) {
    crate::saslong::place(m, length() + END, |m| digits(m, MID + Z * 0.053, seconds));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn slalom_finish_keeps_the_lane_and_time_display_clear() {
        for t in crate::course::SLALOMS
            .into_iter()
            .filter(|t| *t != Track::Schladming)
        {
            t.during(|| {
                let mut m = Mesh::default();
                arch(&mut m);
                let start = frame(length());
                for v in &m.v {
                    let p = v.p - start.p;
                    assert!(
                        p.dot(start.right()).abs() >= half_width(length()) || p.y > 3.1,
                        "{t:?} {p:?}"
                    );
                }
                let mut back = Mesh::default();
                let wall = frame(length() + END);
                area(&mut back, (length() + END).div_euclid(50.) * 50.);
                assert!(!back.i.is_empty());
                for v in &back.v {
                    let p = v.p - wall.p;
                    assert!(p.dot(wall.forward()) > -0.3, "{t:?} {p:?}");
                }
                let mut display = Mesh::default();
                clock(&mut display, 57.89);
                assert!(!display.i.is_empty());
                for v in &display.v {
                    let p = v.p - wall.p;
                    assert!((p.dot(-wall.forward()) - MID.z - 0.053).abs() < 0.005);
                    assert!(p.dot(wall.right()).abs() < 7. && (p.y - MID.y).abs() < 1.65);
                }
            });
        }
    }
}
