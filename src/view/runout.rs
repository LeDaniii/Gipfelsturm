//! Lokale Bewegung nach der Zeitnahme. Der gewertete Rider bleibt auf der Linie.
use super::*;

#[derive(Clone, Copy)]
pub struct Runout {
    pub rider: Rider,
    elapsed: f32,
    duration: f32,
    side: f32,
    pub(super) yaw: f32,
}

impl Runout {
    const HOLD: f32 = 0.48;

    pub fn new(finish: &Rider) -> Self {
        // Der Schwung verkürzt den Vortrieb auf 89,8 % des Gleitwegs.
        // Auf der Planai bleiben damit über 12 m bis zur Querbande.
        let v = finish.speed.max(1.);
        let glide = if crate::course::active() == crate::course::Track::Schladming {
            44.
        } else {
            84.
        };
        let duration = (1.45 + 0.058 * v).min(2. * glide / v);
        let side = if finish.x.abs() > 1.5 {
            -finish.x.signum()
        } else if finish.vx.abs() > 0.6 {
            finish.vx.signum()
        } else {
            -1.
        };
        Self {
            rider: *finish,
            elapsed: 0.,
            duration,
            side,
            yaw: finish.racing_yaw(),
        }
    }

    pub fn stopped(&self) -> bool {
        // Erst nach dem Aufrichten und Abklingen der Schneefahne wegschalten.
        self.elapsed >= self.duration + Self::HOLD
    }

    pub fn skip(&mut self, finish: &Rider) {
        self.advance(finish, self.duration + Self::HOLD);
    }

    pub fn advance(&mut self, finish: &Rider, dt: f32) {
        self.elapsed = (self.elapsed + dt).min(self.duration + Self::HOLD);
        let t = self.elapsed;
        let u = (t / self.duration).min(1.);
        // Die Verzögerung wächst beim Aufkanten und lässt vor dem Stand nach.
        // Das Integral der Geschwindigkeit ergibt die normierte Wegstrecke.
        let v = 1. - blend(0., 1., u);
        let q = 2. * u - 2. * u.powi(3) + u.powi(4);
        let dq = 2. * v / self.duration;
        let distance = 0.5 * self.duration * finish.speed;
        let carve = if ski() { 1. } else { 0.23 };
        // Eintrittsrichtung stetig übernehmen. An der Bande früher abfangen.
        let room = (half_width(length()) - 1.1 - finish.x * finish.vx.signum()).max(0.);
        let release = (3. * room / finish.vx.abs().max(0.01)).clamp(0.001, 0.84);
        let glide = (1. - t / release).max(0.);
        let drift = finish.vx * release / 3. * (1. - glide.powi(3));
        let free = half_width(length()) - 1.4 - self.side * (finish.x + finish.vx * release / 3.);
        let span = self.side * (distance * 0.145).min(9.8).min(free.max(0.)) * carve;
        let r = &mut self.rider;
        // Der Bogen wird zum Ende enger. Die Ableitungen liefern die
        // Geschwindigkeiten für Tacho, Kamera und Ton.
        r.s = finish.s + distance * (q - 0.102 * carve * q.powi(9));
        r.speed = finish.speed * v * (1. - 0.918 * carve * q.powi(8));
        r.x = finish.x + drift + span * q.powi(5);
        r.vx = finish.vx * glide.powi(2) + 5. * span * q.powi(4) * dq;
        // Kommt eine Schaufel über der Ziellinie noch nicht auf, bleibt
        // die Flugbahn bis zum ersten Bodenkontakt im Auslauf erhalten.
        if ski() && finish.air > 0. && r.air > 0. {
            let from = frame(finish.s);
            let floor = frame(r.s);
            let launch = finish.vy + from.drop * finish.speed;
            let height = finish.air + (launch - 0.5 * GRAVITY * t) * t + (from.p.y - floor.p.y);
            r.air = height.max(0.);
            r.vy = if r.air > 0. {
                launch - GRAVITY * t - floor.drop * r.speed
            } else {
                0.
            };
        }
        r.time = finish.time + t;
        r.shift = if crate::course::slalom() {
            0.
        } else {
            finish.shift + t
        };
        let release_pose = 1. - blend(0., 0.24, u);
        r.tuck = finish.tuck * release_pose;
        r.impact = (finish.impact - 2.8 * t).max(0.);
        let pressure = blend(0.12, 0.47, u) * (1. - blend(0.68, 0.99, u));
        r.brake = finish.brake * release_pose + 0.82 * pressure;
        r.lean = finish.lean * release_pose + self.side * 0.57 * pressure * carve;
        self.yaw = finish.racing_yaw() * release_pose
            - self.side * if ski() { 1.74 } else { 0.24 } * blend(0.13, 0.80, u);
    }

    // Die laufende Kamera bleibt beim Fahrer. Außen zieht sie neben den Schwung,
    // im Helm folgt der Blick der Drehung, auch wenn die Schi quer rutschen.
    pub(super) fn camera(
        &self,
        base: Vec3,
        helmet: bool,
        near: bool,
        original: (Vec3, Vec3, Vec3, f32),
    ) -> (Vec3, Vec3, Vec3, f32) {
        let (eye, look, up, fov) = original;
        let u = self.elapsed / self.duration;
        if helmet {
            let dir = look - eye;
            let turn = self.yaw - (-dir.x).atan2(-dir.z);
            let rot = Quat::from_rotation_y(turn * blend(0.10, 0.61, u));
            let rise = blend(0.35, 0.91, u);
            let position = base + rot * (eye - base) + Vec3::Y * (0.18 * rise);
            let gaze = rot * dir + Vec3::Y * (0.24 * rise);
            return (
                position,
                position + gaze,
                (rot * up).lerp(Vec3::Y, rise),
                fov,
            );
        }
        let mix = blend(0.09, 0.82, u);
        let lateral = (half_width(length()) - 1.1 - self.rider.x * self.side).clamp(0., 3.2);
        let height = if ski() { 1.39 } else { 1.05 };
        let back = if near { 2.25 } else { 3.15 };
        let offset = vec3(
            self.side * lateral,
            height - frame(self.rider.s).grade * back,
            back,
        );
        let focus = Vec3::Y * if ski() { 0.86 } else { 0.5 };
        let follow = eye.lerp(base + offset, mix);
        let aim = (look - eye)
            .normalize()
            .lerp((focus - offset).normalize(), mix);
        (
            follow,
            follow + aim,
            up.lerp(Vec3::Y, mix),
            fov + (45. - fov) * mix,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course::Track, sport::Sport};

    #[test]
    fn airborne_finish_lands_on_the_runout_without_moving_the_clock() {
        Sport::Schi.during(|| {
            for course in crate::course::ALL {
                course.during(|| {
                    let finish = Rider {
                        s: length(),
                        speed: 34.,
                        air: 0.55,
                        vy: -0.5,
                        time: 87.5,
                        ..Rider::default()
                    };
                    let mut run = Runout::new(&finish);
                    run.advance(&finish, 0.05);
                    assert!(run.rider.air > 0. && run.rider.air < finish.air);
                    run.advance(&finish, 0.7);
                    assert_eq!((run.rider.air, run.rider.vy), (0., 0.));
                    run.skip(&finish);
                    assert!(run.stopped() && run.rider.air == 0.);
                });
            }
        });
    }

    #[test]
    fn fast_and_slow_riders_stop_inside_the_finish_area() {
        for (course, sport, limit) in crate::course::ALL
            .into_iter()
            .map(|track| (track, Sport::Schi, 84.))
            .chain([
                (Track::Streif, Sport::Rodel, 84.),
                (Track::Schladming, Sport::Schi, 40.),
            ])
        {
            course.during(|| {
                assert_eq!(frame(length() + 44.).grade, 0.);
                sport.during(|| {
                    for (x, vx) in [(-12., -7.), (0., 0.), (1., 9.), (12., -6.), (12., 7.)] {
                        for speed in [5., 25., 41., 50.] {
                            let finish = Rider {
                                s: length(),
                                x,
                                vx,
                                speed,
                                time: 110.,
                                tuck: 1.,
                                ..Rider::default()
                            };
                            let mut run = Runout::new(&finish);
                            let mut previous = finish;
                            for _ in 0..160 {
                                run.advance(&finish, 1. / 30.);
                                let r = run.rider;
                                assert!(r.s >= previous.s - 0.001 && r.s <= length() + limit);
                                assert!(r.x.abs() < half_width(r.s) - 1.);
                                assert!(r.speed <= previous.speed + 0.001);
                                previous = r;
                            }
                            assert!(run.stopped());
                            assert_eq!(
                                (previous.speed, previous.vx, previous.lean, previous.tuck),
                                (0., 0., 0., 0.)
                            );
                            if ski() {
                                assert!(run.yaw.abs() > 1.5);
                            }
                        }
                    }
                });
            });
        }
    }
}
