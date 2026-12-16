use super::*;
use super::{net::Phase, session::Page};
use crate::{game::Game, hochfilzen::pose, look::Look, race::Input, ui::Canvas};
use winit::keyboard::KeyCode as Key;

#[test]
fn continuous_trails_meet_at_the_stadium() {
    let (a, t) = pose(0., false, 0.);
    for (length, penalty) in [(LAP, false), (PENALTY, true)] {
        let (b, u) = pose(length, penalty, 0.);
        assert!(a.distance(b) < 0.01 && t.dot(u) > 0.999);
        for i in 0..length as usize {
            let s = i as f32;
            let (p, v) = pose(s, penalty, 0.);
            let (q, w) = pose(s + 1., penalty, 0.);
            assert!((0.94..1.06).contains(&p.distance(q)) && v.dot(w) > 0.95);
            assert!(grade(s, penalty).abs() < 0.20);
        }
    }
}

fn first_leg(mut input: impl FnMut(usize, &Runner) -> Controls) -> Runner {
    let mut r = Runner::new(0, 1);
    for i in 0..36000 {
        let ctrl = input(i, &r);
        r.step(STEP, ctrl);
        if r.state == STOP {
            return r;
        }
    }
    panic!("Stadion nicht erreicht");
}
#[test]
fn timing_and_energy_matter() {
    let glide = first_leg(|_, _| Controls::default());
    let regular = first_leg(|i, _| Controls {
        push: (i / 60) as u16,
        right_push: (i / 60) % 2 == 1,
        pole: true,
        ..Controls::default()
    });
    let spam = first_leg(|i, _| Controls {
        push: (i / 9) as u16,
        right_push: (i / 9) % 2 == 1,
        pole: true,
        ..Controls::default()
    });
    let hard = first_leg(|i, r| Controls {
        push: (i / 60) as u16,
        right_push: (i / 60) % 2 == 1,
        pole: true,
        sprint: r.s > LAP - 110.,
        ..Controls::default()
    });
    let tucked = first_leg(|i, r| Controls {
        push: (i / 60) as u16,
        right_push: (i / 60) % 2 == 1,
        pole: true,
        tuck: grade(r.s, false) < -0.035,
        ..Controls::default()
    });
    eprintln!("700m gleiten {:.2}, hektisch {:.2}, Rhythmus {:.2}, Sprint {:.2}, Hocke {:.2}, Puls {:.1}/{:.1}",glide.time,spam.time,regular.time,hard.time,tucked.time,glide.pulse,hard.pulse);
    assert!(
        regular.time < glide.time * 0.68 && regular.time < spam.time && hard.time < regular.time
    );
    assert!(
        hard.energy < regular.energy
            && hard.pulse > regular.pulse
            && hard.window() < regular.window()
    );
    assert!(tucked.time < regular.time);
    let mut r = hard;
    for _ in 0..340 {
        r.step(STEP, Controls::default());
    }
    assert!(r.window() > hard.window() && r.pulse < hard.pulse);
}

#[test]
fn each_missed_beat_adds_an_actual_loop_and_a_held_key_does_not_repeat() {
    let mut r = Runner::new(0, 1);
    r.s = LAP - 0.01;
    r.speed = 11.;
    let mut c = Controls::default();
    r.step(STEP, c);
    while r.state == SKATE || r.changing() {
        r.step(STEP, c);
    }
    for i in 0..5 {
        for _ in 0..26 {
            r.step(STEP, c);
        }
        assert_eq!(r.attempts, i);
        c.tap += 1;
        c.tap_time = r.time;
        r.step(STEP, c);
        assert_eq!(r.loops, i + 1);
    }
    for _ in 0..210 {
        r.step(STEP, c);
    }
    assert_eq!(r.state, EXIT);
    for _ in 0..1800 {
        if r.state != EXIT {
            break;
        }
        r.step(STEP, c);
    }
    assert_eq!(r.state, EXTRA);
    let mut distance = 0.;
    let mut turns = 0;
    while r.state == EXTRA {
        let last = r.loops;
        r.step(STEP, c);
        distance += r.speed * STEP;
        if r.loops != last {
            turns += 1;
        }
        assert!(distance < 406.);
    }
    assert_eq!(turns, 5);
    assert!((distance - PENALTY * 5.).abs() < 1.);
    assert_eq!((r.state, r.lap, r.misses()), (SKATE, 1, 5));
}

#[test]
fn game_menu_pause_keyboard_and_two_stops() {
    let mut g = Game::new(false);
    let mut c = Canvas::new(1440, 810);
    g.draw(&mut c);
    g.mouse(glam::vec2(648., 60.));
    assert!(g.clickable());
    g.click();
    assert!(g.biathlon.is_some());
    g.draw(&mut c);
    assert!(active());
    g.key(Key::Enter, None);
    for _ in 0..95 {
        g.update(0.04, Input::default());
    }
    g.focus_lost();
    let last = g.biathlon.as_ref().unwrap().local().runner.time;
    g.update(0.2, Input::default());
    assert_eq!(last, g.biathlon.as_ref().unwrap().local().runner.time);
    g.key(Key::Escape, None);
    for i in 0..12500 {
        let b = g.biathlon.as_ref().unwrap();
        let r = b.local().runner;
        if b.phase == Phase::Results {
            break;
        }
        if r.finished() {
            g.key(Key::Enter, None);
            continue;
        }
        if r.state == STOP && r.beat > CENTRE - 0.025 && !r.complete_set() {
            g.key(Key::Space, None);
        } else if i % 10 == 0 {
            g.key(if i % 20 == 0 { Key::KeyA } else { Key::KeyD }, None);
        }
        g.update(
            0.05,
            Input {
                tuck: true,
                brake: grade(r.s, false) < -0.035,
                ..Input::default()
            },
        );
    }
    let b = g.biathlon.as_ref().unwrap();
    let r = b.local().runner;
    assert!(r.finished() && b.page == Page::Results);
    assert_eq!((r.attempts, r.hits, r.misses(), r.lap), (10, 1023, 0, 2));
    assert!(b
        .field()
        .iter()
        .all(|p| p.runner.finished() && p.runner.attempts == 10));
    assert_eq!(b.best, Some(r.finish));
    g.draw(&mut c);
    g.key(Key::Enter, None);
    assert_eq!(g.biathlon.as_ref().unwrap().phase, Phase::Countdown);
    g.key(Key::Escape, None);
    g.key(Key::KeyQ, None);
    g.key(Key::Escape, None);
    g.draw(&mut c);
    assert!(g.biathlon.is_none() && !active() && !g.done);
}

#[test]
fn all_eight_mats_join_the_trail_and_the_last_lap_stays_straight() {
    let mut stopped = None;
    for id in 0..8 {
        let mut r = Runner::new(id, 8);
        r.s = ENTRY - 0.1;
        r.x = r.lane * 0.69;
        r.speed = 17.;
        let mut prev = r.position(id);
        let mut progress = r.progress();
        for _ in 0..3600 {
            r.step(STEP, Controls::default());
            let now = r.position(id);
            assert!(now.0.distance(prev.0) < 0.20 && now.1.dot(prev.1) > 0.97);
            assert!(r.progress() >= progress);
            progress = r.progress();
            prev = now;
            if r.state == STOP {
                break;
            }
        }
        assert_eq!(r.state, STOP);
        assert_eq!(r.speed, 0.);
        assert_eq!(prev, (crate::hochfilzen::mat(id), glam::Vec3::X));
        assert_eq!(r.time, *stopped.get_or_insert(r.time));
        let c = Controls {
            tap: 1,
            tap_time: r.time,
            ..Controls::default()
        };
        for _ in 0..155 {
            r.step(STEP, c);
        }
        assert!(r.changing() && r.attempts == 0 && r.beat == 0.);
        for loops in [0, 1] {
            let mut out = r;
            out.attempts = 5;
            out.hits = if loops == 0 { 31 } else { 30 };
            out.loops = loops;
            out.cycle_start = out.time;
            let mut prev = out.position(id);
            let mut progress = out.progress();
            for _ in 0..2000 {
                out.step(STEP, Controls { pole: true, ..c });
                let now = out.position(id);
                assert!(now.0.distance(prev.0) < 0.2 && now.1.dot(prev.1) > 0.97);
                assert!(out.progress() >= progress);
                progress = out.progress();
                prev = now;
                if matches!(out.state, SKATE | EXTRA) {
                    break;
                }
            }
            assert_eq!(out.state, if loops == 0 { SKATE } else { EXTRA });
            assert!(prev.0.z.abs() < 0.005 && prev.1.dot(glam::Vec3::NEG_Z) > 0.99);
        }
        let mut last = Runner::new(id, 8);
        last.lap = 2;
        last.s = ENTRY;
        last.speed = 17.;
        while !last.finished() {
            assert_eq!(last.state, SKATE);
            assert_eq!(last.position(id), pose(last.s, false, last.x));
            last.step(STEP, Controls::default());
        }
    }
}

#[test]
fn poses_stay_finite_during_both_changes_with_a_full_field() {
    let mut b = Biathlon::new("Nora", Look::default(), false);
    b.count = 7;
    b.race();
    b.phase = Phase::Racing;
    b.countdown = 0.;
    let mut v = crate::view::View::new();
    let mut c = Canvas::new(1440, 810);
    for lap in [0, 1] {
        for (i, t) in [0., 0.35, 0.65, 0.87, 1.3, 1.7, 2.1, 2.6, 3.0]
            .into_iter()
            .enumerate()
        {
            for p in &mut b.players {
                let r = &mut p.runner;
                r.state = STOP;
                r.s = LAP;
                r.lap = lap;
                r.time = 90. + t;
                r.since = 90.;
                r.cycle_start = 91.6;
                r.attempts = 5 * lap + if t >= 1.6 { 5 } else { 0 };
            }
            b.near = i % 2 == 0;
            b.draw(&mut c, &mut v, false);
            assert!(v.scene.vp.is_finite() && v.scene.inv.is_finite());
            assert!(v.mesh.v.len() < crate::geometry::MAX_DYNAMIC_VERTICES);
            assert!(v.mesh.i.len() < crate::geometry::MAX_DYNAMIC_INDICES);
            assert!(v.mesh.v.iter().all(|p| p.p.is_finite() && p.n.is_finite()));
        }
    }
}

#[test]
fn enter_keeps_guests_connected_while_the_host_decides() {
    let mut b = Biathlon::new("Gast", Look::default(), false);
    b.net = Some(net::Session::join("Gast", Look::default(), "127.0.0.1").unwrap());
    b.buttons
        .push((glam::Vec2::ZERO, glam::Vec2::ONE, Key::Escape));
    for page in [Page::Lobby, Page::Results] {
        b.page = page;
        for key in [Key::Enter, Key::NumpadEnter, Key::KeyR] {
            b.key(key, None);
            assert!(b.net.is_some() && b.page == page);
        }
    }
    b.key(Key::Escape, None);
    assert!(b.net.is_none() && b.page == Page::Home);
}

#[test]
fn eight_athletes_fit_the_render_buffers() {
    let mut b = Biathlon::new("Mira", Look::default(), false);
    b.count = 7;
    b.race();
    let mut v = crate::view::View::new();
    let mut c = Canvas::new(1366, 768);
    for reduced in [false, true] {
        b.draw(&mut c, &mut v, reduced);
        assert!(v.mesh.v.len() < crate::geometry::MAX_DYNAMIC_VERTICES);
        assert!(v.mesh.i.len() + v.mesh.translucent.len() < crate::geometry::MAX_DYNAMIC_INDICES);
        assert!(v.mesh.v.iter().all(|p| p.p.is_finite() && p.n.is_finite()));
        assert!(c.v.len() < 130000);
    }
}

#[test]
fn quiet_and_active_sounds_are_distinct() {
    use crate::audio::{Audio, MusicScene};
    let mut r = Runner::new(0, 1);
    let mut audio = Audio::offline();
    let mut render = Audio::record_effects();
    let mut samples = Vec::new();
    r.state = STOP;
    r.time = 100.;
    for attempt in 1..=5 {
        let prev = r;
        r.attempts = attempt;
        r.hits |= 1 << (attempt - 1);
        audio.nordic(0, &r, &prev, true, false, 0, MusicScene::Race);
        render(&audio, &mut samples);
    }
    assert!(samples.iter().any(|s| s.unsigned_abs() > 70));
    samples.clear();
    audio.nordic(0, &r, &r, true, true, 0, MusicScene::Race);
    for _ in 0..16 {
        render(&audio, &mut samples);
    }
    assert!(samples.iter().rev().take(200).all(|s| s.unsigned_abs() < 5));
}
