//! Die Blickrichtung folgt der Bewegung des Fahrers, auch wenn der Hang
//! unter den Schiern wegbricht. Die Filter laufen mit der Rennzeit.
use crate::race::{blend, frame, Rider, STEP};
use crate::sport::ski;
use glam::{vec3, Quat, Vec3};

// Beim ersten Doppelstockschub ist der Kopf zeitweise mehr als einen
// Meter vor den Bindungen. Nur den Vorlauf übernehmen. Weder der Blick
// noch die Kamerahöhe sollen beim Abfedern den Schultern nachspringen.
pub(super) fn start_eye(eye: Vec3, eyes: Vec3, r: &Rider, t: f32) -> Vec3 {
    let forward = frame(r.s).forward();
    let lead = (eyes - eye).dot(forward);
    // Beim Aufrichten laufen die Schi unter den Kopf. Den Vorlauf über
    // das Aufsetzen hinweg abbauen, damit die Kamera nicht zurückschnellt.
    let peak = 0.5 * crate::race::SKI_TOUCHDOWN;
    let carry = 1.16
        * blend(0., peak, t)
        * (1. - blend(peak, crate::race::SKI_TOUCHDOWN + 0.28, t))
        * (1. - r.brake)
        * (1. - 0.64 * r.lean.abs());
    let weight = 1. - blend(1.82, crate::slalom::LAUNCH_END, t);
    eye + forward * lead.max(carry) * weight
}

#[derive(Default)]
pub(super) struct Motion {
    course: Option<(crate::course::Track, crate::sport::Sport)>,
    last: Option<(f32, f32, f32, bool)>,
    pub pitch: f32,
    yaw: f32,
    pub roll: f32,
    pub compression: f32,
    spring_speed: f32,
    travel: f32,
}

impl Motion {
    pub fn update(&mut self, r: &Rider) {
        // Beim Streckenwechsel kann die Rennuhr auf beiden Hängen bei null
        // stehen. In diesem Fall darf die Kamera die alte Blickachse nicht übernehmen.
        let course = (crate::course::active(), crate::sport::active());
        if self.course.replace(course) != Some(course) {
            self.last = None;
        }
        let f = frame(r.s);
        let speed = r.speed.max(5.);
        // vy ist relativ zum Boden. Im Flug zählt die tatsächliche Flugbahn.
        self.travel = if r.air > 0. {
            (f.drop + r.vy / speed).clamp(-0.94, 0.94).asin()
        } else {
            f.grade.atan()
        };
        let next = frame(r.s + 8.);
        let average = ((next.p.y - frame(r.s - 4.).p.y) / 12.)
            .clamp(-0.94, 0.94)
            .asin();
        let pitch = self.travel * 0.77 + average * 0.23;
        let bend = (next.angle - f.angle).sin();
        // In kurzen Torfolgen bleibt der Blick talwärts, während die
        // Ski unter dem Kopf die Seite wechseln. Kein Schwenk zum nächsten Tor.
        let slalom = course.0.is_slalom() && ski();
        let drift = r.vx.atan2(speed * self.travel.cos());
        let yaw = if slalom {
            f.angle + drift * 0.40 + bend * 0.7 + 0.02 * r.lean
        } else {
            f.angle + drift * 0.87 + bend * 0.7 + 0.055 * r.lean
        };
        let roll = (r.lean * if ski() { 0.30 } else { 0.21 } + (r.vx / speed) * 0.20
            - f.bank * 0.32)
            .clamp(-0.43, 0.43)
            * (1. - 0.68 * blend(0., 0.52, r.air));
        // Beim Schifahren gleichen die Beine Druck und Stöße aus. Die
        // Blickachse folgt nur der Fahrtrichtung und dem Hangverlauf.
        let sink = if ski() {
            self.compression = 0.;
            self.spring_speed = 0.;
            0.
        } else {
            ((r.streif_load() - 1.) * 0.053).clamp(-0.026, 0.135)
        };
        let old = self.last.replace((r.time, r.s, r.vy, r.air > 0.));
        if let Some((time, s, vy, air)) = old {
            let dt = r.time - time;
            if (0. ..=0.25).contains(&dt) && (r.s - s).abs() <= 0.6 + dt * 56. {
                if dt == 0. {
                    return;
                }
                self.pitch += (pitch - self.pitch) * (1. - (-6.0 * dt).exp());
                let delta = yaw - self.yaw;
                self.yaw += delta.sin().atan2(delta.cos()) * (1. - (-12. * dt).exp());
                self.roll += (roll - self.roll) * (1. - (-7. * dt).exp());
                if ski() {
                    return;
                }
                // Rodel: kurzer Impuls beim ersten Bodenkontakt, danach der anhaltende
                // Druck in der Mulde. Kleine Teilschritte auch bei niedrigen FPS.
                if air && r.air == 0. {
                    self.spring_speed += (-vy * 0.24).clamp(0., 2.55);
                }
                let steps = (dt / STEP).ceil() as usize;
                let step = dt / steps as f32;
                for _ in 0..steps {
                    self.spring_speed +=
                        step * (330. * (sink - self.compression) - 25. * self.spring_speed);
                    self.compression += self.spring_speed * step;
                }
                return;
            }
        }
        // Neustart, Streckenwechsel oder Zeitsprung in einer Vorschau.
        self.pitch = pitch;
        self.yaw = yaw;
        self.roll = roll;
        self.compression = sink;
        self.spring_speed = 0.;
    }

    pub fn helmet(&self, r: &Rider, base: Vec3) -> (Vec3, Vec3, Vec3, f32) {
        let moving = blend(0., 8., r.s);
        let jump = blend(0., 0.62, r.air);
        let slalom = ski() && crate::course::slalom();
        let (height, forward, sideways, tilt, fov) = if slalom {
            // Über die Hände hinwegsehen, auch beim Wegdrücken der Stange.
            (1.43 - 0.28 * r.tuck, 0.21 + 0.06 * r.tuck, 0.82, 0.20, 76.)
        } else if ski() {
            // In Schräglage blickt der Fahrer über den vorgestreckten Außenarm.
            let turn = r.lean.abs() * (1. - 0.65 * jump);
            (
                1.34 - 0.33 * r.tuck - 0.045 * turn + 0.024 * jump,
                0.145 + 0.057 * r.tuck + 0.154 * turn,
                1.44,
                0.218,
                79.,
            )
        } else {
            (
                1.09 - 0.12 * r.tuck - 0.055 * r.lean.abs(),
                0.11 + 0.15 * r.tuck,
                1.17,
                0.196,
                76.,
            )
        };
        let yaw = Quat::from_rotation_y(frame(r.s).angle - self.yaw);
        let body = yaw * Quat::from_rotation_x(if ski() { self.pitch } else { self.travel });
        let head = vec3(self.roll * sideways, height - self.compression, -forward);
        let eye = base + Vec3::Y * r.air + body * head;
        // Den Blick aus dem Haus bereits zur Startrampe senken.
        let aim = (self.pitch - tilt + self.compression * 0.09) * moving
            + (self.pitch * 0.76 - 0.255) * (1. - moving);
        let roll = if slalom { self.roll * 0.32 } else { self.roll };
        let look = yaw * Quat::from_rotation_x(aim) * Quat::from_rotation_z(-roll);
        (eye, eye + look * Vec3::NEG_Z, look * Vec3::Y, fov)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::Track,
        sport::Sport,
        view::{Camera, View},
    };

    #[test]
    fn helmet_follows_the_local_skiers_launch_without_a_head_dip() {
        Sport::Schi.during(|| {
            for course in crate::course::ALL.into_iter().chain(crate::course::SLALOMS) {
                course.during(|| {
                    let mut view = View::new();
                    let mut rider = Rider::new(0.);
                    let mut travel = 0_f32;
                    for tick in 0..=72 {
                        if tick % 6 == 0 {
                            view.camera(&rider, rider.time, 16. / 9., Camera::Helmet(0));
                            let fixed = view.scene.eye;
                            let axes = view.scene.vp;
                            view.model(&rider, 0, rider.time, false, true, false);
                            let (pos, rot) = rider.model_transform(rider.racing_yaw());
                            let eyes = pos + rot * Vec3::from_array(view.scratch.eyes);
                            let eye = view.scene.eye;
                            let ahead = (eyes - eye.truncate()).dot(frame(rider.s).forward());
                            assert!(ahead < 0.002, "{course:?} tick {tick}: {ahead}");
                            assert_eq!(eye.y, fixed.y);
                            assert_eq!(view.scene.vp, axes);
                            travel = travel.max((eye - fixed).length());
                            view.model(&rider, 1, rider.time, false, true, false);
                            assert_eq!(view.scene.eye, eye);
                        }
                        rider.step(Default::default());
                    }
                    assert!(travel > 0.6, "{course:?}: {travel}");
                });
            }
        });
    }

    #[test]
    fn switching_to_helmet_keeps_the_riders_entire_pose() {
        Sport::Schi.during(|| {
            for course in crate::course::ALL.into_iter().chain(crate::course::SLALOMS) {
                course.during(|| {
                    for lean in [-0.95, 0., 0.95] {
                        let r = Rider {
                            time: 19.,
                            speed: 30.,
                            s: 477_f32.min(crate::course::length() * 0.72),
                            lean,
                            tuck: if lean == 0. { 1. } else { 0. },
                            ..Rider::default()
                        };
                        let draw = |camera| {
                            let mut view = View::new();
                            view.camera(&r, r.time, 16. / 9., camera);
                            // camera() zeichnet auch die Umgebung, z.B. die
                            // blickabhängigen Lichtkegel in Bormio. Hier
                            // ausschließlich das nachfolgende Fahrermodell prüfen.
                            view.mesh.v.clear();
                            view.mesh.i.clear();
                            view.model(&r, 0, r.time, true, true, false);
                            view
                        };
                        let helmet = draw(Camera::Helmet(0));
                        let chase = draw(Camera::Race { near: true });
                        assert!(helmet.mesh.v.iter().any(|v| v.kind == 31.));
                        assert_eq!(helmet.mesh.v.len(), chase.mesh.v.len());
                        for (v, w) in helmet.mesh.v.iter().zip(&chase.mesh.v) {
                            let clip =
                                helmet.scene.vp * (v.p - helmet.scene.eye.truncate()).extend(1.);
                            assert!(clip.is_finite());
                            assert_eq!(v.p, w.p, "{course:?} {lean}");
                            assert_eq!(v.n, w.n, "{course:?} {lean}");
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn ski_cameras_follow_the_same_line_despite_impacts_and_edge_changes() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                for camera in [
                    Camera::Race { near: false },
                    Camera::Race { near: true },
                    Camera::Helmet(0),
                ] {
                    let mut smooth = View::new();
                    let mut rough = View::new();
                    for i in 0..96 {
                        let dt = i as f32 / 60.;
                        let rider = Rider {
                            s: 2556. + 30. * dt,
                            speed: 30.,
                            lean: -0.75,
                            time: 90. + dt,
                            ..Default::default()
                        };
                        let hit = Rider {
                            impact: if i % 7 == 0 { 1. } else { 0. },
                            brake: if i % 40 < 18 { 0.95 } else { 0. },
                            ..rider
                        };
                        smooth.camera(&rider, dt, 16. / 9., camera);
                        rough.camera(&hit, dt, 16. / 9., camera);
                        assert_eq!(rough.scene.eye, smooth.scene.eye);
                        assert_eq!(rough.scene.vp, smooth.scene.vp);
                        assert_eq!(rough.motion.compression, 0.);
                    }
                }
            })
        });
    }

    #[test]
    fn ski_helmet_uses_the_local_slope_on_every_ski_course() {
        Sport::Schi.during(|| {
            let mut view = View::new();
            for track in crate::course::ALL.into_iter().chain(crate::course::SLALOMS) {
                track.during(|| {
                    // Simuliere aufeinanderfolgende Wechsel bei gleicher Rennuhr.
                    let mut r = Rider {
                        time: 4.,
                        speed: 24.,
                        s: 90.,
                        ..Rider::default()
                    };
                    view.camera(&r, 4., 16. / 9., Camera::Helmet(5));
                    let mut fresh = Motion::default();
                    fresh.update(&r);
                    assert_eq!(view.motion.pitch, fresh.pitch);
                    assert_eq!(view.motion.yaw, fresh.yaw);
                    for s in track
                        .info()
                        .lips
                        .into_iter()
                        .filter(|s| *s > 0.)
                        .chain([track.info().length - 1.])
                    {
                        r.s = s;
                        r.time = s / 35.;
                        r.speed = 35.;
                        r.lean = 0.75;
                        view.camera(&r, r.time, 16. / 9., Camera::Helmet(5));
                        assert_eq!(view.helmet_id, Some(5));
                        assert!(view.scene.vp.is_finite());
                        let camera = view.scene.eye;
                        let distance = camera.truncate().distance(frame(s).p);
                        assert!((0.9..1.7).contains(&distance), "{track:?} {s} {distance}");
                        let impact = Rider {
                            impact: 1.,
                            brake: 1.,
                            ..r
                        };
                        view.camera(&impact, r.time, 16. / 9., Camera::Helmet(5));
                        assert_eq!(view.scene.eye, camera);
                        assert_eq!(view.motion.compression, 0.);
                    }
                });
            }
        });
    }

    #[test]
    fn slalom_helmet_keeps_turning_poles_in_view_on_both_runs() {
        use crate::course::{gates, set_second_run, SLALOMS};
        use crate::{geometry::track, race::autopilot};
        Sport::Schi.during(|| {
            for hill in SLALOMS {
                hill.during(|| {
                    for second in [false, true] {
                        set_second_run(second);
                        let mut view = View::new();
                        let mut r = Rider::new(0.);
                        let mut checked = 0;
                        for step in 0..18000 {
                            if r.done() {
                                break;
                            }
                            if step % 4 == 0 {
                                view.camera(&r, r.time, 16. / 9., Camera::Helmet(0));
                                assert_eq!(view.helmet_id, Some(0));
                                let Some(gate) = gates().get(checked) else {
                                    break;
                                };
                                // Vier Meter vor der Drehstange muss ihr Schaft sichtbar sein,
                                // auch bei der Einfahrt in eine Haarnadel.
                                if gate.s - r.s <= 4. {
                                    let pole = track(gate.s, gate.x - gate.x.signum() * gate.half)
                                        + Vec3::Y;
                                    let delta = pole - view.scene.eye.truncate();
                                    let clip = view.scene.vp * delta.extend(1.);
                                    assert!(
                                        clip.w > 0.
                                            && clip.x.abs() < clip.w
                                            && clip.y.abs() < clip.w,
                                        "{hill:?} run {} gate {} {clip:?}",
                                        second as u8 + 1,
                                        checked + 1
                                    );
                                    checked += 1;
                                }
                            }
                            r.step(autopilot(&r));
                        }
                        assert_eq!(checked, gates().len());
                    }
                    set_second_run(false);
                });
            }
        });
    }

    #[test]
    fn sled_landing_absorbs_impact_and_pause_freezes_motion() {
        Track::Streif.during(|| {
            Sport::Rodel.during(|| {
                let mut r = Rider {
                    time: 10.,
                    s: 207.,
                    speed: 34.,
                    air: 0.1,
                    vy: -7.,
                    ..Rider::default()
                };
                let mut m = Motion::default();
                m.update(&r);
                let flight = m.compression;
                r.time += 1. / 30.;
                r.s += 1.1;
                r.air = 0.;
                r.vy = 0.;
                r.impact = 0.8;
                m.update(&r);
                assert!(m.compression > flight);
                let landed = m.helmet(&r, frame(r.s).p);
                for _ in 0..10 {
                    m.update(&r);
                }
                assert_eq!(landed, m.helmet(&r, frame(r.s).p));
                let start = Rider::new(0.);
                m.update(&start);
                let mut fresh = Motion::default();
                fresh.update(&start);
                assert_eq!(
                    m.helmet(&start, Vec3::ZERO),
                    fresh.helmet(&start, Vec3::ZERO)
                );
            })
        });
    }
}
