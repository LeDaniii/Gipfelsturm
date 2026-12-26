//! Eine Umlaufbahn vom Hang gegenüber bis zur Gegenstation. Das Seil liegt
//! auch außerhalb des sichtbaren Pistenabschnitts im selben Weltkoordinatensystem.
use super::{terminal, Alpen, Cable, Mesh};
use crate::geometry::{rgb, track};
use crate::streif::lidar;
use glam::{vec2, vec3, Quat, Vec3};

// Ein Feld pro Kabinenabstand. In alpine.wgsl läuft jede Kabine auf
// genau diesem 64-m-Feld mit 1,9 m Durchhang von Klemme zu Klemme.
const PITCH: f32 = 64.;
const SAG: f32 = 1.9;
const GAUGE: f32 = 2.56;
const OUTER: usize = 7;

struct Line {
    yaw: f32,
    stops: Vec<Vec3>,
    first: usize,
}

fn height(p: Vec3) -> f32 {
    lidar(p.x, p.z)
}

// Auf beiden Seiten getrennt ein geeignetes Stationsplateau suchen.
// Steile Felskanten und tiefe Geländeeinschnitte verteuern die Variante.
fn end_cost(p: Vec3, axis: Vec3, across: Vec3) -> f32 {
    let h = height(p);
    let mut spread: f32 = 0.;
    for dx in [-5., 5.] {
        for dz in [-5., 5.] {
            spread = spread.max((height(p + axis * dx + across * dz) - h).abs());
        }
    }
    spread
}

// Auf der Rückseite einer Kehre kann die Rennstrecke ein zweites Mal
// unter die Trasse laufen. Die Station muss schon vor dieser Stelle liegen.
fn free_length(piste: &[(Vec3, f32)], dir: Vec3) -> f32 {
    let mut limit = f32::INFINITY;
    for &(d, radius) in piste {
        let u = d.dot(dir);
        if u < PITCH {
            continue;
        }
        let lateral = d - dir * u;
        if lateral.length_squared() < radius * radius {
            limit = limit.min(u - radius);
        }
    }
    limit
}

fn route(s: f32, angle: f32, previous: &[Line]) -> Option<Line> {
    let pivot = track(s, 0.);
    let mut piste: Vec<_> = (-20..crate::course::length() as i32 + 100)
        .step_by(5)
        .filter_map(|m| {
            let d = (track(m as f32, 0.) - pivot).with_y(0.);
            let radius = crate::race::half_width(m as f32) + 14.;
            (d.length_squared() < 530. * 530.).then_some((d, radius))
        })
        .collect();
    // Auch benachbarte Umlaufbahnen (etwa am Saslong-Zielhang)
    // brauchen Platz für ihre Endstationen und freies Schwingen.
    for line in previous {
        for field in line.stops.windows(2) {
            for j in 0..=4 {
                let d = (field[0].lerp(field[1], j as f32 * 0.25) - pivot).with_y(0.);
                piste.push((d, 24.));
            }
        }
    }
    let mut best = None;
    let mut cost = f32::INFINITY;
    for i in -6_i32..=6 {
        let yaw = angle + i as f32 * 0.09;
        let rot = Quat::from_rotation_y(yaw);
        let axis = rot * Vec3::X;
        let across = rot * Vec3::Z;
        let point = |x: f32| pivot + axis * (x * PITCH);
        let mut price = i.abs() as f32 * 1.4;
        // Die beiden pistenahen Träger seitlich hinter dem Fangnetz halten.
        let skew = (yaw + crate::streif::frame(s).angle).abs();
        price += (skew - 0.6).max(0.) * 105.;
        let mut ends = [0; 2];
        for (end, sign) in ends.iter_mut().zip([-1., 1.]) {
            let clear = free_length(&piste, axis * sign);
            let mut last = pivot;
            let mut grade = 0.;
            let mut running = 0.;
            let mut cheapest = f32::INFINITY;
            for k in 0..=OUTER {
                let p = point((k as f32 + 0.5) * sign);
                let rise = height(p) - height(last);
                let steep = (rise.abs() - 0.46 * PITCH).max(0.);
                running += steep * 2. + (rise - grade).abs() * 0.09;
                grade = rise;
                last = p;
                if k >= 4 && (k as f32 + 0.5) * PITCH < clear {
                    let score =
                        running + end_cost(p, axis, across) * 2.5 + 1.8 * (OUTER - k) as f32;
                    if score < cheapest {
                        cheapest = score;
                        *end = k;
                    }
                }
            }
            price += cheapest;
        }
        if price >= cost {
            continue;
        }
        let [left, right] = ends;
        let mut stops: Vec<Vec3> = (0..=left + right + 1)
            .map(|j| {
                let p = point(j as f32 - left as f32 - 0.5);
                let stop = j == 0 || j == left + right + 1;
                let h = if stop { 9.25 } else { 14. };
                p.with_y(height(p) + h)
            })
            .collect();

        // Die Rennschneise liegt teils höher als das Sommergelände.
        // Der mittlere Bogen muss auch über dem modellierten Schnee frei bleiben.
        for p in &mut stops[left..=left + 1] {
            p.y = p.y.max(pivot.y + 13.);
        }
        for j in 0..stops.len() - 1 {
            let a = stops[j];
            let b = stops[j + 1];
            let mut raise = 0_f32;
            for k in 0..=32 {
                let t = k as f32 / 32.;
                let q = Cable { a, b, sag: SAG }.at(t);
                for side in [-GAUGE, GAUGE] {
                    raise = raise.max(height(q + across * side) + 9. - q.y);
                }
            }
            stops[j].y += raise;
            stops[j + 1].y += raise;
            price += raise;
        }
        // Sanfte Richtungswechsel an den Rollenbatterien. Nie wieder unter
        // die bereits gesicherte Durchfahrtshöhe absenken.
        for _ in 0..3 {
            for j in 1..stops.len() - 1 {
                let y = 0.5 * (stops[j - 1].y + stops[j + 1].y) - 4.;
                stops[j].y = stops[j].y.max(y);
            }
        }
        for j in [0, stops.len() - 1] {
            let neighbour = if j == 0 { 1 } else { j - 1 };
            price += (stops[j].y - height(stops[j]) - 12.).max(0.) * 4.;
            price += ((stops[j].y - stops[neighbour].y).abs() - PITCH * 0.40).max(0.) * 2.;
        }
        if price < cost {
            best = Some(Line {
                yaw,
                stops,
                first: left,
            });
            cost = price;
        }
    }
    best
}

impl Alpen {
    pub fn lifts(&self, m: &mut Mesh) -> Vec<(f32, std::ops::Range<u32>)> {
        let mut earlier = Vec::new();
        let mut ranges = Vec::new();
        for &(s, angle) in crate::course::info().lifts {
            if let Some(line) = route(s, angle - crate::streif::frame(s).angle, &earlier) {
                let start = m.i.len() as u32;
                self.draw_line(m, &line);
                ranges.push((s, start..m.i.len() as u32));
                earlier.push(line);
            }
        }
        ranges
    }

    fn draw_line(&self, m: &mut Mesh, line: &Line) {
        let Line {
            yaw,
            ref stops,
            first,
        } = *line;
        let rot = Quat::from_rotation_y(yaw);
        let axis = rot * Vec3::X;
        let across = rot * Vec3::Z;
        for (j, &top) in stops.iter().enumerate() {
            let ground = height(top);
            if j == 0 || j + 1 == stops.len() {
                terminal(m, top, if j == 0 { -axis } else { axis }, GAUGE, ground);
                continue;
            }
            let foot = top.with_y(ground);
            if j >= first - 1 && j <= first + 2 {
                let start = m.v.len();
                self.append(m, 4, top, Vec3::ONE, yaw, None);
                for v in &mut m.v[start..] {
                    if v.p.y < top.y - 25.9 {
                        v.p.y = v.p.y.min(ground - 5.);
                    }
                }
                m.block(top - Vec3::Y * 0.97, vec3(0.82, 0.47, 0.82), 0x47535d);
            } else {
                // In der Ferne nur Silhouette, Streben und Rollenbatterien.
                m.beam(foot - Vec3::Y * 6., top - Vec3::Y * 0.45, 0.86, 0x717b83);
                let hub = top - Vec3::Y * 0.55;
                m.beam(hub - across * 3.1, hub + across * 3.1, 0.65, 0x435262);
                for sign in [-1., 1.] {
                    let roller = top + across * (GAUGE * sign) - Vec3::Y * 0.28;
                    m.beam(roller - axis * 2.7, roller + axis * 2.7, 0.5, 0x263344);
                    m.beam(
                        top - Vec3::Y * 3.45,
                        roller - Vec3::Y * 0.36,
                        0.23,
                        0x5c6973,
                    );
                }
            }
            m.block(foot - Vec3::Y * 1.8, vec3(2.15, 5.1, 2.15), 0x909597);
        }
        for (j, span) in stops.windows(2).enumerate() {
            for side in [-1., 1.] {
                let lane = across * (side * GAUGE);
                let (a, b) = if side > 0. {
                    (span[0] + lane, span[1] + lane)
                } else {
                    (span[1] + lane, span[0] + lane)
                };
                Cable { a, b, sag: SAG }.draw(m);
                let travel = if side > 0. {
                    yaw
                } else {
                    yaw + std::f32::consts::PI
                };
                let movement = vec2(b.y - a.y, travel);
                if j.abs_diff(first) <= 1 {
                    self.append(m, 3, a, Vec3::ONE, yaw, Some(movement));
                } else {
                    let start = m.v.len();
                    for (dy, w, h, d, c, kind) in [
                        (-0.01, 0.72, 0.22, 0.21, 0x414951, 32.),
                        (-0.80, 0.17, 1.34, 0.19, 0x9aa9b5, 32.),
                        (-1.53, 2.37, 0.20, 1.97, 0xe6edf2, 34.),
                        (-1.69, 2.36, 0.16, 1.96, 0xc22916, 32.),
                        (-2.34, 2.31, 1.24, 1.92, 0x244963, 33.),
                        (-3.22, 2.35, 0.56, 1.96, 0xc22916, 32.),
                        (-3.55, 2.18, 0.21, 1.8, 0x202431, 32.),
                    ] {
                        let k = m.v.len();
                        m.prism(a + Vec3::Y * dy, axis * w, Vec3::Y * h, across * d, rgb(c));
                        for v in &mut m.v[k..] {
                            v.kind = kind;
                        }
                    }
                    for v in &mut m.v[start..] {
                        v.uv = movement;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course::ALL, streif::frame};

    #[test]
    fn continuous_circuits_reach_stations_outside_the_piste() {
        for course in ALL {
            course.during(|| {
                let mut earlier = Vec::new();
                for &(s, angle) in course.info().lifts {
                    let line = route(s, angle - frame(s).angle, &earlier)
                        .unwrap_or_else(|| panic!("{course:?} crossing {s} m"));
                    let rot = Quat::from_rotation_y(line.yaw);
                    let axis = rot * Vec3::X;
                    let across = rot * Vec3::Z;
                    let stops = &line.stops;
                    assert!(stops.len() >= 10);
                    for pair in stops.windows(2) {
                        let [a, b] = [pair[0], pair[1]];
                        assert!((b - a).with_y(0.).distance(axis * PITCH) < 0.001);
                        for sign in [-1., 1.] {
                            let lateral = across * (GAUGE * sign);
                            let rope = Cable {
                                a: a + lateral,
                                b: b + lateral,
                                sag: SAG,
                            };
                            for k in 0..=128 {
                                let t = k as f32 / 128.;
                                let p = rope.at(t);
                                assert!(p.y - height(p) > 7., "{course:?} crossing {s} m: {p:?}");
                                let cabin = rope.a
                                    + axis * (64. * t)
                                    + Vec3::Y * ((b.y - a.y) * t - 7.6 * t * (1. - t));
                                assert!(p.distance(cabin) < 0.001);
                            }
                        }
                    }
                    for &p in stops {
                        for i in (0..crate::course::length() as usize).step_by(4) {
                            let d = (p - frame(i as f32).p).with_y(0.).length();
                            assert!(
                                d > crate::race::half_width(i as f32) + 6.,
                                "{course:?} tower {s} near {i} m"
                            );
                        }
                    }
                    earlier.push(line);
                }
            });
        }
    }
}
