use super::*;

#[test]
fn slalom_selection_switches_between_seven_races_and_downhill() {
    Sport::Rodel.during(|| {
        Track::Lauberhorn.during(|| {
            let mut game = Game::new(false);
            game.key(Key::KeyL, None);
            game.key(Key::KeyL, None);
            assert!(game.page == Page::Courses);
            for t in course::SLALOMS {
                assert_eq!(game.active_course(), t);
                assert_eq!(Track::from_id(t as u8), Some(t));
                game.key(Key::Enter, None);
                assert_eq!(game.track, t);
                game.key(Key::KeyT, None);
                game.key(Key::ArrowDown, None);
            }
            assert_eq!(game.active_course(), Track::Schladming);
            game.key(Key::KeyL, None);
            assert_eq!(game.active_course(), Track::Lauberhorn);
            game.key(Key::KeyL, None);
            assert_eq!(game.active_course(), Track::Flachau);
            game.key(Key::Enter, None);
            game.key(Key::KeyW, None);
            assert!(game.page == Page::Cup && game.active_course().is_slalom());
        });
    });
}

#[test]
fn slalom_cup_plays_fourteen_runs_from_the_keyboard() {
    Sport::Rodel.during(|| {
        Track::Streif.during(|| {
            let mut game = Game::new(false);
            let mut canvas = Canvas::new(1440, 810);
            game.key(Key::KeyL, None);
            game.key(Key::KeyK, None);
            game.extra(Extra::Count(3));
            game.key(Key::KeyW, None);
            let mut enter = |game: &mut Game| {
                game.draw(&mut canvas);
                game.key(Key::Enter, None);
            };
            enter(&mut game);
            for (i, t) in course::SLALOMS.into_iter().enumerate() {
                for run in 0..2 {
                    assert_eq!(game.active_course(), t);
                    enter(&mut game);
                    assert_eq!(course::second_run(), run == 1);
                    let mut saw_runout = false;
                    for _ in 0..3600 {
                        let input = game.active_setup().during(|| autopilot(&game.r));
                        game.update(0.05, input);
                        saw_runout |= game.view.runout.is_some();
                        if game.phase == Phase::Results && game.view.runout.is_none() {
                            break;
                        }
                    }
                    assert_eq!(game.phase, Phase::Results);
                    assert!(saw_runout, "{t:?} Lauf {} ohne Auslauf", run + 1);
                    assert!(game.view.runout.is_none());
                    let cup = game.session.as_ref().unwrap().cup.as_ref().unwrap();
                    assert_eq!(cup.done, i * 2 + run + 1);
                    assert!(cup.slalom());
                    assert!(game.r.finished(), "{t:?} {run} {:?}", game.r);
                    if run == 1 {
                        let f = &cup.field[0];
                        assert_eq!(
                            cup.race_time(0, i),
                            Some(f.times[2 * i] + f.times[2 * i + 1])
                        );
                    }
                    if !cup.finished() {
                        enter(&mut game);
                    }
                }
            }
            assert!(game.awards().is_some());
            game.key(Key::Escape, None);
            assert!(!course::second_run());
        })
    });
}

#[test]
fn schladming_miss_belongs_only_to_the_gate_that_was_missed() {
    Track::Streif.during(|| {
        Sport::Rodel.during(|| {
            let mut game = Game::new(false);
            game.key(Key::KeyL, None);
            game.act(Act::Solo);
            game.phase = Phase::Racing;
            let gates = Track::Schladming.info().gates;
            game.r.s = gates[0].s - 0.02;
            game.r.time = 3.;
            game.r.speed = 13.;
            game.r.x = gates[0].x + gates[0].half - 0.10;
            game.update(STEP, Input::default());
            assert_eq!(game.r.missed, 1);
            assert!(game.ttl > 0. && game.feedback.contains("TOR 01 VERPASST"));

            game.r.s = gates[1].s - 0.02;
            game.r.x = gates[1].x;
            game.update(STEP, Input::default());
            assert_eq!(game.r.next_gate, 2);
            assert_eq!((game.r.missed, game.r.penalty), (1, 2.));
            assert_eq!(game.ttl, 0.);
        });
    });
}

#[test]
fn schladming_time_trial_from_home() {
    Sport::Schi.during(|| {
        Track::Streif.during(|| {
            assert!(!course::ALL.contains(&Track::Schladming));
            assert_eq!(Track::from_id(12), Some(Track::Schladming));
            assert_eq!(Track::Schladming.info().length, 596.);
            assert_eq!(Track::Schladming.info().gates.len(), 65);

            let mut game = Game::new(false);
            game.key(Key::KeyL, None);
            assert_eq!(game.track, Track::Schladming);
            assert_eq!(game.sport, Sport::Schi);

            game.draw(&mut Canvas::new(1440, 810));
            game.key(Key::Enter, None);
            assert_eq!(game.phase, Phase::Countdown);
            for _ in 0..7000 {
                game.update(0.04, game.active_setup().during(|| autopilot(&game.r)));
                if game.page == Page::Results {
                    break;
                }
            }
            assert!(game.r.finished());
            assert!(game.r.missed <= 3, "{} Tore verpasst", game.r.missed);
            let finish = game.r;
            let mut canvas = Canvas::new(1440, 810);
            for _ in 0..3 {
                game.update(0.125, Input::default());
                game.draw(&mut canvas);
                assert!(game.view.s > length() && game.view.scene.eye.is_finite());
                assert!(game.buttons.is_empty());
                assert_eq!(game.r, finish);
            }
            game.key(Key::Enter, None);
            assert!(game.page == Page::Results && game.view.runout.is_none());
            let best = game
                .records
                .best(&game.name)
                .expect("finished run records a best time");
            assert_eq!(best, finish.result());
            game.key(Key::Escape, None);
            game.act(Act::Sport(Sport::Schi));
            assert_eq!(game.track, Track::Streif);
            assert!(game.records.best(&game.name).is_none());
            game.key(Key::KeyL, None);
            assert_eq!(game.records.best(&game.name), Some(best));
            game.act(Act::Solo);
            let ghost = game
                .records
                .ghost(25.)
                .expect("Slalomgeist nach Streckenwechsel");
            assert!((200.0..355.0).contains(&ghost.s));
        })
    })
}

#[test]
fn slalom_selection_keeps_the_previous_downhill() {
    Sport::Schi.during(|| {
        Track::Lauberhorn.during(|| {
            let mut game = Game::new(false);
            game.key(Key::KeyT, None);
            game.key(Key::KeyL, None);
            assert_eq!(game.active_course(), Track::Schladming);
            game.key(Key::Enter, None);
            assert_eq!(game.track, Track::Schladming);
            game.key(Key::KeyR, None);
            game.key(Key::ArrowRight, None);
            game.key(Key::Enter, None);
            assert_eq!(game.setup.tune.kit.sled, 1);
            game.act(Act::Sport(Sport::Schi));
            assert_eq!(game.track, Track::Lauberhorn);
            assert_eq!(game.setup.tune.kit.sled, 0);
            game.key(Key::KeyL, None);
            assert_eq!(game.setup.tune.kit.sled, 1);
            game.key(Key::KeyS, None);
            assert_eq!(game.sport, Sport::Rodel);
            assert_eq!(game.track, Track::Lauberhorn);
        })
    })
}

#[test]
fn slalom_race_with_seven_computer_skiers() {
    Sport::Rodel.during(|| {
        Track::Streif.during(|| {
            let mut game = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            game.key(Key::KeyL, None);
            game.key(Key::KeyK, None);
            game.extra(Extra::Count(7));
            game.key(Key::Enter, None);
            game.draw(&mut c);
            game.key(Key::Enter, None);
            assert_eq!(game.phase, Phase::Countdown);
            for i in 0..1800 {
                let input = game.active_setup().during(|| autopilot(&game.r));
                game.update(0.04, input);
                if i % 50 == 0 {
                    game.draw(&mut c);
                    let mesh = &game.view.mesh;
                    assert!(mesh.v.len() <= MAX_DYNAMIC_VERTICES);
                    assert!(mesh.i.len() + mesh.translucent.len() <= MAX_DYNAMIC_INDICES);
                }
                if game.page == Page::Results {
                    break;
                }
            }
            assert_eq!(game.phase, Phase::Results);
            let racers = &game.session.as_ref().unwrap().players;
            assert_eq!(racers.len(), 8);
            for racer in racers {
                assert!(racer.rider.finished() && racer.rider.next_gate == 65);
            }
        })
    });
}

#[test]
fn slalom_help_toggles_during_countdown_and_run_without_affecting_riding() {
    Sport::Rodel.during(|| {
        Track::Streif.during(|| {
            let mut game = Game::new(false);
            assert!(game.slalom_help);
            game.key(Key::KeyL, None);
            let mut canvas = Canvas::new(1440, 810);
            game.draw(&mut canvas);
            game.key(Key::Enter, None);
            assert_eq!(game.phase, Phase::Countdown);

            game.key(Key::KeyH, None);
            assert!(!game.slalom_help);
            game.key(Key::KeyH, None);
            assert!(game.slalom_help);
            for _ in 0..95 {
                game.update(0.04, Input::default());
            }
            assert_eq!(game.phase, Phase::Racing);
            let unchanged = game.r;
            game.draw(&mut canvas);
            assert_eq!(game.view.scene.slalom_guide.y, gates()[0].s);
            game.key(Key::KeyC, None);
            game.key(Key::KeyC, None);
            assert!(game.helmet());
            game.draw(&mut canvas);
            assert_eq!(game.view.scene.slalom_guide.y, gates()[0].s);
            assert!(game.view.mesh.v.iter().any(|v| v.kind == 46.));
            game.key(Key::KeyH, None);
            assert!(!game.slalom_help);
            game.draw(&mut canvas);
            assert_eq!(game.view.scene.slalom_guide, glam::Vec4::ZERO);
            assert_eq!(game.r, unchanged);
            game.key(Key::KeyH, None);
            game.preview(21.);
            game.draw(&mut canvas);
            assert_eq!(game.view.scene.slalom_guide.y, gates()[1].s);
        })
    });
}

#[test]
fn slalom_help_key_has_no_effect_in_downhill() {
    Sport::Schi.during(|| {
        Track::Lauberhorn.during(|| {
            let mut game = Game::new(false);
            game.act(Act::Solo);
            assert!(game.slalom_help);
            game.key(Key::KeyH, None);
            assert!(game.slalom_help);
        })
    });
}

#[test]
fn slalom_camera_and_motion_follow_speed() {
    Sport::Schi.during(|| {
        Track::Schladming.during(|| {
            let mut v = View::new();
            let mut r = Rider {
                s: 310.,
                ..Rider::new(0.)
            };
            let base = track(r.s, 0.);
            // Die Länge der zweiten Projektionszeile ist der Kehrwert des
            // Tangens des halben vertikalen Bildwinkels, unabhängig vom Gefälle.
            let focal = |v: &View| v.scene.vp.row(1).truncate().length();
            for near in [false, true] {
                r.speed = 0.;
                v.camera(&r, 0., 16. / 9., Camera::Race { near });
                let standing = (focal(&v), v.scene.eye.truncate().distance(base));
                assert_eq!(v.scene.shutter, glam::Vec4::ZERO);
                r.speed = 13.5;
                v.camera(&r, 1., 16. / 9., Camera::Race { near });
                assert!(focal(&v) < standing.0 * 0.9);
                assert!(v.scene.eye.truncate().distance(base) < standing.1);
                assert!(v.scene.shutter.truncate().dot(frame(r.s).forward()) > 0.);
                assert!(v.scene.shutter.w > 0.8);
            }
            for cam in [
                Camera::Start(0.5),
                Camera::Rider,
                Camera::Sled,
                Camera::Flyover(2.),
                Camera::Podium(0),
            ] {
                v.camera(&r, 1., 16. / 9., cam);
                assert_eq!(v.scene.shutter, glam::Vec4::ZERO);
            }
        })
    });
}

#[test]
fn slalom_pause_preserves_camera_and_stops_motion_blur() {
    Sport::Rodel.during(|| {
        Track::Streif.during(|| {
            let mut game = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            game.key(Key::KeyL, None);
            game.act(Act::Solo);
            game.preview(311.);
            game.draw(&mut c);
            let before = game.r;
            let camera = game.view.scene.vp;
            assert!(game.view.scene.shutter.w > 0.);
            game.key(Key::Escape, None);
            game.draw(&mut c);
            assert!(game.page == Page::Pause);
            assert_eq!(game.view.scene.shutter, glam::Vec4::ZERO);
            assert_eq!(game.view.scene.vp, camera);
            assert_eq!(game.r, before);
        })
    });
}

fn schladming_shift_run(speed: f32, time: f32, duration: f32, input: Input) -> Rider {
    let mut rider = Rider {
        s: 120.,
        speed,
        time,
        next_gate: 12,
        ..Rider::new(0.)
    };
    for _ in 0..(duration / STEP).round() as usize {
        rider.step(input);
    }
    rider
}

#[test]
fn schladming_shift_boosts_low_speed_straight_skiing() {
    Sport::Schi.during(|| {
        Track::Schladming.during(|| {
            for speed in [5., 8.] {
                let shifted = schladming_shift_run(
                    speed,
                    10.,
                    0.72,
                    Input {
                        press: true,
                        ..Input::default()
                    },
                );
                let straight = schladming_shift_run(speed, 10., 0.72, Input::default());
                assert!(
                    shifted.speed > straight.speed + 0.5,
                    "Shift bei {speed} m/s"
                );
                assert!(shifted.s > straight.s, "Shift bei {speed} m/s");
                assert_eq!(shifted.flex(), 0.);
            }
        })
    });
}

#[test]
fn schladming_shift_adds_no_speed_during_braking_turns_or_start_pushes() {
    Sport::Schi.during(|| {
        Track::Schladming.during(|| {
            let cases = [
                (16., 10., 0.35, Input::default()),
                (
                    8.,
                    10.,
                    0.6,
                    Input {
                        brake: true,
                        ..Input::default()
                    },
                ),
                (
                    8.,
                    10.,
                    0.6,
                    Input {
                        steer: 1.,
                        ..Input::default()
                    },
                ),
                (5., 0.9, 0.35, Input::default()),
            ];
            for (speed, time, duration, input) in cases {
                let shifted = schladming_shift_run(
                    speed,
                    time,
                    duration,
                    Input {
                        press: true,
                        ..input
                    },
                );
                let straight = schladming_shift_run(speed, time, duration, input);
                assert_eq!(shifted, straight);
            }
        })
    });
}

#[test]
fn schladming_shift_releases_immediately_and_w_resumes() {
    Sport::Schi.during(|| {
        Track::Schladming.during(|| {
            let both = Input {
                press: true,
                tuck: true,
                ..Input::default()
            };
            let r = schladming_shift_run(5., 10., 0.18, both);
            assert_eq!(r.shift, 1.);
            assert!(r.tuck < 0.25);
            for stop in [
                Input::default(),
                Input { steer: -1., ..both },
                Input {
                    brake: true,
                    ..both
                },
            ] {
                let mut moving = r;
                let mut coasting = Rider { shift: 0., ..r };
                moving.step(stop);
                coasting.step(stop);
                assert_eq!(moving.speed, coasting.speed);
                assert!(moving.shift < r.shift);
            }
            let mut airborne = Rider { air: 0.5, ..r };
            let mut free = airborne;
            airborne.step(both);
            free.step(Input {
                press: false,
                ..both
            });
            assert_eq!(airborne, free);
            let fast = schladming_shift_run(12., 10., 0.6, both);
            assert_eq!(fast.shift, 0.);
            assert!(fast.tuck > 0.9);
        })
    });
}

#[test]
fn golden_line_tracks_both_sets_in_every_slalom() {
    Sport::Schi.during(|| {
        let mut canvas = Canvas::new(1024, 576);
        for track in course::SLALOMS {
            track.during(|| {
                let mut game = Game::new(false);
                game.new_run();
                game.phase = Phase::Racing;
                for second in [false, true] {
                    course::set_second_run(second);
                    let gates = gates();
                    let index = gates.iter().position(crate::slalom::closed).unwrap();
                    let gate = &gates[index];
                    game.r.s = gate.s - 6.;
                    game.r.next_gate = index;
                    for camera in [RaceView::Chase, RaceView::Near, RaceView::Helmet] {
                        game.race_view = camera;
                        game.draw(&mut canvas);
                        let scene = game.view.scene;
                        assert_eq!(scene.piste.w, second as u8 as f32);
                        assert_eq!(scene.slalom_guide.y, gate.s);
                        assert!(scene.slalom_guide.w < 0.);
                        game.key(Key::KeyH, None);
                        game.draw(&mut canvas);
                        assert_eq!(game.view.scene.slalom_guide, glam::Vec4::ZERO);
                        game.key(Key::KeyH, None);
                    }
                }
                course::set_second_run(false);
            });
        }
    })
}
