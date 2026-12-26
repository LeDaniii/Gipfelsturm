//! Klassische Abfahrtslenkung und optional drei Lenkradien mit der Tastatur.
//! Die Eingabe wird in Physikschritten ausgewertet, unabhängig von der Bildrate.
use crate::race::{blend, demand, streif, Input, Rider, STEP};

const WIDE: f32 = 0.60;

#[derive(Default)]
pub(super) struct Steering {
    key: f32,
    held: f32,
    release: f32,
}

impl Steering {
    pub(super) fn apply(&mut self, three_stage: bool, r: &Rider, input: Input) -> Input {
        let key = input.steer;
        if !streif::active_ski() || r.fall != 0 || (key != 0. && key.abs() != 1.) {
            *self = Self::default();
            return input;
        }

        // S hat Vorrang vor W. Volles Lenksignal erhält die Dosierung
        // der Driftbremse. S allein bleibt die normale Vollbremsung.
        let previous = std::mem::replace(&mut self.key, key);
        let limit = if three_stage && input.tuck && !input.brake {
            WIDE
        } else {
            1.
        };
        let mut control = Input {
            steer: key * limit,
            // Beim Auslaufen der Kante noch dieselbe Seitenführung nutzen.
            downhill_keys: three_stage && (key != 0. || (!input.brake && r.lean.abs() > 0.004)),
            ..input
        };

        // Nur den kurzen Impuls auf schnellen Geraden abfedern. Die
        // Dauerlenkung bleibt auch in Kurven und mit Shift auf ihrem Radius.
        let pressed = key != 0. && key != previous;
        if !pressed && self.held == 0. && self.release == 0. {
            return control;
        }
        let straight = |ahead| demand(r.s + ahead, r.speed).abs() < 3.8;
        // Klassisch gibt es feine Impulse nur in der vollen Hocke.
        if (!three_stage && (!input.tuck || r.tuck < 0.88))
            || input.brake
            || input.press
            || r.speed < 19.
            || r.brake > 0.04
            || r.air > 0.
            || !straight(0.)
        {
            self.held = 0.;
            self.release = 0.;
            return control;
        }

        // Ein neuer Impuls ersetzt den vorigen, Gegenlenken greift sofort.
        if pressed {
            self.release = 0.;
            self.held = 0.;
            if previous != 0.
                || key * r.lean < -0.004
                || r.lean.abs() >= 0.25
                || r.vx.abs() > 2.4
                || !(1..=5).all(|i| straight(i as f32 * 10.))
            {
                return control;
            }
        }
        if key != 0. {
            self.held += STEP;
            let full = blend(0.06, 0.16, self.held);
            if self.held >= 0.24 {
                self.held = 0.;
            }
            control.steer = key * (0.25 + (limit - 0.25) * full);
            return control;
        }
        // Die bereits belastete Kante langsam lösen. Die Restneigung nimmt
        // mit dem Weg ab, die Querbewegung wird weiter vom Schnee gedämpft.
        if previous != 0. {
            self.release = r.lean.clamp(-0.14, 0.14) * (1. - blend(0.09, 0.24, self.held));
            self.held = 0.;
        }
        self.release *= 1. - r.speed * STEP / 11.;
        if self.release.abs() < 0.004 || !straight(10.) {
            self.release = 0.;
        }
        control.steer = self.release;
        control
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course::Track, game::Game, race::gates, sport::Sport};

    fn rider() -> Rider {
        Rider {
            s: 760.,
            speed: 30.,
            time: 24.,
            tuck: 1.,
            next_gate: gates().partition_point(|g| g.s < 760.),
            ..Rider::new(0.)
        }
    }

    fn key(steer: f32) -> Input {
        Input {
            steer,
            tuck: true,
            ..Default::default()
        }
    }

    #[test]
    fn short_taps_build_lateral_offset_over_a_straight() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                for dir in [-1., 1.] {
                    for three_stage in [false, true] {
                        let mut free = rider();
                        let mut one = free;
                        let mut two = free;
                        let mut a = Steering::default();
                        let mut b = Steering::default();
                        for i in 0..270 {
                            let tap = key(if i < 12 { dir } else { 0. });
                            let repeat = if (24..36).contains(&i) { key(dir) } else { tap };
                            free.step(key(0.));
                            one.step(a.apply(three_stage, &one, tap));
                            two.step(b.apply(three_stage, &two, repeat));
                            if i == 0 {
                                assert!(one.lean * dir > 0.);
                            }
                            if i == 39 {
                                assert!((0.02..0.10).contains(&((one.x - free.x) * dir)));
                            }
                            if free.s >= 810. {
                                let shift = (one.x - free.x) * dir;
                                let pair = (two.x - free.x) * dir;
                                assert!((0.22..0.41).contains(&shift));
                                assert!(pair > shift + 0.1 && pair < 0.65);
                                break;
                            }
                        }
                        assert!(free.s >= 810.);
                    }
                }
            })
        });
    }

    #[test]
    fn classic_restores_full_steering_and_the_original_tuck_filter() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut r = rider();
                let mut keys = Steering::default();
                let turn = key(1.);
                assert!(keys.apply(false, &r, turn).steer < 0.5);
                assert_eq!(keys.apply(false, &r, key(-1.)), key(-1.));
                keys.apply(false, &r, key(0.));
                for _ in 0..20 {
                    keys.apply(false, &r, turn);
                }
                assert_eq!(keys.apply(false, &r, turn), turn);
                for direct in [
                    Input {
                        brake: true,
                        ..turn
                    },
                    Input {
                        press: true,
                        ..turn
                    },
                    Input {
                        tuck: false,
                        ..turn
                    },
                    key(0.5),
                ] {
                    assert_eq!(Steering::default().apply(false, &r, direct), direct);
                }
                let mut keys = Steering::default();
                r.step(keys.apply(false, &r, turn));
                assert!(keys.apply(false, &r, key(0.)).steer > 0.);
                r.s = 360.;
                assert_eq!(keys.apply(false, &r, key(0.)), key(0.));
                assert_eq!(keys.apply(false, &r, turn), turn);
                r.s = 400.;
                assert_eq!(keys.apply(false, &r, turn), turn);
            });
        });
    }

    #[test]
    fn change_radius_without_releasing_direction() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let r = rider();
                for dir in [-1., 1.] {
                    let mut keys = Steering::default();
                    let wide = key(dir);
                    let medium = Input {
                        tuck: false,
                        ..wide
                    };
                    let tight = Input {
                        brake: true,
                        ..wide
                    };
                    assert!(keys.apply(true, &r, wide).steer.abs() < 0.5);
                    for _ in 0..120 {
                        assert!(keys.apply(true, &r, wide).steer.abs() <= WIDE);
                    }
                    assert_eq!(keys.apply(true, &r, wide).steer, dir * WIDE);
                    assert_eq!(keys.apply(true, &r, medium).steer, dir);
                    let drift = keys.apply(true, &r, tight);
                    assert!(drift.brake && drift.downhill_keys);
                    assert_eq!(drift.steer, dir);
                    assert_eq!(keys.apply(true, &r, wide).steer, dir * WIDE);
                    assert_eq!(keys.apply(true, &r, key(-dir)).steer, -dir * WIDE);
                    let press = Input {
                        press: true,
                        ease: true,
                        ..wide
                    };
                    let over_crest = keys.apply(true, &r, press);
                    assert!(over_crest.press && over_crest.ease);
                    assert_eq!(over_crest.steer, dir * WIDE);
                }
            });
        });
    }

    #[test]
    fn three_distinct_turns_without_extra_drift_braking() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                for dir in [-1., 1.] {
                    let run = |input: Input, keyboard: bool| {
                        let mut r = rider();
                        let mut keys = Steering::default();
                        for _ in 0..100 {
                            r.step(if keyboard {
                                keys.apply(true, &r, input)
                            } else {
                                input
                            });
                        }
                        r
                    };
                    let w = key(dir);
                    let a = Input { tuck: false, ..w };
                    let s = Input { brake: true, ..a };
                    let wide = run(w, true);
                    let middle = run(a, true);
                    let tight = run(s, true);
                    assert!((middle.x - wide.x) * dir > 0.35);
                    assert!((tight.x - middle.x) * dir > 1.);
                    assert!((middle.x - run(w, false).x).abs() < 0.40);
                    assert!((tight.x - run(a, false).x).abs() < 0.65);
                    assert!(tight.ski_feedback().skid.abs() > 0.8);
                    assert!(tight.speed >= run(s, false).speed - 0.1);
                    assert_eq!(tight, run(Input { tuck: true, ..s }, true));
                    let stop = Input { steer: 0., ..s };
                    assert_eq!(run(stop, true), run(stop, false));
                    assert!(run(stop, true).speed < tight.speed);
                }
            });
        });
    }

    #[test]
    fn held_tuck_carves_through_a_long_bend() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut r = Rider {
                    s: 2655.,
                    next_gate: gates().partition_point(|g| g.s < 2655.),
                    ..rider()
                };
                let mut keys = Steering::default();
                for _ in 0..240 {
                    r.step(keys.apply(true, &r, key(-1.)));
                    if r.s >= 2705. {
                        break;
                    }
                }
                assert!(r.s >= 2705. && r.x.abs() < 0.5, "s={} x={}", r.s, r.x);
                assert!(r.tuck > 0.99 && r.ski_feedback().skid.abs() < 0.2);
            });
        });
    }

    #[test]
    fn preserve_coasting_analog_slalom_and_sled_controls() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let r = rider();
                let mut keys = Steering::default();
                let turn = key(1.);
                assert_eq!(keys.apply(true, &r, Input::default()), Input::default());
                assert_eq!(keys.apply(true, &r, key(0.5)), key(0.5));
                Sport::Rodel.during(|| assert_eq!(keys.apply(true, &r, turn), turn));
                Track::Schladming.during(|| assert_eq!(keys.apply(true, &r, turn), turn));
            });
        });
    }

    #[test]
    fn restart_drops_tuck_input() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut game = Game::new(false);
                let mut r = rider();
                r.step(game.steering.apply(true, &r, key(1.)));
                assert!(game.steering.apply(true, &r, key(0.)).steer > 0.);
                game.new_run();
                assert_eq!(game.steering.apply(true, &r, key(0.)).steer, 0.);
            })
        });
    }
}
