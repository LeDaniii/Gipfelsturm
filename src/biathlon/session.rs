use super::{
    cpu,
    net::{Discovery, Phase, Player, Session},
    Controls, Runner, STEP, STOP,
};
use crate::{
    audio::{Audio, Cue, MusicScene},
    look::Look,
    race::Input,
    ui::Canvas,
    view::View,
};
use glam::Vec2;
use winit::keyboard::KeyCode as Key;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Page {
    Home,
    Search,
    Lobby,
    Run,
    Pause,
    Quit,
    Results,
}

pub struct Biathlon {
    pub(super) page: Page,
    pub(super) phase: Phase,
    pub(super) players: Vec<Player>,
    pub(super) net: Option<Session>,
    pub(super) discovery: Option<Discovery>,
    pub(super) address: String,
    pub(super) error: String,
    pub(super) count: usize,
    pub(super) level: u8,
    pub(super) controls: Controls,
    pub(super) countdown: f32,
    pub(super) time: f32,
    pub(super) selected: usize,
    pub(super) buttons: Vec<(Vec2, Vec2, Key)>,
    pub(super) near: bool,
    pub(super) personal: bool,
    pub(super) best: Option<f32>,
    pub(super) feedback: Option<(bool, f32)>,
    pub(super) audio_status: Option<(String, f32)>,
    record: Option<std::path::PathBuf>,
    fraction: f32,
    cue: Option<Cue>,
    sound_state: Option<(bool, u8)>,
}
impl Biathlon {
    pub fn new(name: &str, look: Look, interactive: bool) -> Self {
        let record = std::env::var_os("LOCALAPPDATA")
            .filter(|_| interactive)
            .map(|p| {
                let key = name
                    .to_lowercase()
                    .bytes()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>();
                std::path::PathBuf::from(p)
                    .join("Gipfelsturm")
                    .join("Biathlon")
                    .join("Stadion")
                    .join(format!("{key}.zeit"))
            });
        let best = record
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| s.parse::<f32>().ok())
            .filter(|v| v.is_finite() && *v > 0.);
        Self {
            page: Page::Home,
            phase: Phase::Lobby,
            net: None,
            discovery: None,
            address: String::new(),
            error: String::new(),
            count: 5,
            level: 1,
            players: vec![Player {
                name: name.into(),
                look,
                id: 0,
                runner: Runner::new(0, 1),
            }],
            controls: Controls::default(),
            countdown: 0.,
            time: 0.,
            selected: 0,
            buttons: vec![],
            near: false,
            personal: false,
            best,
            record,
            feedback: None,
            audio_status: None,
            sound_state: None,
            fraction: 0.,
            cue: None,
        }
    }
    pub(super) fn field(&self) -> &[Player] {
        self.net.as_ref().map_or(&self.players, |n| &n.players)
    }
    pub(super) fn me(&self) -> u8 {
        self.net.as_ref().map_or(0, |n| n.me)
    }
    pub(super) fn local(&self) -> &Player {
        self.net
            .as_ref()
            .and_then(Session::local)
            .unwrap_or(&self.players[0])
    }
    pub(super) fn ranking(&self) -> Vec<&Player> {
        let mut order: Vec<_> = self.field().iter().collect();
        order.sort_by(|a, b| {
            b.runner
                .progress()
                .total_cmp(&a.runner.progress())
                .then_with(|| a.runner.finish.total_cmp(&b.runner.finish))
                .then(a.id.cmp(&b.id))
        });
        order
    }
    fn go(&mut self, page: Page) {
        self.page = page;
        self.buttons.clear();
        self.selected = 0;
        self.error.clear();
        if page != Page::Search {
            self.discovery = None;
        }
        if page == Page::Home {
            self.net = None;
            self.phase = Phase::Lobby;
            self.players.truncate(1);
            self.players[0].runner = Runner::new(0, 1);
            self.controls = Controls::default();
        }
    }
    fn reset(&mut self) {
        self.fraction = 0.;
        self.controls = Controls::default();
        self.personal = false;
        self.feedback = None;
        self.cue = Some(Cue::Tick);
    }
    pub(super) fn race(&mut self) {
        self.reset();
        self.go(Page::Run);
        self.phase = Phase::Countdown;
        self.countdown = 3.;
        self.players.truncate(1);
        self.players[0].runner = Runner::new(0, self.count + 1);
        for id in 1..=self.count as u8 {
            let name = ["Lena", "Toni", "Nora", "Max", "Frida", "Jonas", "Mira"][id as usize - 1];
            let look = Look {
                racer: id % 4,
                suit: 1 + id,
                helmet: id % 6,
                lens: id % 5,
            };
            self.players.push(Player {
                id,
                name: format!("{name} · KI"),
                look,
                runner: Runner::new(id, self.count + 1),
            });
        }
    }
    fn connect(&mut self, host: bool) {
        let me = &self.players[0];
        let result = if host {
            Session::host(&me.name, me.look)
        } else {
            Session::join(&me.name, me.look, self.address.trim())
        };
        match result {
            Ok(n) => {
                self.net = Some(n);
                self.phase = Phase::Lobby;
                self.go(Page::Lobby);
            }
            Err(s) => self.error = s,
        }
    }
    fn at(&self, p: Vec2) -> Option<usize> {
        self.buttons
            .iter()
            .position(|(lo, hi, _)| p.cmpge(*lo).all() && p.cmple(*hi).all())
    }
    pub fn mouse(&mut self, p: Vec2) {
        if let Some(i) = self.at(p) {
            self.selected = i;
        }
    }
    pub fn clickable(&self, p: Vec2) -> bool {
        self.at(p).is_some()
    }
    pub fn click(&mut self, p: Vec2) -> Option<Key> {
        let i = self.at(p)?;
        self.selected = i;
        Some(self.buttons[i].2)
    }
    pub fn focus_lost(&mut self) {
        if self.net.is_none() && self.page == Page::Run {
            self.go(Page::Pause);
        }
    }
    pub fn key(&mut self, mut key: Key, txt: Option<&str>) -> bool {
        use Key::*;
        // Beim Gast ist „Verlassen“ der einzige Knopf. Enter soll ihn nicht aus der Runde werfen.
        if matches!(self.page, Page::Lobby | Page::Results)
            && matches!(key, Enter | NumpadEnter | KeyR)
            && self.net.as_ref().is_some_and(|n| !n.is_host())
        {
            return false;
        }
        if self.page != Page::Run {
            self.cue = Some(Cue::Click);
            let n = self.buttons.len();
            if n > 0 {
                match key {
                    ArrowUp => {
                        self.selected = (self.selected + n - 1) % n;
                        return false;
                    }
                    ArrowDown | Tab => {
                        self.selected = (self.selected + 1) % n;
                        return false;
                    }
                    Enter | NumpadEnter => key = self.buttons[self.selected.min(n - 1)].2,
                    _ => {}
                }
            }
        }
        match self.page {
            Page::Home => match key {
                Escape | Digit4 => return true,
                ArrowLeft | Minus => self.count = (self.count + 7) % 8,
                ArrowRight | Equal => self.count = (self.count + 1) % 8,
                KeyK => self.level = (self.level + 1) % 3,
                Enter | NumpadEnter => self.race(),
                KeyH => self.connect(true),
                KeyJ => {
                    self.go(Page::Search);
                    match Discovery::new() {
                        Ok(d) => self.discovery = Some(d),
                        Err(s) => self.error = s,
                    }
                }
                _ => {}
            },
            Page::Search => match key {
                Escape => self.go(Page::Home),
                Backspace => {
                    self.address.pop();
                    self.selected = 0;
                }
                Delete => self.address.clear(),
                Enter | NumpadEnter => {
                    if self.address.is_empty() {
                        if let Some((_, ip)) = self.discovery.as_ref().and_then(|d| d.rooms.first())
                        {
                            self.address = ip.clone();
                        }
                    }
                    self.connect(false);
                }
                F1 | F2 | F3 | F4 | F5 | F6 => {
                    let index = [F1, F2, F3, F4, F5, F6]
                        .iter()
                        .position(|k| *k == key)
                        .unwrap();
                    if let Some((_, ip)) = self.discovery.as_ref().and_then(|d| d.rooms.get(index))
                    {
                        self.address = ip.clone();
                        self.connect(false);
                    }
                }
                _ => {
                    for ch in txt
                        .unwrap_or("")
                        .chars()
                        .filter(|ch| ch.is_ascii_digit() || ".:,".contains(*ch))
                    {
                        if self.address.len() < 21 {
                            self.address.push(if ch == ',' { '.' } else { ch });
                            self.selected = 0;
                        }
                    }
                }
            },
            Page::Lobby => match key {
                Enter | NumpadEnter => {
                    if let Some(n) = &mut self.net {
                        if n.is_host() && n.players.len() < 2 {
                            self.error = "Für den Start fehlt noch ein zweiter Läufer.".into();
                        } else {
                            n.start();
                        }
                    }
                }
                Escape => self.go(Page::Home),
                _ => {}
            },
            Page::Run => match key {
                Escape => self.go(if self.net.is_some() {
                    Page::Quit
                } else {
                    Page::Pause
                }),
                KeyC => self.near = !self.near,
                KeyR if self.net.is_none() => self.race(),
                KeyA | KeyD | ArrowLeft | ArrowRight if self.phase == Phase::Racing => {
                    self.controls.push = self.controls.push.wrapping_add(1);
                    self.controls.right_push = matches!(key, KeyD | ArrowRight);
                }
                Space
                    if self.phase == Phase::Racing
                        && self.local().runner.state == STOP
                        && !self.local().runner.changing() =>
                {
                    self.controls.tap = self.controls.tap.wrapping_add(1);
                    self.controls.tap_time = self.local().runner.time;
                }
                Enter | NumpadEnter if self.net.is_none() && self.local().runner.finished() => {
                    for _ in 0..4000 {
                        self.simulate(0.25);
                        if self.phase == Phase::Results {
                            break;
                        }
                    }
                    if self.phase == Phase::Results {
                        self.go(Page::Results);
                    }
                }
                _ => {}
            },
            Page::Quit | Page::Pause => match key {
                Enter | NumpadEnter | Escape => self.go(Page::Run),
                KeyQ => self.go(Page::Home),
                KeyR if self.net.is_none() => self.race(),
                _ => {}
            },
            Page::Results => match key {
                Enter | NumpadEnter | KeyR => {
                    if let Some(n) = &mut self.net {
                        n.lobby();
                    } else {
                        self.race();
                    }
                }
                Escape | KeyQ => self.go(Page::Home),
                _ => {}
            },
        }
        false
    }
    fn simulate(&mut self, mut dt: f32) {
        if self.phase == Phase::Countdown {
            self.countdown -= dt;
            if self.countdown > 0. {
                return;
            }
            dt = -self.countdown;
            self.countdown = 0.;
            self.phase = Phase::Racing;
        }
        self.fraction += dt;
        while self.phase == Phase::Racing && self.fraction >= STEP {
            self.fraction -= STEP;
            for p in &mut self.players {
                let c = if p.id == 0 {
                    self.controls
                } else {
                    cpu(&p.runner, p.id, self.level)
                };
                p.runner.step(STEP, c);
            }
            if self.players.iter().all(|p| p.runner.finished()) {
                self.phase = Phase::Results;
            }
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
        if self.page != Page::Pause {
            self.time += dt;
        }
        if let Some(d) = &mut self.discovery {
            d.update(dt);
        }
        let before = self.local().runner;
        let old_phase = self.phase;
        let old_count = self.countdown.ceil();
        self.controls.left = input.steer < 0.;
        self.controls.right = input.steer > 0.;
        self.controls.pole = input.tuck;
        self.controls.sprint = input.press;
        self.controls.tuck = input.brake;
        if let Some(n) = &mut self.net {
            n.update(dt, self.controls);
            self.countdown = n.countdown;
            self.phase = n.phase;
            if self.phase == Phase::Disconnected {
                let msg = n
                    .error
                    .take()
                    .unwrap_or_else(|| "Verbindung getrennt.".into());
                self.go(Page::Home);
                self.error = msg;
            } else if old_phase != self.phase {
                match self.phase {
                    Phase::Lobby => self.go(Page::Lobby),
                    Phase::Countdown => {
                        self.reset();
                        self.go(Page::Run);
                    }
                    Phase::Racing => {
                        if self.page != Page::Quit {
                            self.go(Page::Run);
                        }
                    }
                    Phase::Results => self.go(Page::Results),
                    Phase::Disconnected => {}
                }
            }
        } else if self.page == Page::Run {
            self.simulate(dt);
            if self.phase == Phase::Results {
                self.go(Page::Results);
            }
        }
        let r = self.local().runner;
        if self.phase == Phase::Countdown && old_count > self.countdown.ceil() {
            self.cue = Some(Cue::Tick);
        }
        if self.phase == Phase::Racing && old_phase == Phase::Countdown {
            self.cue = Some(Cue::Go);
        }
        if r.attempts > before.attempts {
            self.feedback = Some((r.hits.count_ones() > before.hits.count_ones(), self.time));
        }
        if r.finished() && !before.finished() && self.best.is_none_or(|b| r.finish < b) {
            self.personal = true;
            self.best = Some(r.finish);
            if let Some(p) = &self.record {
                if std::fs::create_dir_all(p.parent().unwrap())
                    .and_then(|_| std::fs::write(p, r.finish.to_string()))
                    .is_err()
                {
                    self.error = "Bestzeit nur für diese Sitzung gespeichert.".into();
                }
            }
        }
        if let Some((was, track)) = self.sound_state {
            if was != muted || track != music {
                self.audio_status = Some((
                    if was != muted {
                        if muted {
                            "Ton aus".into()
                        } else {
                            "Ton an".into()
                        }
                    } else if music == 0 {
                        "Musik aus".into()
                    } else {
                        format!("Hundertvierzig   /   Mix {music}")
                    },
                    self.time,
                ));
            }
        }
        self.sound_state = Some((muted, music));
        if let Some(a) = audio {
            if let Some(cue) = self.cue.take().filter(|_| !muted) {
                a.play(cue);
            }
            let scene = match self.page {
                Page::Pause => MusicScene::Pause,
                Page::Run | Page::Quit if self.phase == Phase::Countdown => MusicScene::Countdown,
                Page::Run | Page::Quit if !r.finished() => MusicScene::Race,
                Page::Run | Page::Quit | Page::Results => MusicScene::Finish,
                _ => MusicScene::Menu,
            };
            let playing = self.phase == Phase::Racing && self.page != Page::Pause && !r.finished();
            a.nordic(self.local().id, &r, &before, playing, muted, music, scene);
        }
    }
    pub fn draw(&mut self, c: &mut Canvas, view: &mut View, reduced: bool) {
        c.v.clear();
        self.buttons.clear();
        self.render(view, c.w / c.h, reduced);
        self.overlay(c);
        self.selected = self.selected.min(self.buttons.len().saturating_sub(1));
    }
}
