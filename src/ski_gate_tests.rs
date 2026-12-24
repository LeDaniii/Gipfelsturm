use crate::{
    course::Track,
    race::{gates, Input, Rider, STEP},
    sport::Sport,
    view::View,
};

fn cross_first_gate(x: f32, speed: f32, distance_to_gate: f32) -> Rider {
    let gate = gates()[0];
    let mut rider = Rider {
        s: gate.s - distance_to_gate,
        x,
        speed,
        ..Rider::new(x)
    };

    for _ in 0..4 {
        if rider.next_gate != 0 {
            break;
        }
        rider.step(Input::default());
    }
    rider
}

#[test]
fn ski_gate_contact_is_legal_and_disrupts_speed_on_both_sides() {
    Track::Streif.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            let speed = 42.0;
            // Die Bindung liegt 16,8 cm neben der Mitte. Die äußere Schikante
            // streift die Stange, die Spur unter der Bindung liegt noch im Tor.
            let near_pole = gate.half - 0.223 - 0.01;
            let free = cross_first_gate(gate.x, speed, 0.02);

            assert_eq!(free.next_gate, 1);
            assert_eq!(free.missed, 0);
            assert_eq!(free.penalty, 0.0);

            for side in [-1.0, 1.0] {
                let contact = cross_first_gate(gate.x + side * near_pole, speed, 0.02);
                assert_eq!(contact.next_gate, 1, "side={side}");
                assert_eq!(contact.missed, 0, "side={side}");
                assert_eq!(contact.penalty, 0.0, "side={side}");
                assert!(contact.impact > 0.0, "missing gate impact on side {side}");
                assert!(
                    contact.speed + 0.2 < free.speed,
                    "contact should cost speed: free={} contact={} side={side}",
                    free.speed,
                    contact.speed
                );
                assert!(!contact.out(), "gate contact must not cause a fall");
            }
        });
    });
}

#[test]
fn shoulder_can_cut_inside_while_both_skis_clear_the_gate() {
    Track::Streif.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            for side in [-1., 1.] {
                let x = gate.x + side * (gate.half - 0.535);
                let mut r = Rider {
                    s: gate.s - 0.01,
                    x,
                    speed: 40.,
                    lean: side,
                    time: 4.,
                    ..Rider::new(x)
                };
                let hit = crate::race::ski_gate_contact(&r, &gate, side);
                assert!(hit.strength > 0.8 && hit.lower == 0. && hit.lateral * side > 0.);
                // Gleiche Rillen und gleiche Schneehöhe. Nur die Stange ist
                // im Kontrolllauf schon passiert.
                let mut clean = Rider { next_gate: 1, ..r };
                let turn = Input {
                    steer: side,
                    ..Input::default()
                };
                r.step(turn);
                clean.step(turn);
                assert_eq!(r.next_gate, 1);
                assert_eq!(r.penalty, 0.);
                assert!(!r.out());
                assert_eq!(
                    (r.speed, r.vx, r.lean, r.impact),
                    (clean.speed, clean.vx, clean.lean, clean.impact)
                );
            }
        })
    });
}

#[test]
fn ski_gate_miss_is_counted_when_the_whole_skier_passes_outside() {
    Track::Streif.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            let missed = cross_first_gate(gate.x + gate.half + 2.0, 42.0, 0.02);
            assert_eq!(missed.next_gate, 1);
            assert_eq!(missed.missed, 1);
            assert_eq!(missed.penalty, 2.0);
        });
    });
}

#[test]
fn ski_gate_contact_and_crossing_use_interpolation_at_high_speed() {
    Track::Streif.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            let speed = 55.0;
            // Der Schritt legt mehr als die Distanz zum Tor zurück, sodass es
            // innerhalb eines Simulationsschritts überquert wird.
            let distance = speed * STEP * 0.7;
            let near_pole = gate.half - 0.223 - 0.01;
            let crossed = cross_first_gate(gate.x + near_pole, speed, distance);

            assert_eq!(crossed.next_gate, 1);
            assert_eq!(crossed.missed, 0);
            assert_eq!(crossed.penalty, 0.0);
            assert!(crossed.impact > 0.0);
            assert!(crossed.speed < speed - 0.2);
        });
    });
}

#[test]
fn rodel_gate_scoring_remains_based_on_rider_center() {
    Track::Streif.during(|| {
        Sport::Rodel.during(|| {
            let gate = gates()[0];
            let legal = cross_first_gate(gate.x + gate.half - 0.01, 42.0, 0.02);
            assert_eq!(legal.next_gate, 1);
            assert_eq!(legal.missed, 0);
            assert_eq!(legal.penalty, 0.0);

            let missed = cross_first_gate(gate.x + gate.half + 0.01, 42.0, 0.02);
            assert_eq!(missed.next_gate, 1);
            assert_eq!(missed.missed, 1);
            assert_eq!(missed.penalty, 2.0);
        });
    });
}

#[test]
fn slalom_contact_only_occurs_at_the_visible_pair_of_poles() {
    Track::Schladming.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            let contact = |x: f32, lean: f32| {
                let mut view = View::new();
                let mut rider = Rider {
                    s: gate.s - 1.0,
                    speed: 13.,
                    x,
                    lean,
                    ..Rider::new(x)
                };
                view.gates(&[(0, rider)], 0.);
                rider.s = gate.s - 0.58;
                rider.time = 0.03;
                view.gates(&[(0, rider)], rider.time);
                view.gate_reaction(0)
            };
            for side in [-1., 1.] {
                let pole = gate.x + gate.half * side;
                let hit = contact(pole - side * 0.57, side);
                assert_eq!(hit.0, side);
                assert!(hit.1 > 0.9);
                assert_eq!(contact(pole + side * 1.42, 0.), (0., 0.));
            }
        })
    });
}

#[test]
fn ski_gate_view_reacts_then_damps_and_resets() {
    Track::Streif.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            let mut view = View::new();
            let x = gate.x + gate.half - 0.223 - 0.01;
            let mut rider = Rider {
                s: gate.s - 0.8,
                x,
                speed: 42.0,
                ..Rider::new(x)
            };
            view.gates(&[(0, rider)], 0.0);

            rider.s = gate.s - 0.2;
            rider.time = STEP;
            view.gates(&[(0, rider)], 0.05);
            let hit = view.gate_reaction(0);
            assert!(hit.1 > 0.0, "expected a visible gate reaction");
            assert_eq!(hit.0, 1.0, "the skier contacts the right hand pole");

            view.gates(&[(0, rider)], 0.15);
            let damped = view.gate_reaction(0);
            assert!(damped.1 > 0.0 && damped.1 < hit.1);

            view.reset_gates();
            assert_eq!(view.gate_reaction(0), (0.0, 0.0));

            Sport::Rodel.during(|| {
                let mut rodel_view = View::new();
                let mut rodel = rider;
                rodel.s = gate.s - 0.8;
                rodel.time = 0.0;
                rodel_view.gates(&[(0, rodel)], 0.0);
                rodel.s = gate.s - 0.2;
                rodel.time = STEP;
                rodel_view.gates(&[(0, rodel)], 0.05);
                assert_eq!(rodel_view.gate_reaction(0), (0.0, 0.0));
            });
        });
    });
}

#[test]
fn schladming_ski_tips_inside_at_gate_line_stay_legal_after_late_drift() {
    Track::Schladming.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            for side in [-1.0, 1.0] {
                let x = gate.x + side * (gate.half - 0.24);
                let mut r = Rider {
                    s: gate.s - 1.6,
                    speed: 13.,
                    time: 4.,
                    ..Rider::new(x)
                };
                while r.s < gate.s - 0.5 {
                    r.step(Input::default());
                }
                // Beide Spitzen sind schon durch. Erst jetzt querstellen und hinausdriften.
                assert_eq!(r.tips_inside, [Some(true); 2]);
                r.vx = 5.5 * side;
                r.lean = 0.9 * side;
                r.brake = 0.9;
                while r.s < gate.s {
                    r.step(Input {
                        steer: side,
                        brake: true,
                        ..Input::default()
                    });
                }
                assert!((r.x - gate.x).abs() + crate::rodel::schi::tracks(&r).0 > gate.half);
                assert!(
                    r.impact > 0.,
                    "Die Stange gibt beim Querstellen Gegendruck."
                );
                for _ in 0..100 {
                    r.step(Input {
                        steer: side,
                        brake: true,
                        ..Input::default()
                    });
                    if r.s > gate.s + 1.6 {
                        break;
                    }
                }
                assert!(r.s > gate.s + 1.6, "side={side}");
                assert_eq!((r.next_gate, r.missed, r.penalty), (1, 0, 0.));
            }
        })
    });
}

#[test]
fn schladming_ski_tip_outside_at_gate_line_counts_once_even_if_rider_returns_inside() {
    Track::Schladming.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            for side in [-1.0, 1.0] {
                let x = gate.x + side * (gate.half - 0.105);
                let mut r = Rider {
                    s: gate.s - 1.6,
                    x,
                    speed: 13.,
                    time: 4.,
                    ..Rider::new(x)
                };
                while r.s < gate.s - 0.5 {
                    r.step(Input::default());
                }
                r.vx = -5.5 * side;
                r.lean = -0.5 * side;
                while r.s < gate.s {
                    r.step(Input {
                        steer: -side,
                        ..Input::default()
                    });
                }
                assert!((r.x - gate.x).abs() + crate::rodel::schi::tracks(&r).0 < gate.half);
                for _ in 0..100 {
                    r.step(Input {
                        steer: -side,
                        ..Input::default()
                    });
                    if r.s > gate.s + 1.6 {
                        break;
                    }
                }
                assert!(r.s > gate.s + 1.6, "side={side}");
                assert_eq!((r.next_gate, r.missed, r.penalty), (1, 1, 2.));
            }
        })
    });
}

#[test]
fn schladming_second_tip_is_scored_separately_during_a_skid() {
    Track::Schladming.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            for side in [-1., 1.] {
                // Quer zum Hang erreicht die erste Spitze die Torlinie rund
                // einen halben Meter vor der zweiten. Nur die erste ist innen.
                let x = gate.x + side * (gate.half - 1.35);
                let mut r = Rider {
                    s: gate.s - 1.6,
                    speed: 13.,
                    time: 4.,
                    lean: side,
                    brake: 1.,
                    vx: 2.4 * side,
                    ..Rider::new(x)
                };
                let mut first_through = false;
                for _ in 0..40 {
                    r.step(Input {
                        steer: side,
                        brake: true,
                        ..Input::default()
                    });
                    if r.next_gate > 0 {
                        break;
                    }
                    if r.tips_inside.contains(&Some(true)) && r.tips_inside.contains(&None) {
                        assert_eq!((r.missed, r.penalty), (0, 0.));
                        first_through = true;
                    }
                }
                assert!(
                    first_through,
                    "Erste Spitze innen, zweite noch vor dem Tor, side={side}"
                );
                assert_eq!(
                    (r.next_gate, r.missed, r.penalty),
                    (1, 1, 2.),
                    "side={side}"
                );
                assert_eq!(r.tips_inside, [None; 2]);
            }
        });
    });
}

#[test]
fn ski_gate_miss_is_counted_once_when_starting_right_at_a_pole() {
    Track::Schladming.during(|| {
        Sport::Schi.during(|| {
            let gate = gates()[0];
            for side in [-1.0, 1.0] {
                let x = gate.x + side * (gate.half - 0.10);
                let mut r = Rider {
                    s: gate.s - 0.03,
                    x,
                    speed: 13.,
                    time: 4.,
                    ..Rider::new(x)
                };
                for _ in 0..30 {
                    r.step(Input::default());
                    if r.s > gate.s + 1.6 {
                        break;
                    }
                }
                assert!(r.s > gate.s + 1.6, "side={side}");
                assert_eq!((r.next_gate, r.missed, r.penalty), (1, 1, 2.));
            }
        })
    });
}

#[test]
fn streif_drift_can_clear_the_gate_with_both_bindings() {
    Track::Streif.during(|| {
        Sport::Schi.during(|| {
            let g = gates()[0];
            for side in [-1., 1.] {
                // Schaufeln schon nach außen gedreht, die Spur geht durchs Tor.
                let mut r = Rider {
                    s: g.s - 2.,
                    speed: 40.,
                    time: 4.,
                    lean: side,
                    brake: 1.,
                    ..Rider::new(g.x + side * (g.half - 0.48))
                };
                let input = Input {
                    steer: side,
                    brake: true,
                    ..Input::default()
                };
                let mut tip_outside = false;
                for _ in 0..14 {
                    r.step(input);
                    tip_outside |= r.tips_inside.contains(&Some(false));
                }
                assert!(tip_outside && r.s > g.s + 1.6);
                assert_eq!(
                    (r.next_gate, r.missed, r.penalty),
                    (1, 0, 0.),
                    "side={side}"
                );
                assert_eq!(r.tips_inside, [None; 2]);
            }
        });
    });
}

#[test]
fn downhill_graze_is_decided_at_the_line_even_at_high_speed() {
    Sport::Schi.during(|| {
        for track in crate::course::ALL {
            track.during(|| {
                let g = gates()[0];
                for side in [-1., 1.] {
                    // Die äußere Spitze war draußen. Die Bindung wechselt
                    // erst nach der Torlinie in die Kontaktzone oder aus ihr heraus.
                    for (gap, vx, missed) in [(0.11, 6., 0), (0.07, -6., 1)] {
                        let mut r = Rider {
                            s: g.s - 0.02,
                            speed: 42.,
                            time: 4.,
                            vx: side * vx,
                            tips_inside: [Some(side > 0.), Some(side < 0.)],
                            ..Rider::new(g.x + side * (g.half - gap))
                        };
                        r.step(Input::default());
                        assert_eq!(
                            (r.next_gate, r.missed),
                            (1, missed),
                            "{track:?} side={side} gap={gap}"
                        );
                        assert_eq!(r.penalty, 2. * missed as f32);
                        if missed == 0 {
                            assert!(r.impact > 0. && !r.out());
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn streif_distinguishes_a_graze_from_straddling_each_inside_pole() {
    Track::Streif.during(|| {
        Sport::Schi.during(|| {
            for (i, g) in gates().iter().enumerate() {
                for side in [-1., 1.] {
                    // Bei gerader Fahrt liegt die Bindung 16,8 cm neben der Mitte.
                    for (gap, missed) in [(0.12, 0), (0.04, 1)] {
                        let mut r = Rider {
                            next_gate: i,
                            s: g.s - 0.15,
                            speed: 36.,
                            time: 4.,
                            ..Rider::new(g.x + side * (g.half - gap))
                        };
                        for _ in 0..12 {
                            r.step(Input::default());
                        }
                        assert_eq!(
                            (r.next_gate, r.missed, r.penalty),
                            (i + 1, missed, 2. * missed as f32),
                            "Tor {} side={side} gap={gap}",
                            i + 1
                        );
                    }
                }
            }
        });
    });
}
