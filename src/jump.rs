//! Zwei Durchgänge mit gemeinsamer Windfolge, lokal oder parallel im LAN.
mod arena;
mod net;
mod physics;
mod pictures;
mod screen;
mod world;
pub use pictures::pictures;
#[cfg(test)]
mod tests;

use crate::{
    audio::{Audio, Cue, MusicScene},
    look::Look,
    race::Input,
};
use glam::Vec2;
use net::{Discovery, Phase, Player, Resultat, Session};
use physics::{Run, Stage, DT};
use std::cell::Cell;
use std::path::PathBuf;
use winit::keyboard::KeyCode as Key;

thread_local! { static ACTIVE:Cell<Option<Hill>>=const {Cell::new(None)}; }
pub fn active() -> Option<Hill> {
    ACTIVE.get()
}
pub fn activate(hill: Option<Hill>) {
    ACTIVE.set(hill)
}
pub fn build(m: &mut crate::geometry::Mesh, hill: Hill) {
    arena::build(m, hill)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Hill {
    Bergisel,
    Kulm,
}
impl Hill {
    fn name(self) -> &'static str {
        match self {
            Self::Bergisel => "BERGISEL",
            Self::Kulm => "KULM",
        }
    }
    fn town(self) -> &'static str {
        match self {
            Self::Bergisel => "INNSBRUCK",
            Self::Kulm => "BAD MITTERNDORF",
        }
    }
    fn sport(self) -> &'static str {
        match self {
            Self::Bergisel => "SKISPRINGEN",
            Self::Kulm => "SKIFLIEGEN",
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Page {
    Home,
    Search,
    Lobby,
    Run,
    Pause,
    Board,
}

pub struct Jump {
    pub hill: Hill,
    pub cursor: Vec2,
    name: String,
    look: Look,
    page: Page,
    clock: f32,
    buttons: Vec<(Key, Vec2, Vec2)>,
    seed: u32,
    round: usize,
    run: Run,
    fraction: f32,
    side: bool,
    quit: bool,
    players: Vec<Player>,
    net: Option<Session>,
    discovery: Option<Discovery>,
    ip: String,
    room: usize,
    notice: String,
    cue: Option<Cue>,
    records: Option<PathBuf>,
    best: [f32; 2],
    record: bool,
}
impl Jump {
    pub fn new(name: &str, look: Look, interactive: bool) -> Self {
        let hill = Hill::Bergisel;
        let records = std::env::var_os("LOCALAPPDATA")
            .filter(|_| interactive)
            .map(|p| {
                let key = name
                    .to_lowercase()
                    .bytes()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>();
                PathBuf::from(p)
                    .join("Gipfelsturm")
                    .join("Springen")
                    .join(key)
            });
        let best = [Hill::Bergisel, Hill::Kulm].map(|h| {
            records
                .as_ref()
                .and_then(|dir| std::fs::read_to_string(dir.join(h.name())).ok())
                .and_then(|v| v.parse::<f32>().ok())
                .filter(|v| v.is_finite() && *v > 0.)
                .unwrap_or(0.)
        });
        let seed = if interactive {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .subsec_nanos()
        } else {
            34
        };
        Self {
            hill,
            cursor: Vec2::ZERO,
            name: name.into(),
            look,
            page: Page::Home,
            clock: 0.,
            buttons: vec![],
            seed,
            round: 0,
            run: Run::new(hill, seed, 0),
            fraction: 0.,
            side: false,
            quit: false,
            players: vec![],
            net: None,
            discovery: None,
            ip: String::new(),
            room: 0,
            notice: String::new(),
            cue: None,
            records,
            best,
            record: false,
        }
    }
    fn home(&mut self) {
        self.net = None;
        self.discovery = None;
        self.page = Page::Home;
        self.quit = false;
        self.notice.clear();
        self.round = 0;
        self.run = Run::new(self.hill, self.seed, 0);
    }
    fn start(&mut self) {
        self.page = Page::Run;
        self.fraction = 0.;
        self.run = Run::new(self.hill, self.seed, self.round);
        self.record = false;
        self.quit = false;
        self.notice.clear();
        self.cue = Some(Cue::Tick);
    }
    fn solo(&mut self) {
        self.seed = self.seed.wrapping_add(1);
        self.round = 0;
        self.players = [
            self.name.as_str(),
            "Lena · KI",
            "Felix · KI",
            "Nina · KI",
            "Alex · KI",
            "Mia · KI",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, name)| Player {
            id: i as u8,
            name: name.into(),
            results: [None; 2],
        })
        .collect();
        self.start();
    }
    fn connect(&mut self, host: bool) {
        let joined = if host {
            Session::host(&self.name, self.hill)
        } else {
            let addr = if self.ip.is_empty() {
                self.rooms().get(self.room).map_or("", |r| r.1.as_str())
            } else {
                self.ip.as_str()
            };
            Session::join(&self.name, addr)
        };
        match joined {
            Ok(session) => {
                self.notice = session.addresses();
                self.net = Some(session);
                self.discovery = None;
                self.page = Page::Lobby;
            }
            Err(msg) => self.notice = msg,
        }
    }
    fn rooms(&self) -> &[(String, String)] {
        self.discovery.as_ref().map_or(&[], |d| d.rooms.as_slice())
    }
    pub fn click(&self, p: Vec2) -> Option<Key> {
        self.buttons
            .iter()
            .find(|(_, a, b)| p.cmpge(*a).all() && p.cmple(*b).all())
            .map(|b| b.0)
    }
    pub fn focus_lost(&mut self) {
        if self.page == Page::Run && self.net.is_none() {
            self.page = Page::Pause;
        }
    }
    pub fn key(&mut self, key: Key, txt: Option<&str>) -> bool {
        use Key::*;
        if self.quit {
            if key == Enter {
                self.home()
            } else if key == Escape {
                self.quit = false
            }
            return false;
        }
        if key == Escape {
            match self.page {
                Page::Home => return true,
                Page::Pause => self.page = Page::Run,
                Page::Run if self.net.is_none() => self.page = Page::Pause,
                Page::Run => self.quit = true,
                _ => self.home(),
            }
            return false;
        }
        if self.page != Page::Run {
            self.cue = Some(Cue::Click)
        }
        match self.page {
            Page::Home => match key {
                ArrowLeft | ArrowRight | KeyA | KeyD | Digit1 | Digit2 => {
                    self.hill = match key {
                        Digit1 => Hill::Bergisel,
                        Digit2 => Hill::Kulm,
                        _ if self.hill == Hill::Bergisel => Hill::Kulm,
                        _ => Hill::Bergisel,
                    };
                    self.home();
                }
                Enter | Space => self.solo(),
                KeyH => self.connect(true),
                KeyJ => {
                    self.page = Page::Search;
                    self.ip.clear();
                    self.room = 0;
                    self.notice.clear();
                    match Discovery::new() {
                        Ok(d) => self.discovery = Some(d),
                        Err(s) => self.notice = s,
                    }
                }
                _ => {}
            },
            Page::Search => match key {
                Enter => self.connect(false),
                ArrowDown | ArrowUp => {
                    self.ip.clear();
                    let n = self.rooms().len().max(1);
                    self.room = (self.room + if key == ArrowDown { 1 } else { n - 1 }) % n;
                }
                Backspace => {
                    self.ip.pop();
                }
                _ => {
                    if let Some(s) = txt {
                        for ch in s.chars() {
                            if self.ip.len() < 21
                                && (ch.is_ascii_digit() || matches!(ch, '.' | ',' | ':'))
                            {
                                self.ip.push(if ch == ',' { '.' } else { ch });
                            }
                        }
                    }
                }
            },
            Page::Lobby | Page::Board => {
                if key == Enter {
                    if let Some(n) = &mut self.net {
                        n.start()
                    } else if self.round == 0 {
                        self.round = 1;
                        self.start()
                    } else {
                        self.solo()
                    }
                }
            }
            Page::Pause => match key {
                Enter => self.page = Page::Run,
                KeyR => self.start(),
                KeyQ => self.home(),
                _ => {}
            },
            Page::Run => match key {
                Space => self.run.trigger(),
                KeyC => self.side = !self.side,
                KeyR if self.net.is_none() => self.start(),
                _ => {}
            },
        }
        false
    }
    fn complete(&mut self) {
        let result = self.run.result;
        self.page = Page::Board;
        self.quit = false;
        self.cue = Some(Cue::Finish);
        if let Some(n) = &mut self.net {
            n.submit(result)
        } else {
            for (i, p) in self.players.iter_mut().enumerate() {
                p.results[self.round] = Some(if i == 0 {
                    result
                } else {
                    self.run.rival(i - 1)
                });
            }
        }
        let best = &mut self.best[self.hill as usize];
        if !result.crash && result.meters > *best {
            self.record = true;
            *best = result.meters;
            if let Some(dir) = &self.records {
                if std::fs::create_dir_all(dir)
                    .and_then(|_| std::fs::write(dir.join(self.hill.name()), best.to_string()))
                    .is_err()
                {
                    self.notice = "Rekord konnte nicht gespeichert werden.".into();
                }
            }
        }
    }
    fn network(&mut self, dt: f32) {
        if let Some(d) = &mut self.discovery {
            d.update(dt);
            self.room = self.room.min(d.rooms.len().saturating_sub(1));
        }
        let Some(n) = &mut self.net else { return };
        n.update(dt);
        if n.phase == Phase::Disconnected {
            let msg = n.error.take().unwrap_or_default();
            self.home();
            self.notice = msg;
            return;
        }
        if n.local().is_some() && self.hill != n.hill {
            self.hill = n.hill;
            self.run = Run::new(self.hill, n.seed, n.round);
        }
        if n.phase == Phase::Active
            && (self.page == Page::Lobby || n.round != self.round || n.seed != self.seed)
        {
            self.round = n.round;
            self.seed = n.seed;
            self.start();
        }
    }
    pub fn update(
        &mut self,
        dt: f32,
        input: Input,
        audio: Option<&mut Audio>,
        muted: bool,
        music: u8,
    ) {
        self.clock += dt;
        self.network(dt);
        let mut impact = 0.;
        if self.page == Page::Run {
            self.fraction += dt;
            while self.fraction >= DT {
                self.fraction -= DT;
                let before = self.run.stage;
                let tick = self.run.time.floor();
                self.run.step(input);
                if self.run.stage == Stage::Gate && self.run.time.floor() != tick {
                    self.cue = Some(Cue::Tick);
                }
                if self.run.stage != before {
                    match self.run.stage {
                        Stage::Inrun => self.cue = Some(Cue::Go),
                        Stage::Air => {
                            self.cue = Some(if self.run.pop.unwrap_or_default() > 0.65 {
                                Cue::RhythmGood
                            } else {
                                Cue::RhythmMiss
                            })
                        }
                        Stage::Out => {
                            impact = if self.run.result.telemark { 0.58 } else { 1. };
                        }
                        Stage::Done => {
                            self.complete();
                            break;
                        }
                        _ => {}
                    }
                }
            }
        }
        if let Some(a) = audio {
            let scene = match self.page {
                Page::Run if self.run.stage == Stage::Gate => MusicScene::Countdown,
                Page::Run => MusicScene::Race,
                Page::Pause => MusicScene::Pause,
                Page::Board => MusicScene::Finish,
                _ => MusicScene::Menu,
            };
            let r = self.run;
            a.jumping(
                scene,
                muted,
                music,
                r.velocity(),
                self.hill.distance(r.s) / self.hill.k(),
                r.stage == Stage::Air,
                r.lean,
                impact,
                r.braking(),
            );
            if let Some(cue) = self.cue.take() {
                a.play(cue)
            }
        }
    }
}
