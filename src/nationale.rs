//! Crans-Montana. Die Piste und der Nationale Express liegen in LV95.
//! Der lokale Ursprung ist E 2604000, N 1131500 bei 2514 m.
use crate::saslong::{panel, place, stand};
use crate::{geometry::*, race::*};
use glam::{vec3, Vec3};

pub const ALPS: &[u8; 401 * 401 * 2] = include_bytes!("../art/nationale/Alpen.dgm");
pub const PANORAMA: &[u8; 650 * 550 * 2] = include_bytes!("../art/nationale/Wallis.dgm");
const WHITE: u32 = 0xf9fcff;
pub fn valley(m: &mut Mesh) {
    towers(m);
    let first = m.v.len();
    for (i, row) in include_str!("../art/nationale/Ort.csv")
        .lines()
        .skip(1)
        .enumerate()
    {
        let mut data = row.split(',').skip(1).map(|v| v.parse::<f64>().unwrap());
        let x = (data.next().unwrap() - 2604000.) as f32;
        let z = (1131500. - data.next().unwrap()) as f32;
        let y = data.next().unwrap() as f32 - 2514.;
        let w = (data.next().unwrap() as f32).sqrt().clamp(5., 34.);
        let h = (w * 0.68 + ((i * 71) % 8) as f32).clamp(5., 24.);
        let at = vec3(x, y + h, z);
        if crate::geometry::downhill::in_runout(at, w * 0.8) {
            continue;
        }
        let tint = [0x946756, 0xd3c0a3, 0xeae0cd, 0x976f55, 0xcbb6a5][i % 5];
        m.block(
            at - Vec3::Y * (0.5 * h + 4.),
            vec3(w * 1.14, h + 8., w * 0.88),
            tint,
        );
        m.block(at, vec3(w * 1.22, 1.3, w * 0.95), WHITE);
        if w > 11. {
            for k in 0..(h / 3.5) as usize {
                let p = at - Vec3::Y * (2. + k as f32 * 3.5);
                m.block(p, vec3(w * 1.145, 1., w * 0.64), 0x445363);
                m.block(p, vec3(w * 0.94, 1., w * 0.885), 0x445363);
            }
        }
    }
    for v in &mut m.v[first..] {
        v.kind = 44.;
    }
}

const RED: u32 = 0xd31238;
const PETROL: u32 = 0x00485a;
const INK: u32 = 0x102436;
const STEEL: u32 = 0x647584;
const WOOD: u32 = 0x8c4a24;

// Die Holzbrücke am Übergang von der offenen Traverse zur Waldabfahrt.
fn marmottes(m: &mut Mesh, s: f32) {
    let span = half_width(s) + 3.6;
    for z in [-1.6, 1.6] {
        for side in [-1., 1.] {
            let p = vec3(span * side, 0., z);
            m.block(p, vec3(0.69, 15.2, 0.72), WOOD);
            m.block(p, vec3(1.23, 9.1, 1.22), INK);
            m.beam(
                p + Vec3::Y * 3.4,
                p + vec3(-side * 4.2, 7.8, 0.),
                0.51,
                WOOD,
            );
            m.beam(p + Vec3::Y * 4.4, p + vec3(-side * 2., 7.8, 0.), 0.29, WOOD);
        }
        m.block(vec3(0., 7.85, z), vec3(span * 2. + 3., 0.78, 0.57), WOOD);
        for i in -10..=10 {
            let at = vec3(i as f32 * span / 10., 8.93, z);
            m.block(at, vec3(0.13, 1.4, 0.14), WOOD);
            if i < 10 {
                m.beam(
                    at - Vec3::Y * 0.52,
                    at + vec3(span / 10., 0.52, 0.),
                    0.097,
                    WOOD,
                );
                m.beam(
                    at + Vec3::Y * 0.52,
                    at + vec3(span / 10., -0.52, 0.),
                    0.097,
                    WOOD,
                );
            }
        }
        m.block(vec3(0., 9.54, z), vec3(span * 2. + 0.7, 0.19, 0.2), WOOD);
        m.block(vec3(0., 9.69, z), vec3(span * 2. + 0.71, 0.12, 0.24), WHITE);
    }
    m.block(vec3(0., 8.03, 0.), vec3(span * 2. + 3., 0.48, 3.8), WOOD);
    m.block(vec3(0., 8.31, 0.), vec3(span * 2. + 3., 0.13, 3.9), WHITE);
    for (x, row, col) in [(-9., 55, RED), (0., 53, PETROL), (9., 55, RED)] {
        m.block(vec3(x, 8.48, 2.), vec3(8.99, 2.14, 0.19), col);
        panel(m, vec3(x, 8.48, 2.1), Vec3::X * 8.15, 1.92, row, col);
    }
}
fn arch(m: &mut Mesh, s: f32, row: u8) {
    let w = half_width(s) + 2.4;
    for side in [-1., 1.] {
        let at = vec3(w * side, 0., 0.);
        m.block(at + Vec3::Y * 1.35, vec3(1.42, 12.6, 1.35), PETROL);
        m.block(at + Vec3::Y * 5.7, vec3(1.7, 4.35, 1.65), RED);
        m.block(at + vec3(0., 5., 0.84), vec3(1.25, 0.39, 0.035), WHITE);
        m.block(at + vec3(0., 5., 0.84), vec3(0.39, 1.25, 0.035), WHITE);
        m.beam(
            at + Vec3::Y * 4.1,
            at + vec3(-side * 3.5, 7.2, 0.),
            0.51,
            PETROL,
        );
        flags::mast(m, at + Vec3::Y * 8.3, 4.1);
        for i in 0..3 {
            let h = 2.2 + i as f32 * 0.33;
            m.block(at + Vec3::Y * h, vec3(1.47, 0.1, 1.41), WHITE);
        }
    }
    m.block(vec3(0., 7.52, 0.), vec3(2. * w + 2.6, 2.28, 1.77), PETROL);
    m.block(vec3(0., 8.73, 0.), vec3(2. * w + 2.61, 0.18, 1.81), WHITE);
    m.block(vec3(0., 7.53, 0.92), vec3(10.2, 2.25, 0.18), RED);
    panel(m, vec3(0., 7.53, 1.02), Vec3::X * 9.5, 2.17, row, RED);
    for side in [-1., 1.] {
        panel(
            m,
            vec3(side * (w + 5.) * 0.5, 7.5, 0.91),
            Vec3::X * (w - 5.),
            1.92,
            49,
            PETROL,
        );
    }
}
pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    for (s, row) in [(115., 51), (1042., 52), (2977., 54)] {
        if here(s) {
            place(m, s, |m| arch(m, s, row));
        }
    }
    if here(1622.) {
        place(m, 1622., |m| marmottes(m, 1622.));
    }
    for (i, g) in crate::audience::groups(crate::course::Track::Nationale)
        .iter()
        .enumerate()
    {
        if !g.stand || !here(g.s) {
            continue;
        }
        place(m, g.s, |m| stand(m, g.s, g.side, 30 + i));
    }
    // Durchgehende Zieltribüne mit freier Sicht auf die Zeitmessung.
    for j in 0..10 {
        let s = 3502. + 13. * j as f32;
        if here(s) {
            for side in [-1., 1.] {
                if crate::audience::groups(crate::course::Track::Nationale)
                    .iter()
                    .any(|g| g.s == s && g.side == side)
                {
                    continue;
                }
                place(m, s, |m| {
                    stand(m, s, side, 90 + j + if side < 0. { 11 } else { 0 })
                });
            }
        }
    }
}

#[derive(Clone, Copy)]
struct Span {
    start: Vec3,
    end: Vec3,
    right: Vec3,
    end_right: Vec3,
    sag: f32,
    offset: f32,
    len: f32,
}
impl Span {
    fn lane(self, side: f32) -> crate::alpen::Cable {
        crate::alpen::Cable {
            a: self.start + self.right * (side * 2.83),
            b: self.end + self.end_right * (side * 2.83),
            sag: self.sag,
        }
    }
}

// Stützen in der Rennschneise entfallen. Die Seilhöhe folgt dem Profil
// der ganzen Spannweite einschließlich Durchhang und Abstand zum Schnee.
fn cable() -> &'static [Span] {
    static NATIONALE: std::sync::OnceLock<Vec<Span>> = std::sync::OnceLock::new();
    static KVITFJELL: std::sync::OnceLock<Vec<Span>> = std::sync::OnceLock::new();
    let kvitfjell = crate::course::active() == crate::course::Track::Kvitfjell;
    let spans = if kvitfjell { &KVITFJELL } else { &NATIONALE };
    spans.get_or_init(|| {
        let line = if kvitfjell {
            include_str!("../art/kvitfjell/Express.csv")
        } else {
            include_str!("../art/nationale/Express.csv")
        };
        let mut points = Vec::new();
        for row in line.lines().skip(1) {
            let mut fields = row.split(',');
            let a = fields.next().unwrap().parse::<f64>().unwrap();
            let b = fields.next().unwrap().parse::<f64>().unwrap();
            let (x, z) = if kvitfjell {
                (a as f32, b as f32)
            } else {
                ((a - 2604000.) as f32, (1131500. - b) as f32)
            };
            let p = vec3(x, crate::streif::lidar(x, z), z);
            if (0..=length() as usize).step_by(5).all(|s| {
                let d = p - frame(s as f32).p;
                d.x.hypot(d.z) > half_width(s as f32) + 10.
            }) {
                points.push(p);
            }
        }
        let mut tops = vec![13.; points.len()];
        for (i, p) in points.windows(2).enumerate() {
            let sag = p[0].distance(p[1]) * 0.016;
            for k in 0..=36 {
                let u = k as f32 / 36.;
                let q = p[0].lerp(p[1], u);
                let h = crate::streif::lidar(q.x, q.z) - q.y + 12.6 + 4. * u * (1. - u) * sag;
                tops[i] = f32::max(tops[i], h);
                tops[i + 1] = f32::max(tops[i + 1], h);
            }
        }
        for (p, h) in points.iter_mut().zip(tops) {
            p.y += h;
        }
        // Beide Felder treffen sich an derselben Seilscheibe, auch wenn
        // die vermessene Achse an der Stütze leicht abknickt.
        let axis = |a: Vec3, b: Vec3| (b - a).cross(Vec3::Y).normalize();
        let mut offset = 0.;
        points
            .windows(2)
            .enumerate()
            .map(|(i, p)| {
                let len = p[0].distance(p[1]);
                let right = axis(p[0], p[1]);
                let seg = Span {
                    start: p[0],
                    end: p[1],
                    right,
                    end_right: points.get(i + 2).map_or(right, |&q| axis(p[1], q)),
                    sag: len * 0.016,
                    offset,
                    len,
                };
                offset += len;
                seg
            })
            .collect()
    })
}

pub(super) fn towers(m: &mut Mesh) {
    let route = cable();
    for (i, seg) in route.iter().enumerate() {
        for side in [-1., 1.] {
            seg.lane(side).draw(m);
        }
        for top in [Some(seg.start), (i + 1 == route.len()).then_some(seg.end)]
            .into_iter()
            .flatten()
        {
            let post = i + usize::from(top == seg.end);
            let foot = top.with_y(crate::streif::lidar(top.x, top.z));
            if post == 0 || post == route.len() {
                let outward = seg.right.cross(Vec3::Y) * if post == 0 { 1. } else { -1. };
                crate::alpen::terminal(m, top, outward, 2.83, foot.y);
                continue;
            }
            m.beam(foot - Vec3::Y * 6., top - Vec3::Y * 0.35, 0.82, STEEL);
            m.block(foot - Vec3::Y * 2., vec3(1.86, 5.3, 1.86), 0x92999f);
            let back = seg.right.cross(Vec3::Y);
            m.prism(
                top - Vec3::Y * 0.51,
                seg.right * 5.36,
                Vec3::Y * 0.49,
                back * 0.79,
                rgb(INK),
            );
            for side in [-1., 1.] {
                let p = top + seg.right * (side * 2.83);
                let hub = p - seg.right * (side * 0.25);
                m.beam(top - Vec3::Y * 1.59, hub - Vec3::Y * 0.57, 0.22, STEEL);
                m.prism(
                    hub - Vec3::Y * 0.35,
                    seg.right * 0.22,
                    Vec3::Y * 0.34,
                    back * 2.85,
                    rgb(STEEL),
                );
                // Die Rollen folgen der Seilneigung beiderseits des Masts.
                for (field, end) in [(post.checked_sub(1), true), (Some(post), false)] {
                    let Some(span) = field.and_then(|j| route.get(j)) else {
                        continue;
                    };
                    for d in [0.34, 1.02] {
                        let u = d / span.len;
                        let q = span.lane(side).at(if end { 1. - u } else { u });
                        let axle = q - Vec3::Y * 0.22;
                        m.beam(axle - seg.right * (0.32 * side), axle, 0.24, INK);
                        m.beam(
                            axle + seg.right * 0.10,
                            axle - seg.right * 0.10,
                            0.36,
                            STEEL,
                        );
                        m.beam(
                            axle - seg.right * (0.25 * side),
                            hub - Vec3::Y * 0.42,
                            0.13,
                            STEEL,
                        );
                    }
                }
            }
        }
    }
}

pub(super) fn chair(m: &mut Mesh, at: Vec3, right: Vec3, passengers: bool) {
    let back = right.cross(Vec3::Y);
    let at = at - Vec3::Y * 3.32;
    let v = |x: f32, y: f32, z: f32| at + right * x + Vec3::Y * y + back * z;
    // Nach außen gekröpfter Tragarm fährt an der Rollenbatterie vorbei.
    let elbow = v(0.44, 3.18, 0.);
    m.beam(at + Vec3::Y * 3.32, elbow, 0.15, INK);
    m.beam(elbow, v(0.44, 2.66, 0.10), 0.135, STEEL);
    m.beam(v(0.44, 2.66, 0.10), v(0., 2.16, 0.25), 0.135, STEEL);
    for sign in [-1., 1.] {
        m.beam(v(0., 2.16, 0.25), v(sign * 1.86, 1.83, 0.25), 0.079, STEEL);
    }
    m.beam(v(-1.88, 2.16, 0.25), v(1.88, 2.16, 0.25), 0.10, STEEL);
    for side in [-1., 1.] {
        m.beam(
            v(side * 1.86, 2.16, 0.25),
            v(side * 1.86, 0., 0.26),
            0.089,
            INK,
        );
        m.beam(
            v(side * 1.86, 1.04, 0.22),
            v(side * 1.86, 0.54, -0.61),
            0.06,
            STEEL,
        );
    }
    let mut part = |p: Vec3, w, h, d, c| m.prism(p, right * w, Vec3::Y * h, back * d, rgb(c));
    part(v(0., 0.06, 0.), 3.75, 0.18, 0.81, INK);
    part(v(0., 0.47, 0.33), 3.7, 0.81, 0.16, RED);
    part(v(0., 0.87, 0.34), 3.71, 0.074, 0.19, WHITE);
    part(v(0., 0.54, -0.61), 3.75, 0.067, 0.067, STEEL);
    if passengers {
        for (i, c) in [0xf8a212, 0x066c8c, 0x9d1946, 0xf3671c, 0x2d619b, 0x34ada8]
            .into_iter()
            .enumerate()
        {
            let x = i as f32 * 0.6 - 1.5;
            part(v(x, 0.47, -0.04), 0.43, 0.66, 0.38, c);
            part(
                v(x, 0.925, -0.12),
                0.245,
                0.26,
                0.275,
                if i % 2 == 0 { WHITE } else { INK },
            );
            part(v(x, 0.93, -0.26), 0.23, 0.088, 0.045, 0x27618a);
            for side in [-1., 1.] {
                let a = x + 0.12 * side;
                part(v(a, 0.21, -0.29), 0.177, 0.18, 0.59, INK);
                part(v(a, -0.075, -0.51), 0.15, 0.52, 0.16, INK);
                part(v(a, -0.36, -0.6), 0.078, 0.044, 1.68, c);
            }
        }
    }
}

// Beide Seilstränge laufen gegenläufig mit derselben Geschwindigkeit.
pub fn express(m: &mut Mesh, s: f32, t: f32) {
    let eye = frame(s).p;
    for span in cable() {
        if span.start.distance(eye) > 360. + span.len {
            continue;
        }
        for side in [-1., 1.] {
            let mut along = (t * 5.2 * side - span.offset).rem_euclid(43.);
            let rope = span.lane(side);
            while along < span.len {
                let u = along / span.len;
                if rope.at(u).distance(eye) < 355. {
                    let pos = rope.grip(m, u);
                    chair(m, pos, side * span.right, side > 0.);
                }
                along += 43.;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::Track,
        sport::Sport,
        weather::{Setup, Weather},
    };
    #[test]
    fn nationale_profile() {
        Track::Nationale.during(|| {
            assert!(frame(0.).p.y.abs() < 0.1);
            assert!((frame(3600.).p.y + 954.).abs() < 0.1);
            let weather = Weather::Original;
            for sport in [Sport::Schi, Sport::Rodel] {
                sport.during(|| {
                    Setup {
                        weather,
                        tune: weather.recommended(Track::Nationale),
                    }
                    .during(|| {
                        let mut r = Rider::new(0.);
                        let mut takeoff = 0.;
                        let mut jumps = Vec::new();
                        let mut brake = 0.;
                        while !r.done() && r.time < 240. {
                            let old = r;
                            let input = autopilot(&r);
                            r.step(input);
                            if input.brake {
                                brake += STEP;
                            }
                            if old.air == 0. && r.air > 0. {
                                takeoff = r.s;
                            }
                            if old.air > 0. && r.air == 0. && r.s - takeoff > 9. {
                                jumps.push(takeoff);
                            }
                        }
                        assert!(r.finished() && !r.out() && r.missed == 0);
                        assert!((105.0..135.0).contains(&r.time) && brake > 0.3);
                        assert!((138.0..158.0).contains(&(r.top_speed * 3.6)));
                        for (s, _, _) in crate::course::info().ramps {
                            assert!(
                                jumps.iter().any(|a| (a - s).abs() < 8.),
                                "{sport:?}: {s} m, {jumps:?}"
                            );
                        }
                    })
                });
            }
        });
    }
    #[test]
    fn express_clears_the_slope() {
        for track in [Track::Nationale, Track::Kvitfjell] {
            track.during(|| {
                assert!(!cable().is_empty());
                for side in [-1., 1.] {
                    for pair in cable().windows(2) {
                        assert_eq!(pair[0].lane(side).b, pair[1].lane(side).a);
                    }
                    for span in cable() {
                        for i in 0..=50 {
                            let p = span.lane(side).at(i as f32 / 50.);
                            assert!(p.y - crate::streif::lidar(p.x, p.z) > 7., "{track:?} {p:?}");
                        }
                    }
                }
            });
        }
    }
}
