//! UDP/IPv4. Der Host berechnet das Rennen, die Gäste schicken nur Eingaben.
use super::{Controls, Runner, EXIT, EXTRA, SKATE};
use crate::look::Look;
use std::hash::BuildHasher;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
#[cfg(test)]
mod tests;
mod wire;
use wire::Packet;

pub const PORT: u16 = 42737;
const MAX: usize = 8;
const COUNTDOWN: f32 = 3.;
const TIMEOUT: f32 = 6.;
const STEP: f32 = 1. / 120.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Phase {
    Lobby,
    Countdown,
    Racing,
    Results,
    Disconnected,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub name: String,
    pub look: Look,
    pub id: u8,
    pub runner: Runner,
}

fn clean_name(value: &str) -> String {
    let s: String = value.chars().filter(|c| !c.is_control()).take(16).collect();
    if s.trim().is_empty() {
        "Gast".into()
    } else {
        s.trim().to_owned()
    }
}

fn bind(ip: Ipv4Addr, port: u16) -> Result<UdpSocket, String> {
    let s = UdpSocket::bind((ip, port)).map_err(|e| match e.kind() {
        ErrorKind::AddrInUse => format!("UDP-Port {port} ist bereits belegt."),
        _ => format!("LAN nicht verfügbar ({e})"),
    })?;
    s.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(s)
}

// Pro Bild nur eine begrenzte Anzahl Pakete abholen.
fn receive(socket: &UdpSocket) -> Result<Option<(Packet, SocketAddr)>, String> {
    let mut buffer = [0; wire::LIMIT + 1];
    match socket.recv_from(&mut buffer) {
        Ok((n, addr)) => Ok(Packet::decode(&buffer[..n]).map(|m| (m, addr))),
        Err(e)
            if matches!(
                e.kind(),
                ErrorKind::WouldBlock
                    | ErrorKind::ConnectionReset
                    | ErrorKind::ConnectionRefused
                    | ErrorKind::Interrupted
            ) || e.raw_os_error() == Some(10040) =>
        {
            Ok(None)
        }
        Err(e) => Err(format!("LAN-Fehler ({e})")),
    }
}

struct Room {
    id: u64,
    addr: SocketAddr,
    label: String,
    age: f32,
}

pub struct Discovery {
    pub rooms: Vec<(String, String)>,
    found: Vec<Room>,
    socket: UdpSocket,
    due: f32,
    destination: SocketAddr,
}

impl Discovery {
    pub fn new() -> Result<Self, String> {
        let socket = bind(Ipv4Addr::UNSPECIFIED, 0)?;
        socket.set_broadcast(true).map_err(|e| e.to_string())?;
        Ok(Self {
            rooms: vec![],
            found: vec![],
            socket,
            due: 0.,
            destination: (Ipv4Addr::BROADCAST, PORT).into(),
        })
    }

    pub fn update(&mut self, dt: f32) {
        self.due -= dt;
        if self.due <= 0. {
            Packet::Search.send(&self.socket, self.destination);
            if !self.destination.ip().is_loopback() {
                Packet::Search.send(&self.socket, (Ipv4Addr::LOCALHOST, PORT).into());
            }
            self.due = 1.;
        }
        self.found.retain_mut(|r| {
            r.age += dt;
            r.age < 3.5
        });
        let mut changed = self.rooms.len() != self.found.len();
        for _ in 0..32 {
            let Ok(Some((message, addr))) = receive(&self.socket) else {
                break;
            };
            if addr.port() != self.destination.port() {
                continue;
            }
            if let Packet::Room(id, host, n) = message {
                let room = Room {
                    id,
                    addr,
                    label: format!("{host}  {n}/{MAX}"),
                    age: 0.,
                };
                // Der eigene Host kann über Broadcast und Loopback antworten.
                if let Some(old) = self.found.iter_mut().find(|r| r.id == id || r.addr == addr) {
                    if !old.addr.ip().is_loopback() || addr.ip().is_loopback() {
                        *old = room;
                    }
                } else if self.found.len() < 64 {
                    self.found.push(room);
                }
                changed = true;
            }
        }
        if changed {
            self.rooms = self
                .found
                .iter()
                .map(|r| {
                    let addr = if r.addr.port() == PORT {
                        r.addr.ip().to_string()
                    } else {
                        r.addr.to_string()
                    };
                    (r.label.clone(), addr)
                })
                .collect();
        }
    }
}

struct Peer {
    addr: SocketAddr,
    token: u64,
    serial: u64,
    age: f32,
    input: Controls,
}

impl Peer {
    fn new(addr: SocketAddr, token: u64) -> Self {
        Self {
            addr,
            token,
            serial: 0,
            age: 0.,
            input: Controls::default(),
        }
    }
}

pub struct Session {
    pub me: u8,
    pub players: Vec<Player>,
    pub phase: Phase,
    pub countdown: f32,
    pub error: Option<String>,
    socket: UdpSocket,
    token: u64,
    name: String,
    look: Look,
    addresses: String,
    peers: Vec<Peer>,
    serial: u64,
    race: u32,
    due: f32,
    fraction: f32,
    targets: [Runner; MAX],
}

fn local_ips() -> String {
    // UDP connect ermittelt nur die lokale Route und sendet nichts.
    let mut ips = vec![];
    for ip in [
        [192, 168, 0, 1],
        [10, 0, 0, 1],
        [172, 16, 0, 1],
        [224, 0, 0, 1],
    ] {
        if let Ok(s) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) {
            if let Ok(a) = s
                .connect((Ipv4Addr::from(ip), PORT))
                .and_then(|_| s.local_addr())
            {
                let value = a.ip().to_string();
                if !a.ip().is_loopback() && !ips.contains(&value) {
                    ips.push(value);
                }
            }
        }
    }
    if ips.is_empty() {
        "127.0.0.1".into()
    } else {
        ips.join("  /  ")
    }
}

impl Session {
    pub fn host(name: &str, look: Look) -> Result<Self, String> {
        Ok(Self::new(
            name,
            look,
            bind(Ipv4Addr::UNSPECIFIED, PORT)?,
            None,
        ))
    }

    pub fn join(name: &str, look: Look, address: &str) -> Result<Self, String> {
        let value = address.trim();
        let addr = value
            .parse::<SocketAddrV4>()
            .or_else(|_| value.parse().map(|ip| SocketAddrV4::new(ip, PORT)))
            .map_err(|_| "Bitte eine IPv4-Adresse eingeben.")?;
        if addr.ip().is_broadcast()
            || addr.ip().is_multicast()
            || addr.ip().is_unspecified()
            || addr.port() == 0
        {
            return Err("Ungültige Host-Adresse.".into());
        }
        Ok(Self::new(
            name,
            look,
            bind(Ipv4Addr::UNSPECIFIED, 0)?,
            Some(addr.into()),
        ))
    }

    fn new(name: &str, look: Look, socket: UdpSocket, server: Option<SocketAddr>) -> Self {
        let token = std::collections::hash_map::RandomState::new().hash_one(server);
        let name = clean_name(name);
        let mut peers = vec![];
        let mut players = vec![];
        let (me, addresses) = if let Some(addr) = server {
            peers.push(Peer::new(addr, token));
            (u8::MAX, addr.ip().to_string())
        } else {
            players.push(Player {
                id: 0,
                name: name.clone(),
                look,
                runner: Runner::new(0, 1),
            });
            (0, local_ips())
        };
        Self {
            me,
            players,
            phase: Phase::Lobby,
            countdown: 0.,
            error: None,
            socket,
            token,
            name,
            look,
            addresses,
            peers,
            serial: 0,
            race: 0,
            due: 0.,
            fraction: 0.,
            targets: [Runner::default(); MAX],
        }
    }

    pub fn is_host(&self) -> bool {
        self.me == 0
    }

    pub fn local(&self) -> Option<&Player> {
        self.players.iter().find(|p| p.id == self.me)
    }

    pub fn addresses(&self) -> String {
        self.addresses.clone()
    }

    pub fn lobby(&mut self) {
        if !self.is_host() || self.phase == Phase::Disconnected {
            return;
        }
        self.phase = Phase::Lobby;
        self.countdown = 0.;
        self.fraction = 0.;
        self.due = 0.;
        let count = self.players.len();
        for (i, p) in self.players.iter_mut().enumerate() {
            p.id = i as u8;
            p.runner = Runner::new(p.id, count);
        }
        for peer in &mut self.peers {
            peer.input = Controls::default();
        }
    }

    pub fn start(&mut self) {
        if self.is_host()
            && self.players.len() >= 2
            && matches!(self.phase, Phase::Lobby | Phase::Results)
        {
            self.lobby();
            self.race = self.race.wrapping_add(1);
            self.phase = Phase::Countdown;
            self.countdown = COUNTDOWN;
        }
    }

    pub fn update(&mut self, dt: f32, input: Controls) {
        if self.phase == Phase::Disconnected {
            return;
        }
        let dt = dt.max(0.);
        self.due -= dt;
        for peer in &mut self.peers {
            peer.age += dt;
        }
        for _ in 0..128 {
            match receive(&self.socket) {
                Ok(Some((message, addr))) if self.is_host() => self.on_host(message, addr),
                Ok(Some((message, addr))) => self.on_client(message, addr),
                Ok(None) => break,
                Err(e) => self.fail(e),
            }
            if self.phase == Phase::Disconnected {
                return;
            }
        }
        if self.is_host() {
            self.advance(dt.min(0.25), input);
        } else if self.peers[0].age >= TIMEOUT {
            self.fail(if self.me == u8::MAX {
                format!(
                    "Keine Antwort. IP und UDP-Port {} prüfen.",
                    self.peers[0].addr.port()
                )
            } else {
                "Verbindung zum Host verloren.".into()
            });
            return;
        } else {
            self.smooth(dt);
            let last = self.peers[0].input;
            if self.phase == Phase::Racing && (last.tap != input.tap || last.push != input.push) {
                self.due = 0.;
            }
        }
        if self.due <= 0. {
            self.send(input);
        }
    }

    fn send(&mut self, input: Controls) {
        self.serial += 1;
        self.due = match self.phase {
            Phase::Lobby | Phase::Results => 0.2,
            _ if self.is_host() => 1. / 30.,
            _ => 1. / 60.,
        };
        if self.is_host() {
            for (p, peer) in self.players[1..].iter().zip(&self.peers) {
                Packet::State {
                    token: peer.token,
                    serial: self.serial,
                    race: self.race,
                    me: p.id,
                    phase: self.phase,
                    countdown: self.countdown,
                    players: self.players.clone(),
                }
                .send(&self.socket, peer.addr);
            }
        } else {
            let server = &mut self.peers[0];
            let msg = if self.me == u8::MAX {
                Packet::Join(self.token, self.name.clone(), self.look)
            } else {
                server.input = input;
                Packet::Control(self.token, self.serial, self.race, input)
            };
            msg.send(&self.socket, server.addr);
        }
    }

    fn fail(&mut self, error: String) {
        self.error = Some(error);
        self.leave();
    }

    fn leave(&mut self) {
        if self.phase == Phase::Disconnected {
            return;
        }
        for peer in &self.peers {
            let packet = if self.is_host() {
                Packet::Closed(peer.token)
            } else {
                Packet::Leave(peer.token)
            };
            for _ in 0..3 {
                packet.send(&self.socket, peer.addr);
            }
        }
        self.phase = Phase::Disconnected;
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.leave();
    }
}

impl Session {
    fn on_host(&mut self, message: Packet, addr: SocketAddr) {
        match message {
            Packet::Search if self.phase == Phase::Lobby && self.players.len() < MAX => {
                Packet::Room(self.token, self.name.clone(), self.players.len())
                    .send(&self.socket, addr);
            }
            Packet::Join(token, name, look) => {
                if let Some(peer) = self.peers.iter().find(|peer| peer.addr == addr) {
                    if peer.token == token {
                        self.due = 0.;
                    }
                    return;
                }
                if self.phase != Phase::Lobby {
                    Packet::Reject(
                        token,
                        "Bitte warten, bis der Host wieder in der Lobby ist.".into(),
                    )
                    .send(&self.socket, addr);
                    return;
                }
                if self.players.len() >= MAX {
                    Packet::Reject(token, "Lobby voll (8 Spieler).".into())
                        .send(&self.socket, addr);
                    return;
                }
                let taken = |n: &str| self.players.iter().any(|p| p.name.eq_ignore_ascii_case(n));
                let name = if taken(&name) {
                    let short: String = name.chars().take(14).collect();
                    (2..=MAX)
                        .map(|k| format!("{short} {k}"))
                        .find(|s| !taken(s))
                        .unwrap_or(name)
                } else {
                    name
                };
                self.peers.push(Peer::new(addr, token));
                self.players.push(Player {
                    id: 0,
                    name,
                    look,
                    runner: Runner::default(),
                });
                self.lobby();
            }
            Packet::Control(token, serial, race, input) => {
                if let Some(p) = self
                    .peers
                    .iter_mut()
                    .find(|p| p.addr == addr && p.token == token)
                {
                    if serial > p.serial && race == self.race {
                        p.age = 0.;
                        p.serial = serial;
                        if self.phase == Phase::Racing {
                            p.input = input;
                        }
                    }
                }
            }
            Packet::Leave(token) => {
                if let Some(i) = self
                    .peers
                    .iter()
                    .position(|p| p.addr == addr && p.token == token)
                {
                    self.remove_peer(i);
                }
            }
            _ => {}
        }
    }

    fn remove_peer(&mut self, index: usize) {
        self.peers.remove(index);
        self.players.remove(index + 1);
        self.due = 0.;
        if self.phase == Phase::Lobby || self.phase == Phase::Countdown && self.peers.is_empty() {
            self.lobby();
        }
    }

    fn advance(&mut self, dt: f32, input: Controls) {
        for i in (0..self.peers.len()).rev() {
            if self.peers[i].age >= TIMEOUT {
                self.remove_peer(i);
            }
        }
        let mut elapsed = dt;
        if self.phase == Phase::Countdown {
            self.countdown -= dt;
            if self.countdown > 0.00001 {
                return;
            }
            elapsed = (-self.countdown).max(0.);
            self.countdown = 0.;
            self.phase = Phase::Racing;
            self.due = 0.;
        }
        if self.phase != Phase::Racing {
            return;
        }
        self.fraction += elapsed;
        while self.fraction >= STEP {
            self.fraction -= STEP;
            self.players[0].runner.step(STEP, input);
            for (p, peer) in self.players[1..].iter_mut().zip(&self.peers) {
                // Nach kurzem Ausfall Tasten loslassen, aber keine neue Flanke erzeugen.
                let control = if peer.age < 0.35 {
                    peer.input
                } else {
                    Controls {
                        push: peer.input.push,
                        right_push: peer.input.right_push,
                        tap: peer.input.tap,
                        tap_time: peer.input.tap_time,
                        ..Controls::default()
                    }
                };
                p.runner.step(STEP, control);
            }
        }
        if self.players.iter().all(|p| p.runner.finished()) {
            self.phase = Phase::Results;
            self.due = 0.;
        }
    }

    fn on_client(&mut self, message: Packet, addr: SocketAddr) {
        let host = &mut self.peers[0];
        if addr != host.addr {
            return;
        }
        match message {
            Packet::Reject(token, reason) if token == self.token && self.me == u8::MAX => {
                self.fail(reason)
            }
            Packet::Closed(token) if token == self.token => {
                self.fail("Der Host hat das Spiel beendet.".into())
            }
            Packet::State {
                token,
                serial,
                race,
                me,
                phase,
                countdown,
                mut players,
            } if token == self.token && serial > host.serial => {
                host.age = 0.;
                host.serial = serial;
                if phase != self.phase || self.me == u8::MAX {
                    self.due = 0.;
                }
                for p in &mut players {
                    let r = &mut p.runner;
                    self.targets[p.id as usize] = *r;
                    if phase == Phase::Racing
                        && self.phase == phase
                        && race == self.race
                        && matches!(r.state, SKATE | EXTRA | EXIT)
                    {
                        if let Some(old) = self.players.iter().find(|old| old.id == p.id) {
                            let prev = old.runner;
                            if (prev.lap, prev.state, prev.loops) == (r.lap, r.state, r.loops)
                                && (prev.s - r.s).abs() < 4.
                            {
                                r.s = prev.s;
                                r.x = prev.x;
                            }
                        }
                    }
                }
                self.race = race;
                self.me = me;
                self.phase = phase;
                self.countdown = countdown;
                self.players = players;
            }
            _ => {}
        }
    }

    // Nur die Bewegung zwischen zwei Paketen glätten. Im Taktspiel bleiben
    // Zeit und Takt zusammen auf dem letzten bestätigten Stand.
    fn smooth(&mut self, dt: f32) {
        let age = self.peers[0].age;
        if self.phase == Phase::Countdown && age > 0. {
            self.countdown = (self.countdown - dt).max(0.);
        }
        if self.phase != Phase::Racing {
            return;
        }
        let mix = 1. - (-35. * dt).exp();
        let lag = age.min(0.1);
        let step = (0.1 + dt - age).clamp(0., dt);
        for p in &mut self.players {
            let t = self.targets[p.id as usize];
            if !matches!(t.state, SKATE | EXTRA | EXIT) {
                continue;
            }
            let r = &mut p.runner;
            let end = t.distance_limit();
            r.s += t.speed * step;
            r.s = (r.s + (t.s + t.speed * lag - r.s) * mix).clamp(0., end);
            r.x += (t.x - r.x) * mix;
            r.time = t.time + lag;
        }
    }
}
