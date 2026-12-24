//! Lokale Bodenwellen und Kantengriff. Die Eingaben sind bereits gefilterte
//! Simulationswerte. So erleben auch Geist und KI denselben Untergrund.
use super::{blend, frame, ice, ski, zone, Rider};
use crate::course::{active, Track};

#[derive(Default, Debug, Clone, Copy)]
pub(crate) struct SkiFeedback {
    pub skid: f32, // signierter Rutschwinkel als Anteil des maximalen Aufkantens
    pub left: f32,
    pub right: f32,
    pub impact: f32,
    pub compression: f32,
    pub effort: f32,
    pub breath: f32,
    pub airflow: f32,
}

pub(crate) fn active_ski() -> bool {
    ski() && !active().is_slalom()
}

// Kurze, schräg durch die Fahrlinie laufende Rippen mit flacherer Rückseite.
// Der Abstand und die Breite variieren pro Gruppe. Die Abfahrt bleibt bei
// gleicher Linie exakt reproduzierbar, unabhängig von der Bildrate.
pub(crate) fn relief(s: f32, x: f32) -> f32 {
    let track = active();
    let info = track.info();
    if track.is_slalom() || s < 10. || s >= info.length - 10. {
        return 0.;
    }
    // Die Streif behält ihre abgestimmten Abschnitte. Auf den anderen
    // Abfahrten bündeln sich die modellierten Rippen am Kurvenscheitel
    // und in der Landezone der jeweiligen Sprünge. Diese Geometrie ist
    // unabhängig von Fahrer, Wetter und Bildrate wie das Schneenetz.
    let rough = if track == Track::Streif {
        zone(s, 193., 264., 22.)
            .max(zone(s, 343., 594., 27.))
            .max(zone(s, 1115., 1200., 26.))
            .max(zone(s, 1616., 1679., 26.))
            .max(zone(s, 2410., 2521., 43.))
            .max(zone(s, 2556., 2862., 18.))
            .max(zone(s, 3035., 3101., 17.))
    } else {
        let i = info.turns.partition_point(|&apex| apex < s);
        let distance = info.turns[i.saturating_sub(1)..(i + 1).min(info.turns.len())]
            .iter()
            .fold(f32::INFINITY, |d, &apex| d.min((s - apex).abs()));
        let mut rough = 0.79 * (1. - blend(12., 48., distance));
        for &(crest, height, span) in info.ramps {
            let from = s - crest;
            if from > 0. && from < 5. * span {
                rough =
                    rough.max((0.55 + 0.21 * height).min(1.) * zone(from, span, 4. * span, span));
            }
        }
        rough
    };
    let q = s + 0.27 * x + 0.43 * (s * 0.109 + x * 0.74).sin() + 5.37 * track as u8 as f32;
    let t = (q * 0.0581).floor();
    let seed = (t * 137.7).sin();
    let wave = (q * 0.0581).fract() * 17.2117 - 7.9;
    let u = wave + 2.7 * seed + (0.71 * x + t).sin() * 0.72;
    let peak = |d: f32| {
        (1. - (d * if d < 0. { 0.91 } else { 0.53 }).powi(2))
            .max(0.)
            .powi(2)
    };
    let set = peak(u) + 0.70 * peak(u - 3.05) + 0.48 * peak(u + 2.54);
    let rattle = (s * 1.41 + 0.85 * x).sin() * (s * 0.83 - 1.1 * x).cos();
    let amplitude = 0.56 + 0.19 * seed + 0.24 * (1.68 * x + t * 2.7).sin();
    let falloff = zone(s, 24., info.length - 25., 14.);
    falloff * ((0.021 + 0.048 * rough) * set * amplitude + (0.0045 + 0.009 * rough) * rattle)
}

// Einmaliger Lastwechsel beim Aufsetzen, getrennt von Schlägen an
// Toren, Spurrillen und Banden. Die Rennzeit läuft auch bei niedriger
// Bildrate in festen Schritten und bleibt bei einer Pause stehen.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) struct Landing {
    start: f32,
    strength: f32,
}

impl Landing {
    const DURATION: f32 = 0.6;
    fn stroke(self, time: f32) -> f32 {
        // Kritisch gedämpfte Feder nach einem Impuls. Nach 75 ms sind
        // die Beine am tiefsten gebeugt, danach strecken sie sich ohne
        // Nachschwingen. Der Schi bleibt am Boden.
        let t = time - self.start;
        if self.strength <= 0. || !(0. ..Self::DURATION).contains(&t) {
            return 0.;
        }
        let u = t / 0.075;
        self.strength * u * (1. - u).exp() * (1. - blend(0.45, Self::DURATION, t))
    }
}

impl Rider {
    pub(crate) fn follow_landing(&mut self, previous: &Rider) {
        self.landing =
            if self.out() || self.finished() || self.air > 0. || self.time < previous.time {
                Landing::default()
            } else if previous.air > 0. {
                Landing {
                    start: self.time,
                    strength: (self.impact * 1.38).clamp(0., 1.),
                }
            } else if self.time - previous.landing.start < Landing::DURATION {
                previous.landing
            } else {
                Landing::default()
            };
    }

    pub(super) fn absorb_touchdown(&mut self, descent: f32) {
        // Ein Teil des Stoßes geht in die Knie. Die Beine fangen die
        // Querbewegung ab, ohne Lenkrichtung oder Position zu versetzen.
        // Auch volles Gegenlenken beim Aufsetzen bleibt möglich.
        let load = self.landing.strength;
        let support = (0.77 + 0.13 * self.flex() - 0.10 * self.tuck).clamp(0., 1.);
        let slip = blend(1., 8., self.vx.abs());
        let lost = (descent * (1. - support) * (0.23 + 0.15 * slip)).min(1.25);
        self.speed = (self.speed - lost).max(self.speed.min(5.));
        self.vx *= 1. - load * support * (0.12 + 0.31 * slip);
    }

    pub(crate) fn ski_feedback(&self) -> SkiFeedback {
        if !active_ski() || self.out() || self.s < 1. || self.speed < 0.1 {
            return SkiFeedback::default();
        }
        let v = self.speed;
        let s = self.s;
        let x = self.x;
        let contact = 1. - blend(0., 0.055, self.air);
        let pace = blend(6., 22., v) * blend(2., 21., s);
        let ground = pace * contact;
        let turn = self.lean.abs().min(1.);
        let ice = ice(s);
        let corner = frame(s).curvature * v * v;
        // Wer in den Schwung hineinbremst, stellt die Schaufeln an, während
        // die Masse noch quer zur neuen Linie unterwegs ist. Auf Eis rutscht
        // auch der stark belastete Außenschi über die Haftgrenze.
        let opposite = blend(0.55, 4., -self.vx * self.lean);
        let demand = blend(5., 20., corner.abs());
        let release = blend(0.15, 0.68, turn);
        let lean = self.lean.signum();
        let press = release * self.brake;
        let wash = (0.10 + 0.21 * demand + 0.19 * ice + 0.15 * opposite) * blend(0.37, 0.96, turn);
        let compression = self.landing.stroke(self.time) * ground;
        // Kurz seitlich wegrutschende Enden, bis die Kanten tragen.
        // Beim absichtlichen Drift bleibt der größere Winkel erhalten.
        let skid = lean * (wash + (1. - wash) * press) * ground;
        let slip = 0.20 * compression * (self.vx / 5.).clamp(-1., 1.);
        let skid = skid - slip * (1. - skid.abs());
        let span = 0.158 + 0.055 * turn;
        let stagger = 0.19 * skid + 0.085 * self.lean;
        let l = relief(s + stagger, x - span);
        let r = relief(s - stagger, x + span);
        let rise = ((l + r) * 0.5 - relief(s - 0.88, x)).max(0.);
        let impact = ground
            * (rise * 21.
                + 0.34 * (l - r).abs() * 30.
                + 0.48 * (self.streif_load() - 1.).max(0.)
                + 0.73 * self.impact)
                .min(1.)
            * (1. - self.flex() * 0.4);
        let rebound = 0.009 * impact * (s * 2.1 + x * 1.3).sin();
        let left = (l * ground + rebound).clamp(-0.02, 0.06);
        let right = (r * ground - rebound).clamp(-0.02, 0.06);
        let fatigue = blend(5., 110., self.time);
        let effort = (0.12
            + 0.32 * fatigue
            + 0.14 * self.tuck
            + contact * (turn * (0.23 + 0.19 * demand) + 0.2 * skid.abs() + 0.11 * impact))
            .min(1.)
            * blend(1., 9., v)
            * blend(1., 5., self.time);
        // Die Frequenz steigt mit der Fahrzeit. Die Phase bleibt beim
        // Lastwechsel stetig, das Ausatmen dauert länger als das Einatmen.
        let phase = std::f32::consts::TAU * (0.53 * self.time + 0.0015 * self.time.powi(2));
        let phase = phase + 0.29 * (1.28 * self.time).sin() + 0.13 * (2.18 * self.time).sin();
        let (breath, airflow) = (phase + 0.24 * phase.sin()).sin_cos();
        // Unter Druck spannt der Fahrer den Rumpf an und hält kurz die Luft an.
        let airflow = airflow * (1. - 0.55 * impact.powi(2));
        SkiFeedback {
            skid,
            impact,
            compression,
            left,
            right,
            effort,
            breath,
            airflow,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        race::{Input, STEP},
        sport::Sport,
    };
    fn loaded() -> Rider {
        Rider {
            s: 368.,
            speed: 29.,
            lean: 0.93,
            brake: 0.88,
            time: 17.,
            ..Default::default()
        }
    }

    #[test]
    fn drift_and_reengagement() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut r = loaded();
                let drift = r.ski_feedback();
                assert!(drift.skid > 0.8);
                let opposite = Rider { lean: -r.lean, ..r };
                assert!(opposite.ski_feedback().skid < -0.8);
                assert!(r.racing_yaw() < -0.45 && opposite.racing_yaw() > 0.45);
                let mut held = r;
                for _ in 0..(0.29 / STEP) as usize {
                    r.step(Input {
                        steer: 0.65,
                        ..Default::default()
                    });
                    held.step(Input {
                        steer: 0.65,
                        brake: true,
                        ..Default::default()
                    });
                }
                assert!(r.ski_feedback().skid.abs() < 0.36 && held.ski_feedback().skid > 0.8);
                assert!(held.speed < r.speed && (held.x - r.x).abs() > 0.015);
            })
        });
    }

    #[test]
    fn drifting_preserves_more_speed_than_a_straight_stop() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let run = |steer: f32| {
                    let mut r = Rider {
                        s: 377.,
                        speed: 26.66,
                        time: 15.65,
                        lean: 0.58 * steer,
                        ..Default::default()
                    };
                    let mut onset = None;
                    for i in 1..=54 {
                        r.step(Input {
                            steer,
                            brake: true,
                            ..Default::default()
                        });
                        if r.ski_feedback().skid.abs() > 0.44 {
                            onset.get_or_insert(i);
                        }
                    }
                    (r, onset)
                };
                let (straight, _) = run(0.);
                let (turn, onset) = run(1.);
                assert_eq!(straight.brake, turn.brake);
                assert!(onset.is_some_and(|tick| tick <= 6));
                assert!(turn.ski_feedback().skid > 0.95);
                assert!(turn.speed > straight.speed + 3.);
                assert!((24. ..26.66).contains(&turn.speed));
            })
        });
    }

    #[test]
    fn drift_steers_both_ways_and_releases_later_on_ice() {
        use crate::weather::{Setup, Weather};
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                for sign in [-1., 1.] {
                    let mut r = Rider {
                        lean: 0.,
                        brake: 0.,
                        ..loaded()
                    };
                    for _ in 0..28 {
                        r.step(Input {
                            steer: sign,
                            brake: true,
                            ..Default::default()
                        });
                        assert!(r.racing_yaw() * sign < 0.);
                    }
                    let release = |weather| {
                        Setup {
                            weather,
                            ..Default::default()
                        }
                        .during(|| {
                            let mut r = r;
                            for _ in 0..16 {
                                r.step(Input {
                                    steer: sign,
                                    ..Default::default()
                                });
                            }
                            r.brake
                        })
                    };
                    assert!(release(Weather::Ice) > release(Weather::Sunny));
                }
            })
        });
    }

    #[test]
    fn waves_are_spatial_and_only_act_on_contact() {
        Track::Streif.during(|| {
            Sport::Rodel.during(|| assert_eq!(loaded().ski_feedback().skid, 0.));
            Sport::Schi.during(|| {
                let mut split = 0f32;
                let mut impact = 0f32;
                for i in 0..1500 {
                    let r = Rider {
                        s: 2580. + i as f32 * 0.15,
                        ..loaded()
                    };
                    let f = r.ski_feedback();
                    assert_eq!(f.left, Rider { time: 28., ..r }.ski_feedback().left);
                    assert!(f.left.abs() <= 0.06 && f.right.abs() <= 0.06);
                    assert!((0. ..=1.).contains(&f.effort));
                    split = split.max((f.left - f.right).abs());
                    impact = impact.max(f.impact);
                    let air = Rider { air: 0.3, ..r }.ski_feedback();
                    assert_eq!([air.left, air.right, air.impact, air.skid], [0.; 4]);
                }
                assert!(split > 0.017 && impact > 0.48);
                assert_eq!(relief(crate::race::length(), 0.), 0.);
                Track::Schladming.during(|| assert_eq!(loaded().ski_feedback().effort, 0.));
            })
        })
    }

    #[test]
    fn legs_cushion_a_single_impact_and_extend_without_bouncing() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let contact = |vy| {
                    let mut r = Rider {
                        time: 10.,
                        s: 281.,
                        speed: 36.,
                        vx: 5.,
                        air: 0.008,
                        vy,
                        ..Default::default()
                    };
                    r.step(Input::default());
                    assert_eq!((r.air, r.vy), (0., 0.));
                    r
                };
                let mut r = contact(-11.);
                let soft = contact(-3.);
                assert!(!r.out() && r.speed > 34.5 && r.speed < soft.speed);
                assert!(r.vx > 0. && r.vx < soft.vx);
                let mut last = 0.;
                for i in 1..=80 {
                    r.step(Input::default());
                    let depth = r.ski_feedback().compression;
                    assert!(!r.out() && r.air == 0. && (0. ..=1.).contains(&depth));
                    if i <= 9 {
                        assert!(depth > last);
                    } else {
                        assert!(depth <= last);
                    }
                    if i == 9 {
                        assert!(depth > 0.8 && depth > soft.landing.stroke(r.time));
                    }
                    last = depth;
                }
                assert_eq!(last, 0.);
                assert_eq!(r.landing, Landing::default());
            })
        });
    }

    #[test]
    fn shovels_clear_the_landing_slope_during_final_approach() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let r = Rider {
                    time: 10.,
                    s: 209.,
                    speed: 36.,
                    lean: -1.,
                    ..Rider::default()
                };
                let (origin, level) = r.model_transform(0.);
                let normal = level * glam::Vec3::Y;
                for step in 1..=30 {
                    let approach = Rider {
                        air: step as f32 * 0.04,
                        vy: -10.,
                        ..r
                    };
                    for tip in approach.ski_tips() {
                        assert!((tip - origin).dot(normal) > 0.);
                    }
                }
            })
        });
    }

    #[test]
    fn mausefalle_full_steering_in_flight_survives_touchdown() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                // W ab Start, kein Shift. Erst nach dem Abheben A oder D halten.
                let tuck = Input {
                    tuck: true,
                    ..Default::default()
                };
                let mut launch = Rider::new(0.);
                for _ in 0..1800 {
                    launch.step(tuck);
                    if launch.air > 0. {
                        break;
                    }
                }
                assert!(launch.air > 0. && (145. ..165.).contains(&launch.s));
                for steer in [-1., 1.] {
                    let (mut straight, mut r) = (launch, launch);
                    for _ in 0..360 {
                        let before = r;
                        straight.step(tuck);
                        r.step(Input { steer, ..tuck });
                        assert_eq!(r.air, straight.air);
                        if r.air == 0. {
                            assert!(before.speed * 3.6 > 135. && before.lean * steer > 0.95);
                            break;
                        }
                        assert_eq!((r.s, r.x), (straight.s, straight.x));
                    }
                    assert!(r.air == 0. && !r.out() && r.speed > 30.);
                    let land = r.s;
                    for _ in 0..12 {
                        r.step(tuck);
                    }
                    assert!(!r.out() && r.s > land + 2.5);
                }
            })
        })
    }

    #[test]
    fn every_downhill_has_local_ski_contact_drift_and_cushioned_landings() {
        for track in crate::course::ALL {
            track.during(|| {
                let info = track.info();
                let (crest, _, span) = info.ramps[0];
                assert_eq!(relief(0., 0.), 0.);
                assert_eq!(relief(info.length, 0.), 0.);
                Sport::Rodel.during(|| {
                    assert_eq!(loaded().ski_feedback().effort, 0.);
                    if track != Track::Streif {
                        assert_eq!(loaded().streif_load(), 1.);
                    }
                });
                Sport::Schi.during(|| {
                    let mut split = 0_f32;
                    let mut bump = 0_f32;
                    let mut load = 0_f32;
                    for i in 0..360 {
                        let r = Rider {
                            s: crest + i as f32 * 0.2,
                            ..loaded()
                        };
                        let f = r.ski_feedback();
                        split = split.max((f.left - f.right).abs());
                        bump = bump.max(f.impact);
                        load = load.max((r.streif_load() - 1.).abs());
                        assert!(f.effort > 0. && f.skid > 0.8, "{track:?}");
                        assert_eq!(Rider { air: 0.35, ..r }.ski_feedback().impact, 0.);
                    }
                    assert!(
                        split > 0.01 && bump > 0.4 && load > 0.1,
                        "{track:?} L/R {split} Schlag {bump} Last {load}"
                    );
                    for side in [-1., 1.] {
                        let mut r = Rider {
                            s: crest + 2. * span,
                            speed: 36.,
                            air: 0.015,
                            vy: -13.,
                            vx: side * 7.,
                            lean: side,
                            time: 12.,
                            ..Default::default()
                        };
                        r.next_gate = crate::course::gates().partition_point(|g| g.s < r.s);
                        r.step(Input {
                            steer: side,
                            ..Default::default()
                        });
                        assert!(r.air == 0. && !r.out() && r.speed > 33., "{track:?} {r:?}");
                        assert!(r.landing.stroke(r.time + 0.075) > 0.5, "{track:?}");
                    }
                });
            });
        }
        for track in crate::course::SLALOMS {
            track.during(|| {
                Sport::Schi.during(|| {
                    assert_eq!(loaded().ski_feedback().effort, 0.);
                    assert_eq!(relief(181., 0.), 0.);
                    assert_eq!(loaded().streif_load(), 1.);
                })
            });
        }
    }

    #[test]
    fn downhill_ski_absorption_is_specific_to_landing() {
        let land = |sign: f32| {
            let mut r = Rider {
                s: 210.,
                speed: 39.,
                air: 0.04,
                vy: -14.,
                vx: 8. * sign,
                lean: sign,
                ..Default::default()
            };
            r.step(Input {
                steer: sign,
                ..Default::default()
            });
            assert_eq!(r.air, 0.);
            r
        };
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                for sign in [-1., 1.] {
                    assert!(!land(sign).out());
                }
                let mut wall = Rider {
                    s: 210.,
                    speed: 35.,
                    x: crate::race::half_width(210.) - 0.46,
                    vx: 16.,
                    ..Default::default()
                };
                wall.step(Input::default());
                assert!(wall.out());
                Track::Schladming.during(|| assert!(land(1.).out()));
            });
            Sport::Rodel.during(|| assert!(land(1.).out()));
        })
    }
}
