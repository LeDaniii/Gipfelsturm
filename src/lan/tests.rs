use super::*;
const LOCALHOST: Ipv4Addr = Ipv4Addr::LOCALHOST;

fn host() -> Session {
    Session::new("Hütte", bind(LOCALHOST, 0).unwrap(), None)
}

fn guest(host: &Session) -> Session {
    Session::join("Läufer", &host.socket.local_addr().unwrap().to_string()).unwrap()
}

fn tick(host: &mut Session, clients: &mut [Session]) {
    for client in clients {
        client.update(
            0.05,
            Input {
                steer: 0.,
                tuck: true,
                brake: false,
                press: true,
            },
        );
    }
    host.update(0.05, Input::default());
}

#[test]
fn loopback_race_and_rematch() {
    let mut host = host();
    assert!(!host.start());
    let mut clients = [guest(&host)];
    for _ in 0..10 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(clients[0].local().unwrap().name, "Läufer");
    assert!(!clients[0].start());
    assert!(host.start());
    for _ in 0..25 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(clients[0].phase, Phase::Countdown);
    assert!((clients[0].countdown - host.countdown).abs() < 0.11);
    let mut late = guest(&host);
    for _ in 0..10 {
        late.update(0.05, Input::default());
        tick(&mut host, &mut clients);
    }
    assert_eq!(late.phase, Phase::Disconnected);
    assert!(late.error.as_ref().unwrap().contains("Lobby"));
    for _ in 0..100 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(clients[0].phase, Phase::Racing);
    assert!(host.players[1].rider.tuck > 0.9);
    assert!((host.players[1].rider.s - clients[0].local().unwrap().rider.s).abs() < 4.);
    for _ in 0..14000 {
        tick(&mut host, &mut clients);
        if clients[0].phase == Phase::Results {
            break;
        }
    }
    assert_eq!(clients[0].phase, Phase::Results);
    for (a, b) in host.players.iter().zip(&clients[0].players) {
        assert!(a.rider.done());
        assert_eq!(a.rider, b.rider);
    }
    assert!(host.players.iter().any(|p| p.rider.out()));
    assert!(host.start());
    assert!(host.players.iter().all(|p| !p.rider.out()));
    for _ in 0..5 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(clients[0].phase, Phase::Countdown);
    assert_eq!(clients[0].local().unwrap().rider.time, 0.);
    host.lobby();
    for _ in 0..5 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(clients[0].phase, Phase::Lobby);
    host.leave();
    clients[0].update(0.1, Input::default());
    assert_eq!(clients[0].phase, Phase::Disconnected);
    assert!(clients[0].error.as_ref().unwrap().contains("beendet"));
}

#[test]
fn schladming_shift_from_guest_reaches_host_and_returns_with_the_stride() {
    let mut h = host();
    h.sport = Sport::Schi;
    h.configure(Track::Schladming, Setup::default());
    let mut guests = [guest(&h)];
    for _ in 0..10 {
        tick(&mut h, &mut guests);
    }
    assert_eq!(guests[0].course, Track::Schladming);
    assert!(h.start());
    for _ in 0..110 {
        tick(&mut h, &mut guests);
        if guests[0].phase == Phase::Racing {
            break;
        }
    }
    assert_eq!(guests[0].phase, Phase::Racing);
    for p in &mut h.players {
        p.rider = Rider {
            time: 10.,
            s: 120.,
            speed: 5.,
            next_gate: 12,
            ..Rider::new(0.)
        };
    }
    for _ in 0..8 {
        tick(&mut h, &mut guests);
    }
    assert_eq!(h.players[0].rider.shift, 0.);
    assert!(h.players[1].rider.speed > h.players[0].rider.speed + 0.6);
    assert_eq!(guests[0].local().unwrap().rider.shift, 1.);
    for _ in 0..8 {
        guests[0].update(0.05, Input::default());
        h.update(0.05, Input::default());
    }
    assert_eq!(guests[0].local().unwrap().rider.shift, 0.);
}

#[test]
fn full_lobby_and_open_slot() {
    let mut host = host();
    let mut clients: Vec<_> = (1..MAX_PLAYERS).map(|_| guest(&host)).collect();
    for _ in 0..10 {
        tick(&mut host, &mut clients);
    }
    for c in &clients {
        assert_eq!(c.players.len(), MAX_PLAYERS);
    }
    let mut extra = guest(&host);
    for _ in 0..10 {
        extra.update(0.05, Input::default());
        tick(&mut host, &mut clients);
    }
    assert_eq!(extra.phase, Phase::Disconnected);
    assert!(extra.error.as_ref().unwrap().contains("voll"));
    let free = clients.remove(3).me;
    for _ in 0..5 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(host.players.len(), MAX_PLAYERS - 1);
    clients.push(guest(&host));
    for _ in 0..10 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(clients.last().unwrap().me, free);
    assert!(host.start());
    for _ in 0..70 {
        tick(&mut host, &mut clients);
    }
    assert!(clients.iter().all(|c| c.phase == Phase::Racing));
}

#[test]
fn discovery_and_timeout() {
    let mut host = host();
    host.sport = Sport::Schi;
    let mut search = Discovery {
        rooms: Vec::new(),
        socket: bind(LOCALHOST, 0).unwrap(),
        due: 0.,
        destination: host.socket.local_addr().unwrap(),
    };
    for _ in 0..10 {
        search.update(0.05);
        host.update(0.05, Input::default());
    }
    assert_eq!(search.rooms.len(), 1);
    assert_eq!(search.rooms[0].host, "Hütte");
    assert_eq!(search.rooms[0].sport, Sport::Schi);
    let mut clients = [Session::join("Mario", &search.rooms[0].address).unwrap()];
    for _ in 0..10 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(clients[0].phase, Phase::Lobby);
    for _ in 0..150 {
        host.update(0.05, Input::default());
    }
    assert_eq!(host.players.len(), 1);
    for _ in 0..150 {
        clients[0].update(0.05, Input::default());
    }
    assert_eq!(clients[0].phase, Phase::Disconnected);
    assert!(clients[0].error.as_ref().unwrap().contains("verloren"));
    search.update(5.);
    assert!(search.rooms.is_empty());
}

#[test]
fn rejects_stale_and_forged_controls() {
    let mut host = host();
    let addr: SocketAddr = (LOCALHOST, 2345).into();
    host.on_host(Message::Join(56, "Test".into(), Look::default()), addr);
    let input = Input {
        steer: 1.,
        tuck: false,
        brake: false,
        press: true,
    };
    host.on_host(Message::Control(56, 5, input, Preparation::default()), addr);
    host.on_host(
        Message::Control(56, 4, Input::default(), Preparation::default()),
        addr,
    );
    host.on_host(
        Message::Control(57, 6, Input::default(), Preparation::default()),
        addr,
    );
    host.on_host(
        Message::Control(56, 7, Input::default(), Preparation::default()),
        (LOCALHOST, 2346).into(),
    );
    assert_eq!(host.peers[0].input, input);
}

#[test]
fn looks_survive_revanche() {
    let a = Look::read([1, 9, 5, 4]).unwrap();
    let b = Look::read([3, 5, 2, 1]).unwrap();
    let mut host = host().with_look(a);
    let mut clients = [guest(&host).with_look(b)];
    for _ in 0..10 {
        tick(&mut host, &mut clients);
    }
    assert_eq!(host.players[1].look, b);
    for _ in 0..2 {
        assert!(host.start());
        for _ in 0..85 {
            tick(&mut host, &mut clients);
        }
        for session in [&host, &clients[0]] {
            assert_eq!(session.players[0].look, a);
            assert_eq!(session.players[1].look, b);
        }
        host.lobby();
        for _ in 0..5 {
            tick(&mut host, &mut clients);
        }
    }
}

#[test]
fn worldcup_clock_and_late_confirmation() {
    let mut h = host();
    let mut cup = Cup::draw();
    let w = cup.plan[0];
    cup.register("Hütte", Look::default()).unwrap();
    h.cup_lobby(cup, Tune::default()).unwrap();
    let mut guests = [guest(&h)];
    for _ in 0..15 {
        tick(&mut h, &mut guests);
    }
    let mut duplicate = guest(&h);
    for _ in 0..10 {
        tick(&mut h, &mut guests);
        duplicate.update(0.05, Input::default());
    }
    assert!(duplicate.error.as_ref().unwrap().contains("Name"));
    assert_eq!(h.players.len(), 2);
    assert!(!h.start());
    let saved = crate::weather::PRESETS[3].1;
    guests[0].prepare(saved, true);
    h.configure(Track::Saslong, Setup::default());
    assert_eq!((h.course, h.weather), (Track::Streif, w));
    h.begin_preparation();
    for _ in 0..30 {
        tick(&mut h, &mut guests);
    }
    assert!(guests[0].preparation.unwrap() > 58.);
    assert!(!h.start());
    for _ in 0..1168 {
        tick(&mut h, &mut guests);
    }
    assert_eq!(h.phase, Phase::Lobby);
    for _ in 0..6 {
        tick(&mut h, &mut guests);
    }
    assert_eq!(h.phase, Phase::Countdown);
    assert_eq!(guests[0].phase, Phase::Countdown);
    assert_eq!(h.players[1].tune, saved);
    assert!(h.preparation.is_none());
}

#[test]
fn worldcup_disconnect_before_start_cancels_clock() {
    let mut h = host();
    h.cup_lobby(Cup::draw(), Tune::default()).unwrap();
    let mut guests = [guest(&h)];
    for _ in 0..20 {
        tick(&mut h, &mut guests);
    }
    h.begin_preparation();
    guests[0].leave();
    for _ in 0..5 {
        h.update(0.05, Input::default());
    }
    assert!(h.preparation.is_none());
    assert_eq!(h.phase, Phase::Lobby);
    assert_eq!(h.cup.as_ref().unwrap().done, 0);
}

#[test]
fn worldcup_resume_new_start_numbers_preserve_times_and_outfits() {
    let mut h = host();
    let mut cup = Cup::draw();
    for name in ["Hütte", "Mira", "Läufer"] {
        cup.register(name, Look::default()).unwrap();
    }
    cup.finish([13412, 13000, 13792, 0, 0, 0, 0, 0]);
    let data = cup.encode();
    h.cup_lobby(Cup::decode(&data).unwrap(), Tune::default())
        .unwrap();
    let addr = h.socket.local_addr().unwrap().to_string();
    let look = Look::read([3, 5, 4, 0]).unwrap();
    let mut guests = [
        guest(&h).with_look(look),
        Session::join("Mira", &addr).unwrap(),
    ];
    for _ in 0..24 {
        tick(&mut h, &mut guests);
    }
    assert_eq!(h.players[1].name, "Läufer");
    for n in [&h, &guests[0], &guests[1]] {
        let season = n.cup.as_ref().unwrap();
        assert_eq!(season.done, 1);
        assert_eq!(season.field[2].name, "Läufer");
        assert_eq!(season.field[2].look, look);
        assert_eq!(season.field[2].times[0], 13792);
    }
    h.begin_preparation();
    assert!(h.start());
    for _ in 0..70 {
        tick(&mut h, &mut guests);
    }
    h.players[1].rider.s = h.course.info().length;
    h.players[1].rider.time = 121.;
    h.players[1].rider.penalty = 2.;
    tick(&mut h, &mut guests);
    guests[0].leave();
    for _ in 0..8 {
        tick(&mut h, &mut guests);
    }
    assert_eq!(h.players.len(), 2);
    for p in &mut h.players {
        p.rider.s = h.course.info().length;
        p.rider.time = 124.;
    }
    for _ in 0..10 {
        tick(&mut h, &mut guests);
    }
    let cup = h.cup.as_ref().unwrap();
    assert_eq!(cup.done, 2);
    assert_eq!(cup.field[2].times[1], 12300);
    assert_eq!(cup.total(2), 100);
    assert_eq!(guests[1].cup.as_ref(), Some(cup));
}
