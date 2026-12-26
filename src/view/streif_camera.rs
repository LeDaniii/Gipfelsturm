//! Die Blickrichtung folgt der Bewegung des Fahrers, auch wenn der Hang
//! unter den Schiern wegbricht. Die Filter laufen mit der Rennzeit.
use crate::race::{blend, frame, Rider, STEP};
use crate::sport::ski;
use glam::{vec2, vec3, Quat, Vec2, Vec3};

// Übergang vom Doppelstockschub zur normalen Rennhaltung.
fn racing_weight(t: f32) -> f32 {
    blend(1.82, crate::slalom::LAUNCH_END, t)
}

// Beim ersten Doppelstockschub ist der Kopf zeitweise mehr als einen
// Meter vor den Bindungen. Nur den Vorlauf übernehmen. Weder der Blick
// noch die Kamerahöhe sollen beim Abfedern den Schultern nachspringen.
fn start_eye(eye: Vec3, eyes: Vec3, r: &Rider, t: f32) -> Vec3 {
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
    let weight = 1. - racing_weight(t);
    eye + forward * lead.max(carry) * weight
}

const NEAR: f32 = 8.;

// Nur der Blick wandert weiter talwärts. Die Kopfposition und die Außenkamera
// folgen weiterhin dem lokalen Hang. Keine Orientierung an Toren oder Ideallinie.
fn look_distance(speed: f32) -> f32 {
    (speed * 0.9).clamp(NEAR, 36.)
}

#[derive(Default)]
pub(super) struct Motion {
    course: Option<(crate::course::Track, crate::sport::Sport)>,
    last: Option<(f32, f32, f32, bool)>,
    pub pitch: f32,
    yaw: f32,
    gaze_offset: Vec2,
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
        let next = frame(r.s + NEAR);
        let back_y = frame(r.s - 4.).p.y;
        let slope = |y: f32, ahead: f32| ((y - back_y) / (ahead + 4.)).clamp(-0.94, 0.94).asin();
        let average = slope(next.p.y, NEAR);
        let ahead = look_distance(r.speed);
        let weight = racing_weight(r.time) * blend(0., 36., crate::course::length() - r.s);
        let gaze_offset = if ski() && ahead > NEAR && weight > 0. {
            let far = frame(r.s + ahead);
            // Die Verbindungsgerade über den ganzen Bogen glättet kurze
            // Richtungswechsel. In engen Kurven bleibt die Einfahrt im Bild.
            let bearing = |d: Vec3| d.x.atan2(-d.z);
            let bend = bearing(far.p - f.p) - bearing(next.p - f.p);
            let pan = (0.7 * bend.sin()).clamp(-0.18, 0.18);
            // Ein fester Meter Augenhöhe verhindert, dass die Beinarbeit
            // oder die Hocke den Blickwinkel beim Umkanten verändert.
            let lift = (1. / NEAR).atan() - (1. / ahead).atan();
            let rise = lift + 0.23 * (slope(far.p.y, ahead) - average);
            vec2(pan, rise) * weight
        } else {
            Vec2::ZERO
        };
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
                let pitch_mix = 1. - (-6.0 * dt).exp();
                let yaw_mix = 1. - (-12. * dt).exp();
                self.pitch += (pitch - self.pitch) * pitch_mix;
                let delta = yaw - self.yaw;
                self.yaw += delta.sin().atan2(delta.cos()) * yaw_mix;
                self.gaze_offset += (gaze_offset - self.gaze_offset) * vec2(yaw_mix, pitch_mix);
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
        self.gaze_offset = gaze_offset;
        self.roll = roll;
        self.compression = sink;
        self.spring_speed = 0.;
    }

    // Beim schnellen Umkanten bleibt der gefilterte Blick kurz auf der
    // alten Seite. Nur quer zur Blickrichtung mit dem Kopf mitgehen, bevor
    // die Kamera in den Ärmel gerät. Kleine Bewegungen der Pose auslassen.
    pub(super) fn rider_eye(&self, eye: Vec3, eyes: Vec3, r: &Rider, t: f32) -> Vec3 {
        let eye = if t < crate::slalom::LAUNCH_END {
            start_eye(eye, eyes, r, t)
        } else {
            eye
        };
        let (sin, cos) = (self.yaw + self.gaze_offset.x).sin_cos();
        let right = vec3(cos, 0., sin);
        let offset = (eyes - eye).dot(right);
        let mut shift = offset - offset.clamp(-0.04, 0.04);
        if crate::course::slalom() {
            // Zwischen engen Toren den kürzeren Weg des Blicks beibehalten.
            shift *= 0.25 * r.tuck;
        }
        let finish = crate::course::length();
        let weight = racing_weight(t) * (1. - blend(finish, finish + 6., r.s));
        eye + right * (shift * weight)
    }

    pub fn helmet(&self, r: &Rider, base: Vec3) -> (Vec3, Vec3, Vec3, f32) {
        let moving = blend(0., 8., r.s);
        let jump = blend(0., 0.62, r.air);
        let slalom = ski() && crate::course::slalom();
        // Nur der geglätteten Hocke folgen. Der animierte Augenpunkt
        // enthält auch Schläge und die Beinarbeit beim Landen. Beim
        // Doppelstockschub übernimmt start_eye noch die Vorlage.
        let fold = r.tuck * racing_weight(r.time);
        let (height, forward, sideways, tilt, fov) = if slalom {
            // Über die Hände hinwegsehen, auch beim Wegdrücken der Stange.
            (
                1.43 - (0.28 + 0.09 * fold) * r.tuck,
                0.21 + 0.06 * r.tuck + 0.13 * fold,
                0.82,
                0.20,
                76.,
            )
        } else if ski() {
            // In der Kurve steckt ein Teil der Vorlage bereits im Vorgriff
            // über den Außenarm. Abstand zu Handschuhen und Griffen lassen.
            let turn = r.lean.abs() * (1. - 0.65 * jump);
            (
                1.34 - (0.33 + 0.15 * fold) * r.tuck - 0.045 * turn + 0.024 * jump,
                0.145 + 0.057 * r.tuck + 0.154 * turn + (0.14 - 0.115 * turn) * fold,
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
        let look = yaw
            * Quat::from_rotation_y(-self.gaze_offset.x)
            * Quat::from_rotation_x(aim + self.gaze_offset.y)
            * Quat::from_rotation_z(-roll);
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
    fn camera_separates_distant_slopes_from_each_other_and_the_sky() {
        Sport::Schi.during(|| {
            for course in [Track::Lauberhorn, Track::Nationale, Track::Beaver] {
                course.during(|| {
                    let mut view = View::new();
                    for camera in [Camera::Helmet(0), Camera::Race { near: false }] {
                        view.camera(&Rider::new(0.), 0., 16. / 9., camera);
                        let scene = &view.scene;
                        let ray = (scene.inv * glam::vec4(0., 0., 0., 1.))
                            .truncate()
                            .normalize();
                        let depth = |d| scene.vp.project_point3(ray * d).z;
                        for d in [2_000., 8_000., 36_000.] {
                            // Ein Meter Abstand muss auch im entfernten Bergraster
                            // zwei verschiedene, vor dem Himmel liegende Tiefen liefern.
                            assert!(
                                depth(d) > depth(d + 1.) && depth(d + 1.) > 0.,
                                "{course:?} {d}"
                            );
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn only_the_helmet_gaze_reaches_farther_at_speed() {
        assert_eq!(look_distance(0.), 8.);
        assert!((look_distance(120. / 3.6) - 30.).abs() < 0.001);
        assert_eq!(look_distance(50.), 36.);
        Track::Streif.during(|| {
            let mut r = Rider {
                speed: 120. / 3.6,
                s: 365.,
                time: 12.,
                ..Rider::new(0.)
            };
            let mut motion = Motion::default();
            Sport::Schi.during(|| {
                motion.update(&r);
                let (eye, far, _, fov) = motion.helmet(&r, Vec3::ZERO);
                let shift = motion.gaze_offset;
                assert!(shift.x.abs() > 0.01 && shift.x.abs() <= 0.18);
                motion.gaze_offset = Vec2::ZERO;
                let (fixed, near, _, old_fov) = motion.helmet(&r, Vec3::ZERO);
                assert_eq!((eye, fov), (fixed, old_fov));
                assert!(far.distance(near) > 0.01);
                r.s = 0.;
                r.time = 0.;
                motion.update(&r);
                assert_eq!(motion.gaze_offset, Vec2::ZERO);
            });
            Sport::Rodel.during(|| {
                r.s = 365.;
                r.time = 12.;
                motion.update(&r);
                assert_eq!(motion.gaze_offset, Vec2::ZERO);
            });
        });
    }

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
                            if v.kind == 31. && clip.w > clip.x.abs().max(clip.y.abs()) {
                                assert!(
                                    (0. ..=clip.w).contains(&clip.z),
                                    "{course:?} {lean}: Handschuh angeschnitten"
                                );
                            }
                            assert_eq!(v.p, w.p, "{course:?} {lean}");
                            assert_eq!(v.n, w.n, "{course:?} {lean}");
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn fast_edge_changes_keep_sleeves_clear_of_the_helmet() {
        Sport::Schi.during(|| {
            for (course, start, interval, racer) in
                [(Track::Streif, 560., 22, 0), (Track::Levi, 180., 7, 2)]
            {
                course.during(|| {
                    let mut view = View::new();
                    view.looks[0].racer = racer;
                    let mut r = Rider::new(0.);
                    while r.s < start && !r.done() {
                        r.step(crate::race::autopilot(&r));
                    }
                    // Blickfilter durchlaufen lassen. Gerade während des
                    // Gegenlenkens dreht der Körper schneller als die Kamera.
                    for i in 0..66 {
                        let input = crate::race::Input {
                            steer: if i / interval % 2 == 1 { 1. } else { -1. },
                            tuck: true,
                            ..Default::default()
                        };
                        r.step(input);
                        r.step(input);
                        assert!(!r.out());
                        view.camera(&r, r.time, 16. / 9., Camera::Helmet(0));
                        let before = view.scene.eye;
                        let vp = view.scene.vp;
                        let first = view.mesh.v.len();
                        view.model(&r, 0, r.time, true, true, false);
                        let eye = view.scene.eye;
                        assert_eq!(eye.y, before.y);
                        assert_eq!(view.scene.vp, vp);
                        assert!((vp * (eye - before)).w.abs() < 0.001);
                        for v in &view.mesh.v[first..] {
                            if v.kind == 46. {
                                continue;
                            }
                            let clip = vp * (v.p - eye.truncate()).extend(1.);
                            if clip.w > clip.x.abs().max(clip.y.abs()) {
                                assert!(
                                    (0. ..=clip.w).contains(&clip.z),
                                    "{course:?} Bild {i}, Material {}, Tiefe {}",
                                    v.kind,
                                    clip.w
                                );
                            }
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn helmet_follows_the_tuck_down_and_forward_without_tipping() {
        Sport::Schi.during(|| {
            for course in crate::course::ALL.into_iter().chain(crate::course::SLALOMS) {
                course.during(|| {
                    let mut r = Rider {
                        time: 16.,
                        s: 216.,
                        ..Rider::default()
                    };
                    // Im lokalen Bezugssystem des Hangs messen.
                    let motion = Motion {
                        yaw: frame(r.s).angle,
                        ..Motion::default()
                    };
                    let (upright, look, up, fov) = motion.helmet(&r, Vec3::ZERO);
                    let mut prev = upright;
                    for tuck in [0.25, 0.5, 0.75, 1.] {
                        r.tuck = tuck;
                        let (eye, target, vertical, angle) = motion.helmet(&r, Vec3::ZERO);
                        assert!(eye.y < prev.y && eye.z < prev.z, "{course:?} {tuck}");
                        assert!((target - eye).distance(look - upright) < 1e-5);
                        assert_eq!((vertical, angle), (up, fov));
                        prev = eye;
                    }
                    let travel = upright - prev;
                    let drop = if course.is_slalom() { 0.37 } else { 0.48 };
                    assert!((travel.y - drop).abs() < 0.025, "{course:?} {travel:?}");
                    assert!((0.17..0.22).contains(&travel.z), "{course:?} {travel:?}");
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
                            tuck: blend(0.35, 0.95, dt),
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
