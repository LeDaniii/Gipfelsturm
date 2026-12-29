//! Flache Spurrillen auf allen Schistrecken. Zwei zusammenhängende Bänder im
//! transparenten Schneepass lassen die präparierte Piste durchscheinen.
use super::*;
use glam::Vec2;

const SKI_TRACK: f32 = 51.;

// Gleiche Teilung und Diagonale wie in geometry::terrain.
// Die Abfahrten besitzen zusätzlich kurze Rippen zwischen den Höhenlinien.
fn snow(p: Vec2) -> Vec3 {
    floor(p) + Vec3::Y * 0.009
}

pub(super) fn floor(p: Vec2) -> Vec3 {
    let s = (p.y * 2.).floor() * 0.5;
    let v = (p.y - s) * 2.;
    let widths = [half_width(s), half_width(s + 0.5)];
    let lanes = crate::geometry::snow_lanes() as f32;
    let lane = (lanes * p.x / (widths[0] + (widths[1] - widths[0]) * v)).clamp(-lanes, lanes);
    let k = lane.floor().min(lanes - 1.);
    let u = lane - k;
    let sample = |row: usize, lane: f32| {
        let s = s + row as f32 * 0.5;
        let x = widths[row] * lane / lanes;
        let relief = if !crate::course::slalom() {
            crate::race::streif::relief(s, x) * (1. - blend(-1.5, 0., x.abs() - widths[row]))
        } else {
            0.
        };
        track(s, x) + Vec3::Y * relief
    };
    let a = sample(0, k);
    let b = sample(1, k + 1.);
    let mid = if u > v {
        sample(0, k + 1.)
    } else {
        sample(1, k)
    };
    a + (b - a) * u.min(v) + (mid - a) * (u - v).abs()
}

#[derive(Clone, Copy)]
struct Section {
    center: Vec2,
    wing: Vec2,
    tint: Vec4,
}

// Derselbe Aufstandspunkt für die Spur und für lose Schollen.
pub(super) fn binding_offset(
    right: Vec2,
    side: f32,
    spacing: f32,
    lean: f32,
    advance: f32,
) -> Vec2 {
    let rake = if crate::course::slalom() {
        0.147
    } else {
        0.087
    };
    right * (side * spacing + 0.026 * lean) + right.perp() * (rake * side * lean + advance)
}

fn section(t: &Trace, dir: Vec2, side: f32, fade: f32) -> Section {
    let (sin, cos) = t.yaw.sin_cos();
    let right = vec2(cos, sin);
    let center = vec2(t.x, t.s)
        + binding_offset(
            right,
            side,
            t.spacing,
            t.lean,
            t.advance[(side > 0.) as usize],
        );
    // Beim Aufkanten trägt der Außenschi mehr Last, nach dem Aufsetzen kurzzeitig wieder beide.
    let weight = 1. - 0.64 * side * t.lean * (1. - t.landing);
    let pressure = ((0.53 + 0.42 * t.load) * weight).clamp(0., 1.);
    // Quer zur tatsächlichen Fahrspur: nur die seitlich rutschende
    // Lauffläche schabt breit, selbst in einem engen geschnittenen Bogen.
    let slip = dir.dot(right);
    let skid = blend(0.10, 0.84, slip.abs());
    let half = 0.059 - 0.019 * t.lean.abs() + 0.51 * skid * skid + 0.036 * t.landing;
    Section {
        center,
        wing: vec2(dir.y, -dir.x) * half,
        tint: Vec4::new(pressure, skid * slip.signum(), t.landing, fade),
    }
}

pub(super) fn draw(mesh: &mut Mesh, trail: &VecDeque<Trace>) {
    let Some(last) = trail.back() else { return };
    let mut previous: [Option<(Section, u32)>; 2] = [None; 2];
    let position = |t: &Trace| vec2(t.x, t.s);
    for (j, t) in trail.iter().enumerate() {
        let distance = last.s - t.s;
        if distance > 26. {
            continue;
        }
        let from = position(&trail[j.saturating_sub(1)]);
        let to = position(trail.get(j + 1).unwrap_or(t));
        let dir = (to - from).try_normalize().unwrap_or(Vec2::Y);
        let fade = 1. - blend(16., 25., distance);
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            if !t.down[i] {
                previous[i] = None;
                continue;
            }
            let end = section(t, dir, side, fade);
            let start = previous[i].map_or(end, |p| p.0);
            let steps = (start.center.distance(end.center) / 0.5)
                .ceil()
                .clamp(1., 9.) as usize;
            for step in 1..=steps {
                if mesh.v.len() + 2 > MAX_DYNAMIC_VERTICES
                    || mesh.i.len() + mesh.translucent.len() + 6 > MAX_DYNAMIC_INDICES
                {
                    return;
                }
                let f = step as f32 / steps as f32;
                let center = start.center.lerp(end.center, f);
                let wing = start.wing.lerp(end.wing, f);
                let col = start.tint.lerp(end.tint, f).to_array();
                let id = mesh.v.len() as u32;
                for u in [-1., 1.] {
                    mesh.v.push(Vertex {
                        p: snow(center + wing * u),
                        n: Vec3::Y,
                        col,
                        uv: vec2(u, center.y),
                        kind: SKI_TRACK,
                    });
                }
                if let Some((_, a)) = previous[i] {
                    mesh.translucent.extend([a, a + 1, id + 1, a, id + 1, id]);
                }
                previous[i] = Some((end, id));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sport::Sport;

    fn sample(j: usize) -> Trace {
        Trace {
            s: 2650. + 0.375 * j as f32,
            x: 0.,
            time: 0.01 * j as f32,
            lean: 0.,
            load: 0.4,
            brake: 0.,
            drift: 0.,
            landing: 0.,
            down: [true; 2],
            spacing: 0.18,
            advance: [0.; 2],
            spray: Default::default(),
            yaw: 0.,
        }
    }

    #[test]
    fn rebound_advances_the_two_contacts_independently_on_edge() {
        let t = Trace {
            yaw: -0.5,
            lean: 0.84,
            ..sample(0)
        };
        let travel = vec2(-t.yaw.sin(), t.yaw.cos());
        let next = Trace {
            advance: [0.04, 0.16],
            ..t
        };
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let from = section(&t, travel, side, 1.);
            let to = section(&next, travel, side, 1.);
            assert!((to.center - from.center - travel * next.advance[i]).length() < 0.0003);
        }
    }

    #[test]
    fn edges_follow_travel_and_widen_only_in_a_slide() {
        let t = Trace {
            yaw: -0.65,
            lean: 0.8,
            ..sample(0)
        };
        let travel = vec2(-t.yaw.sin(), t.yaw.cos());
        let outer = section(&t, travel, -1., 1.);
        let inner = section(&t, travel, 1., 1.);
        let slight = section(&t, vec2(0.35, 0.94).normalize(), -1., 1.);
        let slide = section(&t, Vec2::Y, -1., 1.);
        assert!(outer.wing.dot(travel).abs() < 1e-5);
        assert!(outer.wing.length() < 0.05 && outer.tint.x > inner.tint.x);
        assert!(slight.wing.length() < 0.07);
        assert!(slide.wing.length() > 0.25);
        assert!(slide.tint.y < 0.);
    }

    #[test]
    fn slalom_tracks_follow_the_four_lane_mesh_without_extra_relief() {
        for course in crate::course::SLALOMS {
            course.during(|| {
                // Stützpunkte beider Dreiecke am Zielhang und im Auslauf.
                for s in [81.5, 331., length() - 13.5, length() + 16.] {
                    let a = half_width(s) / 4.;
                    let b = half_width(s + 0.5) / 4.;
                    for (u, v) in [(0.75_f32, 0.25_f32), (0.25, 0.75)] {
                        let p = vec2(u * (a + v * (b - a)), s + 0.5 * v);
                        let corner = if u > v {
                            track(s, a)
                        } else {
                            track(s + 0.5, 0.)
                        };
                        let expected = 0.25 * (track(s, 0.) + track(s + 0.5, b))
                            + 0.5 * corner
                            + 0.009 * Vec3::Y;
                        assert!(snow(p).distance(expected) < 0.00015);
                    }
                }
            });
        }
    }

    #[test]
    fn each_ski_breaks_contact_independently_and_resumes_after_landing() {
        for track in crate::course::ALL {
            track.during(|| {
                Sport::Schi.during(|| {
                    let mut trail: VecDeque<_> = (0..8).map(sample).collect();
                    trail[2].down = [false, true];
                    trail[4].down = [false; 2];
                    trail[5].down = [false; 2];
                    trail[6].landing = 1.;
                    let mut mesh = Mesh::default();
                    draw(&mut mesh, &trail);
                    assert!(mesh.i.is_empty());
                    assert_eq!(mesh.translucent.len(), 6 * 6);
                    assert_eq!(mesh.v.len(), 11 * 2);
                    assert!(mesh
                        .v
                        .iter()
                        .all(|v| v.kind == SKI_TRACK && v.p.is_finite()));
                    for segment in mesh.translucent.chunks_exact(6) {
                        let start = mesh.v[segment[0] as usize].uv.y;
                        let end = mesh.v[segment[2] as usize].uv.y;
                        assert_eq!(end - start, 0.375);
                    }
                    assert!(mesh
                        .v
                        .iter()
                        .any(|v| v.uv.y == trail[6].s && v.col[2] == 1.));
                })
            });
        }
    }
}
