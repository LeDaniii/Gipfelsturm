//! Jedes Paket enthält den kompletten Stand bzw. alle aktuellen Eingaben.
use super::*;

const MAGIC: &[u8] = b"GSBIO\x02";
pub(super) const LIMIT: usize = 1200;

pub(super) enum Packet {
    Search,
    Room(u64, String, usize),
    Join(u64, String, Look),
    Reject(u64, String),
    Control(u64, u64, u32, Controls),
    Leave(u64),
    Closed(u64),
    State {
        token: u64,
        serial: u64,
        race: u32,
        me: u8,
        phase: Phase,
        countdown: f32,
        players: Vec<Player>,
    },
}

fn text(out: &mut Vec<u8>, value: &str) {
    out.push(value.len() as u8);
    out.extend(value.as_bytes());
}

impl Packet {
    pub(super) fn send(&self, socket: &UdpSocket, addr: SocketAddr) {
        let _ = socket.send_to(&self.encode(), addr);
    }

    pub(super) fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(if matches!(self, Self::State { .. }) {
            LIMIT
        } else {
            96
        });
        out.extend(MAGIC);
        match self {
            Self::Search => out.push(0),
            Self::Room(room, host, count) => {
                out.push(1);
                out.extend(room.to_le_bytes());
                out.push(*count as u8);
                text(&mut out, host);
            }
            Self::Join(token, name, look) => {
                out.push(2);
                out.extend(token.to_le_bytes());
                text(&mut out, name);
                out.extend(look.bytes());
            }
            Self::Reject(token, reason) => {
                out.push(3);
                out.extend(token.to_le_bytes());
                text(&mut out, reason);
            }
            Self::Control(token, serial, race, c) => {
                out.push(4);
                out.extend(token.to_le_bytes());
                out.extend(serial.to_le_bytes());
                out.extend(race.to_le_bytes());
                out.push(
                    c.left as u8
                        | (c.right as u8) << 1
                        | (c.pole as u8) << 2
                        | (c.sprint as u8) << 3
                        | (c.tuck as u8) << 4
                        | (c.right_push as u8) << 5,
                );
                out.extend(c.push.to_le_bytes());
                out.extend(c.tap.to_le_bytes());
                out.extend(c.tap_time.to_le_bytes());
            }
            Self::Leave(token) | Self::Closed(token) => {
                out.push(if matches!(self, Self::Leave(_)) { 5 } else { 6 });
                out.extend(token.to_le_bytes());
            }
            Self::State {
                token,
                serial,
                race,
                me,
                phase,
                countdown,
                players,
            } => {
                out.push(7);
                out.extend(token.to_le_bytes());
                out.extend(serial.to_le_bytes());
                out.extend(race.to_le_bytes());
                out.extend([*me, *phase as u8]);
                out.extend(countdown.to_le_bytes());
                out.push(players.len() as u8);
                for p in players {
                    out.push(p.id);
                    text(&mut out, &p.name);
                    out.extend(p.look.bytes());
                    let r = p.runner;
                    for x in [
                        r.time,
                        r.s,
                        r.x,
                        r.speed,
                        r.energy,
                        r.pulse,
                        r.stride,
                        r.pole,
                        r.tuck,
                        r.effort,
                        r.last_push,
                        r.since,
                        r.beat,
                        r.finish,
                        r.cycle_start,
                    ] {
                        out.extend(x.to_le_bytes());
                    }
                    out.extend([r.lap, r.state, r.loops, r.attempts]);
                    out.extend(r.hits.to_le_bytes());
                }
            }
        }
        debug_assert!(out.len() <= LIMIT);
        out
    }

    pub(super) fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() > LIMIT {
            return None;
        }
        let mut r = Reader(bytes.strip_prefix(MAGIC)?);
        let packet = match r.byte()? {
            0 => Self::Search,
            1 => {
                let id = r.serial()?;
                let count = r.count()?;
                Self::Room(id, r.name()?, count)
            }
            2 => Self::Join(r.serial()?, r.name()?, Look::read(r.read()?)?),
            3 => Self::Reject(r.serial()?, r.text()?),
            4 => {
                let token = r.serial()?;
                let serial = r.serial()?;
                let race = u32::from_le_bytes(r.read()?);
                let flags = r.byte()?;
                if flags >= 64 {
                    return None;
                }
                Self::Control(
                    token,
                    serial,
                    race,
                    Controls {
                        left: flags & 1 != 0,
                        right: flags & 2 != 0,
                        pole: flags & 4 != 0,
                        sprint: flags & 8 != 0,
                        tuck: flags & 16 != 0,
                        right_push: flags & 32 != 0,
                        push: u16::from_le_bytes(r.read()?),
                        tap: u16::from_le_bytes(r.read()?),
                        tap_time: r.float()?,
                    },
                )
            }
            5 => Self::Leave(r.serial()?),
            6 => Self::Closed(r.serial()?),
            7 => {
                let token = r.serial()?;
                let serial = r.serial()?;
                let race = u32::from_le_bytes(r.read()?);
                let me = r.id()?;
                let phase = match r.byte()? {
                    0 => Phase::Lobby,
                    1 => Phase::Countdown,
                    2 => Phase::Racing,
                    3 => Phase::Results,
                    _ => return None,
                };
                let countdown = r.float()?;
                if !(0. ..=COUNTDOWN).contains(&countdown)
                    || (countdown > 0.) != (phase == Phase::Countdown)
                {
                    return None;
                }
                let count = r.count()?;
                let mut players = Vec::with_capacity(count);
                let mut seen = [false; MAX];
                for i in 0..count {
                    let id = r.id()?;
                    if seen[id as usize] || (i == 0) != (id == 0) {
                        return None;
                    }
                    seen[id as usize] = true;
                    players.push(Player {
                        id,
                        name: r.name()?,
                        look: Look::read(r.read()?)?,
                        runner: r.runner()?,
                    });
                }
                if me == 0
                    || !seen[me as usize]
                    || (phase == Phase::Results && players.iter().any(|p| !p.runner.finished()))
                {
                    return None;
                }
                Self::State {
                    token,
                    serial,
                    race,
                    me,
                    phase,
                    countdown,
                    players,
                }
            }
            _ => return None,
        };
        r.0.is_empty().then_some(packet)
    }
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn read<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.0.split_off(..N)?.try_into().ok()
    }
    fn byte(&mut self) -> Option<u8> {
        self.0.split_off_first().copied()
    }
    fn serial(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.read()?))
    }
    fn float(&mut self) -> Option<f32> {
        let v = f32::from_le_bytes(self.read()?);
        (v.abs() < 1_000_000.).then_some(v)
    }
    fn count(&mut self) -> Option<usize> {
        let n = self.byte()? as usize;
        (1..=MAX).contains(&n).then_some(n)
    }
    fn id(&mut self) -> Option<u8> {
        let id = self.byte()?;
        (id < MAX as u8).then_some(id)
    }
    fn text(&mut self) -> Option<String> {
        let n = self.byte()? as usize;
        let s = std::str::from_utf8(self.0.split_off(..n)?).ok()?;
        (!s.is_empty() && !s.chars().any(char::is_control)).then(|| s.to_owned())
    }
    fn name(&mut self) -> Option<String> {
        let s = self.text()?;
        (s == clean_name(&s)).then_some(s)
    }
    fn runner(&mut self) -> Option<Runner> {
        let r = Runner {
            time: self.float()?,
            s: self.float()?,
            x: self.float()?,
            speed: self.float()?,
            energy: self.float()?,
            pulse: self.float()?,
            stride: self.float()?,
            pole: self.float()?,
            tuck: self.float()?,
            effort: self.float()?,
            last_push: self.float()?,
            since: self.float()?,
            beat: self.float()?,
            finish: self.float()?,
            cycle_start: self.float()?,
            lap: self.byte()?,
            state: self.byte()?,
            loops: self.byte()?,
            attempts: self.byte()?,
            hits: u16::from_le_bytes(self.read()?),
            ..Runner::default()
        };
        (r.time >= 0.
            && (0. ..=r.distance_limit()).contains(&r.s)
            && r.x.abs() <= 6.
            && (0. ..=28.).contains(&r.speed)
            && (0. ..=1.).contains(&r.energy)
            && r.lap <= 2
            && r.state <= EXIT
            && r.loops <= 5
            && r.attempts <= 10
            && r.hits < 1024
            && r.hits.count_ones() <= u32::from(r.attempts))
        .then_some(r)
    }
}
