//! Ein vollständiger Spielstand bleibt auch mit acht Fahrern unter 1400 Bytes.
//! Unbekannte Protokollversionen, abgeschnittene Pakete und ungültige Werte verwerfen.
use super::*;

const MAGIC: &[u8] = b"GSLED\x10";
pub(super) const LIMIT: usize = 1400;

pub(super) enum Message {
    Search,
    Room(String, usize, Phase, Track, Weather, bool, Sport),
    Join(u64, String, Look),
    Reject(u64, String),
    Control(u64, u64, Input, Preparation),
    Leave(u64),
    Closed(u64),
    State {
        course: Track,
        sport: Sport,
        weather: Weather,
        cup: Option<Cup>,
        preparation: Option<f32>,
        token: u64,
        serial: u64,
        me: u8,
        phase: Phase,
        countdown: f32,
        players: Vec<Player>,
    },
}

fn put_text(out: &mut Vec<u8>, value: &str) {
    assert!(value.len() <= 255);
    out.push(value.len() as u8);
    out.extend(value.as_bytes());
}

impl Message {
    pub(super) fn send(&self, socket: &UdpSocket, addr: SocketAddr) {
        let _ = socket.send_to(&self.encode(), addr);
    }

    fn encode(&self) -> Vec<u8> {
        let mut out = MAGIC.to_vec();
        match self {
            Self::Search => out.push(0),
            Self::Room(name, count, phase, course, weather, cup, sport) => {
                out.extend([
                    1,
                    *count as u8,
                    *phase as u8,
                    *course as u8,
                    *weather as u8,
                    *cup as u8,
                    *sport as u8,
                ]);
                put_text(&mut out, name);
            }
            Self::Join(token, name, look) => {
                out.push(2);
                out.extend(token.to_le_bytes());
                put_text(&mut out, name);
                out.extend(look.bytes());
            }
            Self::Reject(token, name) => {
                out.push(3);
                out.extend(token.to_le_bytes());
                put_text(&mut out, name);
            }
            Self::Control(token, serial, input, prep) => {
                out.push(4);
                out.extend(token.to_le_bytes());
                out.extend(serial.to_le_bytes());
                out.extend(input.steer.to_le_bytes());
                out.extend([input.tuck as u8, input.brake as u8, input.press as u8]);
                out.extend([
                    prep.track as u8,
                    prep.setup.weather as u8,
                    prep.editing as u8,
                ]);
                out.push(prep.setup.tune.kit.code());
                out.extend(prep.setup.tune.bytes());
            }
            Self::Leave(token) | Self::Closed(token) => {
                out.push(if matches!(self, Self::Leave(..)) {
                    5
                } else {
                    6
                });
                out.extend(token.to_le_bytes());
            }
            Self::State {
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
                players,
            } => {
                out.extend([7, *course as u8, *weather as u8, *sport as u8]);
                out.extend(token.to_le_bytes());
                out.extend(serial.to_le_bytes());
                out.extend([*me, *phase as u8]);
                out.extend(countdown.to_le_bytes());
                if let Some(cup) = cup {
                    let data = cup.encode();
                    out.extend((data.len() as u16).to_le_bytes());
                    out.extend(data);
                    out.extend(preparation.unwrap_or(0.).to_le_bytes());
                } else {
                    out.extend(0u16.to_le_bytes());
                }
                out.push(players.len() as u8);
                for p in players {
                    out.push(p.id);
                    if let Some(cup) = cup {
                        out.push(cup.index(&p.name).unwrap() as u8);
                    } else {
                        put_text(&mut out, &p.name);
                        out.extend(p.look.bytes());
                    }
                    out.push(p.tune.kit.code());
                    out.extend(p.tune.bytes());
                    out.push(p.editing as u8);
                    let r = p.rider;
                    for x in [
                        r.s,
                        r.x,
                        r.speed,
                        r.vx,
                        r.lean,
                        r.tuck,
                        r.brake,
                        r.air,
                        r.vy,
                        r.time,
                        r.penalty,
                        r.impact,
                        r.shift,
                        r.top_speed,
                    ] {
                        out.extend(x.to_le_bytes());
                    }
                    // Beide Zähler sind durch die Toranzahl der Strecke begrenzt.
                    out.extend([r.next_gate as u8, r.missed as u8]);
                    out.extend(r.fall.to_le_bytes());
                }
            }
        }
        debug_assert!(out.len() <= LIMIT);
        out
    }

    pub(super) fn decode(packet: &[u8]) -> Option<Self> {
        let mut r = Reader(packet.strip_prefix(MAGIC)?);
        let msg = match r.byte()? {
            0 => Self::Search,
            1 => {
                let count = r.count()?;
                let phase = r.phase()?;
                let course = Track::from_id(r.byte()?)?;
                let weather = Weather::from_id(r.byte()?)?;
                let cup = r.byte()? != 0;
                let sport = Sport::from_id(r.byte()?)?;
                if course.is_slalom() && sport != Sport::Schi {
                    return None;
                }
                Self::Room(r.name()?, count, phase, course, weather, cup, sport)
            }
            2 => Self::Join(r.number()?, r.name()?, Look::read(r.read()?)?),
            3 => Self::Reject(r.number()?, r.text()?),
            4 => Self::Control(
                r.number()?,
                r.number()?,
                Input {
                    steer: r.float()?.clamp(-1., 1.),
                    tuck: r.byte()? != 0,
                    brake: r.byte()? != 0,
                    press: r.byte()? != 0,
                },
                {
                    let track = Track::from_id(r.byte()?)?;
                    let weather = Weather::from_id(r.byte()?)?;
                    let editing = r.byte()? != 0;
                    let kit = crate::kit::Kit::from_code(r.byte()?)?;
                    let tune = Tune::read(r.read()?)?.equip(kit);
                    Preparation {
                        track,
                        setup: Setup { weather, tune },
                        editing,
                    }
                },
            ),
            5 => Self::Leave(r.number()?),
            6 => Self::Closed(r.number()?),
            7 => {
                let course = Track::from_id(r.byte()?)?;
                let weather = Weather::from_id(r.byte()?)?;
                let sport = Sport::from_id(r.byte()?)?;
                if course.is_slalom() && sport != Sport::Schi {
                    return None;
                }
                let token = r.number()?;
                let serial = r.number()?;
                let me = r.id()?;
                let phase = r.phase()?;
                let countdown = r.float()?.clamp(0., COUNTDOWN + (MAX_PLAYERS - 1) as f32);
                let n = usize::from(u16::from_le_bytes(r.read()?));
                let (cup, preparation) = if n > 0 {
                    let tour = Cup::decode(r.0.split_off(..n)?)?;
                    let left = r.float()?;
                    if !(0. ..=PREPARATION).contains(&left)
                        || (left > 0. && phase != Phase::Lobby)
                        || (phase == Phase::Results && tour.done == 0)
                        || (tour.finished() && phase != Phase::Results)
                        || tour.event(phase == Phase::Results) != (course, weather)
                    {
                        return None;
                    }
                    (Some(tour), (left > 0.).then_some(left))
                } else {
                    (None, None)
                };
                let mut roster = [false; MAX_PLAYERS];
                let count = r.count()?;
                let mut players = Vec::with_capacity(count);
                let mut seen = [false; MAX_PLAYERS];
                for _ in 0..count {
                    let id = r.id()?;
                    if seen[id as usize] {
                        return None;
                    }
                    seen[id as usize] = true;
                    let (name, look) = if let Some(tour) = &cup {
                        let index = r.id()? as usize;
                        if roster[index] || (id == 0) != (index == 0) {
                            return None;
                        }
                        roster[index] = true;
                        let entry = tour.field.get(index)?;
                        (entry.name.clone(), entry.look)
                    } else {
                        (r.name()?, Look::read(r.read()?)?)
                    };
                    let kit = crate::kit::Kit::from_code(r.byte()?)?;
                    let tune = Tune::read(r.read()?)?.equip(kit);
                    let editing = r.byte()? != 0;
                    let rider = Rider {
                        kit,
                        s: r.float()?.clamp(0., course.info().length),
                        x: r.float()?,
                        speed: r.float()?,
                        vx: r.float()?,
                        lean: r.float()?,
                        tuck: r.float()?,
                        brake: r.float()?,
                        air: r.float()?,
                        vy: r.float()?,
                        time: r.float()?,
                        penalty: r.float()?,
                        impact: r.float()?,
                        shift: r.float()?,
                        top_speed: r.float()?,
                        next_gate: usize::from(r.byte()?),
                        missed: u32::from(r.byte()?),
                        tips_inside: [None; 2],
                        fall: i16::from_le_bytes(r.read()?),
                    };
                    if rider.fall.unsigned_abs() > crate::race::FALL_STEPS as u16
                        || rider.next_gate > course.info().gates.len()
                        || rider.missed as usize > rider.next_gate
                    {
                        return None;
                    }
                    players.push(Player {
                        id,
                        name,
                        rider,
                        tune,
                        editing,
                        look,
                    });
                }
                if !seen[0] || me == 0 || !seen[me as usize] {
                    return None;
                }
                Self::State {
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
                    players,
                }
            }
            _ => return None,
        };
        r.0.is_empty().then_some(msg)
    }
}

struct Reader<'a>(&'a [u8]);

#[test]
fn rejects_truncated_packets_and_nonfinite_controls() {
    let msg = Message::State {
        sport: Sport::Schi,
        course: Track::Lauberhorn,
        weather: Weather::Ice,
        cup: None,
        preparation: None,
        token: 1,
        serial: 3,
        me: 1,
        phase: Phase::Racing,
        countdown: 0.,
        players: (0..MAX_PLAYERS as u8)
            .map(|id| Player {
                id,
                tune: Tune::default(),
                editing: false,
                name: "🛷".repeat(16),
                look: Look {
                    racer: id % 4,
                    suit: id + 1,
                    helmet: id % 6,
                    lens: id % 5,
                },
                rider: Rider::default(),
            })
            .collect(),
    };
    let data = msg.encode();
    assert!(data.len() < LIMIT);
    assert!(Message::decode(&data).is_some());
    let mut previous = data.clone();
    previous[MAGIC.len() - 1] = 13;
    assert!(Message::decode(&previous).is_none());
    let mut invalid_track = data.clone();
    invalid_track[MAGIC.len() + 1] = 255;
    assert!(Message::decode(&invalid_track).is_none());
    let mut invalid_weather = data.clone();
    invalid_weather[MAGIC.len() + 2] = 250;
    assert!(Message::decode(&invalid_weather).is_none());
    let mut invalid_sport = data.clone();
    invalid_sport[MAGIC.len() + 3] = 255;
    assert!(Message::decode(&invalid_sport).is_none());
    let mut invalid_tune =
        Message::Control(1, 2, Input::default(), Preparation::default()).encode();
    *invalid_tune.last_mut().unwrap() = 100;
    assert!(Message::decode(&invalid_tune).is_none());
    for n in 0..data.len() {
        assert!(Message::decode(&data[..n]).is_none());
    }
    let mut invalid = Message::Join(1, "Eva".into(), Look::default()).encode();
    *invalid.last_mut().unwrap() = 255;
    assert!(Message::decode(&invalid).is_none());
    let bad = Message::Control(
        1,
        2,
        Input {
            steer: f32::NAN,
            ..Input::default()
        },
        Preparation::default(),
    );
    assert!(Message::decode(&bad.encode()).is_none());
}

impl Reader<'_> {
    fn read<const N: usize>(&mut self) -> Option<[u8; N]> {
        self.0.split_off(..N)?.try_into().ok()
    }
    fn byte(&mut self) -> Option<u8> {
        self.0.split_off_first().copied()
    }
    fn number(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.read()?))
    }
    fn float(&mut self) -> Option<f32> {
        let f = f32::from_le_bytes(self.read()?);
        (f.is_finite() && f.abs() < 1_000_000.).then_some(f)
    }
    fn count(&mut self) -> Option<usize> {
        let n = self.byte()? as usize;
        (1..=MAX_PLAYERS).contains(&n).then_some(n)
    }
    fn id(&mut self) -> Option<u8> {
        let id = self.byte()?;
        (id < MAX_PLAYERS as u8).then_some(id)
    }
    fn text(&mut self) -> Option<String> {
        let n = self.byte()? as usize;
        let text = std::str::from_utf8(self.0.split_off(..n)?).ok()?;
        (!text.chars().any(char::is_control)).then(|| text.to_owned())
    }
    fn name(&mut self) -> Option<String> {
        let name = self.text()?;
        (name == clean_name(&name)).then_some(name)
    }
    fn phase(&mut self) -> Option<Phase> {
        let b = self.byte()?;
        [
            Phase::Lobby,
            Phase::Countdown,
            Phase::Racing,
            Phase::Results,
        ]
        .into_iter()
        .find(|p| *p as u8 == b)
    }
}

#[test]
fn full_worldcup_snapshot_is_bounded_and_self_contained() {
    let mut cup = Cup::draw();
    for i in 0..8 {
        cup.register(&format!("{}{}", "ö".repeat(15), i), Look::default())
            .unwrap();
    }
    for _ in 0..crate::cup::RUNS {
        cup.finish([15000; 8]);
    }
    let players = cup
        .field
        .iter()
        .enumerate()
        .map(|(i, f)| Player {
            id: i as u8,
            name: f.name.clone(),
            look: f.look,
            tune: Tune::default(),
            editing: false,
            rider: Rider::default(),
        })
        .collect();
    let (course, weather) = cup.event(true);
    let data = Message::State {
        sport: Sport::Schi,
        course,
        weather,
        cup: Some(cup.clone()),
        preparation: None,
        token: 1,
        serial: 1,
        me: 3,
        phase: Phase::Results,
        countdown: 0.,
        players,
    }
    .encode();
    assert!(data.len() <= LIMIT);
    for end in 0..data.len() {
        assert!(Message::decode(&data[..end]).is_none());
    }
    let Some(Message::State {
        sport: Sport::Schi,
        cup: Some(decoded),
        players,
        ..
    }) = Message::decode(&data)
    else {
        panic!()
    };
    assert_eq!(cup, decoded);
    assert_eq!(players[7].name, cup.field[7].name);
}
