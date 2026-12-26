//! Lokale Rennen gegen die KI. Alle Fahrer benutzen dieselbe Startspur.
//! Jede Rennuhr beginnt beim eigenen Start, unabhängig vom Startplatz.
use crate::{
    bots::Field,
    course::{self, Track},
    cup::{Cup, DNF},
    look::Look,
    race::{Input, Rider, STEP},
    sport::Sport,
    weather::{Setup, Tune, Weather},
};

const COUNTDOWN: f32 = 3.;
const MAX_PLAYERS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Ready,
    Countdown,
    Racing,
    Results,
}

#[derive(Clone, Debug)]
pub struct Player {
    pub tune: Tune,
    pub editing: bool,
    pub look: Look,
    pub id: u8,
    pub name: String,
    pub rider: Rider,
    pub splits: [Option<u32>; 2],
}

impl Player {
    fn measure(&mut self, before: f32, penalty: f32, lines: [f32; 2]) {
        let r = &self.rider;
        for (split, at) in self.splits.iter_mut().zip(lines) {
            if before < at && at <= r.s && !r.out() {
                // Ein Tor knapp hinter der Messstelle kann im selben
                // Physikschritt eine Strafe auslösen. Sie zählt erst danach.
                let after = r.penalty > penalty
                    && r.next_gate > 0
                    && course::gates()[r.next_gate - 1].s > at;
                let seconds = r.time - STEP * ((r.s - at) / (r.s - before));
                let total = seconds + if after { penalty } else { r.penalty };
                *split = Some((total * 100.).round() as u32);
            }
        }
    }

    fn step(&mut self, input: Input, lines: [f32; 2]) {
        let before = self.rider.s;
        let penalty = self.rider.penalty;
        self.rider.step(input);
        self.measure(before, penalty, lines);
    }

    // Derselbe Takt relativ zum eigenen Start für Einzelrennen und Weltcup.
    fn bot_step(
        &mut self,
        field: Field,
        run: usize,
        tick: u32,
        control: &mut Input,
        lines: [f32; 2],
    ) {
        if tick.is_multiple_of(field.interval()) {
            *control = field.control(self.id, &self.rider, run);
        }
        self.step(*control, lines);
    }

    pub fn on_course(&self) -> bool {
        self.rider.time > 0. && !self.rider.out() && !self.rider.finished()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TimingPoint {
    Split(usize),
    Finish,
}

pub struct Standing<'a> {
    pub player: &'a Player,
    pub time: Option<u32>,
    pub rank: Option<usize>,
}

pub struct Session {
    pub computer: Field,
    pub cup: Option<Cup>,
    pub players: Vec<Player>,
    pub me: u8,
    pub phase: Phase,
    pub course: Track,
    pub sport: Sport,
    pub weather: Weather,
    pub countdown: f32,
    ticks: u32,
    fraction: f32,
    start_delay: [u32; MAX_PLAYERS],
    controls: [Input; MAX_PLAYERS],
}

impl Session {
    pub fn computer(name: &str, field: Field) -> Result<Self, String> {
        if !(1..MAX_PLAYERS).contains(&field.count) || field.level >= crate::bots::LEVELS.len() {
            return Err("Ungültiges KI-Feld.".into());
        }
        let name = name.trim();
        let name = if name.is_empty() { "Gast" } else { name };
        let mut players = Vec::with_capacity(field.count + 1);
        for id in 0..=field.count {
            let (nick, look) = if id == 0 {
                (name, Look::default())
            } else {
                let nick = field.name(id - 1);
                if nick.to_lowercase() == name.to_lowercase() {
                    return Err("Name bereits von der KI belegt. Mit N ändern.".into());
                }
                (nick, field.look(id - 1))
            };
            players.push(Player {
                id: id as u8,
                name: nick.into(),
                look,
                rider: Rider::new(0.),
                splits: [None; 2],
                tune: Tune::default(),
                editing: false,
            });
        }
        let mut race = Self {
            computer: field,
            players,
            cup: None,
            me: 0,
            course: course::active(),
            sport: crate::sport::active(),
            weather: Weather::Original,
            phase: Phase::Ready,
            countdown: 0.,
            ticks: 0,
            fraction: 0.,
            start_delay: [0; MAX_PLAYERS],
            controls: [Input::default(); MAX_PLAYERS],
        };
        race.reset_bots();
        Ok(race)
    }

    pub fn with_look(mut self, look: Look) -> Self {
        self.players[0].look = look;
        self
    }

    pub fn local(&self) -> Option<&Player> {
        self.players.first()
    }

    // Alle Einträge auf derselben Messlinie vergleichen. Ein Frühstarter
    // ist erst dann platziert, wenn eine zweite Zeit zum Vergleich vorliegt.
    pub fn standings(&self) -> (TimingPoint, Vec<Standing<'_>>) {
        let me = &self.players[self.me as usize];
        let point = if me.rider.finished() {
            TimingPoint::Finish
        } else {
            TimingPoint::Split(usize::from(me.splits[1].is_some()))
        };
        let mut rows: Vec<_> = self
            .players
            .iter()
            .map(|player| {
                let time = match point {
                    _ if player.rider.out() => None,
                    TimingPoint::Split(i) => player.splits[i],
                    TimingPoint::Finish => player
                        .rider
                        .finished()
                        .then(|| (player.rider.result() * 100.).round() as u32),
                };
                Standing {
                    player,
                    time,
                    rank: None,
                }
            })
            .collect();
        rows.sort_by_key(|row| {
            (
                row.time.unwrap_or(u32::MAX),
                row.player.rider.out(),
                self.start_delay[row.player.id as usize],
            )
        });
        if rows.get(1).is_some_and(|row| row.time.is_some()) {
            let mut last_time = None;
            let mut rank = 0;
            for (i, row) in rows.iter_mut().enumerate() {
                if row.time.is_none() {
                    break;
                }
                if row.time != last_time {
                    rank = i + 1;
                    last_time = row.time;
                }
                row.rank = Some(rank);
            }
        }
        (point, rows)
    }

    fn reset_bots(&mut self) {
        for p in &mut self.players[1..] {
            p.tune = self.computer.tune(self.course, self.weather, p.id);
            p.rider.kit = p.tune.kit;
        }
    }

    pub fn prepare(&mut self, tune: Tune, editing: bool) {
        if self.phase == Phase::Ready {
            let p = &mut self.players[0];
            p.tune = tune;
            p.rider.kit = tune.kit;
            p.editing = editing;
        }
    }

    pub fn configure(&mut self, track: Track, setup: Setup) {
        if self.phase == Phase::Ready && self.cup.is_none() {
            self.course = track;
            self.weather = setup.weather;
            self.reset_bots();
            self.prepare(setup.tune, false);
        }
    }

    pub fn selected_tune(&self) -> Tune {
        self.players[0].tune
    }

    pub fn prepare_stage(&mut self, mut cup: Cup, tune: Tune) -> Result<(), String> {
        if cup.finished() || !matches!(self.phase, Phase::Ready | Phase::Results) {
            return Err("Diese Saison ist bereits beendet.".into());
        }
        if cup.computer != Some(self.computer) {
            return Err("Die Saison gehört zu einem anderen KI-Feld.".into());
        }
        for p in &mut self.players {
            let i = cup.register(&p.name, p.look)?;
            if p.id == 0 && i != 0 {
                return Err("Die Saison gehört einem anderen Fahrer.".into());
            }
            p.name.clone_from(&cup.field[i].name);
        }
        (self.course, self.weather) = cup.event(false);
        course::set_second_run(cup.slalom() && cup.done % 2 == 1);
        self.cup = Some(cup);
        self.reset_bots();
        self.prepare_grid();
        self.prepare(tune, false);
        Ok(())
    }

    pub fn prepare_grid(&mut self) {
        self.phase = Phase::Ready;
        self.countdown = 0.;
        self.fraction = 0.;
        self.ticks = 0;
        self.controls.fill(Input::default());
        for p in &mut self.players {
            p.rider = Rider::new(0.);
            p.splits = [None; 2];
            p.rider.kit = p.tune.kit;
        }
    }

    pub fn restart_computer(&mut self) -> bool {
        let rider = &self.players[0].rider;
        if rider.out()
            || rider.finished()
            || !matches!(self.phase, Phase::Racing | Phase::Countdown)
        {
            return false;
        }
        self.prepare_grid();
        self.start()
    }

    // Nur im Einzelrennen entspricht ein Platz einer Sekunde. Im Weltcup
    // startet der Spieler nach allen qualifizierten KI-Fahrern.
    pub fn start_slots(&self) -> Option<[Option<u8>; MAX_PLAYERS]> {
        let mut slots = [None; MAX_PLAYERS];
        if let Some(cup) = &self.cup {
            let mut order = cup.start_order(self.players.iter().filter_map(|p| cup.index(&p.name)));
            // Der lokale Fahrer ist im Saisonstand immer der erste Eintrag.
            // Die umgekehrte Reihenfolge der KI in Lauf zwei bleibt erhalten.
            order.sort_by_key(|&i| i == 0);
            for p in &self.players {
                let i = cup.index(&p.name)?;
                slots[p.id as usize] = order.iter().position(|&idx| idx == i).map(|s| s as u8);
            }
        } else {
            for p in &self.players {
                slots[p.id as usize] = Some(p.id);
            }
        }
        Some(slots)
    }

    pub fn start(&mut self) -> bool {
        if !(self.phase == Phase::Ready || self.phase == Phase::Results && self.cup.is_none())
            || self.players.iter().any(|p| p.editing)
        {
            return false;
        }
        let Some(slots) = self.start_slots() else {
            return false;
        };
        self.prepare_grid();
        for p in &mut self.players {
            if let Some(cup) = &mut self.cup {
                let i = cup.index(&p.name).unwrap();
                cup.field[i].kit = p.tune.kit;
            }
            let id = p.id as usize;
            self.start_delay[id] = match slots[id] {
                Some(_) if self.cup.is_some() => 0,
                Some(slot) => (slot as f32 / STEP).round() as u32,
                None => {
                    p.rider.fall = 1;
                    0
                }
            };
        }
        if let Some(cup) = &self.cup {
            let run = cup.done;
            self.sport
                .during(|| self.course.during(|| self.run_field_first(slots, run)));
        }
        self.phase = Phase::Countdown;
        self.countdown = COUNTDOWN;
        true
    }

    // Vollständige Einzelfahrten vor dem Countdown. Die eigene Uhr und die
    // Saisonwertung bleiben bis zum Start bzw. Zieleinlauf unangetastet.
    fn run_field_first(&mut self, slots: [Option<u8>; MAX_PLAYERS], run: usize) {
        let lines = crate::race::splits();
        for place in 0..self.players.len() {
            let Some(id) = slots.iter().position(|&s| s == Some(place as u8)) else {
                break;
            };
            if id == self.me as usize {
                break;
            }
            let p = &mut self.players[id];
            Setup {
                weather: self.weather,
                tune: p.tune,
            }
            .during(|| {
                let mut control = Input::default();
                for tick in 0..(1050. / STEP) as u32 {
                    p.bot_step(self.computer, run, tick, &mut control, lines);
                    if p.rider.done() {
                        return;
                    }
                }
                // Ein steckengebliebener Fahrer darf den Start nicht blockieren.
                p.rider.fall = 1;
            });
        }
    }

    pub fn local_clock(&self, id: u8) -> (Phase, f32) {
        if matches!(self.phase, Phase::Countdown | Phase::Racing) {
            let remaining = self.start_delay[id as usize].saturating_sub(self.ticks);
            if remaining > 0 {
                return (Phase::Countdown, self.countdown + remaining as f32 * STEP);
            }
        }
        (self.phase, self.countdown)
    }

    pub fn update(&mut self, dt: f32, input: Input) {
        self.update_player(dt, |_| input);
    }

    pub fn update_player(&mut self, dt: f32, input: impl FnMut(&Rider) -> Input) {
        self.sport.during(|| {
            self.course.during(|| {
                self.advance(dt.clamp(0., 0.25), input);
                if self.players[0].rider.out() && self.players[0].rider.done() {
                    self.finish_bots();
                }
            })
        });
    }

    pub fn finish_bots(&mut self) {
        if self.phase != Phase::Racing {
            return;
        }
        self.sport.during(|| {
            self.course.during(|| {
                if !self.players[0].rider.done() {
                    return;
                }
                for _ in 0..4200 {
                    self.advance(0.25, |_| Input::default());
                    if self.phase == Phase::Results {
                        break;
                    }
                }
            })
        });
    }

    fn advance(&mut self, mut dt: f32, mut input: impl FnMut(&Rider) -> Input) {
        if self.phase == Phase::Countdown {
            self.countdown -= dt;
            if self.countdown > 0.00001 {
                return;
            }
            dt = (-self.countdown).max(0.);
            self.countdown = 0.;
            self.phase = Phase::Racing;
        }
        if self.phase != Phase::Racing {
            return;
        }
        self.fraction += dt;
        let run = self.cup.as_ref().map_or(0, |c| c.done);
        let lines = crate::race::splits();
        while self.fraction >= STEP {
            self.fraction -= STEP;
            for p in &mut self.players {
                let id = p.id as usize;
                if self.ticks < self.start_delay[id] || p.rider.done() {
                    continue;
                }
                Setup {
                    weather: self.weather,
                    tune: p.tune,
                }
                .during(|| {
                    if p.id == self.me {
                        p.step(input(&p.rider), lines);
                    } else {
                        p.bot_step(
                            self.computer,
                            run,
                            self.ticks - self.start_delay[id],
                            &mut self.controls[id],
                            lines,
                        );
                    }
                });
            }
            self.ticks += 1;
        }
        if self.players.iter().all(|p| p.rider.done()) {
            if let Some(cup) = &mut self.cup {
                let mut times = [0; MAX_PLAYERS];
                for p in &self.players {
                    let i = cup.index(&p.name).unwrap();
                    times[i] = if p.rider.out() {
                        DNF
                    } else {
                        (p.rider.result() * 100.).round() as u32
                    };
                }
                cup.finish(times);
            }
            self.phase = Phase::Results;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_lane_with_separate_clocks_and_rematches() {
        let field = Field { count: 7, level: 1 };
        let look = Look::read([1, 9, 5, 4]).unwrap();
        let mut race = Session::computer("Mira", field).unwrap().with_look(look);
        for _ in 0..2 {
            assert!(race.start());
            assert_eq!(race.local_clock(0), (Phase::Countdown, 3.));
            assert_eq!(race.local_clock(7), (Phase::Countdown, 10.));
            for (i, p) in race.players.iter().enumerate() {
                assert_eq!((p.rider.x, p.rider.s, p.rider.time), (0., 0., 0.));
                assert_eq!(p.look, if i == 0 { look } else { field.look(i - 1) });
            }
            for _ in 0..17 {
                race.update(0.25, Input::default());
            }
            assert!((race.players[0].rider.time - 1.25).abs() < 0.02);
            assert!((race.players[1].rider.time - 0.25).abs() < 0.02);
            assert!(race.players[2..]
                .iter()
                .all(|p| p.rider.time == 0. && p.rider.s == 0.));
            race.prepare_grid();
        }
    }

    #[test]
    fn splits_rank_only_matching_times_and_reset_on_restart() {
        let mut race = Session::computer("Mira", Field::default()).unwrap();
        assert!(race.start());
        assert!(!race.players[1].on_course());
        let marks = crate::race::splits();
        let p = &mut race.players[0];
        p.rider.time = 18.006;
        p.rider.penalty = 2.;
        p.rider.s = marks[0] + 0.1;
        p.measure(marks[0] - 0.1, 2., marks);
        assert!(p.on_course());
        assert_eq!(p.splits[0], Some(2000));
        p.rider.penalty = 4.;
        assert!(race.standings().1.iter().all(|row| row.rank.is_none()));
        race.players[1].splits = [Some(1900), Some(3900)];
        race.players[2].splits[0] = Some(1900);
        race.players[3].splits[0] = Some(1600);
        race.players[3].rider.fall = 1;
        let (point, rows) = race.standings();
        assert_eq!(point, TimingPoint::Split(0));
        assert_eq!(
            rows.iter().map(|row| row.rank).collect::<Vec<_>>(),
            [Some(1), Some(1), Some(3), None]
        );
        assert_eq!(rows[2].player.id, 0);
        assert_eq!(rows[2].time, Some(2000));
        race.players[0].splits[1] = Some(3800);
        let (point, rows) = race.standings();
        assert_eq!(point, TimingPoint::Split(1));
        assert_eq!(rows[0].player.id, 0);
        assert_eq!(rows[0].rank, Some(1));
        assert_eq!(rows[2].time, None);
        assert!(race.restart_computer());
        assert!(race.players.iter().all(|p| p.splits == [None; 2]));
    }

    #[test]
    fn result_includes_penalty_only_after_crossing_the_gate() {
        let mut race = Session::computer("Mira", Field::default()).unwrap();
        let p = &mut race.players[0];
        let at = course::gates()[0].s;
        p.rider.time = 8.;
        p.rider.s = at + 0.01;
        p.rider.next_gate = 1;
        p.rider.penalty = 2.;
        p.measure(at - 0.19, 0., [at - 0.02, at]);
        assert_eq!(p.splits, [Some(800), Some(1000)]);
        p.rider.s = course::length();
        assert!(!p.on_course());
        let (point, rows) = race.standings();
        assert_eq!(point, TimingPoint::Finish);
        assert_eq!(rows[0].time, Some(1000));
        assert_eq!(rows[1].time, None);
    }

    #[test]
    fn cup_bots_finish_before_countdown_with_the_same_times_as_a_live_race() {
        Sport::Schi.during(|| {
            Track::Streif.during(|| {
                let field = Field { count: 2, level: 1 };
                let mut session = Session::computer("Mira", field).unwrap();
                let mut cup = Cup {
                    format: crate::cup::CupFormat::Downhill,
                    computer: Some(field),
                    ..Cup::draw()
                };
                cup.plan[0] = Weather::Sunny;
                session.prepare_stage(cup, Tune::default()).unwrap();
                assert!(session.start());
                assert_eq!(
                    session.start_slots().unwrap()[..3],
                    [Some(2), Some(0), Some(1)]
                );
                assert_eq!(session.local_clock(0), (Phase::Countdown, COUNTDOWN));
                assert_eq!(session.players[0].rider.time, 0.);
                assert_eq!(session.cup.as_ref().unwrap().done, 0);
                for bot in &session.players[1..] {
                    assert!(bot.rider.finished() && !bot.on_course());
                    assert!(bot.splits.iter().all(Option::is_some));
                }

                let mut live = Session::computer("Mira", field).unwrap();
                live.configure(
                    Track::Streif,
                    Setup {
                        weather: Weather::Sunny,
                        ..Setup::default()
                    },
                );
                assert!(live.start());
                live.players[0].rider.fall = 1;
                for _ in 0..16 {
                    live.update(0.25, Input::default());
                    if live.phase == Phase::Results {
                        break;
                    }
                }
                assert_eq!(live.phase, Phase::Results);
                for (p, other) in session.players[1..].iter().zip(&live.players[1..]) {
                    assert_eq!(p.splits, other.splits);
                    assert_eq!(p.rider.time, other.rider.time);
                    assert_eq!(p.rider.penalty, other.rider.penalty);
                }
            })
        });
    }

    #[test]
    fn resumed_cup_keeps_first_run_outfits_and_penalties() {
        let field = Field { count: 2, level: 1 };
        let mut race = Session::computer("Mira", field).unwrap();
        let mut cup = Cup {
            computer: Some(field),
            ..Cup::draw()
        };
        for p in &race.players {
            cup.register(&p.name, p.look).unwrap();
        }
        cup.finish([13412, 13000, 13792, 0, 0, 0, 0, 0]);
        let look = Look::read([3, 5, 4, 0]).unwrap();
        race = race.with_look(look);
        race.prepare_stage(Cup::decode(&cup.encode()).unwrap(), Tune::default())
            .unwrap();
        assert!(race.start());
        for _ in 0..21 {
            race.update(0.25, Input::default());
        }
        for (i, p) in race.players.iter_mut().enumerate() {
            p.rider.s = race.course.info().length;
            p.rider.time = 120. + i as f32;
            p.rider.penalty = 2.;
        }
        race.update(STEP, Input::default());
        let cup = race.cup.unwrap();
        assert_eq!(cup.done, 2);
        assert_eq!(cup.field[0].look, look);
        assert_eq!(&cup.field[1].times[..2], &[13000, 12300]);
        assert_eq!(cup.total(0), 100);
    }
}
