//! Die Beine beschleunigen beim Entlasten vor dem Rumpf. Die Schi gewinnen
//! dabei Relativgeschwindigkeit, der Schwerpunkt keinen Gratis-Schub.
use super::{blend, pressure, Rider, LAUNCH_END};
use crate::race::STEP;

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Rebound {
    pub amount: f32,
    pub reach: f32,
    velocity: f32,
    peak: f32,
    direction: f32,
    cooldown: f32,
}

impl Rebound {
    pub fn ski_lead(self) -> f32 {
        0.19 * self.amount
    }

    pub fn interpolate(self, before: Self, t: f32) -> Self {
        Self {
            amount: before.amount + t * (self.amount - before.amount),
            reach: before.reach + t * (self.reach - before.reach),
            ..self
        }
    }

    // Wenn der Schi frei wird, schnellt die Bindung vor. Erst danach
    // ziehen Sprunggelenk und Hüfte die Füße unter den Rumpf zurück.
    fn advance(&mut self, r: &Rider, dt: f32, forward: bool, load: f32) {
        if r.air > 0. || r.out() || r.speed < 5. || r.time < LAUNCH_END || r.finished() {
            *self = Self::default();
            return;
        }
        self.cooldown = (self.cooldown - dt).max(0.);
        let mut impulse = 0.;
        if self.cooldown == 0. {
            if load > self.peak && load >= 1.54 {
                self.peak = load;
                self.direction = r.lean.signum();
            } else if self.peak > 0. && self.peak - load > 0.27 {
                let energy = blend(1.38, 2.45, self.peak)
                    * blend(6., 12., r.speed)
                    * blend(0., 8., crate::course::length() - r.s)
                    * (1. - 0.76 * r.brake)
                    * (1. - r.shift);
                impulse = 19.5 * energy;
                self.peak = 0.;
                self.cooldown = 0.29;
            }
        }
        // Ein neuer Druck auf W wirkt auch bei kurzem Antippen. Eine vor
        // dem Schwung gehaltene Hocke zentriert den Fahrer nicht von selbst.
        let change = blend(0.06, 0.56, -self.direction * r.lean);
        if self.amount > 0.07 || impulse > 0. {
            let effort = if forward { 1. } else { 0.56 * change };
            let rate = if effort > self.reach { 27. } else { 5. };
            self.reach += (effort - self.reach) * rate * dt;
        } else {
            self.reach *= 1. - 14. * dt;
        }
        let recover = self.reach * (1. - blend(0., 9., self.velocity + impulse));
        let rate = 7.3 + 11. * recover;
        self.velocity += impulse - dt * rate * (2. * self.velocity + rate * self.amount);
        self.amount = (self.amount + dt * self.velocity).clamp(0., 1.);
        if self.amount >= 1. {
            self.velocity = self.velocity.min(0.);
        }
        if self.amount < 0.003 && self.velocity <= 0. {
            self.amount = 0.;
            self.velocity = 0.;
            if self.reach < 0.003 {
                self.reach = 0.;
            }
        }
    }
}

impl Rider {
    pub(crate) fn release_skis(&mut self, previous: &Rider, load: f32) {
        let forward = self.tuck > previous.tuck && previous.tuck < 0.52;
        let mut spring = previous.rebound;
        spring.advance(self, STEP, forward, load);
        self.rebound = spring;
    }

    // Geister erhalten Stützstellen in größerem Abstand.
    // Physik und Wertung bleiben an die feste Rennuhr gebunden.
    pub(crate) fn follow_rebound(&mut self, previous: &Rider) {
        let elapsed = self.time - previous.time;
        if !(0. ..=0.20).contains(&elapsed) || self.s < previous.s {
            self.rebound = Rebound::default();
            return;
        }
        let n = (elapsed / STEP).round().max(1.);
        let dt = elapsed / n;
        let mut spring = previous.rebound;
        for i in 1..=n as usize {
            let mut r = self.at_fraction(previous, i as f32 / n);
            r.time = previous.time + i as f32 * dt;
            spring.advance(
                &r,
                dt,
                self.tuck > previous.tuck && r.tuck < 0.52,
                pressure(&r).load,
            );
        }
        self.rebound = spring;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course::Track, sport::Sport};

    #[test]
    fn loaded_ski_only_shoots_ahead_on_release_and_a_new_forward_press_retrieves_it() {
        Track::Schladming.during(|| {
            Sport::Schi.during(|| {
                let r = Rider {
                    s: 100.,
                    speed: 14.,
                    time: 10.,
                    lean: 0.72,
                    ..Rider::default()
                };
                let mut spring = Rebound::default();
                for _ in 0..15 {
                    spring.advance(&r, STEP, false, 2.52);
                }
                assert_eq!(spring.ski_lead(), 0.);
                let mut peak = 0.;
                for _ in 0..16 {
                    spring.advance(&r, STEP, false, 0.65);
                    assert!(spring.amount >= peak);
                    peak = spring.amount;
                }
                assert!(spring.ski_lead() > 0.17 && spring.ski_lead() <= 0.19);
                let mut passive = Rider {
                    rebound: spring,
                    ..r
                };
                let mut tap = passive;
                let mut change = passive;
                let mut held = Rider {
                    tuck: 1.,
                    ..passive
                };
                for i in 0..25 {
                    for (person, lean, forward) in [
                        (&mut passive, 0.72, false),
                        (&mut tap, 0.72, i < 10),
                        (&mut change, -0.72, false),
                        (&mut held, 0.72, true),
                    ] {
                        let before = *person;
                        person.lean = lean;
                        person.tuck += (forward as u8 as f32 - person.tuck) * 5. * STEP;
                        person.release_skis(&before, 0.8);
                    }
                }
                assert_eq!(passive.rebound, held.rebound);
                assert!(tap.rebound.amount < 0.7 * passive.rebound.amount);
                assert!(change.rebound.amount < passive.rebound.amount);
                let mut off = Rider {
                    air: 0.05,
                    ..passive
                };
                off.release_skis(&passive, 0.);
                assert_eq!(off.rebound, Rebound::default());
            })
        });
    }

    #[test]
    fn rebound_survives_sampling_and_is_quiet_without_load() {
        Track::Schladming.during(|| {
            Sport::Schi.during(|| {
                let mut r = Rider::default();
                let mut replay = r;
                let mut hits = 0;
                let mut visible = 0;
                for i in 1..9000 {
                    r.step(crate::race::autopilot(&r));
                    if r.finished() {
                        break;
                    }
                    if i % 8 == 0 {
                        let mut sample = Rider {
                            rebound: Rebound::default(),
                            ..r
                        };
                        sample.follow_rebound(&replay);
                        replay = sample;
                        if r.rebound.amount > 0.6 {
                            hits += 1;
                            if replay.rebound.amount > 0.25 {
                                visible += 1;
                            }
                        }
                        assert!((0. ..=1.).contains(&replay.rebound.amount));
                    }
                }
                assert!(hits > 50 && visible * 2 > hits, "{visible}/{hits}");
                assert!(r.finished() && r.rebound.amount == 0.);
            })
        });
    }
}
