//! Auf den Abfahrten sammeln sich kleine Schollen am Außenrand ausgefahrener
//! Bögen. Nur ein kurzer Ausschnitt um den Fahrer hält bewegte Stücke vor.
use super::*;
use glam::Vec2;

const CHUNK: f32 = 55.;
const BAND: f32 = 2.;
const BEHIND: f32 = 18.;
const AHEAD: f32 = 40.;
const RIM: usize = 9;
const VERTICES: usize = 2 + RIM * 2;
const INDICES: usize = RIM * 12;

#[derive(Default)]
pub(super) struct Debris {
    pieces: Vec<Piece>,
    next: i32,
    last: Option<Pass>,
}

struct Piece {
    at: Vec2, // Querposition und Rennmeter am Fundort
    floor: Vec3,
    radius: f32,
    twist: f32,
    shape: f32,
    kick: Option<Kick>,
}

#[derive(Clone, Copy)]
struct Pass {
    track: crate::course::Track,
    time: f32,
    s: f32,
    right: Vec2,
    centers: [Vec2; 2],
    down: [bool; 2],
}

impl Pass {
    fn new(r: &Rider) -> Self {
        let (sin, cos) = r.racing_yaw().sin_cos();
        let right = vec2(cos, sin);
        let (spacing, down) = schi::tracks(r);
        let centers = [-1., 1.].map(|side| {
            vec2(r.x, r.s)
                + skitracks::binding_offset(
                    right,
                    side,
                    spacing,
                    r.lean,
                    r.ski_response(side).advance,
                )
        });
        Self {
            track: crate::course::active(),
            time: r.time,
            s: r.s,
            right,
            centers,
            down: if r.air > 0. || r.out() {
                [false; 2]
            } else {
                down
            },
        }
    }

    fn local(&self, ski: usize, p: Vec2) -> Vec2 {
        let d = p - self.centers[ski];
        vec2(self.right.dot(d), self.right.perp_dot(d))
    }
}

// Im Bezugssystem jedes Schis die komplette Bewegung von Schaufel bis
// Ende prüfen. Auch ein großer Bildabstand überspringt so keine Scholle.
fn crossing(a: Vec2, b: Vec2, radius: f32) -> Option<f32> {
    let half = vec2(0.055, 0.97) + radius;
    let a = a - vec2(0., 0.09);
    let b = b - vec2(0., 0.09);
    let mut enter = 0_f32;
    let mut leave = 1_f32;
    for i in 0..2 {
        let d = b[i] - a[i];
        if d.abs() < 1e-6 {
            if a[i].abs() > half[i] {
                return None;
            }
        } else {
            let from = (-half[i] - a[i]) / d;
            let to = (half[i] - a[i]) / d;
            enter = enter.max(from.min(to));
            leave = leave.min(from.max(to));
        }
    }
    (enter <= leave).then_some(enter)
}

struct Kick {
    time: f32,
    velocity: Vec2,
    lift: f32,
}

impl Kick {
    fn position(&self, now: f32) -> (Vec2, f32, f32) {
        // Ein kurzer zweiter Hüpfer. Die Reibung beim Aufsetzen bremst
        // das Rutschen bis zum Stillstand. Nur die Rennuhr bewegt Schnee.
        let age = (now - self.time).max(0.);
        let first = 2. * self.lift / GRAVITY;
        let slide = (age - first).clamp(0., 0.34);
        let flight = age.min(first);
        let travel = flight * (1. - 0.42 * flight) + 0.36 * slide * (1. - slide / 0.68);
        let height =
            0.5 * GRAVITY * (flight * (first - flight) + slide * (0.26 * first - slide).max(0.));
        (self.velocity * travel, height, travel)
    }
}

impl Piece {
    fn hit(&mut self, a: &Pass, b: &Pass, r: &Rider) {
        if self.kick.is_some() || self.at.y < a.s - 1.6 || self.at.y > b.s + 1.6 {
            return;
        }
        let mut contact = None;
        for ski in 0..2 {
            if !a.down[ski] || !b.down[ski] {
                continue;
            }
            let start = a.local(ski, self.at);
            let end = b.local(ski, self.at);
            if let Some(t) = crossing(start, end, self.radius) {
                if contact.is_none_or(|(prev, _)| t < prev) {
                    contact = Some((t, ski));
                }
            }
        }
        let Some((t, ski)) = contact else { return };
        let direction = (b.centers[ski] - a.centers[ski]).normalize_or_zero();
        let slip = direction.dot(a.right.lerp(b.right, t));
        let side = if slip.abs() > 0.055 {
            slip.signum()
        } else if r.lean.abs() > 0.16 {
            -r.lean.signum()
        } else if ski == 0 {
            -1.
        } else {
            1.
        };
        let skid = blend(0.04, 0.68, slip.abs());
        let force = blend(1., 26., r.speed)
            * (0.52 + 0.32 * r.lean.abs() + 0.69 * skid)
            * (1.13 - self.radius * 3.);
        let out = vec2(side, 0.) * (1.1 + 3.9 * self.shape);
        let carry = direction * (r.speed * (0.16 + 0.28 * skid) * (1.2 - 0.40 * self.shape));
        self.kick = Some(Kick {
            time: a.time + (b.time - a.time) * t,
            velocity: (out + carry) * force,
            lift: (0.59 + 1.06 * self.shape) * force,
        });
    }

    fn draw(&self, m: &mut Mesh, r: &Rider) {
        let distance = self.at.y - r.s;
        let radius =
            self.radius * (1. - blend(25., AHEAD, distance)) * blend(-BEHIND, -12., distance);
        if radius < 0.005 {
            return;
        }
        let (mut at, mut floor, mut height, mut spin) = (self.at, self.floor, 0., 0.);
        if let Some(k) = &self.kick {
            let (delta, h, travel) = k.position(r.time);
            at += delta;
            floor = skitracks::floor(at);
            height = h;
            spin = travel * (11. + 16. * self.shape) * k.velocity.x.signum();
        }
        let f = frame(at.y);
        let along = (f.forward() + Vec3::Y * f.grade).normalize();
        let up = (f.right() + Vec3::Y * f.bank).cross(along).normalize();
        let base = glam::Mat3::from_cols(along.cross(up), up, -along);
        let flight = blend(0., radius, height);
        let roll = spin.sin() * flight;
        let axes = base
            * glam::Mat3::from_rotation_y(self.twist + spin)
            * glam::Mat3::from_rotation_x(roll);
        // Die flachen, ausgefransten Ränder laufen im Boden aus. Erst im
        // Flug ist die Unterseite sichtbar. Nach dem Aufprall zerfällt der
        // weiche Teil, der kompakte Rest bleibt liegen.
        let settled = self.kick.as_ref().map_or(0., |k| {
            let touchdown = k.time + 2. * k.lift / GRAVITY;
            blend(touchdown, touchdown + 0.13, r.time)
        });
        let radius = radius * (1. - 0.46 * settled);
        let center = floor + up * (height + radius * (0.075 + 0.52 * roll.abs()));
        let start = m.v.len() as u32;
        // Materialkoordinaten folgen dem Bruchstück auch beim Taumeln.
        let mut vertex = |p: Vec3, n: Vec3| {
            let local = p * radius;
            m.v.push(Vertex {
                p: center + axes * local,
                n: axes * n.normalize(),
                col: [local.x + self.twist, local.z + self.shape, local.y, flight],
                uv: at,
                kind: CHUNK,
            });
        };
        let crown = 0.32 + self.shape * 0.52;
        vertex(vec3(0.23, crown, -0.21), Vec3::Y);
        vertex(vec3(-0.15, -0.22, 0.11), Vec3::NEG_Y);
        // Unregelmäßige, überlappende Plättchen. Die flache Seite ist
        // ausgebrochen, am gegenüberliegenden Rand sitzt der Grat.
        let mut rand = crate::geometry::Rand(self.twist.to_bits() ^ self.shape.to_bits());
        for i in 0..RIM {
            let angle = (i as f32 + 0.36 * rand.next()) * std::f32::consts::TAU / RIM as f32;
            let (z, x) = angle.sin_cos();
            let rim =
                vec3(x * (0.61 + 0.27 * self.shape), 0., z * 1.32) * (0.62 + 0.65 * rand.next());
            let h = crown * (0.17 + 0.61 * rand.next() + 0.27 * x);
            let slope = 0.35 + 0.59 * rand.next();
            vertex(
                rim * (0.49 + 0.46 * rand.next()) + Vec3::Y * h,
                rim * slope + Vec3::Y,
            );
            vertex(rim - Vec3::Y * 0.18, rim * 0.86 + Vec3::Y * (0.59 - flight));
            let a = start + 2 + i as u32 * 2;
            let b = start + 2 + ((i + 1) % RIM) as u32 * 2;
            m.i.extend([
                start,
                b,
                a,
                a,
                b,
                b + 1,
                a,
                b + 1,
                a + 1,
                start + 1,
                a + 1,
                b + 1,
            ]);
        }
    }
}

impl Debris {
    fn seed_band(&mut self, band: i32) {
        let s = (band as f32 + 0.5) * BAND;
        let deposit = downhill_deposit(s);
        let mut rand = crate::geometry::Rand((band as u32).wrapping_mul(2654435761));
        if deposit.abs() < 0.09 || rand.next() > 0.72 * deposit.abs().sqrt() {
            return;
        }
        let side = deposit.signum();
        // Lücken zwischen Nestern. Jeder Haufen besteht aus mehreren
        // einzeln lösbaren Schollen und feinem, dicht anliegendem Bruch.
        let peak = s + (rand.next() - 0.5) * 1.12;
        let drift = (rand.next() - 0.5) * 0.45;
        let count = 2 + (3. * rand.next() * deposit.abs()) as usize;
        for _ in 0..count {
            let along = peak + (rand.next() - 0.5) * 0.97;
            let across = drift + (rand.next() - 0.5) * 0.36;
            let size = 0.041 + 0.035 * rand.next();
            let grains = 7 + (7. * rand.next()) as usize;
            for j in 0..grains {
                let v = rand.next() - rand.next();
                let u = rand.next() - rand.next();
                let at = along + v * 0.28;
                let offset = deposit_offset(at, side) + side * (across + u * 0.17 + 0.09 * v);
                let x = racing_line(at) + offset;
                let radius = size
                    * if j == 0 {
                        1.
                    } else {
                        0.24 + 0.67 * rand.next().powi(2)
                    };
                let twist = (rand.next() - 0.5) * 2.1;
                let shape = rand.next();
                // Nach dem Streuen erneut prüfen. Kein Stück vor dem
                // Scheitel, in der freien Spur oder jenseits der blauen Linie.
                if downhill_deposit(at) * side < 0.055
                    || offset * side < 1.04 + 1.7 * radius
                    || offset.abs() > crate::geometry::gate_half(at) - 0.48
                    || x.abs() >= half_width(at) - 0.5
                {
                    continue;
                }
                let pos = vec2(x, at);
                self.pieces.push(Piece {
                    at: pos,
                    floor: skitracks::floor(pos),
                    radius,
                    twist,
                    shape,
                    kick: None,
                });
            }
        }
    }

    pub(super) fn draw(&mut self, m: &mut Mesh, r: &Rider) {
        let now = Pass::new(r);
        if self.last.is_none_or(|last| {
            now.track != last.track
                || now.time < last.time
                || now.s < last.s - 0.35
                || now.s - last.s > 10.
        }) {
            self.pieces.clear();
            self.next = ((r.s - BEHIND) / BAND).floor() as i32;
            self.last = None;
        }
        let stop = ((r.s + AHEAD) / BAND).ceil() as i32;
        if self.next < stop {
            self.pieces.retain(|p| p.at.y > r.s - BEHIND);
            for band in self.next..stop {
                self.seed_band(band);
            }
            self.next = stop;
        }
        if let Some(last) = &self.last {
            if now.time > last.time && r.speed > 1. && now.down != [false; 2] {
                for piece in &mut self.pieces {
                    piece.hit(last, &now, r);
                }
            }
        }
        self.last = Some(now);
        for piece in &self.pieces {
            if m.v.len() + VERTICES > MAX_DYNAMIC_VERTICES
                || m.i.len() + m.translucent.len() + INDICES > MAX_DYNAMIC_INDICES
            {
                break;
            }
            piece.draw(m, r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::{Track, ALL, SLALOMS},
        sport::Sport,
    };

    fn sample() -> Piece {
        Piece {
            at: vec2(-0.2, 620.),
            floor: Vec3::ZERO,
            radius: 0.045,
            twist: 1.2,
            shape: 0.58,
            kick: None,
        }
    }

    #[test]
    fn only_a_grounded_edge_sweeps_a_piece_even_between_frames() {
        let r = Rider {
            speed: 32.,
            lean: 0.84,
            ..Rider::new(0.)
        };
        let pass = |y, t, angle: f32, down| Pass {
            track: Track::Streif,
            s: y,
            time: t,
            right: Vec2::from_angle(angle),
            centers: [vec2(-0.2, y), vec2(0.2, y)],
            down,
        };
        let shot = |angle, down| {
            let mut p = sample();
            p.hit(
                &pass(618., 0., angle, down),
                &pass(622., 0.125, angle, down),
                &r,
            );
            p.kick
        };
        assert!(shot(0., [false, true]).is_none());
        assert!(shot(-0.63, [false, false]).is_none());
        let carve = shot(-0.08, [true; 2]).unwrap();
        let skid = shot(-0.63, [true; 2]).unwrap();
        assert!(skid.velocity.x < carve.velocity.x && carve.velocity.x < 0.);
        assert!(skid.lift > carve.lift);
        assert!(skid.time > 0. && skid.time < 0.125);
        assert!(skid.position(0.14).1 > 0.);
        assert_eq!(skid.position(2.), skid.position(3.));
        assert_eq!(skid.position(2.).1, 0.);
        // Die Schaufel trifft bei 30 und bei 120 Hz denselben Punkt.
        let mut fine = sample();
        for i in 0..15 {
            let at = |i| {
                pass(
                    618. + 32. * STEP * i as f32,
                    STEP * i as f32,
                    -0.63,
                    [true; 2],
                )
            };
            fine.hit(&at(i), &at(i + 1), &r);
        }
        let hit = fine.kick.unwrap();
        assert!((hit.time - skid.time).abs() < 0.00001);
        assert!(hit.position(0.14).0.distance(skid.position(0.14).0) < 0.001);
    }

    #[test]
    fn deposits_only_beyond_the_clear_lane_on_every_downhill() {
        Sport::Schi.during(|| {
            for track in ALL {
                track.during(|| {
                    let mut field = Debris::default();
                    let mut sides = [0; 2];
                    let mut occupied = 0;
                    for band in 0..(length() / BAND) as i32 {
                        field.pieces.clear();
                        field.seed_band(band);
                        if field.pieces.is_empty() {
                            continue;
                        }
                        occupied += 1;
                        assert!(field.pieces.len() <= 4 * 13);
                        for p in &field.pieces {
                            let s = p.at.y;
                            let offset = p.at.x - racing_line(s);
                            let turn = frame(s).curvature;
                            sides[(turn > 0.) as usize] += 1;
                            assert!(turn.abs() > 0.0075 && turn * offset < 0., "{track:?} {s}");
                            assert!(
                                (frame(s - 9.).curvature - frame(s + 9.).curvature) * turn.signum()
                                    > -0.001
                            );
                            assert!(offset.abs() - 1.7 * p.radius >= 1.04);
                            assert!(offset.abs() < crate::geometry::gate_half(s) - 0.47);
                            assert!(p.at.x.abs() < half_width(s));
                            assert!(p.floor.is_finite());
                            for (lip, mark) in lips().into_iter().zip(crate::course::jump_marks()) {
                                assert!(s < lip - 6. || s > mark + 58., "{track:?} {s}");
                            }
                        }
                    }
                    assert!(sides.iter().all(|&count| count > 0), "{track:?}");
                    assert!(
                        occupied > 10 && occupied < (length() / BAND * 0.1) as usize,
                        "{track:?}"
                    );
                });
            }
            // Versetzte Tore auf dem Brückenschuss reichen nicht aus.
            Track::Streif.during(|| {
                for s in 735..960 {
                    assert_eq!(downhill_deposit(s as f32), 0.);
                }
            });
        });
    }

    #[test]
    fn only_downhill_has_chunks_and_camera_switch_keeps_them() {
        let points = |v: &View| {
            v.mesh
                .v
                .iter()
                .filter(|v| v.kind == CHUNK)
                .map(|p| p.p)
                .collect::<Vec<_>>()
        };
        Sport::Schi.during(|| {
            for track in ALL.into_iter().chain(SLALOMS) {
                track.during(|| {
                    let mut view = View::new();
                    let mut field = Debris::default();
                    let mut r = Rider {
                        s: 60.,
                        time: 23.,
                        speed: 28.,
                        ..Rider::new(0.)
                    };
                    // Echte Stelle jeder Abfahrt statt fester Meterzahl der Streif.
                    if !track.is_slalom() {
                        for i in 0..(length() / BAND) as i32 {
                            field.seed_band(i);
                            if let Some(p) = field.pieces.first() {
                                r.s = p.at.y - 5.;
                                break;
                            }
                        }
                    }
                    view.camera(&r, r.time, 16. / 9., Camera::Helmet(0));
                    let initial = points(&view);
                    assert_eq!(initial.is_empty(), track.is_slalom(), "{track:?}");
                    assert!(initial.len() <= VERTICES * 30 * 4 * 13);
                    view.camera(&r, r.time + 1., 16. / 9., Camera::Race { near: true });
                    assert_eq!(initial, points(&view));
                    if !track.is_slalom() {
                        Sport::Rodel.during(|| {
                            view.camera(&r, r.time, 16. / 9., Camera::Race { near: true });
                            assert!(points(&view).is_empty());
                        });
                    }
                });
            }
        });
    }

    #[test]
    fn switching_courses_at_the_same_distance_replaces_the_snow() {
        Sport::Schi.during(|| {
            let r = Rider {
                s: 616.,
                time: 23.,
                speed: 28.,
                ..Rider::new(0.)
            };
            let mut field = Debris::default();
            let draw = |field: &mut Debris| {
                field.draw(&mut Mesh::default(), &r);
                field.pieces.iter().map(|p| p.floor).collect::<Vec<_>>()
            };
            let first = Track::Streif.during(|| draw(&mut field));
            assert!(!first.is_empty());
            Track::Beaver.during(|| {
                let fresh = draw(&mut Debris::default());
                assert_ne!(first, fresh);
                assert_eq!(fresh, draw(&mut field));
            });
        });
    }

    #[test]
    fn a_jump_cannot_clear_the_bank_and_a_new_run_restores_it() {
        Sport::Schi.during(|| {
            Track::Streif.during(|| {
                let mut field = Debris::default();
                let mut m = Mesh::default();
                let mut r = Rider {
                    s: 616.,
                    time: 24.,
                    speed: 30.,
                    ..Rider::new(0.)
                };
                field.draw(&mut m, &r);
                let at = field
                    .pieces
                    .iter()
                    .find(|p| (619. ..624.).contains(&p.at.y))
                    .unwrap()
                    .at;
                for air in [1., 0.] {
                    r.air = air;
                    r.s = at.y - 1.6;
                    r.x = at.x + schi::tracks(&r).0;
                    r.time = 24.;
                    field.draw(&mut m, &r);
                    assert!(field.pieces.iter().all(|p| p.kick.is_none()));
                    r.s += 3.2;
                    r.time += 3.2 / r.speed;
                    field.draw(&mut m, &r);
                    let piece = field.pieces.iter().find(|p| p.at == at).unwrap();
                    assert_eq!(piece.kick.is_some(), air == 0.);
                    let mut first = Mesh::default();
                    field.draw(&mut first, &r);
                    let mut pause = Mesh::default();
                    field.draw(&mut pause, &r);
                    assert!(first.v.iter().map(|p| p.p).eq(pause.v.iter().map(|p| p.p)));
                }
                field.draw(&mut m, &Rider::new(0.));
                assert!(field.pieces.iter().all(|p| p.kick.is_none()));
            })
        });
    }
}
