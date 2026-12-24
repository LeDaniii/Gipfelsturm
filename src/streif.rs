//! Gemeinsame, nach Bogenlänge abgetastete Fahrlinie. Daten in art/streif sowie art/wengen, art/saslong, art/stelvio, art/kandahar, art/corviglia und art/nationale.
//! X nach Osten, -Z nach Norden, Höhe in Metern relativ zum Start.
use glam::{vec2, vec3, Vec2, Vec3};
use std::sync::OnceLock;

use crate::course::{self, length, saslong, wengen};
const NATIONALE: &[u8; 2000 * 2000 * 2] = include_bytes!("../art/nationale/Nationale.dgm");
const NATIONALE_PATH: &str = include_str!("../art/nationale/Nationale.csv");
const CORVIGLIA: &[u8; 2000 * 2000 * 2] = include_bytes!("../art/corviglia/Corviglia.dgm");
const CORVIGLIA_PATH: &str = include_str!("../art/corviglia/Corviglia.csv");
const KREUZJOCH: &[u8; 3000 * 3000 * 2] = include_bytes!("../art/kandahar/Kreuzjoch.dgm");
const KANDAHAR_PATH: &str = include_str!("../art/kandahar/Kandahar.csv");
const BORMIO: &[u8; 800 * 800 * 2] = include_bytes!("../art/stelvio/Stelvio.dgm");
const STELVIO_PATH: &str = include_str!("../art/stelvio/Stelvio.csv");
const GROEDEN: &[u8; 1600 * 1600 * 2] = include_bytes!("../art/saslong/Groeden.dgm");
const SASLONG_PATH: &str = include_str!("../art/saslong/Saslong.csv");
const SWISS: &[u8; 1800 * 1750 * 2] = include_bytes!("../art/wengen/Wengen.dgm");
const WENGEN_PATH: &str = include_str!("../art/wengen/Lauberhorn.csv");
const TIFF: &[u8] = include_bytes!("../art/streif/Hahnenkamm.tif");
const PATH: &str = include_str!("../art/streif/Streif.csv");
const ORIGIN: f32 = 1663.;
// Lokale metrische Näherung am 47,43. Breitengrad.
const EAST: f64 = 75450.;
const NORTH: f64 = 111180.;
const EXT: usize = 75;

// Kleine, versetzte Kuppen und Mulden im präparierten Schnee der Streif.
// Gestaltete Ergänzung zum geglätteten Sommerprofil, keine Messpunkte.
// Rennmeter, Höhe relativ zum Profil und Halblänge in Metern. An den Rändern
// verschwinden auch erste und zweite Ableitung. Die vier Sprünge bleiben frei.
const STREIF_WAVES: &[(f32, f32, f32)] = &[
    (267., 0.138, 16.),
    (286., 0.072, 13.),
    (727., 0.124, 17.),
    (751., 0.066, 12.),
    (811., 0.095, 16.),
    (861., -0.139, 17.),
    (1059., 0.091, 14.),
    (1095., -0.116, 16.),
    (1330., 0.117, 15.),
    (1354., 0.061, 12.),
    (1387., 0.146, 16.),
    (2079., 0.106, 15.),
    (2110., 0.041, 13.),
    (2174., 0.138, 18.),
    (2199., -0.066, 14.),
    (2683., 0.089, 15.),
    (2714., 0.056, 15.),
    (2744., 0.053, 11.),
    (2856., 0.106, 17.),
    (2882., 0.070, 13.),
    (2913., 0.085, 15.),
    (2972., 0.061, 13.),
    (3128., 0.128, 18.),
];

// Der fest hinterlegte WCS-Ausschnitt hat unkomprimierte 128²-Kacheln
// (Float32, little endian, 8 Kacheln pro Zeile), kein allgemeiner TIFF-Decoder.
fn sample(x: usize, y: usize) -> f32 {
    let tile = (y / 128) * 8 + x / 128;
    let offset = 1734 + 4 * (tile * 128 * 128 + (y % 128) * 128 + x % 128);
    f32::from_le_bytes(TIFF[offset..offset + 4].try_into().unwrap()) - ORIGIN
}
pub fn lidar(x: f32, z: f32) -> f32 {
    if course::panorama() {
        let (data, cols, u, v): (&[u8], usize, f32, f32) = if let Some(v) = crate::tour::active() {
            return v.near.sample(x, z) - course::info().start as f32;
        } else if course::corviglia() || course::nationale() {
            // Beide swissALTI3D-Ausschnitte sind um die jeweilige LV95-Referenz zentriert.
            (
                if course::nationale() {
                    NATIONALE
                } else {
                    CORVIGLIA
                },
                2000,
                ((x + 1999.) * 0.5).clamp(0., 1998.99),
                ((z + 1999.) * 0.5).clamp(0., 1998.99),
            )
        } else if course::kandahar() {
            // DGM1, ETRS89 / UTM 32N. Zentrum E 656000 / N 5258500.
            (
                KREUZJOCH,
                3000,
                (x + 1499.5).clamp(0., 2998.99),
                (z + 1499.5).clamp(0., 2998.99),
            )
        } else if course::stelvio() {
            // HR-DTM-5m, RDN2008 / Italy zone. Rasterzentren um E 6876250 / N 5140000.
            (
                BORMIO,
                800,
                ((x + 1997.5) * 0.2).clamp(0., 798.99),
                ((z + 1997.5) * 0.2).clamp(0., 798.99),
            )
        } else if saslong() {
            // ETRS89 / UTM 32N, Ursprung E 710000 / N 5158500.
            (
                GROEDEN,
                1600,
                ((x + 2000.) * 0.4).clamp(0., 1598.99),
                ((z + 2000.) * 0.4).clamp(0., 1598.99),
            )
        } else {
            // LV95, E 2638000 / N 1159000, Rasterzentren im Abstand von 2 m.
            (
                SWISS,
                1800,
                ((x + 1799.) * 0.5).clamp(0., 1798.99),
                ((z + 2199.) * 0.5).clamp(0., 1748.99),
            )
        };
        let i = 2 * (v as usize * cols + u as usize);
        let height = |p: usize| u16::from_le_bytes([data[p], data[p + 1]]) as f32 * 0.1;
        let row = |p| height(p) * (1. - u.fract()) + height(p + 2) * u.fract();
        return row(i) * (1. - v.fract()) + row(i + 2 * cols) * v.fract()
            - course::info().start as f32;
    }
    let u = ((x / (EAST as f32) + 0.035) * 980. / 0.065 - 0.5).clamp(0., 978.99);
    let v = ((z / (NORTH as f32) + 0.03) * 1000. / 0.045 - 0.5).clamp(0., 998.99);
    let (a, b) = (u as usize, v as usize);
    let row = |j| sample(a, j) * (1. - u.fract()) + sample(a + 1, j) * u.fract();
    row(b) * (1. - v.fract()) + row(b + 1) * v.fract()
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Frame {
    pub p: Vec3,
    pub angle: f32,
    pub grade: f32,
    pub curvature: f32,
    pub drop: f32,
    pub bank: f32,
}
impl Frame {
    pub fn right(self) -> Vec3 {
        vec3(self.angle.cos(), 0., self.angle.sin())
    }
    pub fn forward(self) -> Vec3 {
        vec3(self.angle.sin(), 0., -self.angle.cos())
    }
    pub fn at(self, x: f32) -> Vec3 {
        self.p + (self.right() + Vec3::Y * self.bank) * x
    }
}
static FRAMES: [OnceLock<Vec<Frame>>; course::TRACK_COUNT] =
    [const { OnceLock::new() }; course::TRACK_COUNT];
pub fn frame(s: f32) -> Frame {
    // Die Vorschau kann zwischen Schi und Rodel wechseln, ohne dass sich
    // der Ort ändert. Nur der Flyway hat zwei verschiedene Höhenprofile.
    static SKI_BEAVER: OnceLock<Vec<Frame>> = OnceLock::new();
    let cache = if crate::beaver::ski_start() {
        &SKI_BEAVER
    } else {
        &FRAMES[course::active() as usize]
    };
    let f = cache.get_or_init(build);
    let ski_launch = s < MERGE && crate::sport::ski();
    let edge = if ski_launch {
        crate::start::SKI_EDGE
    } else {
        1.5
    };
    if (-22. ..=edge).contains(&s) {
        let start = f[0];
        // Im Haus und unter beiden Schiern steht der Schnee waagerecht.
        // Bergwärts geht der Boden erst hinter dem Haus ins Gelände über.
        let mut p = start.p + start.forward() * s;
        let weight = crate::race::blend(8., 22., -s);
        if weight > 0. {
            let uphill = (start.forward() + Vec3::Y * start.grade).normalize();
            p = p.lerp(start.p + uphill * s, weight);
        }
        return Frame {
            p,
            angle: start.angle,
            grade: start.grade * weight,
            drop: start.drop * weight,
            bank: 0.,
            curvature: 0.,
        };
    }
    if !(0. ..=length()).contains(&s) {
        let t = s.clamp(0., length());
        let mut a = f[t as usize];
        if s > t && (!course::slalom() || course::active() == course::Track::Schladming) {
            // Im Zielraum läuft der Hang auf einem Kreisbogen in die Ebene aus.
            // Die Rennlinie bis einschließlich der Zeitnahme bleibt unverändert.
            let d = s - t;
            let pitch = a.grade.atan();
            let bend = d.min(44.);
            let angle = pitch * (1. - bend / 44.);
            let (along, height) = if pitch.abs() > 0.0001 {
                let radius = 44. / pitch;
                (
                    radius * (pitch.sin() - angle.sin()),
                    radius * (angle.cos() - pitch.cos()),
                )
            } else {
                (bend, 0.)
            };
            a.p += a.forward() * (along + d - bend) + Vec3::Y * height;
            a.curvature = 0.;
            a.bank = 0.;
            a.grade = angle.tan();
            a.drop = angle.sin();
            return a;
        }
        let slope = if s < 0. { a.grade } else { a.grade.max(-0.15) };
        a.p += (a.forward() + Vec3::Y * slope).normalize() * (s - t);
        a.curvature = 0.;
        a.bank = 0.;
        a.grade = slope;
        return a;
    }
    let i = (s as usize).min(f.len() - 2);
    let t = s - i as f32;
    let a = f[i];
    let b = f[i + 1];
    let mix = |x: f32, y: f32| x + t * (y - x);
    let mut sample = Frame {
        p: a.p.lerp(b.p, t),
        angle: mix(a.angle, b.angle),
        grade: mix(a.grade, b.grade),
        curvature: mix(a.curvature, b.curvature),
        drop: mix(a.drop, b.drop),
        bank: mix(a.bank, b.bank),
    };
    if s < MERGE {
        let join = if ski_launch { JOIN_SKI } else { 9 };
        start_transition(&mut sample, f[0], f[join], s, edge, join as f32);
    }
    sample
}

// Die Bindungen bleiben in der Ebene, die Schaufeln ragen über den
// Startstab zu den Stockmatten im Gefälle. Die Rodel behält ihren Auslauf.
const JOIN_SKI: usize = 4;
const MERGE: f32 = 52.;

fn start_transition(f: &mut Frame, start: Frame, end: Frame, s: f32, edge: f32, join_at: f32) {
    // Sanft aus der Ebene ins örtliche Gefälle. Die Neigung steigt mit
    // 1-(1-u)^3 an, das Integral liefert die tatsächliche Schneehöhe.
    let span = join_at - edge;
    if s >= join_at {
        // Den Höhenversatz über eine lange Strecke abbauen. Die Kante
        // würde sonst steiler als der eigentliche Startschuss.
        let lift = start.p.y + 0.75 * span * end.drop - end.p.y;
        let u = ((s - 16.) / (MERGE - 16.)).max(0.);
        let adjust = lift * 6. * u * (1. - u) / (MERGE - 16.);
        f.p.y += lift * (1. - u * u * (3. - 2. * u));
        if f.drop.abs() > 0.001 {
            f.grade *= (f.drop - adjust) / f.drop;
        }
        f.drop -= adjust;
        return;
    }
    // Im Grundriss verbindet eine Hermite-Kurve die gerade Plattform
    // tangentenstetig mit der bestehenden Rennlinie.
    let u = (s - edge) / span;
    let d0 = start.forward();
    let d1 = end.forward()
        * if end.grade.abs() > 0.001 {
            end.drop / end.grade
        } else {
            1.
        };
    let from = start.p + d0 * edge;
    let delta = (end.p - from) / span;
    let a = 3. * delta - 2. * d0 - d1;
    let b = d0 + d1 - 2. * delta;
    let tangent = d0 + u * (2. * a + 3. * u * b);
    f.p = from + (s - edge) * (d0 + u * (a + u * b));
    f.p.y = start.p.y + end.drop * span * (u - 0.25 * (1. - (1. - u).powi(4)));
    f.drop = end.drop * (1. - (1. - u).powi(3));
    let join = crate::race::blend(edge, join_at, s);
    f.bank *= join;
    f.curvature *= join;
    let heading = tangent.x.atan2(-tangent.z) - start.angle;
    f.angle = start.angle + heading.sin().atan2(heading.cos());
    f.grade = f.drop / tangent.x.hypot(tangent.z);
}

fn build() -> Vec<Frame> {
    let path = match course::active() {
        course::Track::Lauberhorn => WENGEN_PATH,
        course::Track::Saslong => SASLONG_PATH,
        course::Track::Stelvio => STELVIO_PATH,
        course::Track::Kandahar => KANDAHAR_PATH,
        course::Track::Corviglia => CORVIGLIA_PATH,
        course::Track::Nationale => NATIONALE_PATH,
        course::Track::Streif => PATH,
        other => crate::tour::venue(other).unwrap().line,
    };
    let tour = crate::tour::active();
    let mut points: Vec<Vec2> = path
        .lines()
        .skip(1)
        .map(|row| {
            let (x, y) = row.split_once(',').unwrap();
            if tour.is_some() {
                return vec2(
                    x.parse().unwrap(),
                    y.split(',').next().unwrap().parse().unwrap(),
                );
            }
            if course::panorama() {
                let (east, north) = if course::nationale() {
                    (2604000., 1131500.)
                } else if course::corviglia() {
                    (2782000., 1153000.)
                } else if course::kandahar() {
                    (656000., 5258500.)
                } else if course::stelvio() {
                    (6876250., 5140000.)
                } else if saslong() {
                    (710000., 5158500.)
                } else {
                    (2638000., 1159000.)
                };
                let n = y.split_once(',').unwrap().0;
                return vec2(
                    (x.parse::<f64>().unwrap() - east) as f32,
                    (north - n.parse::<f64>().unwrap()) as f32,
                );
            }
            vec2(
                ((x.parse::<f64>().unwrap() - 12.37) * EAST) as f32,
                ((47.425 - y.parse::<f64>().unwrap()) * NORTH) as f32,
            )
        })
        .collect();
    // Die erfasste Saslong beginnt unterhalb der Startplattform am Ciampinoi.
    if saslong() {
        points.insert(0, points[0] + (points[0] - points[1]).normalize() * 22.);
    }
    if course::stelvio() {
        // Den Rennstart auf dem ersten Teilstück des oberen Stelvio-Asts platzieren.
        let dir = (points[1] - points[0]).normalize();
        points[0] += dir * 31.;
    }
    if course::kandahar() {
        let dir = (points[1] - points[0]).normalize();
        points[0] += dir * 5.45;
    }
    if course::nationale() {
        // Die Piste beginnt hinter der Bergstation, die Zeitnahme etwas tiefer.
        let dir = (points[1] - points[0]).normalize();
        points[0] += dir * 18.6;
    }
    // Die erfassten Pisten enthalten auch den Auslauf.
    let mut raw = Vec::new();
    let mut distance = 0.;
    let mut station = 0;
    for pair in points.windows(2) {
        let len = pair[0].distance(pair[1]);
        while (station as f32) < distance + len {
            let at = pair[0].lerp(pair[1], (station as f32 - distance) / len);
            raw.push(vec3(at.x, lidar(at.x, at.y), at.y));
            station += 1;
        }
        distance += len;
    }
    let drop = (course::info().finish - course::info().start) as f32;
    let goal = if tour.is_some() {
        raw.len() - 1
    } else {
        raw.iter()
            .position(|v| v.y <= drop + if saslong() { 0.35 } else { 0. })
            .unwrap()
    };
    // Schmale Knicke der erfassten Polylinie und Unebenheiten des Sommerbodens
    // glätten. Die Ausläufe linear fortsetzen, damit die Tangenten stabil sind.
    let last = raw.len() - 1;
    let point = |i: i32| {
        if i < 0 {
            raw[0] + (raw[28] - raw[0]) * (i as f32 / 28.)
        } else if tour.is_some() && i > last as i32 {
            raw[last] + (raw[last] - raw[last - 28]) * ((i - last as i32) as f32 / 28.)
        } else {
            raw[(i as usize).min(last)]
        }
    };
    let mut line = Vec::new();
    let mut arc = Vec::new();
    let mut arc_len = 0.;
    for i in -(EXT as i32)..=(goal + EXT) as i32 {
        let mut p = Vec3::ZERO;
        let mut total = Vec3::ZERO;
        let origin = point(i);
        for j in -57..=57 {
            let d = j as f32;
            let width = if tour.is_some() {
                match course::active() {
                    course::Track::Kvitfjell => 27.,
                    course::Track::Cortina => 20.,
                    _ => 23.,
                }
            } else if course::nationale() {
                if (800..1100).contains(&i) {
                    28.
                } else if i > 2970 {
                    21.
                } else {
                    18.
                }
            } else if course::corviglia() {
                if i < 320 {
                    25.
                } else if (2050..2350).contains(&i) {
                    14.
                } else {
                    18.
                }
            } else {
                16.5
            };
            let plan = (-0.5 * (d / width).powi(2)).exp();
            // Die kurze Geländekante im Freien Fall erhalten.
            let sigma = if tour.is_some() {
                15.5
            } else if course::kandahar() {
                12.5 - 9.6 * (1. - ((origin.y + 778.) / 37.).powi(2)).max(0.).powi(2)
            } else {
                12.5
            };
            let vertical = (-0.5 * (d / sigma).powi(2)).exp();
            let w = vec3(plan, vertical, plan);
            p += (point(i + j) - origin) * w;
            total += w;
        }
        let p = origin + p / total;
        if let Some(&v) = line.last() {
            arc_len += p.distance(v);
        }
        line.push(p);
        arc.push(arc_len);
    }
    let begin = arc[EXT];
    let end = arc[goal + EXT];
    let flyway = crate::beaver::ski_start();
    let pos = |s: f32| {
        let a = begin + (end - begin) * s / length();
        let hi = arc.partition_point(|&v| v < a).clamp(1, arc.len() - 1);
        let mut p = line[hi - 1].lerp(line[hi], (a - arc[hi - 1]) / (arc[hi] - arc[hi - 1]));
        if let Some(v) = tour {
            // Die Sommerhöhen auf die vermessenen Start- und Zielhöhen beziehen.
            let fraction = s / length();
            p.y += -line[EXT].y * (1. - fraction) + (drop - line[EXT + goal].y) * fraction;
            if flyway {
                p.y -= crate::beaver::flyway(s);
            }
            for (at, radius, shift) in v.bends {
                let u = (s - at) / radius;
                if u.abs() < 1. {
                    let center = begin + (end - begin) * at / length();
                    let k = arc
                        .partition_point(|&v| v < center)
                        .clamp(10, line.len() - 11);
                    let d = line[k + 10] - line[k - 10];
                    p += vec3(-d.z, 0., d.x).normalize_or_zero() * (shift * (1. - u * u).powi(3));
                }
            }
        }
        if course::nationale() {
            p.y -= line[EXT].y * (1. - crate::race::blend(0., 75., s));
            p.y += (drop - line[EXT + goal].y) * crate::race::blend(length() - 66., length(), s);
            // Wechselnde Auflage in der Traverse, dann zwei weite Bögen vor dem Tunnel.
            for (middle, span, count, amplitude, right) in [
                (385., 233., 2.6, 6.4, vec3(-0.88, 0., -0.48)),
                (1441., 204., 2.4, 6.5, vec3(-0.66, 0., 0.75)),
                (2654., 178., 2.25, 5.15, vec3(-0.79, 0., 0.61)),
            ] {
                let u = (s - middle) / span;
                if u.abs() < 1. {
                    p += right
                        * (amplitude
                            * (std::f32::consts::PI * u * count).sin()
                            * (1. - u * u).powi(3));
                }
            }
            // Querender Schwung vor den Marmottes und Richtungswechsel am Waldausgang.
            for (at, radius, shift, axis) in [
                (1655., 39., 8.75, vec3(-0.65, 0., 0.76)),
                (2878., 35.5, -8.35, vec3(-0.77, 0., 0.64)),
            ] {
                let u = (s - at) / radius;
                p += axis * (shift * (1. - u * u).max(0.).powi(3));
            }
            for (a, b, spacing, height) in [(348., 754., 53., 0.22), (2490., 2752., 38., 0.31)] {
                if (a..b).contains(&s) {
                    let phase = std::f32::consts::PI * (s - a) / spacing;
                    p.y +=
                        height * phase.sin().powi(2) * crate::race::zone(s, a + 35., b - 35., 35.);
                }
            }
        }
        // Präparierte Absprungkanten auf dem geglätteten Sommergelände.
        if course::corviglia() {
            // Vom Startgerüst in den Free Fall und vor dem Ziel zur Zeitmesslinie.
            let top = line[EXT];
            let launch = vec3(top.x, 0., top.z)
                + vec3(-0.664, -1., 0.7477486) * (s * std::f32::consts::FRAC_1_SQRT_2);
            p = launch.lerp(p, crate::race::blend(41., 146., s));
            // Die Rennlinie zieht auf der Traverse zweimal von der Falllinie weg.
            let u = (s - 1450.) / 226.;
            if u.abs() < 1. {
                p += vec3(-0.33, 0., 0.944) * (6.45 * (u * 11.4).sin() * (1. - u * u).powi(3));
            }
            let turn = (s - 2259.) / 46.;
            p += vec3(0.55, 0., -0.835) * (4.1 * (1. - turn * turn).powi(3).max(0.));
            p.y +=
                (drop - line[EXT + goal].y) * (1. - (length() - s).max(0.) / 74.).max(0.).powi(2);
        }
        if wengen() {
            // Ausgleich der Startplattform über dem Sommergelände.
            p.y += 3.8 * (1. - s.max(0.) / 72.).max(0.).powi(2);
        }
        if saslong() {
            p.y += 3.8 * (1. - s.max(0.) / 67.).max(0.).powi(2);
            // Die Rennsetzung pendelt auf der Ciaslatwiese um die erfasste Pistenmitte.
            if (2130. ..=2780.).contains(&s) {
                let t = (s - 2130.) / 650.;
                let d = 5.1
                    * (std::f32::consts::TAU * 6.0 * t).sin()
                    * (std::f32::consts::PI * t).sin().powi(2);
                p += vec3(1., 0., -1.).normalize() * d;
            }
            // Späte, enge Linie über die hängende Nucia-Kurve.
            let v = (s - 2904.) / 39.;
            p -= vec3(0.86, 0., -0.51) * (5.3 * (1. - v * v).max(0.).powi(3));
            // 17 versetzte Kuppen in der Ciaslat. Dasselbe Profil wirkt auf Kufen und Kamera.
            if (2180. ..=2741.).contains(&s) {
                let t = (s - 2180.) / 33.;
                let phase = t + 0.12 * (t * 1.34).sin() * (std::f32::consts::PI * t / 17.).sin();
                let amplitude = 0.19 + 0.16 * (t * 1.85 + 1.).sin().powi(2);
                p.y += amplitude * (std::f32::consts::PI * phase).sin().powi(2);
            }
        }
        if course::stelvio() {
            // Ausgleich der Startplattform über dem Sommergelände.
            p.y += 1.83 * (1. - s.max(0.) / 86.).max(0.).powi(2);
            // Kurven der Rennlinie innerhalb der langen kartierten Geraden.
            for (middle, span, count, amplitude, right) in [
                (1650., 211., 2.36, 6.45, vec3(0.956, 0., -0.293)),
                (2840., 264., 2.87, 5.2, vec3(0.548, 0., -0.836)),
            ] {
                let u = (s - middle) / span;
                if u.abs() < 1. {
                    p += right
                        * (amplitude
                            * (std::f32::consts::PI * u * count).sin()
                            * (1. - u * u).powi(3));
                }
            }
        }
        if course::kandahar() {
            // Versetzte Linie durch den Stegerwald und im Eishang vor dem Seilbahnsprung.
            for (middle, span, count, amplitude, right) in [
                (1240., 182., 2.38, 6.6, vec3(0.28, 0., -0.96)),
                (1930., 143., 1.8, 6.35, vec3(0.45, 0., -0.89)),
            ] {
                let u = (s - middle) / span;
                if u.abs() < 1. {
                    p += right
                        * (amplitude
                            * (std::f32::consts::PI * u * count).sin()
                            * (1. - u * u).powi(3));
                }
            }
            // Die präparierte Kante erreicht lokal die 92 % der Rennstrecke.
            let d = s - 2825.;
            p.y -= 0.047 * d * (1. - (d / 26.).powi(2)).max(0.).powi(3);
            // Der Außenbogen leitet in die Linkskurve zum Tauber-Schuss ein.
            let u = (s - 2989.) / 46.5;
            p += vec3(0.82, 0., -0.57) * (6.8 * (1. - u * u).max(0.).powi(3));
        }
        let waves = if course::active() == course::Track::Streif {
            STREIF_WAVES
        } else {
            &[]
        };
        for &(crest, rise, extent) in course::info().ramps.iter().chain(waves) {
            if (s - crest).abs() >= extent {
                continue;
            }
            let u = (s - crest) / extent;
            p.y += rise * (1. - u * u).powi(3);
        }
        p
    };
    let angle = |s: f32| {
        let d = pos(s + 3.) - pos(s - 3.);
        d.x.atan2(-d.z)
    };
    let wrap = |x: f32| x.sin().atan2(x.cos());
    let mut previous = angle(0.);
    (0..=length() as usize)
        .map(|k| {
            let s = k as f32;
            let p = pos(s);
            let d = pos(s + 3.) - pos(s - 3.);
            // Über die Südrichtung hinweg darf die Kamera keinen Vollkreis drehen.
            let mut yaw = angle(s);
            if course::panorama() {
                yaw = previous + wrap(yaw - previous);
                previous = yaw;
            }
            let normal = vec3(yaw.cos(), 0., yaw.sin());
            let mut bank = 0.;
            for j in -10..=10 {
                let a = pos(s + 3. * j as f32);
                let side = |x: f32| {
                    let v = a + normal * x;
                    lidar(v.x, v.z)
                };
                bank += ((side(9.) - side(-9.)) / 18.).clamp(-0.48, 0.48);
            }
            let fade = (s / 70.).min(1.).min((length() - s) / 65.);
            let bank = (bank / 21. * 0.48).clamp(-0.155, 0.155) * fade;
            Frame {
                p,
                angle: yaw,
                grade: d.y / d.x.hypot(d.z),
                curvature: {
                    let delta = angle(s + 4.) - angle(s - 4.);
                    if course::panorama() {
                        wrap(delta) / 8.
                    } else {
                        delta / 8.
                    }
                },
                drop: d.y / 6.,
                bank,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn level_stance_and_smooth_launch_on_every_course() {
        use crate::sport::Sport;
        Sport::Schi.during(|| {
            for track in course::ALL.into_iter().chain(course::SLALOMS) {
                track.during(|| {
                    let mut r = crate::race::Rider::new(0.);
                    let start = frame(0.);
                    for station in [-5., -1.2, 0., 0.23, crate::start::SKI_EDGE] {
                        let ground = frame(station);
                        for x in [-2., 0., 2.] {
                            assert_eq!(ground.at(x).y, start.p.y, "{track:?} bei {station}");
                        }
                        assert_eq!((ground.grade, ground.drop, ground.bank), (0., 0., 0.));
                    }
                    // Die Bindungen werden im gleichen Bezugssystem wie der Schnee gezeichnet.
                    let (_, pose) = r.model_transform(r.racing_yaw());
                    assert!(pose.y_axis.distance(Vec3::Y) < 0.0001);
                    assert!(frame(crate::start::SKI_EDGE + 0.01).grade < 0.);
                    assert!(frame(0.9).p.y < start.p.y);
                    assert!(frame(3.).p.y < start.p.y);
                    for _ in 0..600 {
                        r.step(crate::race::Input {
                            tuck: true,
                            ..Default::default()
                        });
                        assert!(
                            r.air == 0. && r.fall == 0,
                            "{track:?} bei {:.2} m, Luftstand {:.3}",
                            r.s,
                            r.air
                        );
                        if r.s >= 16. {
                            break;
                        }
                    }
                    assert!(r.s >= 16., "{track:?} kommt nicht aus dem Haus");
                })
            }
        });
    }

    #[test]
    fn terrain() {
        assert_eq!(TIFF.len(), 4196038);
        assert!(frame(0.).p.y.abs() < 4.);
        assert!((frame(length()).p.y + 858.).abs() < 4.);
        for i in 0..=length() as usize {
            let f = frame(i as f32);
            assert!(f.p.is_finite() && f.curvature.abs() < 0.060);
            assert!(f.bank.abs() <= 0.156);
        }
        assert!((frame(450.).angle - frame(350.).angle).to_degrees() > 100.);
        assert!(frame(500.).grade < -0.65);
        assert!(frame(2950.).p.y > frame(3200.).p.y + 40.);
    }
}
