use super::*;

fn host() -> Session {
    Session::new(
        "Hütte",
        Look::default(),
        bind(Ipv4Addr::LOCALHOST, 0).unwrap(),
        None,
    )
}

fn guest(host: &Session) -> Session {
    let look = Look::read([3, 9, 4, 2]).unwrap();
    Session::join(
        "Läufer",
        look,
        &host.socket.local_addr().unwrap().to_string(),
    )
    .unwrap()
}

#[test]
fn four_clients_finish_together_with_verified_stops_and_penalty_distances() {
    let mut h = host();
    let mut clients = [guest(&h), guest(&h), guest(&h)];
    tick(&mut h, &mut clients, 15);
    assert_eq!(h.players.len(), 4);
    h.start();
    let mut controls = [Controls::default(); 4];
    let mut seen_extra = [false; 4];
    let mut mat_visits = [0u8; 4];
    let mut departures = [0u8; 4];
    let play = |s: &mut Session, c: &mut Controls, index: usize, step: usize| {
        let r = s.local().unwrap().runner;
        if step.is_multiple_of(10) {
            c.push = c.push.wrapping_add(1);
            c.right_push = !c.right_push;
        }
        c.pole = true;
        if r.state == 1 && r.beat >= if r.attempts < index as u8 { 0.25 } else { 0.59 } {
            c.tap = c.tap.wrapping_add(1);
            c.tap_time = r.time;
        }
        s.update(0.05, *c);
    };
    for step in 0..10500 {
        for (i, c) in clients.iter_mut().enumerate() {
            play(c, &mut controls[i + 1], i + 1, step);
        }
        play(&mut h, &mut controls[0], 0, step);
        for client in clients.iter().chain(std::iter::once(&h)) {
            let p = client.local().unwrap();
            if p.runner.state == super::super::STOP {
                assert_eq!(p.runner.position(p.id).0, crate::hochfilzen::mat(p.id));
                mat_visits[p.id as usize] |= 1 << p.runner.lap;
            } else if p.runner.state == EXIT {
                departures[p.id as usize] |= 1 << p.runner.lap;
            }
        }
        for p in &h.players {
            seen_extra[p.id as usize] |= p.runner.state == 2;
        }
        if h.phase == Phase::Results {
            break;
        }
    }
    tick(&mut h, &mut clients, 10);
    assert_eq!(h.phase, Phase::Results);
    assert_eq!(seen_extra, [false, true, true, true]);
    assert_eq!(mat_visits, [3; 4]);
    assert_eq!(departures, [3; 4]);
    for c in clients.iter().chain(std::iter::once(&h)) {
        assert_eq!(c.phase, Phase::Results);
        assert_eq!(c.players.len(), 4);
        for (i, p) in c.players.iter().enumerate() {
            let r = p.runner;
            assert_eq!(r.attempts, 10);
            assert_eq!(r.misses(), i as u8);
            assert_eq!(r.finish, h.players[i].runner.finish);
        }
    }
}

fn tick(host: &mut Session, clients: &mut [Session], count: usize) {
    for _ in 0..count {
        for c in &mut *clients {
            c.update(0.05, Controls::default());
        }
        host.update(0.05, Controls::default());
    }
}

#[test]
fn loopback_race_rematch_and_close() {
    let mut h = host();
    h.start();
    assert_eq!(h.phase, Phase::Lobby);
    let mut clients = [guest(&h)];
    tick(&mut h, &mut clients, 12);
    assert_eq!(clients[0].local().unwrap().name, "Läufer");
    assert_eq!(h.players[1].look.bytes(), [3, 9, 4, 2]);
    clients[0].start();
    assert_eq!(clients[0].phase, Phase::Lobby);
    h.start();
    tick(&mut h, &mut clients, 10);
    assert_eq!(clients[0].phase, Phase::Countdown);
    assert!((clients[0].countdown - h.countdown).abs() < 0.11);
    let mut late = guest(&h);
    for _ in 0..10 {
        late.update(0.05, Controls::default());
        tick(&mut h, &mut clients, 1);
    }
    assert_eq!(late.phase, Phase::Disconnected);
    assert!(late.error.as_ref().unwrap().contains("Lobby"));
    tick(&mut h, &mut clients, 60);
    assert_eq!(clients[0].phase, Phase::Racing);
    assert!((h.players[1].runner.time - 1.).abs() < 0.02);
    for p in &mut h.players {
        p.runner.state = 3;
        p.runner.finish = p.runner.time;
    }
    tick(&mut h, &mut clients, 10);
    assert_eq!(clients[0].phase, Phase::Results);
    assert_eq!(
        clients[0].local().unwrap().runner.finish,
        h.players[1].runner.finish
    );
    h.start();
    tick(&mut h, &mut clients, 5);
    assert_eq!(clients[0].phase, Phase::Countdown);
    assert_eq!(clients[0].local().unwrap().runner.time, 0.);
    h.lobby();
    tick(&mut h, &mut clients, 5);
    assert_eq!(clients[0].phase, Phase::Lobby);
    drop(h);
    clients[0].update(0.05, Controls::default());
    assert_eq!(clients[0].phase, Phase::Disconnected);
}

#[test]
fn full_lobby_disconnect_and_rejoin() {
    let mut h = host();
    let mut clients = (1..MAX).map(|_| guest(&h)).collect::<Vec<_>>();
    tick(&mut h, &mut clients, 12);
    assert!(clients.iter().all(|c| c.players.len() == MAX));
    let mut extra = guest(&h);
    for _ in 0..10 {
        extra.update(0.05, Controls::default());
        tick(&mut h, &mut clients, 1);
    }
    assert_eq!(extra.phase, Phase::Disconnected);
    assert!(extra.error.as_ref().unwrap().contains("voll"));
    clients.remove(2);
    tick(&mut h, &mut clients, 5);
    assert_eq!(h.players.len(), MAX - 1);
    clients.push(guest(&h));
    tick(&mut h, &mut clients, 12);
    assert_eq!(h.players.len(), MAX);
    h.start();
    tick(&mut h, &mut clients, 72);
    clients.remove(1);
    tick(&mut h, &mut clients, 10);
    assert!(clients
        .iter()
        .all(|c| c.phase == Phase::Racing && c.players.len() == MAX - 1));
    for c in &clients {
        assert_eq!(
            c.local().unwrap().name,
            h.players.iter().find(|p| p.id == c.me).unwrap().name
        );
    }
}

#[test]
fn discovery_and_timeout() {
    let mut host = host();
    let mut d = Discovery::new().unwrap();
    d.destination = host.socket.local_addr().unwrap();
    for _ in 0..25 {
        d.update(0.05);
        host.update(0.05, Controls::default());
    }
    assert_eq!(d.rooms.len(), 1);
    assert!(d.rooms[0].0.contains("Hütte"));
    let mut clients = [Session::join("Mira", Look::default(), &d.rooms[0].1).unwrap()];
    tick(&mut host, &mut clients, 15);
    assert_eq!(host.players.len(), 2);
    host.start();
    host.update(TIMEOUT + 1., Controls::default());
    assert_eq!(host.players.len(), 1);
    assert_eq!(host.phase, Phase::Lobby);
    for _ in 0..150 {
        clients[0].update(0.05, Controls::default());
    }
    assert_eq!(clients[0].phase, Phase::Disconnected);
    assert!(clients[0].error.as_ref().unwrap().contains("verloren"));
    d.update(5.);
    assert!(d.rooms.is_empty());
}

#[test]
fn timing_and_old_controls() {
    let mut h = host();
    let mut clients = [guest(&h)];
    tick(&mut h, &mut clients, 10);
    h.start();
    tick(&mut h, &mut clients, 72);
    let r = &mut h.players[1].runner;
    r.state = 1;
    r.beat = 1.25;
    r.time = 8.125;
    h.send(Controls::default());
    let c = &mut clients[0];
    for _ in 0..3 {
        c.update(0.02, Controls::default());
    }
    let shown = c.local().unwrap().runner;
    assert_eq!((shown.time, shown.beat), (8.125, 1.25));
    let controls = Controls {
        tap: 2,
        tap_time: shown.time,
        push: 7,
        right_push: true,
        ..Controls::default()
    };
    c.update(0., controls);
    h.update(0., Controls::default());
    let p = &h.peers[0];
    let (addr, token, serial, race) = (p.addr, p.token, p.serial, h.race);
    for (key, seq, run) in [
        (token, serial - 1, race),
        (token ^ 1, serial + 1, race),
        (token, serial + 1, race - 1),
    ] {
        h.on_host(Packet::Control(key, seq, run, Controls::default()), addr);
    }
    let input = h.peers[0].input;
    assert_eq!(
        (input.tap, input.tap_time, input.push, input.right_push),
        (2, shown.time, 7, true)
    );
}

#[test]
fn bounded_valid_snapshots_only() {
    let mut players: Vec<_> = (0..MAX as u8)
        .map(|id| Player {
            id,
            name: "🎿".repeat(16),
            look: Look::default(),
            runner: Runner::new(id, MAX),
        })
        .collect();
    let snapshot = |players| {
        Packet::State {
            token: 42,
            serial: 1,
            race: 2,
            me: 1,
            phase: Phase::Racing,
            countdown: 0.,
            players,
        }
        .encode()
    };
    let bytes = snapshot(players.clone());
    assert!(bytes.len() <= wire::LIMIT);
    assert!(Packet::decode(&bytes).is_some());
    for n in 0..bytes.len() {
        assert!(Packet::decode(&bytes[..n]).is_none());
    }
    players[2].id = 1;
    assert!(Packet::decode(&snapshot(players.clone())).is_none());
    players[2].id = 2;
    players[2].runner.time = f32::NAN;
    assert!(Packet::decode(&snapshot(players)).is_none());
    let mut data = Packet::Join(42, "Eva".into(), Look::default()).encode();
    *data.last_mut().unwrap() = 255;
    assert!(Packet::decode(&data).is_none());
    for address in ["", "0.0.0.0", "224.1.1.1", "127.0.0.1:0", "255.255.255.255"] {
        assert!(Session::join("Eva", Look::default(), address).is_err());
    }
}
