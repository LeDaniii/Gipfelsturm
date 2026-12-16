use super::*;
use crate::{game::Game, ui::Canvas};
use glam::vec2;

fn jump(hill: Hill, seed: u32, controlled: bool, tele: bool) -> Run {
    let mut r = Run::new(hill, seed, 0);
    for _ in 0..3600 {
        if controlled && r.stage == Stage::Inrun && r.s >= -2.5 {
            r.trigger();
        }
        if tele && r.stage == Stage::Air && r.eta < 0.31 {
            r.trigger();
        }
        r.step(Input {
            tuck: controlled,
            steer: if controlled { r.correction() } else { 0. },
            ..Default::default()
        });
        if r.stage == Stage::Done {
            return r;
        }
    }
    panic!("kein Auslauf");
}

#[test]
fn profiles_and_markers_agree() {
    for h in [Hill::Bergisel, Hill::Kulm] {
        assert_eq!(h.y(0.), 0.);
        assert!(h.landing(0.) < -2.);
        let mut last = 0.;
        for d in (1..=h.hs() as usize + 20).map(|d| d as f32) {
            let x = h.at(d);
            assert!(x > last && (h.distance(x) - d).abs() < 0.01);
            last = x;
        }
    }
}

#[test]
fn flight_and_timing() {
    for h in [Hill::Bergisel, Hill::Kulm] {
        for seed in 0..32 {
            let ideal = jump(h, seed, true, true);
            let bad = jump(h, seed, false, false);
            let parallel = jump(h, seed, true, false);
            let a = ideal.result;
            assert!(a.meters > h.k() && a.meters < h.hs() + 19., "{a:?}");
            assert!(a.telemark && !a.crash && a.points > bad.result.points);
            assert!(a.speed > bad.result.speed && a.meters > bad.result.meters + 25.);
            assert_eq!(a.meters, parallel.result.meters);
            assert!(a.style > parallel.result.style + 6.);
            assert!(ideal.s < h.end() && ideal.speed < 0.2);
        }
    }
}

#[test]
fn major_imbalance_loses_the_jump() {
    let mut r = Run::new(Hill::Kulm, 5, 0);
    for _ in 0..3000 {
        if r.s >= -2.6 {
            r.trigger();
        }
        r.step(Input {
            steer: 1.,
            tuck: true,
            ..Default::default()
        });
        if r.stage == Stage::Out {
            break;
        }
    }
    assert!(r.result.crash);
    assert_eq!(r.result.points, 0.);
}

#[test]
fn menu_keyboard_and_restart() {
    let mut g = Game::new(false);
    let mut c = Canvas::new(1440, 810);
    g.draw(&mut c);
    g.mouse(vec2(530., 60.));
    g.click();
    g.key(Key::ArrowRight, None);
    g.draw(&mut c);
    assert_eq!(active(), Some(Hill::Kulm));
    g.key(Key::Enter, None);
    g.update(3., Input::default());
    g.focus_lost();
    assert_eq!(g.jumping.as_ref().unwrap().page, Page::Pause);
    g.key(Key::KeyR, None);
    let j = g.jumping.as_ref().unwrap();
    assert_eq!(j.run.stage, Stage::Gate);
    assert_eq!(j.hill, Hill::Kulm);
    g.key(Key::Escape, None);
    g.key(Key::KeyQ, None);
    g.key(Key::Escape, None);
    assert!(g.jumping.is_none() && active().is_none());
}

#[test]
fn lancup_two_rounds_and_revanche() {
    let mut host = Jump::new("Gastgeber", Look::default(), false);
    let mut guest = Jump::new("Gast", Look::default(), false);
    host.key(Key::Digit2, None);
    host.key(Key::KeyH, None);
    assert_eq!(host.page, Page::Lobby, "{}", host.notice);
    guest.key(Key::KeyJ, None);
    guest.key(Key::Digit1, Some("127.0.0.1"));
    guest.key(Key::Enter, None);
    let tick = |j: &mut Jump| {
        let r = j.run;
        if r.stage == Stage::Inrun && r.s > -3. || r.stage == Stage::Air && r.eta < 0.33 {
            j.key(Key::Space, None);
        }
        j.update(
            0.05,
            Input {
                steer: r.correction(),
                tuck: true,
                ..Default::default()
            },
            None,
            true,
            0,
        );
    };
    for _ in 0..30 {
        tick(&mut host);
        tick(&mut guest);
    }
    assert_eq!(guest.hill, Hill::Kulm);
    assert_eq!(host.net.as_ref().unwrap().players.len(), 2);
    for round in 0..2 {
        host.key(Key::Enter, None);
        for _ in 0..650 {
            tick(&mut host);
            tick(&mut guest);
            if guest.net.as_ref().unwrap().phase == Phase::Board && guest.round == round {
                break;
            }
        }
        for j in [&host, &guest] {
            let n = j.net.as_ref().unwrap();
            assert_eq!(n.phase, Phase::Board);
            assert_eq!(j.page, Page::Board);
            assert_eq!(j.round, round);
            for p in &n.players {
                assert!(p.results[round].unwrap().meters > 200.);
            }
        }
        assert_eq!(host.seed, guest.seed);
        assert_eq!(host.run.wind, guest.run.wind);
    }
    host.key(Key::Enter, None);
    for _ in 0..12 {
        tick(&mut host);
        tick(&mut guest);
    }
    assert_eq!(guest.round, 0);
    assert_eq!(guest.page, Page::Run);
    assert!(guest
        .net
        .as_ref()
        .unwrap()
        .players
        .iter()
        .all(|p| p.results == [None; 2]));
}
