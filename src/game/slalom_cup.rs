use super::worldcup::time;
use super::*;
use crate::cup::{Cup, DNF};

pub(super) fn ranking(c: &mut Canvas, cup: &Cup, x: f32, y: f32, local: &str, race: Option<usize>) {
    let mut order = cup.standings();
    c.label("PL.", x, y, 16., ICE);
    c.label("FAHRER", x + 53., y, 16., ICE);
    if let Some(r) = race {
        order.sort_by_key(|&i| cup.race_time(i, r).unwrap_or(DNF));
        for (off, title) in [
            (342., "LAUF 1"),
            (441., "LAUF 2"),
            (548., "SUMME"),
            (627., "PKT."),
        ] {
            c.right(0, title, x + off, y, 16., ICE);
        }
    } else {
        for r in 0..cup.tracks().len() {
            c.right(
                0,
                &format!("R{}", r + 1),
                x + 251. + 48. * r as f32,
                y,
                16.,
                ICE,
            );
        }
        c.right(0, "GESAMT", x + 627., y, 16., GOLD);
    }
    for (j, i) in order.into_iter().enumerate() {
        let f = &cup.field[i];
        let yy = y + 43. + j as f32 * 44.;
        let me = f.name.eq_ignore_ascii_case(local);
        let rank = match race {
            Some(r) => cup.place(i, r),
            None => (cup.total(i) > 0).then(|| cup.rank(i)),
        };
        c.plate(
            x - 6.,
            yy - 30.,
            652.,
            40.,
            if me { 0x19547e } else { 0x122e48 },
            0.95,
        );
        c.plate(
            x - 6.,
            yy - 30.,
            5.,
            40.,
            if me { FIRE } else { f.look.marker(i as u8) },
            1.,
        );
        c.big(
            &rank.map_or("–".into(), |v| format!("{v:02}")),
            x + 7.,
            yy,
            27.,
            if rank == Some(1) { GOLD } else { WHITE },
        );
        c.fit(
            &f.name,
            x + 53.,
            yy,
            21.,
            if race.is_some() { 183. } else { 154. },
            WHITE,
        );
        if let Some(r) = race {
            let first = f.times[2 * r];
            let second = if first == DNF || first == 0 {
                0
            } else {
                f.times[2 * r + 1]
            };
            let sum = cup.race_time(i, r).unwrap_or(DNF);
            for (off, t) in [(342., first), (441., second), (548., sum)] {
                c.right(
                    0,
                    &time(t),
                    x + off,
                    yy,
                    19.,
                    if t == DNF {
                        FIRE
                    } else if off == 548. {
                        MINT
                    } else {
                        ICE
                    },
                );
            }
            let p = cup.points(i, r);
            c.right(
                0,
                &if p == 0 {
                    "–".into()
                } else {
                    format!("+{p}")
                },
                x + 627.,
                yy,
                20.,
                GOLD,
            );
        } else {
            for r in 0..cup.tracks().len() {
                let p = cup.points(i, r);
                c.right(
                    0,
                    &if p == 0 { "–".into() } else { p.to_string() },
                    x + 251. + 48. * r as f32,
                    yy,
                    18.,
                    if p == 100 { MINT } else { ICE },
                );
            }
            c.right(1, &cup.total(i).to_string(), x + 627., yy, 28., GOLD);
        }
    }
}

pub(super) fn start_list(c: &mut Canvas, cup: &Cup, n: &Session, x: f32, y: f32) {
    let slots = n.start_slots().unwrap_or([None; 8]);
    c.label("STARTREIHENFOLGE    /    1 S ABSTAND", x, y, 17., ICE);
    c.right(0, "LAUF 1", x + 451., y, 16., ICE);
    let mut players: Vec<_> = n.players.iter().collect();
    players.sort_by_key(|p| slots[p.id as usize].unwrap_or(8));
    for (j, p) in players.iter().enumerate() {
        let yy = y + 43. + j as f32 * 44.;
        let start = slots[p.id as usize];
        let first = cup.field[cup.index(&p.name).unwrap()].times[cup.done - 1];
        c.plate(
            x,
            yy - 30.,
            634.,
            40.,
            if p.id == n.me { 0x19547e } else { 0x122e48 },
            0.96,
        );
        c.plate(x, yy - 30., 6., 40., p.look.marker(p.id), 1.);
        c.label(
            &start.map_or("–".into(), |v| format!("{:02}", v + 1)),
            x + 20.,
            yy,
            20.,
            GOLD,
        );
        c.fit(&p.name, x + 72., yy, 21., 245., WHITE);
        c.right(0, &time(first), x + 451., yy, 20., ICE);
        c.right(
            0,
            if start.is_none() {
                "AUS"
            } else if p.editing {
                "RÜSTET"
            } else {
                "BEREIT"
            },
            x + 614.,
            yy,
            16.,
            if start.is_none() {
                FIRE
            } else if p.editing {
                GOLD
            } else {
                MINT
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lan_second_run_sends_the_guests_own_countdown_and_combined_times() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                let (mut host, mut guests) = Session::local_grid(2).unwrap();
                let guest = &mut guests[0];
                let mut cup = Cup {
                    slalom: true,
                    ..Cup::draw()
                };
                for name in ["Mira", "Lukas"] {
                    cup.register(name, Look::default()).unwrap();
                }
                cup.finish([4300, 4100, 0, 0, 0, 0, 0, 0]);
                host.cup_lobby(cup, Tune::default()).unwrap();
                let frame = |host: &mut Session, guest: &mut Session| {
                    host.update(0.05, Input::default());
                    guest.update(0.05, Input::default());
                };
                for _ in 0..20 {
                    frame(&mut host, guest);
                }
                assert_eq!(guest.phase, Phase::Lobby);
                host.begin_preparation();
                assert!(host.start());
                for _ in 0..70 {
                    frame(&mut host, guest);
                }
                assert_eq!(host.phase, Phase::Racing);
                assert_eq!(guest.phase, Phase::Countdown);
                assert_eq!(host.start_slots(), guest.start_slots());
                assert_eq!(guest.local().unwrap().rider.time, 0.);
                for _ in 0..20 {
                    frame(&mut host, guest);
                }
                assert_eq!(guest.phase, Phase::Racing);
                for (p, time) in host.players.iter_mut().zip([40., 42.]) {
                    p.rider.s = Track::Schladming.info().length;
                    p.rider.time = time;
                    p.rider.penalty = 2.;
                }
                for _ in 0..8 {
                    frame(&mut host, guest);
                }
                assert_eq!(guest.phase, Phase::Results);
                assert_eq!(guest.cup, host.cup);
                let result = guest.cup.as_ref().unwrap();
                assert_eq!(result.race_time(0, 0), Some(8500));
                assert_eq!(result.race_time(1, 0), Some(8500));
                assert_eq!(result.points(1, 0), 100);
                course::set_second_run(false);
            })
        });
    }

    #[test]
    fn second_start_is_staggered_and_the_clock_excludes_waiting() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                let field = crate::bots::Field { count: 3, level: 1 };
                let mut session = Session::computer("Mira", field).unwrap();
                let mut cup = Cup {
                    slalom: true,
                    computer: Some(field),
                    ..Cup::draw()
                };
                for p in &session.players {
                    cup.register(&p.name, p.look).unwrap();
                }
                cup.finish([4100, 4200, DNF, 4300, 0, 0, 0, 0]);
                session.cup_lobby(cup, Tune::default()).unwrap();
                assert!(course::second_run());
                assert!(session.start());
                assert_eq!(
                    session.start_slots().unwrap()[..4],
                    [Some(2), Some(1), None, Some(0)]
                );
                assert_eq!(session.local_clock(0), (Phase::Countdown, 5.));
                for _ in 0..14 {
                    session.update(0.25, Input::default());
                }
                assert!(session.players[3].rider.time > 0.4);
                assert_eq!(session.players[1].rider.time, 0.);
                assert!(session.players[2].rider.out());
                assert_eq!(session.players[0].rider.time, 0.);
                for _ in 0..8 {
                    session.update(0.25, Input::default());
                }
                assert!((session.players[0].rider.time - 0.5).abs() < 0.02);
                assert!((session.players[1].rider.time - 1.5).abs() < 0.02);
                course::set_second_run(false);
            })
        });
    }

    #[test]
    fn slalom_sums_times_and_reverses_only_valid_starters() {
        let mut cup = Cup {
            slalom: true,
            ..Cup::draw()
        };
        for name in ["Mira", "Jon", "Alex", "Noa"] {
            cup.register(name, Look::default()).unwrap();
        }
        for track in course::SLALOMS {
            assert_eq!(cup.event(false).0, track);
            cup.finish([4100, 4200, DNF, 4300, 0, 0, 0, 0]);
            assert_eq!(cup.start_order(0..4), [3, 1, 0]);
            let r = cup.done / 2;
            assert_eq!(cup.points(0, r), 0);
            assert_eq!(cup.event(false).0, track);
            cup.finish([4900, 4400, DNF, DNF, 0, 0, 0, 0]);
            assert_eq!(cup.race_time(0, r), Some(9000));
            assert_eq!(cup.points(1, r), 100);
            assert_eq!(cup.points(0, r), 80);
            assert_eq!(cup.points(2, r), 0);
            assert_eq!(cup.points(3, r), 0);
            assert_eq!(Cup::decode(&cup.encode()).as_ref(), Some(&cup));
        }
        assert!(cup.finished());
        assert_eq!(cup.total(1), 700);
    }
}
