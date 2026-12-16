//! Kleine, wiederholte UDP-Snapshots; Ergebnisse sind an Partie und Runde gebunden.
use super::Hill;
use std::{
    hash::BuildHasher,
    net::{Ipv4Addr, SocketAddr, UdpSocket},
};
pub const PORT: u16 = 42738;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Lobby,
    Active,
    Board,
    Disconnected,
}
#[derive(Default, Clone, Copy, Debug, PartialEq)]
pub(super) struct Resultat {
    pub meters: f32,
    pub points: f32,
    pub style: f32,
    pub wind: f32,
    pub speed: f32,
    pub telemark: bool,
    pub crash: bool,
}
#[derive(Clone, Debug)]
pub struct Player {
    pub id: u8,
    pub name: String,
    pub results: [Option<Resultat>; 2],
}
struct Peer {
    addr: SocketAddr,
    token: u64,
    id: u8,
    age: f32,
}
pub struct Session {
    pub players: Vec<Player>,
    pub me: u8,
    pub hill: Hill,
    pub seed: u32,
    pub round: usize,
    pub phase: Phase,
    pub error: Option<String>,
    socket: UdpSocket,
    peers: Vec<Peer>,
    token: u64,
    serial: u64,
    seen: u64,
    game: u64,
    due: f32,
    pending: Option<Resultat>,
    name: String,
}
fn nonce() -> u64 {
    std::collections::hash_map::RandomState::new().hash_one(std::time::SystemTime::now())
}
fn clean(s: &str) -> String {
    let s: String = s
        .chars()
        .filter(|c| !c.is_control() && *c != '|')
        .take(24)
        .collect();
    if s.trim().is_empty() {
        "Gast".into()
    } else {
        s.trim().into()
    }
}
fn socket(port: u16) -> Result<UdpSocket, String> {
    let s =
        UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(|e| format!("UDP {port}: {e}"))?;
    s.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(s)
}
fn send(s: &UdpSocket, a: SocketAddr, v: &str) {
    let _ = s.send_to(v.as_bytes(), a);
}
fn receive(s: &UdpSocket) -> Option<(String, SocketAddr)> {
    let mut b = [0; 4096];
    let (n, a) = s.recv_from(&mut b).ok()?;
    Some((std::str::from_utf8(&b[..n]).ok()?.to_owned(), a))
}
fn result(r: Option<Resultat>) -> String {
    match r {
        None => "-".into(),
        Some(r) => format!(
            "{},{},{},{},{},{},{}",
            r.meters, r.points, r.style, r.wind, r.speed, r.telemark as u8, r.crash as u8
        ),
    }
}
fn parse_result(s: &str) -> Option<Option<Resultat>> {
    if s == "-" {
        return Some(None);
    }
    let v: Vec<_> = s.split(',').collect();
    if v.len() != 7 {
        return None;
    }
    let mut f = [0.; 5];
    for i in 0..5 {
        f[i] = v[i].parse::<f32>().ok()?;
        if !f[i].is_finite() || f[i].abs() > 100000. {
            return None;
        }
    }
    Some(Some(Resultat {
        meters: f[0],
        points: f[1],
        style: f[2],
        wind: f[3],
        speed: f[4],
        telemark: match v[5] {
            "0" => false,
            "1" => true,
            _ => return None,
        },
        crash: match v[6] {
            "0" => false,
            "1" => true,
            _ => return None,
        },
    }))
}
impl Session {
    pub fn host(name: &str, hill: Hill) -> Result<Self, String> {
        Self::new(name, hill, None)
    }
    pub fn join(name: &str, ip: &str) -> Result<Self, String> {
        let a = ip
            .trim()
            .parse::<SocketAddr>()
            .or_else(|_| ip.trim().parse::<Ipv4Addr>().map(|ip| (ip, PORT).into()))
            .map_err(|_| "Bitte IPv4-Adresse eingeben.".to_string())?;
        if !a.is_ipv4()
            || a.ip().is_unspecified()
            || a.ip().is_multicast()
            || a.ip() == Ipv4Addr::BROADCAST
            || a.port() == 0
        {
            return Err("Ungültige Adresse".into());
        }
        Self::new(name, Hill::Bergisel, Some(a))
    }
    fn new(name: &str, hill: Hill, server: Option<SocketAddr>) -> Result<Self, String> {
        let token = nonce();
        let name = clean(name);
        Ok(Self {
            socket: socket(if server.is_some() { 0 } else { PORT })?,
            players: if server.is_none() {
                vec![Player {
                    id: 0,
                    name: name.clone(),
                    results: [None; 2],
                }]
            } else {
                vec![]
            },
            me: if server.is_some() { 255 } else { 0 },
            hill,
            seed: nonce() as u32,
            round: 0,
            phase: Phase::Lobby,
            error: None,
            peers: server
                .map(|addr| {
                    vec![Peer {
                        addr,
                        token,
                        id: 0,
                        age: 0.,
                    }]
                })
                .unwrap_or_default(),
            token,
            serial: 0,
            seen: 0,
            game: nonce(),
            due: 0.,
            pending: None,
            name,
        })
    }
    pub fn is_host(&self) -> bool {
        self.me == 0
    }
    pub fn local(&self) -> Option<&Player> {
        self.players.iter().find(|p| p.id == self.me)
    }
    pub fn addresses(&self) -> String {
        if !self.is_host() {
            return self.peers[0].addr.to_string();
        }
        let mut ips = vec![];
        for dest in ["192.168.0.1", "10.0.0.1", "172.16.0.1"] {
            if let Ok(s) = socket(0) {
                if s.connect(format!("{dest}:{PORT}")).is_ok() {
                    if let Ok(a) = s.local_addr() {
                        let ip = a.ip().to_string();
                        if !ips.contains(&ip) {
                            ips.push(ip)
                        }
                    }
                }
            }
        }
        if ips.is_empty() {
            "127.0.0.1".into()
        } else {
            ips.join(" / ")
        }
    }
    pub fn start(&mut self) {
        if !self.is_host()
            || self.players.len() < 2
            || !matches!(self.phase, Phase::Lobby | Phase::Board)
        {
            return;
        }
        if self.phase == Phase::Board && self.round == 0 {
            self.round = 1
        } else {
            self.round = 0;
            self.seed = nonce() as u32;
            self.game = nonce();
            for p in &mut self.players {
                p.results = [None; 2]
            }
        }
        self.pending = None;
        self.phase = Phase::Active;
        self.due = 0.;
    }
    pub fn submit(&mut self, r: Resultat) {
        if self.phase != Phase::Active || parse_result(&result(Some(r))).is_none() {
            return;
        }
        if self.is_host() {
            if self.players[0].results[self.round].is_none() {
                self.players[0].results[self.round] = Some(r)
            }
        } else {
            self.pending = Some(r)
        }
        self.due = 0.;
    }
    fn board(&mut self) {
        if self.phase == Phase::Active
            && self.players.iter().all(|p| p.results[self.round].is_some())
        {
            self.phase = Phase::Board;
            self.due = 0.;
        }
    }
    pub fn update(&mut self, dt: f32) {
        if self.phase == Phase::Disconnected {
            return;
        }
        let dt = if dt.is_finite() { dt.max(0.) } else { 0. };
        self.due -= dt;
        for p in &mut self.peers {
            p.age += dt
        }
        for _ in 0..128 {
            let Some((s, a)) = receive(&self.socket) else {
                break;
            };
            let v: Vec<_> = s.split('|').collect();
            if v.first() != Some(&"GSJ1") {
                continue;
            }
            if self.is_host() {
                self.host_packet(&v, a)
            } else {
                self.client_packet(&v, a)
            }
        }
        if self.is_host() {
            let lost: Vec<_> = self
                .peers
                .iter()
                .filter(|p| p.age > 8.)
                .map(|p| p.id)
                .collect();
            self.peers.retain(|p| !lost.contains(&p.id));
            self.players.retain(|p| !lost.contains(&p.id));
            self.board();
        } else if self.peers[0].age > 8. {
            self.error = Some("Verbindung zum Host verloren.".into());
            self.phase = Phase::Disconnected;
        }
        if self.due <= 0. && self.phase != Phase::Disconnected {
            self.transmit();
            self.due = 0.15;
        }
    }
    fn host_packet(&mut self, v: &[&str], a: SocketAddr) {
        match v.get(1).copied() {
            Some("Q") if self.phase == Phase::Lobby && self.players.len() < 8 => send(
                &self.socket,
                a,
                &format!("GSJ1|R|{}|{}|{}", self.token, self.name, self.players.len()),
            ),
            Some("J") if v.len() == 4 => {
                let Ok(token) = v[2].parse() else { return };
                if let Some(p) = self
                    .peers
                    .iter_mut()
                    .find(|p| p.addr == a && p.token == token)
                {
                    p.age = 0.;
                    self.due = 0.;
                    return;
                }
                if self.phase != Phase::Lobby || self.players.len() >= 8 {
                    send(
                        &self.socket,
                        a,
                        &format!("GSJ1|X|{token}|Lobby voll oder Partie läuft."),
                    );
                    return;
                }
                if self.peers.iter().any(|p| p.addr == a) {
                    return;
                }
                let id = (1..8)
                    .find(|id| !self.players.iter().any(|p| p.id == *id))
                    .unwrap();
                self.players.push(Player {
                    id,
                    name: clean(v[3]),
                    results: [None; 2],
                });
                self.peers.push(Peer {
                    addr: a,
                    token,
                    id,
                    age: 0.,
                });
                self.due = 0.;
            }
            Some("P") if v.len() == 6 => {
                let Some(p) = self
                    .peers
                    .iter_mut()
                    .find(|p| p.addr == a && v[2].parse::<u64>() == Ok(p.token))
                else {
                    return;
                };
                p.age = 0.;
                if v[3].parse::<u64>() == Ok(self.game)
                    && v[4].parse::<usize>() == Ok(self.round)
                    && self.phase == Phase::Active
                {
                    if let Some(Some(r)) = parse_result(v[5]) {
                        if let Some(player) = self.players.iter_mut().find(|x| x.id == p.id) {
                            if player.results[self.round].is_none() {
                                player.results[self.round] = Some(r);
                                self.due = 0.;
                            }
                        }
                    }
                }
            }
            Some("L") if v.len() == 3 => {
                if let Some(i) = self
                    .peers
                    .iter()
                    .position(|p| p.addr == a && v[2].parse::<u64>() == Ok(p.token))
                {
                    let id = self.peers.remove(i).id;
                    self.players.retain(|p| p.id != id);
                    self.due = 0.;
                }
            }
            _ => {}
        }
    }
    fn transmit(&mut self) {
        if self.is_host() {
            self.serial += 1;
            let players = self
                .players
                .iter()
                .map(|p| {
                    format!(
                        "{}~{}~{}~{}",
                        p.id,
                        p.name.replace('~', " "),
                        result(p.results[0]),
                        result(p.results[1])
                    )
                })
                .collect::<Vec<_>>()
                .join("|");
            for p in &self.peers {
                send(
                    &self.socket,
                    p.addr,
                    &format!(
                        "GSJ1|S|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                        p.token,
                        self.serial,
                        self.game,
                        p.id,
                        if self.hill == Hill::Kulm { 1 } else { 0 },
                        self.seed,
                        self.round,
                        self.phase as u8,
                        players
                    ),
                )
            }
        } else {
            let p = &self.peers[0];
            let s = if self.me == 255 {
                format!("GSJ1|J|{}|{}", self.token, self.name)
            } else {
                format!(
                    "GSJ1|P|{}|{}|{}|{}",
                    self.token,
                    self.game,
                    self.round,
                    result(self.pending)
                )
            };
            send(&self.socket, p.addr, &s)
        }
    }
    fn client_packet(&mut self, v: &[&str], a: SocketAddr) {
        if a != self.peers[0].addr
            || v.get(2).and_then(|s| s.parse::<u64>().ok()) != Some(self.token)
        {
            return;
        }
        if v.get(1) == Some(&"X") {
            self.error = Some(v.get(3).unwrap_or(&"Host beendet").to_string());
            self.phase = Phase::Disconnected;
            return;
        }
        if v.get(1) != Some(&"S") || v.len() < 11 {
            return;
        }
        let Ok(serial) = v[3].parse::<u64>() else {
            return;
        };
        if serial <= self.seen {
            return;
        }
        let (Ok(game), Ok(me), Ok(seed), Ok(round)) = (
            v[4].parse::<u64>(),
            v[5].parse::<u8>(),
            v[7].parse::<u32>(),
            v[8].parse::<usize>(),
        ) else {
            return;
        };
        if round > 1 {
            return;
        }
        let hill = match v[6] {
            "0" => Hill::Bergisel,
            "1" => Hill::Kulm,
            _ => return,
        };
        let phase = match v[9] {
            "0" => Phase::Lobby,
            "1" => Phase::Active,
            "2" => Phase::Board,
            _ => return,
        };
        let mut players = vec![];
        for s in &v[10..] {
            let f: Vec<_> = s.split('~').collect();
            if f.len() != 4 {
                return;
            }
            let Ok(id) = f[0].parse::<u8>() else { return };
            if id > 7 || players.iter().any(|p: &Player| p.id == id) {
                return;
            }
            let (Some(r0), Some(r1)) = (parse_result(f[2]), parse_result(f[3])) else {
                return;
            };
            players.push(Player {
                id,
                name: clean(f[1]),
                results: [r0, r1],
            });
        }
        if players.len() > 8
            || !players.iter().any(|p| p.id == me)
            || !players.iter().any(|p| p.id == 0)
        {
            return;
        }
        if game != self.game || round != self.round {
            self.pending = None
        }
        self.players = players;
        self.me = me;
        self.game = game;
        self.seed = seed;
        self.round = round;
        self.hill = hill;
        self.phase = phase;
        self.seen = serial;
        self.peers[0].age = 0.;
    }
}
impl Drop for Session {
    fn drop(&mut self) {
        for p in &self.peers {
            for _ in 0..3 {
                send(
                    &self.socket,
                    p.addr,
                    &if self.is_host() {
                        format!("GSJ1|X|{}|Host hat die Partie beendet.", p.token)
                    } else {
                        format!("GSJ1|L|{}", self.token)
                    },
                );
            }
        }
    }
}
pub struct Discovery {
    pub rooms: Vec<(String, String)>,
    socket: UdpSocket,
    found: Vec<(String, String, f32)>,
    due: f32,
}
impl Discovery {
    pub fn new() -> Result<Self, String> {
        let s = socket(0)?;
        s.set_broadcast(true).map_err(|e| e.to_string())?;
        Ok(Self {
            rooms: vec![],
            socket: s,
            found: vec![],
            due: 0.,
        })
    }
    pub fn update(&mut self, dt: f32) {
        let dt = if dt.is_finite() { dt.max(0.) } else { 0. };
        self.due -= dt;
        for r in &mut self.found {
            r.2 += dt
        }
        self.found.retain(|r| r.2 < 3.5);
        if self.due <= 0. {
            for ip in [Ipv4Addr::BROADCAST, Ipv4Addr::LOCALHOST] {
                send(&self.socket, (ip, PORT).into(), "GSJ1|Q")
            }
            self.due = 1.;
        }
        for _ in 0..64 {
            let Some((s, a)) = receive(&self.socket) else {
                break;
            };
            let v: Vec<_> = s.split('|').collect();
            if a.port() != PORT || v.len() != 5 || v[0] != "GSJ1" || v[1] != "R" {
                continue;
            }
            let ip = a.ip().to_string();
            let label = format!("{}  {}/8", clean(v[3]), v[4]);
            if let Some(r) = self.found.iter_mut().find(|r| r.1 == ip) {
                *r = (label, ip, 0.)
            } else if self.found.len() < 64 {
                self.found.push((label, ip, 0.))
            }
        }
        self.rooms = self
            .found
            .iter()
            .map(|r| (r.0.clone(), r.1.clone()))
            .collect();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn result_wire() {
        let r = Resultat {
            wind: -4.2,
            meters: 125.,
            telemark: true,
            ..Default::default()
        };
        assert_eq!(parse_result(&result(Some(r))), Some(Some(r)));
        assert!(parse_result("NaN,1,2,3,4,0,0").is_none());
    }
    #[test]
    fn names() {
        assert_eq!(clean("a|b\n"), "ab");
    }
}
