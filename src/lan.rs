//! LAN über UDP/IPv4. Nur der Host führt die Physik aus. Jeder Spielstand
//! ersetzt ältere Pakete vollständig, daher sind keine Nachsendungen nötig.
use crate::course::{self, Track};
use crate::cup::{Cup, PREPARATION};
use crate::look::Look;
use crate::sport::Sport;
use crate::weather::{Setup, Tune, Weather};
#[derive(Clone, Copy, Debug, Default)]
struct Preparation {
    track: Track,
    setup: Setup,
    editing: bool,
}
use crate::race::{Input, Rider, STEP};
use std::hash::BuildHasher;
use std::io::ErrorKind;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
#[cfg(test)]
mod tests;
mod wire;
use wire::Message;

pub const PORT: u16 = 42736;
pub const MAX_PLAYERS: usize = 8;
const COUNTDOWN: f32 = 3.;
const TIMEOUT: f32 = 6.;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum Phase {
    Connecting,
    Lobby,
    Countdown,
    Racing,
    Results,
    Disconnected,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub tune: Tune,
    pub editing: bool,
    pub look: Look,
    pub id: u8,
    pub name: String,
    pub rider: Rider,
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
    let socket = UdpSocket::bind((ip, port)).map_err(|e| match e.kind() {
        ErrorKind::AddrInUse => format!("UDP-Port {port} ist bereits belegt."),
        _ => format!("LAN nicht verfügbar ({e})"),
    })?;
    socket.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(socket)
}

// Auch bei dauerhaft ankommenden Paketen genügend Zeit fürs Zeichnen lassen.
fn receive(socket: &UdpSocket) -> Result<Option<(Message, SocketAddr)>, String> {
    let mut buffer = [0; wire::LIMIT + 1];
    match socket.recv_from(&mut buffer) {
        Ok((n, addr)) => Ok(wire::Message::decode(&buffer[..n]).map(|m| (m, addr))),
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

#[derive(Clone, Debug)]
pub struct Room {
    pub cup: bool,
    pub address: String,
    pub host: String,
    pub players: usize,
    pub phase: Phase,
    pub course: Track,
    pub sport: Sport,
    pub weather: Weather,
    age: f32,
}

pub struct Discovery {
    pub rooms: Vec<Room>,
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
            socket,
            due: 0.,
            destination: (Ipv4Addr::BROADCAST, PORT).into(),
        })
    }

    pub fn update(&mut self, dt: f32) {
        self.due -= dt;
        if self.due <= 0. {
            Message::Search.send(&self.socket, self.destination);
            self.due = 1.;
        }
        self.rooms.retain_mut(|r| {
            r.age += dt;
            r.age < 3.5
        });
        for _ in 0..32 {
            let Ok(Some((message, addr))) = receive(&self.socket) else {
                break;
            };
            if addr.port() != self.destination.port() {
                continue;
            }
            if let Message::Room(host, players, phase, course, weather, cup, sport) = message {
                let address = if addr.port() == PORT {
                    addr.ip().to_string()
                } else {
                    addr.to_string()
                };
                let room = Room {
                    sport,
                    cup,
                    course,
                    weather,
                    host,
                    players,
                    phase,
                    address,
                    age: 0.,
                };
                if let Some(old) = self.rooms.iter_mut().find(|r| r.address == room.address) {
                    *old = room;
                } else if self.rooms.len() < 64 {
                    self.rooms.push(room);
                }
            }
        }
    }
}

struct Peer {
    addr: SocketAddr,
    token: u64,
    id: u8,
    serial: u64,
    age: f32,
    input: Input,
}

impl Peer {
    fn new(addr: SocketAddr, token: u64, id: u8) -> Self {
        Self {
            addr,
            token,
            id,
            serial: 0,
            age: 0.,
            input: Input::default(),
        }
    }
}

pub struct Session {
    pub computer: Option<crate::bots::Field>,
    controls: [Input; MAX_PLAYERS],
    ticks: u32,
    start_delay: [u32; 8],
    pub cup: Option<Cup>,
    pub preparation: Option<f32>,
    times: [u32; 8],
    pub players: Vec<Player>,
    pub me: u8,
    pub phase: Phase,
    pub course: Track,
    pub sport: Sport,
    pub weather: Weather,
    pub countdown: f32,
    pub error: Option<String>,
    host: bool,
    choice: Tune,
    editing: bool,
    look: Look,
    name: String,
    socket: UdpSocket,
    peers: Vec<Peer>,
    serial: u64,
    due: f32,
    fraction: f32,
    targets: [Rider; MAX_PLAYERS],
}

impl Session {
    /// Für den integrierten Grafiktest wird ausschließlich Loopback verwendet.
    pub fn local_grid(count: usize) -> Result<(Self, Vec<Self>), String> {
        let host = Self::new("Mira", bind(Ipv4Addr::LOCALHOST, 0)?, None).with_look(Look {
            racer: 1,
            helmet: 5,
            lens: 1,
            ..Look::default()
        });
        let address = host
            .socket
            .local_addr()
            .map_err(|e| e.to_string())?
            .to_string();
        let clients = ["Lukas", "Anna", "Max", "Nina", "Leo", "Eva", "Paul"]
            .into_iter()
            .take(count - 1)
            .enumerate()
            .map(|(i, name)| {
                Self::join(name, &address).map(|session| {
                    session.with_look(Look {
                        racer: [2, 3, 0, 3, 2, 1, 0][i],
                        helmet: (i % 6) as u8,
                        lens: ((i + 2) % 5) as u8,
                        ..Look::default()
                    })
                })
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok((host, clients))
    }

    pub fn with_look(mut self, look: Look) -> Self {
        self.look = look;
        if self.host {
            self.players[0].look = look;
        }
        self
    }

    pub fn computer(name: &str, field: crate::bots::Field) -> Result<Self, String> {
        let mut n = Self::new(name, bind(Ipv4Addr::LOCALHOST, 0)?, None);
        n.computer = Some(field);
        for i in 0..field.count {
            let nick = field.name(i);
            if name.to_lowercase() == nick.to_lowercase() {
                return Err("Name bereits von der KI belegt. Mit N ändern.".into());
            }
            n.players.push(Player {
                id: (i + 1) as u8,
                name: nick.into(),
                look: field.look(i),
                rider: Rider::default(),
                tune: Tune::default(),
                editing: false,
            });
        }
        n.reset_bots();
        n.lobby();
        Ok(n)
    }
    fn reset_bots(&mut self) {
        if let Some(field) = self.computer {
            for p in &mut self.players[1..] {
                p.tune = field.tune(self.course, self.weather, p.id);
                p.rider.kit = p.tune.kit;
                p.editing = false;
            }
        }
    }
    pub fn host(name: &str) -> Result<Self, String> {
        Ok(Self::new(name, bind(Ipv4Addr::UNSPECIFIED, PORT)?, None))
    }

    pub fn join(name: &str, address: &str) -> Result<Self, String> {
        let address = address.trim();
        let addr = address
            .parse::<SocketAddrV4>()
            .or_else(|_| address.parse().map(|ip| SocketAddrV4::new(ip, PORT)))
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
            bind(Ipv4Addr::UNSPECIFIED, 0)?,
            Some(addr.into()),
        ))
    }

    fn new(name: &str, socket: UdpSocket, server: Option<SocketAddr>) -> Self {
        let name = clean_name(name);
        let host = server.is_none();
        let mut peers = vec![];
        let mut players = vec![];
        if let Some(addr) = server {
            let token = std::collections::hash_map::RandomState::new().hash_one(addr);
            peers.push(Peer::new(addr, token, 0));
        } else {
            players.push(Player {
                tune: Tune::default(),
                editing: false,
                id: 0,
                look: Look::default(),
                name: name.clone(),
                rider: Rider::new(0.),
            });
        }
        Self {
            players,
            cup: None,
            preparation: None,
            times: [0; 8],
            computer: None,
            controls: [Input::default(); MAX_PLAYERS],
            ticks: 0,
            start_delay: [0; 8],
            me: if host { 0 } else { u8::MAX },
            course: course::active(),
            sport: crate::sport::active(),
            weather: Weather::Original,
            choice: Tune::default(),
            editing: false,
            phase: if host {
                Phase::Lobby
            } else {
                Phase::Connecting
            },
            countdown: 0.,
            error: None,
            host,
            look: Look::default(),
            name,
            socket,
            peers,
            serial: 0,
            due: 0.,
            fraction: 0.,
            targets: [Rider::default(); MAX_PLAYERS],
        }
    }

    pub fn prepare(&mut self, tune: Tune, editing: bool) {
        if self.phase != Phase::Lobby {
            return;
        }
        self.choice = tune;
        self.editing = editing;
        if self.host {
            self.players[0].tune = tune;
            self.players[0].rider.kit = tune.kit;
            self.players[0].editing = editing;
        }
        self.due = 0.;
    }
    pub fn configure(&mut self, track: Track, setup: Setup) {
        if self.host && self.phase == Phase::Lobby && self.cup.is_none() {
            if (self.course, self.weather) != (track, setup.weather) {
                for p in &mut self.players[1..] {
                    p.tune = Tune::default();
                    p.editing = true;
                }
            }
            self.course = track;
            self.weather = setup.weather;
            self.reset_bots();
            self.prepare(setup.tune, false);
        }
    }
    pub fn selected_tune(&self) -> Tune {
        if self.phase == Phase::Lobby {
            self.choice
        } else {
            self.local().map_or(self.choice, |p| p.tune)
        }
    }
    pub fn is_host(&self) -> bool {
        self.host
    }

    pub fn local(&self) -> Option<&Player> {
        self.players.iter().find(|p| p.id == self.me)
    }

    pub fn addresses(&self) -> Vec<String> {
        // UDP connect wählt nur die lokale Route, es wird nichts versendet.
        let mut result = vec![];
        for ip in [
            Ipv4Addr::new(192, 168, 0, 1),
            Ipv4Addr::new(10, 0, 0, 1),
            Ipv4Addr::new(172, 16, 0, 1),
            Ipv4Addr::new(224, 0, 0, 1),
        ] {
            if let Ok(s) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) {
                if let Ok(addr) = s.connect((ip, PORT)).and_then(|_| s.local_addr()) {
                    let value = addr.ip().to_string();
                    if !addr.ip().is_loopback() && !result.contains(&value) {
                        result.push(value);
                    }
                }
            }
        }
        result
    }

    pub fn cup_lobby(&mut self, mut cup: Cup, tune: Tune) -> Result<(), String> {
        if !self.host || cup.finished() || !matches!(self.phase, Phase::Lobby | Phase::Results) {
            return Err("Diese Saison ist bereits beendet.".into());
        }
        if cup.computer != self.computer {
            return Err("Die Saison gehört zu einem anderen Spielmodus.".into());
        }
        for p in &mut self.players {
            let i = cup.register(&p.name, p.look)?;
            p.name.clone_from(&cup.field[i].name);
            p.editing = p.id != 0;
        }
        if cup.field[0].name != self.players[0].name {
            return Err("Die Saison gehört einem anderen Host.".into());
        }
        (self.course, self.weather) = cup.event(false);
        crate::course::set_second_run(cup.slalom && cup.done % 2 == 1);
        self.cup = Some(cup);
        self.reset_bots();
        self.times = [0; 8];
        self.preparation = None;
        self.lobby();
        self.prepare(tune, false);
        Ok(())
    }
    pub fn begin_preparation(&mut self) {
        if self.host
            && self.cup.is_some()
            && self.phase == Phase::Lobby
            && self.players.len() >= 2
            && self.preparation.is_none()
        {
            self.preparation = Some(PREPARATION);
            self.due = 0.;
        }
    }

    pub fn restart_computer(&mut self) -> bool {
        if self.computer.is_none()
            || self.players[0].rider.out()
            || !matches!(self.phase, Phase::Racing | Phase::Countdown)
        {
            return false;
        }
        self.times.fill(0);
        self.lobby();
        self.start()
    }
    // Dieselbe Reihenfolge steuert die Physik beim Host und die Startboxen auf allen PCs.
    pub fn start_slots(&self) -> Option<[Option<u8>; 8]> {
        let cup = self.cup.as_ref().filter(|c| c.slalom && c.done % 2 == 1)?;
        let order = cup.start_order(self.players.iter().filter_map(|p| cup.index(&p.name)));
        let mut slots = [None; 8];
        for p in &self.players {
            if let Some(idx) = cup.index(&p.name) {
                slots[p.id as usize] = order.iter().position(|&i| i == idx).map(|s| s as u8);
            }
        }
        Some(slots)
    }

    pub fn start(&mut self) -> bool {
        if self.cup.is_some()
            && (self.phase != Phase::Lobby
                || (self.computer.is_none() && self.preparation.is_none()))
        {
            return false;
        }
        if !self.host
            || self.players.len() < 2
            || self.players.iter().any(|p| p.editing)
            || !matches!(self.phase, Phase::Lobby | Phase::Results)
        {
            return false;
        }
        self.preparation = None;
        self.lobby();
        if let Some(cup) = &mut self.cup {
            for p in &self.players {
                let idx = cup.index(&p.name).unwrap();
                cup.field[idx].kit = p.tune.kit;
            }
        }
        self.start_delay.fill(0);
        if let Some(slots) = self.start_slots() {
            for p in &mut self.players {
                if let Some(slot) = slots[p.id as usize] {
                    self.start_delay[p.id as usize] = (slot as f32 / STEP).round() as u32;
                } else {
                    // Nach einem Ausfall in Lauf eins gibt es keinen zweiten Start.
                    p.rider.fall = 1;
                    let idx = self.cup.as_ref().unwrap().index(&p.name).unwrap();
                    self.times[idx] = crate::cup::DNF;
                }
            }
        }
        self.phase = Phase::Countdown;
        self.countdown = COUNTDOWN;
        true
    }

    pub fn local_clock(&self, id: u8) -> (Phase, f32) {
        if self.host && matches!(self.phase, Phase::Countdown | Phase::Racing) {
            let remaining = self.start_delay[id as usize].saturating_sub(self.ticks);
            if remaining > 0 {
                return (Phase::Countdown, self.countdown + remaining as f32 * STEP);
            }
        }
        (self.phase, self.countdown)
    }

    pub fn lobby(&mut self) {
        if !self.host || self.phase == Phase::Disconnected {
            return;
        }
        self.phase = Phase::Lobby;
        self.countdown = 0.;
        self.fraction = 0.;
        self.ticks = 0;
        self.controls.fill(Input::default());
        self.due = 0.;
        let center = (self.players.len() - 1) as f32 * 0.5;
        for (i, p) in self.players.iter_mut().enumerate() {
            p.rider = Rider::new((i as f32 - center) * crate::start::LANE);
            p.rider.kit = p.tune.kit;
        }
    }

    pub fn leave(&mut self) {
        if self.phase == Phase::Disconnected {
            return;
        }
        for peer in &self.peers {
            let msg = if self.host {
                Message::Closed(peer.token)
            } else {
                Message::Leave(peer.token)
            };
            for _ in 0..3 {
                msg.send(&self.socket, peer.addr);
            }
        }
        self.phase = Phase::Disconnected;
    }

    fn fail(&mut self, message: String) {
        self.error = Some(message);
        self.leave();
    }

    pub fn update(&mut self, dt: f32, input: Input) {
        self.sport.during(|| self.advance_session(dt, input));
    }
    fn advance_session(&mut self, dt: f32, input: Input) {
        if self.phase == Phase::Disconnected {
            return;
        }
        let dt = dt.max(0.);
        self.due -= dt;
        for peer in &mut self.peers {
            peer.age += dt;
        }
        if self.computer.is_some() {
            self.course.during(|| self.advance(dt.min(0.25), input));
            if self.players[0].rider.out() && self.players[0].rider.done() {
                self.finish_bots();
            }
            return;
        }
        let previous = (self.phase, self.course, self.weather);
        for _ in 0..128 {
            match receive(&self.socket) {
                Ok(Some((msg, addr))) if self.host => self.on_host(msg, addr),
                Ok(Some((msg, addr))) => self.on_client(msg, addr),
                Ok(None) => break,
                Err(e) => self.fail(e),
            }
            if self.phase == Phase::Disconnected {
                return;
            }
        }
        if self.host {
            self.course.during(|| self.advance(dt.min(0.25), input));
        } else if self.peers[0].age >= TIMEOUT {
            self.fail(if self.phase == Phase::Connecting {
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
            // Vor der ersten Bestätigung lädt das Spiel die lokal gespeicherten Kufen.
            if self.phase == Phase::Lobby && previous != (self.phase, self.course, self.weather) {
                self.due = 0.;
                return;
            }
        }
        if self.due <= 0. {
            self.serial += 1;
            self.due = match self.phase {
                Phase::Connecting => 0.3,
                Phase::Lobby | Phase::Results => 0.2,
                _ if self.host => 1. / 30.,
                _ => 1. / 60.,
            };
            for peer in &self.peers {
                let msg = if self.host {
                    Message::State {
                        sport: self.sport,
                        course: self.course,
                        weather: self.weather,
                        cup: self.cup.clone(),
                        preparation: self.preparation,
                        token: peer.token,
                        serial: self.serial,
                        me: peer.id,
                        phase: self.local_clock(peer.id).0,
                        countdown: self.local_clock(peer.id).1,
                        players: self.players.clone(),
                    }
                } else if self.phase == Phase::Connecting {
                    Message::Join(peer.token, self.name.clone(), self.look)
                } else {
                    Message::Control(
                        peer.token,
                        self.serial,
                        input,
                        Preparation {
                            track: self.course,
                            setup: Setup {
                                weather: self.weather,
                                tune: self.choice,
                            },
                            editing: self.editing,
                        },
                    )
                };
                msg.send(&self.socket, peer.addr);
            }
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.leave();
    }
}

impl Session {
    fn on_host(&mut self, msg: Message, addr: SocketAddr) {
        match msg {
            Message::Search => {
                Message::Room(
                    self.name.clone(),
                    self.players.len(),
                    self.phase,
                    self.course,
                    self.weather,
                    self.cup.is_some(),
                    self.sport,
                )
                .send(&self.socket, addr);
            }
            Message::Join(token, name, look) => {
                if let Some(peer) = self.peers.iter().find(|peer| peer.addr == addr) {
                    if peer.token == token {
                        self.due = 0.;
                    }
                    return;
                }
                if self.phase != Phase::Lobby {
                    Message::Reject(
                        token,
                        "Bitte warten, bis der Host wieder in der Lobby ist.".into(),
                    )
                    .send(&self.socket, addr);
                    return;
                }
                let Some(id) =
                    (1..MAX_PLAYERS as u8).find(|id| self.players.iter().all(|p| p.id != *id))
                else {
                    Message::Reject(token, "Lobby voll (8 Spieler).".into())
                        .send(&self.socket, addr);
                    return;
                };
                let name = if let Some(cup) = &mut self.cup {
                    if self
                        .players
                        .iter()
                        .any(|p| p.name.to_lowercase() == name.to_lowercase())
                    {
                        Message::Reject(
                            token,
                            "Name bereits im Weltcup. Bitte mit N ändern.".into(),
                        )
                        .send(&self.socket, addr);
                        return;
                    }
                    match cup.register(&name, look) {
                        Ok(i) => cup.field[i].name.clone(),
                        Err(reason) => {
                            Message::Reject(token, reason.into()).send(&self.socket, addr);
                            return;
                        }
                    }
                } else if self
                    .players
                    .iter()
                    .any(|p| p.name.eq_ignore_ascii_case(&name))
                {
                    let short: String = name.chars().take(13).collect();
                    (2..=MAX_PLAYERS)
                        .map(|k| format!("{short} {k}"))
                        .find(|s| !self.players.iter().any(|p| p.name.eq_ignore_ascii_case(s)))
                        .unwrap_or(name)
                } else {
                    name
                };
                self.peers.push(Peer::new(addr, token, id));
                self.players.push(Player {
                    tune: self
                        .cup
                        .as_ref()
                        .map_or_else(Tune::default, |_| self.weather.recommended(self.course)),
                    editing: true,
                    id,
                    name,
                    look,
                    rider: Rider::default(),
                });
                self.lobby();
            }
            Message::Control(token, serial, input, prep) => {
                if let Some(peer) = self
                    .peers
                    .iter_mut()
                    .find(|p| p.addr == addr && p.token == token)
                {
                    if serial > peer.serial {
                        peer.serial = serial;
                        peer.age = 0.;
                        peer.input = input;
                        // Nur bestätigte Einstellungen zur aktuellen Lobby annehmen.
                        if self.phase == Phase::Lobby
                            && prep.track == self.course
                            && prep.setup.weather == self.weather
                        {
                            if let Some(p) = self.players.iter_mut().find(|p| p.id == peer.id) {
                                if (p.tune, p.editing) != (prep.setup.tune, prep.editing) {
                                    self.due = 0.;
                                }
                                p.tune = prep.setup.tune;
                                p.rider.kit = p.tune.kit;
                                p.editing = prep.editing;
                            }
                        }
                    }
                }
            }
            Message::Leave(token) => {
                if let Some(peer) = self
                    .peers
                    .iter_mut()
                    .find(|p| p.addr == addr && p.token == token)
                {
                    peer.age = TIMEOUT;
                }
            }
            _ => {}
        }
    }

    pub fn finish_bots(&mut self) {
        if self.computer.is_none() || self.phase != Phase::Racing || !self.players[0].rider.done() {
            return;
        }
        self.course.during(|| {
            for _ in 0..4200 {
                self.advance(0.25, Input::default());
                if self.phase == Phase::Results {
                    break;
                }
            }
        });
    }
    fn advance(&mut self, dt: f32, input: Input) {
        self.peers.retain(|p| p.age < TIMEOUT);
        if self.computer.is_none() && self.players.len() != self.peers.len() + 1 {
            self.players
                .retain(|p| p.id == 0 || self.peers.iter().any(|peer| peer.id == p.id));
            if self.phase == Phase::Lobby {
                if let Some(cup) = &mut self.cup {
                    // Ein kurzer Lobbybesuch belegt keinen der acht Saisonplätze.
                    cup.field.retain(|entry| {
                        entry.times.iter().any(|&v| v > 0)
                            || self.players.iter().any(|p| p.name == entry.name)
                    });
                }
            }
            self.due = 0.;
            if self.phase == Phase::Lobby || self.phase == Phase::Countdown && self.peers.is_empty()
            {
                self.lobby();
            }
        }
        if self.phase == Phase::Lobby {
            if let Some(left) = self.preparation {
                if self.players.len() < 2 {
                    self.preparation = None;
                    self.due = 0.;
                } else if left <= dt + 0.0001 {
                    // Der letzte bestätigte Satz Kufen gilt auch bei offenem Editor.
                    for p in &mut self.players {
                        p.editing = false;
                    }
                    self.editing = false;
                    self.start();
                    return;
                } else {
                    self.preparation = Some(left - dt);
                }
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
            let player = &mut self.players[0];
            if self.ticks >= self.start_delay[0] {
                Setup {
                    weather: self.weather,
                    tune: player.tune,
                }
                .during(|| player.rider.step(input));
            }
            if let Some(field) = self.computer {
                let run = self.cup.as_ref().map_or(0, |c| c.done);
                for p in &mut self.players[1..] {
                    if self.ticks < self.start_delay[p.id as usize] {
                        continue;
                    }
                    let input = &mut self.controls[p.id as usize];
                    Setup {
                        weather: self.weather,
                        tune: p.tune,
                    }
                    .during(|| {
                        if self.ticks.is_multiple_of(field.interval()) {
                            *input = field.control(p.id, &p.rider, run);
                        }
                        p.rider.step(*input);
                    });
                }
            }
            for (p, peer) in self.players[1..].iter_mut().zip(&self.peers) {
                debug_assert_eq!(p.id, peer.id);
                if self.ticks < self.start_delay[p.id as usize] {
                    continue;
                }
                let control = if peer.age < 0.35 {
                    peer.input
                } else {
                    Input::default()
                };
                Setup {
                    weather: self.weather,
                    tune: p.tune,
                }
                .during(|| p.rider.step(control));
            }
            self.ticks += 1;
        }
        if let Some(cup) = &self.cup {
            // Bereits im Ziel gewertete Zeiten bleiben auch bei späterer Trennung erhalten.
            for p in &self.players {
                if p.rider.finished() || p.rider.out() {
                    let i = cup.index(&p.name).unwrap();
                    if self.times[i] == 0 {
                        self.times[i] = if p.rider.out() {
                            crate::cup::DNF
                        } else {
                            (p.rider.result() * 100.).round() as u32
                        };
                    }
                }
            }
        }
        if self.players.iter().all(|p| p.rider.done()) {
            if let Some(cup) = &mut self.cup {
                cup.finish(self.times);
            }
            self.phase = Phase::Results;
            self.due = 0.;
        }
    }

    fn on_client(&mut self, msg: Message, addr: SocketAddr) {
        let host = &mut self.peers[0];
        if addr != host.addr {
            return;
        }
        match msg {
            Message::Reject(token, reason)
                if token == host.token && self.phase == Phase::Connecting =>
            {
                self.fail(reason)
            }
            Message::Closed(token) if token == host.token => {
                self.fail("Der Host hat das Spiel beendet.".into())
            }
            Message::State {
                sport,
                course,
                weather,
                cup,
                preparation,
                token,
                serial,
                me,
                phase,
                countdown,
                mut players,
            } if token == host.token && serial > host.serial => {
                host.age = 0.;
                host.serial = serial;
                if self.sport != sport || self.course != course || self.weather != weather {
                    self.choice = Tune::default();
                    self.editing = false;
                    self.due = 0.;
                }
                crate::course::set_second_run(
                    cup.as_ref()
                        .is_some_and(|c| c.slalom && c.current(phase == Phase::Results) % 2 == 1),
                );
                self.cup = cup;
                self.preparation = preparation;
                self.sport = sport;
                self.weather = weather;
                self.course = course;
                if phase != self.phase {
                    self.due = 0.;
                }
                for p in &mut players {
                    self.targets[p.id as usize] = p.rider;
                    if self.phase == Phase::Racing
                        && phase == Phase::Racing
                        && !p.rider.done()
                        && p.rider.s < self.course.info().length
                    {
                        if let Some(old) = self.players.iter().find(|other| other.id == p.id) {
                            if (old.rider.s - p.rider.s).abs() < 5. {
                                p.rider.x = old.rider.x;
                                p.rider.s = old.rider.s;
                                p.rider.air = old.rider.air;
                            }
                        }
                    }
                }
                self.players = players;
                self.phase = phase;
                self.me = me;
                self.countdown = countdown;
            }
            _ => {}
        }
    }

    // Bei Paketverlust höchstens 100 ms weiterzeichnen. Über Zieleinlauf
    // und Strafzeiten entscheidet ausschließlich der nächste Host-Spielstand.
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
        for p in &mut self.players {
            let t = self.targets[p.id as usize];
            if t.s >= self.course.info().length || t.done() {
                continue;
            }
            let r = &mut p.rider;
            let step = (0.1 + dt - age).clamp(0., dt);
            r.s += t.speed * step;
            r.x += t.vx * step;
            r.air += t.vy * step;
            r.s = (r.s + (t.s + t.speed * lag - r.s) * mix)
                .clamp(0., self.course.info().length - 0.001);
            r.x += (t.x + t.vx * lag - r.x) * mix;
            r.air = (r.air + (t.air + t.vy * lag - r.air) * mix).max(0.);
            if !t.out() {
                r.time = t.time + lag;
            }
        }
    }
}
