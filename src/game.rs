use crate::{
    audio::{Audio, Cue},
    geometry::*,
    lan::{self, Discovery, Phase, Session},
    look::Look,
    race::*,
    records::Records,
    sport::{self, ski, Sport},
    ui::*,
    view::{Camera, View},
};
use glam::{vec2, Vec2, Vec3};
use winit::keyboard::KeyCode as Key;
mod courses;
mod extras;
#[cfg(test)]
mod slalom_tests;
use extras::{Extra, Extras};
mod slalom_cup;
mod worldcup;
use worldcup::{CupAction, Season};
mod garage;
use crate::weather::{Setup, Tune, Weather};
use garage::{Garage, Tool};
mod screens;
use crate::course::{self, Track};
mod wardrobe;
use wardrobe::Wardrobe;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Home,
    Workshop,
    Bots,
    Cup,
    Courses,
    Garage,
    Outfit,
    Help,
    Name,
    Search,
    Waiting,
    Run,
    Results,
    Scores,
    Pause,
    QuitRace,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
    Biathlon,
    Jump,
    Slalom,
    Sport(Sport),
    Extra(Extra),
    Cup(CupAction),
    Prepare,
    Adjust(Tool),
    Courses,
    Preview(Track),
    ConfirmTrack,
    Solo,
    Help,
    Host,
    Search,
    Connect,
    Room(usize),
    Edit,
    Save,
    Start,
    Back,
    Resume,
    Leave,
    Lobby,
    Scores,
    Quit,
    Sound,
    Music,
    Showcase,
    Outfit,
    Choose(usize, u8),
    Turn(i8),
    Zoom,
    Wear,
}
struct Button {
    act: Act,
    pos: Vec2,
    size: Vec2,
}
impl Button {
    fn hit(&self, p: Vec2) -> bool {
        p.cmpge(self.pos).all() && p.cmple(self.pos + self.size).all()
    }
}
fn stamp(secs: f32) -> String {
    let n = (secs * 100.).round() as u32;
    format!("{:02}:{:02},{:02}", n / 6000, n / 100 % 60, n % 100)
}
fn config() -> Option<std::path::PathBuf> {
    Some(
        std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("Gipfelsturm")
            .join("Fahrer.txt"),
    )
}
fn clean(s: &str) -> String {
    s.trim()
        .chars()
        .filter(|c| (' '..='~').contains(c) || ('À'..='ÿ').contains(c))
        .take(16)
        .collect()
}
// Sprungweite entlang der Piste. Im LAN liefern die empfangenen Fahrzustände die Messpunkte.
#[derive(Default)]
struct Flight {
    takeoff: Option<f32>,
    result: Option<(f32, f32)>,
}
impl Flight {
    fn observe(&mut self, before: Rider, now: Rider) {
        if course::slalom() {
            return;
        }
        if now.s <= before.s
            || !(saslong()
                || kandahar()
                || corviglia()
                || nationale()
                || crate::tour::active().is_some())
        {
            return;
        }
        let jump = if let Some(t) = crate::tour::active() {
            let crest = course::info().ramps[t.jump].0;
            (crest - 25.)..=(crest + 15.)
        } else if nationale() {
            1075. ..=1110.
        } else if corviglia() {
            1390. ..=1421.
        } else if kandahar() {
            2126. ..=2152.
        } else {
            1800. ..=1831.
        };
        if jump.contains(&now.s) && before.air <= 0. && now.air > 0. {
            self.takeoff = Some((before.s + now.s) * 0.5);
        }
        if now.air <= 0. {
            if let Some(from) = self.takeoff.take() {
                let distance = (before.s + now.s) * 0.5 - from;
                if distance > 9. {
                    self.result = Some((distance, now.time));
                }
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Warning {
    MissedGate,
    SlowerSplit,
}

pub struct Game {
    pub(crate) biathlon: Option<Box<crate::biathlon::Biathlon>>,
    pub(crate) jumping: Option<Box<crate::jump::Jump>>,
    sport: Sport,
    alternate_season: Season,
    extras: Extras,
    season: Season,
    page: Page,
    track: Track,
    downhill: Track,
    draft_course: Track,
    course_clock: f32,
    flight: Flight,
    banks: std::collections::BTreeMap<(Sport, u8, u8), Records>,
    setup: Setup,
    garage: Garage,
    interactive: bool,
    pub done: bool,
    name: String,
    look: Look,
    outfits: Wardrobe,
    edit: String,
    addr: String,
    addresses: String,
    net: Option<Session>,
    discovery: Option<Discovery>,
    r: Rider,
    phase: Phase,
    countdown: f32,
    grid: crate::start::Grid,
    time: f32,
    acc: f32,
    splits: [f32; 2],
    feedback: String,
    ttl: f32,
    warning: Option<Warning>,
    personal: bool,
    audio: Option<Audio>,
    muted: bool,
    music: u8,
    music_notice: f32,
    near: bool,
    sled_only: bool,
    ghost: bool,
    slalom_help: bool,
    records: Records,
    error: String,
    buttons: Vec<Button>,
    selected: usize,
    pub cursor: Vec2,
    pub view: View,
    pub reduced: bool,
}
impl Game {
    pub fn new(interactive: bool) -> Self {
        let name = config()
            .filter(|_| interactive)
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|s| clean(&s))
            .filter(|n| !n.is_empty())
            .unwrap_or("Gast".into());
        let mut outfits = Wardrobe::new(
            config()
                .filter(|_| interactive)
                .and_then(|p| p.parent().map(|d| d.to_owned())),
        );
        let look = outfits.load(&name);
        let track = course::active();
        let mut garage = Garage::new(interactive);
        let setup = garage.load(&name, track, Weather::Original);
        Self {
            biathlon: None,
            jumping: None,
            sport: sport::active(),
            alternate_season: Season::default(),
            setup,
            garage,
            track,
            downhill: if track.is_slalom() {
                Track::Streif
            } else {
                track
            },
            draft_course: track,
            course_clock: 0.,
            interactive,
            banks: Default::default(),
            flight: Flight::default(),
            look,
            outfits,
            page: Page::Home,
            extras: Extras::default(),
            season: Season::default(),
            done: false,
            name,
            edit: String::new(),
            addr: String::new(),
            addresses: String::new(),
            net: None,
            discovery: None,
            r: Rider::default(),
            phase: Phase::Lobby,
            countdown: 0.,
            grid: Default::default(),
            time: 0.,
            acc: 0.,
            splits: [0.; 2],
            feedback: String::new(),
            ttl: 0.,
            warning: None,
            personal: false,
            audio: interactive.then(Audio::new),
            muted: false,
            music: 2,
            music_notice: 0.,
            near: false,
            sled_only: false,
            ghost: true,
            slalom_help: true,
            records: if interactive {
                Records::load(setup.weather)
            } else {
                Records::default()
            },
            error: String::new(),
            buttons: vec![],
            selected: 0,
            cursor: Vec2::splat(-10.),
            view: View::new(),
            reduced: false,
        }
    }
    fn active_sport(&self) -> Sport {
        self.net.as_ref().map_or(self.sport, |n| n.sport)
    }
    fn choose_sport(&mut self, sport: Sport) {
        if self.page != Page::Home || self.net.is_some() {
            return;
        }
        let changed = self.sport != sport;
        if !changed && !self.track.is_slalom() {
            return;
        }
        let track = if self.track.is_slalom() {
            self.downhill
        } else {
            self.track
        };
        sport.activate();
        let setup = self.garage.load(&self.name, track, self.setup.weather);
        self.change_profile(sport, track, setup);
        if changed {
            std::mem::swap(&mut self.season, &mut self.alternate_season);
        }
        self.r = Rider::default();
        self.sled_only = false;
        self.go(Page::Home);
    }
    fn go(&mut self, page: Page) {
        self.active_sport().activate();
        self.selected = 0;
        self.buttons.clear();
        self.error.clear();
        self.page = page;
        if page == Page::Home {
            course::set_second_run(false);
        }
        self.outfits.drag = None;
        self.extras.drag = None;
        self.garage.drag = None;
        if page != Page::Search {
            self.discovery = None;
        }
    }
    fn sound(&self, cue: Cue) {
        if !self.muted {
            if let Some(a) = &self.audio {
                a.play(cue);
            }
        }
    }
    pub fn mouse(&mut self, p: Vec2) {
        self.cursor = p;
        if let Some(j) = &mut self.jumping {
            j.cursor = p;
            return;
        }
        if let Some(b) = &mut self.biathlon {
            b.mouse(p);
            return;
        }
        if let Some(x) = &mut self.extras.drag {
            self.extras.angle += (p.x - *x) * 0.01;
            *x = p.x;
            return;
        }
        if self.page == Page::Garage && self.garage.slide_to(p.x) {
            return;
        }
        if let Some(x) = &mut self.outfits.drag {
            self.outfits.angle += (p.x - *x) * 0.009;
            *x = p.x;
            self.outfits.goal = self.outfits.angle;
            return;
        }
        if let Some(idx) = self.buttons.iter().position(|b| b.hit(p)) {
            self.selected = idx;
        }
    }
    pub fn clickable(&self) -> bool {
        if let Some(j) = &self.jumping {
            return j.click(self.cursor).is_some();
        }
        if let Some(b) = &self.biathlon {
            return b.clickable(self.cursor);
        }
        self.buttons.iter().any(|b| b.hit(self.cursor))
    }
    pub fn click(&mut self) {
        if let Some(j) = &self.jumping {
            if let Some(key) = j.click(self.cursor) {
                self.key(key, None);
            }
            return;
        }
        if let Some(b) = &mut self.biathlon {
            if let Some(key) = b.click(self.cursor) {
                self.key(key, None);
            }
            return;
        }
        if let Some(b) = self.buttons.iter().find(|b| b.hit(self.cursor)) {
            self.act(b.act);
        } else if self.page == Page::Workshop && self.cursor.x > 670. {
            self.extras.drag = Some(self.cursor.x);
        } else if self.page == Page::Outfit && self.cursor.x > 640. {
            self.outfits.drag = Some(self.cursor.x);
        }
    }
    pub fn release(&mut self) {
        self.outfits.drag = None;
        self.extras.drag = None;
        self.garage.drag = None;
    }
    pub fn key(&mut self, key: Key, txt: Option<&str>) {
        self.active_sport().activate();
        use Key::*;
        if let Some(j) = &mut self.jumping {
            match key {
                KeyM => self.act(Act::Sound),
                KeyB => self.act(Act::Music),
                _ => {
                    if j.key(key, txt) {
                        self.jumping = None;
                        crate::jump::activate(None);
                        self.go(Page::Home);
                    }
                }
            }
            return;
        }
        if let Some(b) = &mut self.biathlon {
            match key {
                KeyM => self.act(Act::Sound),
                KeyB => self.act(Act::Music),
                _ => {
                    if b.key(key, txt) {
                        self.biathlon = None;
                        crate::biathlon::activate(false);
                        self.go(Page::Home);
                    }
                }
            }
            return;
        }
        if key == Escape {
            let act = match self.page {
                Page::Home => Act::Quit,
                Page::Cup if self.season.confirm => Act::Cup(CupAction::Cancel),
                Page::Pause | Page::QuitRace => Act::Resume,
                Page::Run => {
                    self.go(if self.net.is_none() || self.cpu() {
                        Page::Pause
                    } else {
                        Page::QuitRace
                    });
                    return;
                }
                _ => Act::Back,
            };
            self.act(act);
            return;
        }
        if key == KeyR && (self.can_prepare() || self.page == Page::Garage) {
            self.act(Act::Extra(Extra::Shop));
            return;
        }
        if key == KeyK && matches!(self.page, Page::Home | Page::Cup) {
            self.act(Act::Extra(Extra::Bots));
            return;
        }
        if matches!(self.page, Page::Workshop | Page::Bots) && self.extra_key(key) {
            return;
        }
        if self.page == Page::Run
            && self.cpu()
            && self.r.finished()
            && matches!(key, Enter | NumpadEnter)
        {
            self.net.as_mut().unwrap().finish_bots();
            return;
        }
        if self.page == Page::Garage && self.garage_key(key) {
            return;
        }
        if self.page == Page::Courses && self.course_key(key) {
            return;
        }
        if self.page == Page::Outfit && self.outfit_key(key) {
            return;
        }
        if matches!(self.page, Page::Name | Page::Search) {
            let name = self.page == Page::Name;
            let target = if name { &mut self.edit } else { &mut self.addr };
            if key == Backspace {
                target.pop();
                return;
            }
            if key == Delete {
                target.clear();
                return;
            }
            if !matches!(key, Enter | NumpadEnter | ArrowDown | ArrowUp | Tab) {
                for ch in txt.unwrap_or("").chars() {
                    if name
                        && target.chars().count() < 16
                        && ((' '..='~').contains(&ch) || ('À'..='ÿ').contains(&ch))
                    {
                        target.push(ch);
                    } else if !name
                        && target.len() < 21
                        && (ch.is_ascii_digit() || ".:,".contains(ch))
                    {
                        target.push(if ch == ',' { '.' } else { ch });
                        self.selected = 0;
                    }
                }
                return;
            }
        }
        match key {
            Digit4 | KeyI if self.page == Page::Home => self.act(Act::Biathlon),
            Digit5 if self.page == Page::Home => self.act(Act::Jump),
            KeyL if self.page == Page::Home => self.act(Act::Slalom),
            KeyH if self.active_course().is_slalom()
                && matches!(
                    self.page,
                    Page::Home | Page::Waiting | Page::Run | Page::Pause
                ) =>
            {
                self.slalom_help = !self.slalom_help;
            }
            KeyS if self.page == Page::Home => {
                self.act(Act::Sport(if ski() { Sport::Rodel } else { Sport::Schi }))
            }
            KeyM => self.act(Act::Sound),
            KeyB => self.act(Act::Music),
            KeyC if self.page == Page::Home => self.act(Act::Showcase),
            KeyC => self.near = !self.near,
            KeyW if self.page == Page::Home => self.act(Act::Cup(CupAction::Open)),
            KeyG if (matches!(self.page, Page::Results | Page::Waiting) && self.cup_session())
                || (self.page == Page::Cup && !self.season.confirm && self.season.saved) =>
            {
                self.act(Act::Cup(CupAction::Table))
            }
            KeyG => self.ghost = !self.ghost,
            KeyP if self.can_prepare() => self.act(Act::Prepare),
            KeyT if self.may_select() => self.act(Act::Courses),
            KeyF if self.page == Page::Home => self.act(Act::Outfit),
            KeyN if matches!(self.page, Page::Home | Page::Cup) => self.act(Act::Edit),
            F1 if self.page == Page::Home => self.act(Act::Help),
            F1 if self.page == Page::Help => self.act(Act::Back),
            KeyR if matches!(self.page, Page::Run | Page::Pause | Page::Results)
                && (self.net.is_none() || (self.cpu() && self.page != Page::Results)) =>
            {
                self.act(Act::Solo)
            }
            Space if self.page == Page::Run && (self.net.is_none() || self.cpu()) => {
                self.go(Page::Pause)
            }
            ArrowUp | ArrowDown | Tab if !self.buttons.is_empty() => {
                let n = self.buttons.len();
                self.selected = (self.selected + if key == ArrowUp { n - 1 } else { 1 }) % n;
                self.sound(Cue::Click);
            }
            Enter | NumpadEnter | Space => {
                if let Some(b) = self.buttons.get(self.selected) {
                    if matches!(self.page, Page::Waiting | Page::Results)
                        && b.act == Act::Back
                        && self.buttons.len() == 1
                    {
                        return;
                    }
                    self.act(b.act);
                }
            }
            _ => {}
        }
    }
    pub fn focus_lost(&mut self) {
        self.release();
        if let Some(j) = &mut self.jumping {
            j.focus_lost();
            return;
        }
        if let Some(b) = &mut self.biathlon {
            b.focus_lost();
            return;
        }
        if self.page == Page::Run && (self.net.is_none() || self.cpu()) {
            self.go(Page::Pause);
        }
    }
    fn new_run(&mut self) {
        self.go(Page::Run);
        self.r = Rider::new(0.);
        self.r.kit = self.active_setup().tune.kit;
        self.phase = Phase::Countdown;
        self.countdown = self.net.as_ref().map_or(3., |n| n.local_clock(n.me).1);
        self.view.reset_gates();
        if let Some(net) = &self.net {
            self.grid.set(
                net.players.iter().map(|p| (p.id, p.look.marker(p.id))),
                net.start_slots(),
            );
        } else {
            self.grid.set([(0, self.look.marker(0))], None);
        }
        self.splits = [0.; 2];
        self.flight = Flight::default();
        self.ttl = 0.;
        self.acc = 0.;
        self.personal = false;
        if self.net.is_none() {
            self.records.begin(&self.name);
            self.records.record(&self.r);
        }
        if self
            .grid
            .delay(self.net.as_ref().map_or(0, |n| n.me))
            .is_some()
            && self.countdown <= 3.
        {
            self.sound(Cue::Tick);
        }
    }
    fn connect(&mut self, host: bool) {
        let s = if host {
            Session::host(&self.name)
        } else {
            Session::join(&self.name, &self.addr)
        };
        match s {
            Ok(net) => {
                let mut net = net.with_look(self.look);
                net.configure(self.track, self.setup);
                self.addresses = if host {
                    net.addresses().join("   /   ")
                } else {
                    self.addr.clone()
                };
                self.phase = net.phase;
                self.net = Some(net);
                self.go(Page::Waiting);
            }
            Err(e) => self.error = e,
        }
    }
    fn act(&mut self, a: Act) {
        self.active_sport().activate();
        self.sound(Cue::Click);
        match a {
            Act::Jump => {
                if self.page == Page::Home && self.net.is_none() {
                    self.buttons.clear();
                    self.jumping = Some(Box::new(crate::jump::Jump::new(
                        &self.name,
                        self.look,
                        self.interactive,
                    )));
                }
            }
            Act::Biathlon => {
                if self.page == Page::Home && self.net.is_none() {
                    self.buttons.clear();
                    self.biathlon = Some(Box::new(crate::biathlon::Biathlon::new(
                        &self.name,
                        self.look,
                        self.interactive,
                    )));
                }
            }
            Act::Sport(sport) => self.choose_sport(sport),
            Act::Slalom
                if self.page == Page::Home && self.net.is_none() && !self.track.is_slalom() =>
            {
                self.choose_sport(Sport::Schi);
                self.draft_course = Track::Schladming;
                self.close_courses(true);
            }
            Act::Slalom if self.page == Page::Home => self.act(Act::Courses),
            Act::Slalom => {}
            Act::Extra(action) => self.extra(action),
            Act::Back if matches!(self.page, Page::Workshop | Page::Bots) => {
                self.leave_extra(false)
            }
            Act::Cup(action) => self.cup_action(action),
            Act::Prepare => self.open_garage(),
            Act::Adjust(tool) => self.adjust(tool),
            Act::Back if self.page == Page::Name && self.season.naming => {
                self.season.naming = false;
                self.go(Page::Cup);
            }
            Act::Back if self.page == Page::Garage => self.close_garage(false),
            Act::Courses => {
                if self.may_select() {
                    self.draft_course = self.track;
                    self.course_clock = 0.;
                    self.go(Page::Courses);
                }
            }
            Act::Preview(t) => {
                self.draft_course = t;
                self.course_clock = 0.;
            }
            Act::ConfirmTrack => self.close_courses(true),
            Act::Back if self.page == Page::Courses => self.close_courses(false),
            Act::Quit => self.done = true,
            Act::Help => self.go(Page::Help),
            Act::Showcase => self.sled_only = !self.sled_only,
            Act::Outfit => {
                self.outfits.open(self.look);
                self.go(Page::Outfit);
            }
            Act::Choose(row, choice) => self.outfits.set(row, choice),
            Act::Turn(dir) => self.outfits.goal += dir as f32 * std::f32::consts::FRAC_PI_4,
            Act::Zoom => self.outfits.zoom = !self.outfits.zoom,
            Act::Wear => {
                self.look = self.outfits.draft;
                self.sled_only = false;
                self.go(Page::Home);
                if self.outfits.save(&self.name, self.look).is_err() {
                    self.error = "Outfit nur für diese Sitzung gespeichert.".into();
                }
            }
            Act::Sound => self.muted = !self.muted,
            Act::Music => {
                self.music = (self.music + 2) % 3;
                self.music_notice = 1.6;
            }
            Act::Edit => {
                self.season.naming = self.page == Page::Cup;
                self.edit = if self.name == "Gast" {
                    String::new()
                } else {
                    self.name.clone()
                };
                self.go(Page::Name);
            }
            Act::Save => {
                let name = clean(&self.edit);
                if name.is_empty() {
                    self.error = "Bitte einen Namen eingeben.".into();
                    return;
                }
                self.name = name;
                self.look = self.outfits.load(&self.name);
                self.setup = self.garage.load(&self.name, self.track, self.setup.weather);
                self.go(Page::Home);
                if std::mem::take(&mut self.season.naming) {
                    self.reopen_cup();
                }
                if let Some(p) = config().filter(|_| self.outfits.dir.is_some()) {
                    let _ = std::fs::create_dir_all(p.parent().unwrap());
                    if std::fs::write(p, &self.name).is_err() {
                        self.error = "Name nur für diese Sitzung gespeichert.".into();
                    }
                }
            }
            Act::Host => self.connect(true),
            Act::Search => {
                self.go(Page::Search);
                match Discovery::new() {
                    Ok(d) => self.discovery = Some(d),
                    Err(e) => self.error = e,
                }
            }
            Act::Room(i) => {
                if let Some(r) = self.discovery.as_ref().and_then(|d| d.rooms.get(i)) {
                    self.addr = r.address.clone();
                    self.connect(false);
                }
            }
            Act::Connect => self.connect(false),
            Act::Start => {
                if let Some(n) = &mut self.net {
                    if n.start() {
                        self.new_run();
                    }
                }
            }
            Act::Solo if self.cpu() => {
                if self.net.as_mut().unwrap().restart_computer() {
                    self.new_run();
                }
            }
            Act::Solo => self.new_run(),
            Act::Scores => self.go(Page::Scores),
            Act::Resume => self.go(Page::Run),
            Act::Back | Act::Leave => {
                if let Some(mut net) = self.net.take() {
                    net.leave();
                }
                self.phase = Phase::Lobby;
                self.track.activate();
                self.go(Page::Home);
            }
            Act::Lobby => {
                if let Some(n) = &mut self.net {
                    n.lobby();
                }
                self.phase = Phase::Lobby;
                self.go(Page::Waiting);
            }
        }
    }
    pub fn update(&mut self, dt: f32, input: Input) {
        if let Some(j) = &mut self.jumping {
            j.update(dt, input, self.audio.as_mut(), self.muted, self.music);
            return;
        }
        if let Some(b) = &mut self.biathlon {
            b.update(dt, input, self.audio.as_mut(), self.muted, self.music);
            return;
        }
        self.active_sport().activate();
        self.active_course().activate();
        if matches!(self.page, Page::Courses | Page::Garage) {
            self.course_clock += dt;
        }
        self.time += dt;
        self.outfits.angle += (self.outfits.goal - self.outfits.angle) * (1. - (-17. * dt).exp());
        self.music_notice = (self.music_notice - dt).max(0.);
        if let Some(d) = &mut self.discovery {
            d.update(dt);
        }
        let prev = self.r;
        let old_phase = self.phase;
        let old_count = self.countdown.ceil();
        if self.page == Page::Pause && self.cpu() {
            // Auch die KI wartet, solange ein lokales Rennen pausiert ist.
        } else if self.net.is_some() {
            let net = self.net.as_mut().unwrap();
            let last = (net.sport, net.course, net.weather);
            net.update(
                dt,
                if self.page == Page::QuitRace {
                    Input::default()
                } else {
                    input
                },
            );
            net.sport.activate();
            if self.page != Page::Courses {
                net.course.activate();
            }
            let (phase, count) = net.local_clock(net.me);
            if !net.is_host()
                && phase == Phase::Lobby
                && (last != (net.sport, net.course, net.weather) || old_phase != Phase::Lobby)
            {
                let setup = self.garage.load(&self.name, net.course, net.weather);
                if self.page == Page::Workshop {
                    self.extras.kit = setup.tune.kit;
                    self.garage.reset(setup);
                }
                if self.page == Page::Garage {
                    self.garage.reset(setup);
                    self.course_clock = 0.;
                    self.error.clear();
                }
                net.prepare(
                    setup.tune,
                    matches!(self.page, Page::Garage | Page::Workshop),
                );
            }
            let r = net.local().map(|p| p.rider).unwrap_or_default();
            if phase == Phase::Disconnected {
                let msg = net
                    .error
                    .take()
                    .unwrap_or_else(|| "Verbindung getrennt.".into());
                self.net = None;
                self.track.activate();
                self.go(Page::Home);
                self.error = msg;
            } else if phase != old_phase {
                match phase {
                    Phase::Lobby => {
                        self.season.table = false;
                        self.go(Page::Waiting);
                    }
                    Phase::Countdown => self.new_run(),
                    Phase::Racing if !matches!(self.page, Page::Run | Page::QuitRace) => {
                        self.go(Page::Run)
                    }
                    Phase::Results => {
                        self.cup_finish();
                        self.go(Page::Results);
                    }
                    _ => {}
                }
            }
            self.flight.observe(prev, r);
            self.r = r;
            self.phase = phase;
            self.countdown = count;
        } else if self.page == Page::Run {
            self.acc += dt;
            while self.acc >= STEP {
                self.acc -= STEP;
                if self.phase == Phase::Countdown {
                    self.countdown -= STEP;
                    if self.countdown <= 0. {
                        self.countdown = 0.;
                        self.phase = Phase::Racing;
                    }
                    continue;
                }
                let before = self.r;
                self.setup.during(|| self.r.step(input));
                self.flight.observe(before, self.r);
                if self.r.out() {
                    if self.r.done() {
                        self.phase = Phase::Results;
                        self.go(Page::Results);
                        break;
                    }
                    continue;
                }
                self.records.record(&self.r);
                if self.r.finished() {
                    self.phase = Phase::Results;
                    self.go(Page::Results);
                    match self.records.finish(&self.r) {
                        Ok(best) => self.personal = best,
                        Err(e) => self.error = e,
                    }
                    break;
                }
            }
        }
        if self.page != Page::Pause {
            self.ttl -= dt;
        }
        if self.phase == Phase::Countdown
            && old_phase == Phase::Countdown
            && self.countdown.ceil() < old_count
            && self.countdown <= 3.
            && !self.r.out()
        {
            self.sound(Cue::Tick);
        }
        if self.phase == Phase::Racing && old_phase != Phase::Racing && !self.r.out() {
            self.sound(Cue::Go);
        }
        if self.r.next_gate > prev.next_gate {
            if self.r.missed > prev.missed {
                self.warning = Some(Warning::MissedGate);
                self.feedback = if ski() {
                    format!("TOR {:02} VERPASST    +2,00 S", self.r.next_gate)
                } else {
                    "TOR VERPASST    +2,00 S".into()
                };
                self.ttl = if course::slalom() { 0.6 } else { 1.7 };
                self.sound(Cue::Miss);
            } else if !course::slalom() {
                self.warning = None;
                self.feedback = format!("TOR {:02}   /   {:02}", self.r.next_gate, gates().len());
                self.ttl = 0.74;
                self.sound(Cue::Gate);
            } else if self.warning == Some(Warning::MissedGate) {
                // In engen Torfolgen darf der vorige Fehler nicht am nächsten Tor stehen.
                self.warning = None;
                self.ttl = 0.;
            }
        }
        for (i, &s) in splits().iter().enumerate() {
            if !self.r.out() && prev.s < s && self.r.s >= s {
                let elapsed = self.r.result() - (self.r.s - s) / self.r.speed.max(0.01);
                self.splits[i] = elapsed;
                self.feedback = format!("Z{}    {}", i + 1, stamp(elapsed));
                self.warning = None;
                if self.net.is_none() {
                    if let Some(p) = self.records.split(i) {
                        self.feedback += &format!("    {:+.2} S", elapsed - p).replace('.', ",");
                        self.warning = (elapsed > p).then_some(Warning::SlowerSplit);
                    }
                }
                self.ttl = 2.3;
            }
        }
        if self.r.finished() && !prev.finished() {
            self.sound(Cue::Finish);
        }
        let setup = self.active_setup();
        if let Some(a) = &mut self.audio {
            use crate::audio::MusicScene;
            if ski()
                && !self.muted
                && self.phase == Phase::Racing
                && !self.r.out()
                && self.page == Page::Run
            {
                if SKI_PUSHES
                    .iter()
                    .any(|&(t, _, _)| prev.time <= t && self.r.time > t)
                    && self.r.brake < 0.5
                {
                    a.plant();
                }
                if course::slalom()
                    && self.r.shift >= prev.shift
                    && !input.brake
                    && input.steer.abs() < 0.2
                {
                    let stride = crate::slalom::Stride::new(&self.r);
                    if stride.planted_since(prev.time, self.r.time) {
                        a.skate_push(stride.side, stride.weight, stride.poles);
                    }
                }
                if let Some(gate) = gates().get(prev.next_gate) {
                    let contact_s = if course::slalom() {
                        gate.s - crate::slalom::HAND_LEAD
                    } else {
                        gate.s
                    };
                    if prev.s <= contact_s && self.r.s > contact_s {
                        let u = (contact_s - prev.s) / (self.r.s - prev.s);
                        let r = self.r.at_fraction(&prev, u);
                        for side in [-1., 1.] {
                            for &offset in gate_offsets() {
                                let post = Gate {
                                    half: gate.half + offset,
                                    ..*gate
                                };
                                let contact = ski_gate_contact(&r, &post, side);
                                if contact.strength > 0. {
                                    a.gate_hit(side, contact.strength);
                                }
                            }
                        }
                    }
                }
            }
            let music_scene = match self.page {
                Page::Pause => MusicScene::Pause,
                Page::Results if self.r.out() => MusicScene::Pause,
                Page::Results => MusicScene::Finish,
                Page::Run | Page::QuitRace if self.phase == Phase::Countdown => {
                    MusicScene::Countdown
                }
                Page::Run | Page::QuitRace if self.r.finished() => MusicScene::Finish,
                Page::Run | Page::QuitRace => MusicScene::Race,
                _ => MusicScene::Menu,
            };
            a.scene(self.music, music_scene, &self.r);
            setup.during(|| {
                a.update(
                    self.phase == Phase::Racing && !self.r.done() && self.page != Page::Pause,
                    &self.r,
                    self.muted,
                )
            });
        }
    }
    pub fn draw(&mut self, c: &mut Canvas) {
        crate::biathlon::activate(self.biathlon.is_some());
        crate::jump::activate(self.jumping.as_ref().map(|j| j.hill));
        if let Some(j) = &mut self.jumping {
            j.draw(c, &mut self.view, self.reduced);
            return;
        }
        if let Some(b) = &mut self.biathlon {
            b.draw(c, &mut self.view, self.reduced);
            return;
        }
        self.active_sport().activate();
        self.active_course().activate();
        self.active_setup().during(|| self.draw_scene(c));
    }
    fn draw_scene(&mut self, c: &mut Canvas) {
        c.v.clear();
        self.buttons.clear();
        let menu = !matches!(
            self.page,
            Page::Run | Page::Pause | Page::QuitRace | Page::Results
        );
        let id = self.net.as_ref().map_or(0, |n| n.me).min(7);
        self.view.looks.fill(self.look);
        if let Some(n) = &self.net {
            for p in &n.players {
                self.view.looks[p.id as usize] = p.look;
            }
        }
        if self.page == Page::Outfit {
            self.view.looks[0] = self.outfits.draft;
        } else if self.page == Page::Waiting && self.cup_session() {
            self.view.looks[0] = self.look;
        }
        let podium = (self.page == Page::Results && !self.r.out()).then_some(id);
        let camera = if let Some((winners, looks, kits)) = self.awards() {
            self.view.kits = kits;
            self.view.looks = looks;
            Camera::Awards(winners)
        } else if self.page == Page::Workshop {
            Camera::Workshop(self.extras.angle)
        } else if self.page == Page::Bots {
            Camera::Rider
        } else if matches!(self.page, Page::Courses | Page::Garage) {
            Camera::Flyover(self.course_clock)
        } else if self.page == Page::Results && self.r.out() {
            Camera::Wreck
        } else if let Some(id) = podium {
            Camera::Podium(id)
        } else if !menu && self.phase == Phase::Countdown && self.countdown > 2. {
            Camera::Start((3. - self.countdown).max(0.))
        } else if self.page == Page::Outfit {
            Camera::Outfit {
                angle: self.outfits.angle,
                zoom: self.outfits.zoom,
            }
        } else if menu {
            if (self.sled_only || self.page != Page::Home)
                && self.page != Page::Cup
                && !self.cup_session()
            {
                Camera::Sled
            } else {
                Camera::Rider
            }
        } else {
            Camera::Race { near: self.near }
        };
        self.view.camera(&self.r, self.time, c.w / c.h, camera);
        if self.page != Page::Run || self.phase != Phase::Racing {
            self.view.scene.shutter = glam::Vec4::ZERO;
        }
        if self.slalom_help
            && course::slalom()
            && matches!(camera, Camera::Race { .. })
            && !self.r.done()
            && !self.r.out()
            && matches!(self.phase, Phase::Countdown | Phase::Racing)
        {
            // Nur die lokale Kamera kennt die Fahrhilfe. Der Host wertet die Tore unverändert.
            self.view.scene.slalom_guide = match gates().get(self.r.next_gate) {
                Some(g) => glam::vec4(self.r.s, g.s, g.x, g.half),
                None => glam::vec4(self.r.s, length(), 0., 0.),
            };
        }
        self.view.start_countdown =
            (!menu && self.phase == Phase::Countdown).then_some(self.countdown);
        // Nur echte Fahrer bewegen die Torstangen. Die Rennzeit friert bei Pause ein.
        let mut field = [(id, self.r); 8];
        let start = self.grid.delay(id);
        let race_clock = if self.phase == Phase::Countdown {
            start.unwrap_or(0.) - self.countdown
        } else if let Some(offset) = start.filter(|_| !self.r.done()) {
            self.r.time + offset
        } else {
            self.net.as_ref().map_or(self.r.time, |n| {
                n.players.iter().map(|p| p.rider.time).fold(0., f32::max)
            })
        };
        let count = if menu
            || !ski()
            || race_clock < 0.
            || !matches!(self.phase, Phase::Racing | Phase::Countdown)
        {
            0
        } else if let Some(net) = &self.net {
            for (slot, p) in field.iter_mut().zip(&net.players) {
                *slot = (p.id, p.rider);
            }
            net.players.len().min(field.len())
        } else {
            1
        };
        self.view.gates(&field[..count], race_clock);
        if !menu && podium.is_none() && !matches!(camera, Camera::Awards(_)) {
            if self.r.s < 10. {
                self.grid.draw(&mut self.view.mesh, race_clock);
            }
            if start.is_some() {
                self.view.model(&self.r, id, self.time, true, true, false);
            }
            if let Some(n) = &self.net {
                // Bevorzugt die nächsten drei sichtbaren Konkurrenten für die feinen Netze.
                let distance = |r: &Rider| (self.r.s - r.s).hypot(self.r.x - r.x);
                let mut nearby: Vec<_> = n.players.iter().collect();
                nearby.sort_by(|a, b| distance(&a.rider).total_cmp(&distance(&b.rider)));
                let mut budget = if self.reduced { 0 } else { 3 };
                for p in nearby {
                    let Some(delay) = self.grid.delay(p.id) else {
                        continue;
                    };
                    if p.id == id
                        || p.rider.s < self.r.s - 1.6
                        || p.rider.s > self.r.s + 145.
                        || p.rider.finished() && self.r.finished()
                    {
                        continue;
                    }
                    // Direkt hinter der eigenen Rodel die Sicht für den Fahrer freihalten.
                    let dx = (p.rider.x - self.r.x).abs();
                    let ds = p.rider.s - self.r.s;
                    if ds < 0.22 && dx < 0.8 {
                        continue;
                    }
                    // Im Slalom bleibt die nächste Drehstange auch im dichten Feld sichtbar.
                    let overlap = if course::slalom() && self.phase == Phase::Racing {
                        ds.abs() < 8. && dx < 1.5
                    } else {
                        ds.abs() < 1.25 && dx < 0.65
                    };
                    let detailed = budget > 0 && !overlap && distance(&p.rider) < 7.5;
                    if detailed {
                        budget -= 1;
                    }
                    self.view.start_countdown = (race_clock < delay).then_some(delay - race_clock);
                    self.view
                        .model(&p.rider, p.id, self.time, detailed, true, overlap);
                }
            } else if self.ghost && !self.r.out() && self.page == Page::Run {
                if let Some(g) = self.records.ghost(self.r.time) {
                    if ((g.s - self.r.s).abs() > 1.1 || (g.x - self.r.x).abs() > 0.65)
                        && g.s >= self.r.s - 1.
                        && g.s < self.r.s + 120.
                    {
                        self.view.model(&g, 1, self.time, false, true, true);
                    }
                }
            }
        }
        if matches!(self.page, Page::Workshop | Page::Bots) {
            self.extra_screen(c);
        } else if self.page == Page::Cup
            || (matches!(self.page, Page::Waiting | Page::Results) && self.cup_session())
        {
            self.cup_screen(c);
        } else if self.page == Page::Courses {
            self.course_menu(c);
        } else if self.page == Page::Garage {
            self.garage_screen(c);
        } else if self.page == Page::Outfit {
            self.outfit_screen(c);
        } else if menu {
            self.menu(c);
        } else if self.page == Page::Run {
            self.hud(c);
            self.cup_hud(c);
        } else if self.page == Page::Results {
            self.results(c);
        } else {
            self.pause(c);
        }
        if self.music_notice > 0. && self.page == Page::Run {
            c.plate(42., 196., 292., 39., DARK, 0.9);
            c.label(self.music_label(), 61., 223., 19., ICE);
        }
        if self.page != Page::Garage && !self.error.is_empty() {
            c.plate(62., c.h - 118., 652., 39., 0x922410, 0.98);
            c.fit(&self.error, 82., c.h - 92., 19., 608., WHITE);
        }
        if self.selected >= self.buttons.len() {
            self.selected = 0;
        }
    }
    pub fn preview(&mut self, s: f32) {
        if self.page != Page::Run && self.net.is_none() {
            self.grid.set([(0, self.look.marker(0))], None);
        }
        self.go(Page::Run);
        self.phase = Phase::Racing;
        while self.r.s < s && !self.r.done() {
            let before = self.r;
            self.setup.during(|| self.r.step(autopilot(&self.r)));
            self.flight.observe(before, self.r);
        }
        self.time = self.r.time;
    }

    // Nach einer kurzen Anfahrt jeden vierten Physikschritt mit passendem Fahrton aufnehmen.
    pub fn preview_speed(
        &mut self,
        c: &mut Canvas,
        mut shot: impl FnMut(&View, &Canvas, usize),
    ) -> Vec<i16> {
        self.audio = Some(Audio::offline());
        self.preview(276.);
        let mut record = Audio::record_effects();
        let mut samples = Vec::new();
        for i in 0..192 {
            for _ in 0..4 {
                let input = self.active_setup().during(|| autopilot(&self.r));
                self.update(STEP, input);
            }
            self.draw(c);
            if i >= 12 {
                record(self.audio.as_ref().unwrap(), &mut samples);
                shot(&self.view, c, i - 12);
            }
        }
        samples
    }

    pub fn preview_outfit(&mut self, model: u8, yaw: f32, zoom: bool) {
        self.act(Act::Outfit);
        let i = model as usize;
        self.outfits.draft = Look {
            racer: model,
            suit: [1, 6, 3, 4][i],
            helmet: [0, 1, 3, 5][i],
            lens: [0, 1, 2, 3][i],
        };
        self.outfits.angle = yaw;
        self.outfits.zoom = zoom;
    }
    pub fn preview_result(&mut self) {
        self.new_run();
        for _ in 0..8000 {
            self.update(0.04, self.setup.during(|| autopilot(&self.r)));
            if self.page == Page::Results {
                return;
            }
        }
        panic!("Zeitfahren hat das Ziel nicht erreicht.");
    }
    pub fn preview_pack(&mut self) {
        for (id, x) in [(1, -1.23), (2, 0.12), (3, 1.52)] {
            let r = Rider {
                s: self.r.s + 1.35 + id as f32 * 0.37,
                x: self.r.x + x,
                ..self.r
            };
            self.view
                .model(&r, id, self.time, !self.reduced, true, false);
        }
    }

    // Ausgabe mit 30 Bildern/s. Zum Vergleich der Stockführung denselben
    // Start noch einmal seitlich zeigen. Das Tor läuft mit 1/4 Geschwindigkeit.
    pub fn preview_technique(
        c: &mut Canvas,
        mut shot: impl FnMut(&View, &Canvas, usize),
    ) -> Vec<i16> {
        let mut index = 0;
        let mut samples = Vec::new();
        let mut record = Audio::record_effects();
        let new_game = || {
            let mut g = Self::new(false);
            g.audio = Some(Audio::offline());
            g
        };
        let tuck = Input {
            tuck: true,
            ..Input::default()
        };
        let mut run = |game: &mut Self, frames, dt, input, angle: Option<f32>, caption: &str| {
            let mut peak = 0_f32;
            for _ in 0..frames {
                game.draw(c);
                if let Some(angle) = angle {
                    let mut r = game.r;
                    let slow = dt == STEP;
                    if slow {
                        let gate = gates()[1];
                        r.s = gate.s + 0.2 * (r.s - gate.s);
                        r.x = gate.x + gate.half;
                    }
                    let f = frame(r.s);
                    let rot = glam::Quat::from_rotation_y(-f.angle)
                        * glam::Quat::from_rotation_x(f.grade.atan());
                    let focus = track(r.s, r.x)
                        + rot
                            * Vec3::new(
                                0.,
                                if r.tuck > 0.9 && r.time > 3. {
                                    0.59
                                } else {
                                    0.87
                                },
                                -0.09,
                            );
                    let offset = rot
                        * Vec3::new(angle.sin() * 3.32, 0.44, angle.cos() * 3.32)
                        * if slow { 1.86 } else { 1. };
                    let scene = &mut game.view.scene;
                    scene.eye = (focus + offset).extend(scene.eye.w);
                    scene.vp =
                        glam::Mat4::perspective_rh(40_f32.to_radians(), c.w / c.h, 0.15, 16500.)
                            * glam::Mat4::look_at_rh(Vec3::ZERO, -offset, Vec3::Y);
                    scene.inv = scene.vp.inverse();
                    c.v.clear();
                }
                if !caption.is_empty() {
                    c.plate(42., 36., 338., 46., DARK, 0.94);
                    c.fit(caption, 60., 67., 23., 302., WHITE);
                }
                peak = peak.max(game.view.gate_reaction(0).1);
                record(game.audio.as_ref().unwrap(), &mut samples);
                shot(&game.view, c, index);
                index += 1;
                game.update(dt, input);
            }
            peak
        };
        let mut game = new_game();
        game.new_run();
        run(&mut game, 195, 4. * STEP, tuck, None, "");
        let mut side = new_game();
        side.new_run();
        for _ in 0..69 {
            side.update(4. * STEP, tuck);
        }
        run(
            &mut side,
            110,
            4. * STEP,
            tuck,
            Some(-1.32),
            "START   /   STOCKSCHUB",
        );
        let mut fast = new_game();
        fast.preview(2940.);
        run(
            &mut fast,
            50,
            4. * STEP,
            tuck,
            Some(-1.98),
            "SCHUSS   /   HOCKE",
        );

        let mut close = new_game();
        close.go(Page::Run);
        close.phase = Phase::Racing;
        let gate = gates()[1];
        close.r = Rider {
            s: gate.s - 5.8,
            speed: 19.,
            vx: -2.1,
            lean: 0.87,
            time: 7.,
            next_gate: 1,
            ..close.r
        };
        let turn = Input {
            steer: 0.92,
            ..Input::default()
        };
        let mut test = close.r;
        close.setup.during(|| {
            for _ in 0..60 {
                if test.s >= gate.s {
                    break;
                }
                test.step(turn);
            }
        });
        close.r.x += gate.x + gate.half - 0.545 - test.x;
        let peak = run(
            &mut close,
            85,
            STEP,
            turn,
            Some(-1.77),
            "TORKONTAKT   /   0,25×",
        );
        assert!(
            close.r.next_gate == 2 && close.r.missed == 0 && peak > 0.3,
            "Torkontakt {peak}, {:?}",
            close.r
        );
        samples
    }

    pub fn preview_start(&mut self, c: &mut Canvas, mut capture: impl FnMut(&View, &Canvas, &str)) {
        // Die mittlere Box liegt direkt unter der Deckenleuchte.
        let mut solo = Self::new(false);
        solo.new_run();
        for _ in 0..49 {
            solo.update(0.05, Input::default());
        }
        for (near, tag) in [(false, "Einzelstart"), (true, "EinzelstartNah")] {
            solo.near = near;
            solo.draw(c);
            capture(&solo.view, c, tag);
        }
        let (host, mut peers) = Session::local_grid(8).unwrap();
        let mut host = host;
        host.configure(self.track, self.setup);
        self.net = Some(host);
        self.go(Page::Waiting);
        for step in 0..120 {
            for p in &mut peers {
                p.update(0.05, Input::default());
            }
            self.update(0.05, Input::default());
            if step == 10 {
                assert_eq!(self.net.as_ref().unwrap().players.len(), 8);
                self.act(Act::Start);
            }
            if step == 20 || step == 61 || step == 74 || step == 103 {
                let name = match step {
                    20 => "Startfeld",
                    61 => "Achterstart",
                    74 => "Klappen",
                    _ => "Starttor",
                };
                let players = &self.net.as_ref().unwrap().players;
                for (i, p) in players.iter().enumerate() {
                    if step < 70 {
                        assert_eq!(p.rider.s, 0.);
                        assert_eq!(p.rider.x, (i as f32 - 3.5) * crate::start::LANE);
                    } else {
                        assert!(p.rider.s > 0.);
                        assert_eq!(p.rider.time, players[0].rider.time);
                    }
                }
                self.draw(c);
                capture(&self.view, c, name);
            }
        }
        assert!(peers.iter().all(|p| p.phase == Phase::Racing));
    }
    pub fn preview_lan(&mut self, c: &mut Canvas, mut frame: impl FnMut(&View, &Canvas, &str)) {
        let (host, mut peers) = Session::local_grid(4).unwrap();
        let mut host = host;
        host.configure(self.track, self.setup);
        self.net = Some(host);
        self.addresses = "127.0.0.1".into();
        self.phase = Phase::Lobby;
        self.go(Page::Waiting);
        for _ in 0..15 {
            for p in &mut peers {
                p.update(0.05, Input::default());
            }
            self.update(0.05, Input::default());
        }
        assert_eq!(self.net.as_ref().unwrap().players.len(), 4);
        self.draw(c);
        frame(&self.view, c, "Lobby");
        self.key(Key::Enter, None);
        assert!(self.phase == Phase::Countdown);
        let mut shot = 0;
        let mut start_shot = 0;
        for _ in 0..14000 {
            for (i, p) in peers.iter_mut().enumerate() {
                let r = p.local().unwrap().rider;
                let mut input = Setup {
                    weather: p.weather,
                    tune: p.selected_tune(),
                }
                .during(|| autopilot(&r));
                if r.s < 90. {
                    input.steer = 0.;
                    input.tuck = i != 2;
                } else if i == 1 && r.s > 700. {
                    input.tuck = false;
                }
                p.update(0.05, input);
            }
            let input = if self.r.s < 90. {
                Input::default()
            } else {
                self.setup.during(|| autopilot(&self.r))
            };
            self.update(0.05, input);
            let start = match start_shot {
                0 if self.countdown <= 2.46 => Some("Starthaus"),
                1 if self.countdown <= 1.47 => Some("Startboxen"),
                2 if self.phase == Phase::Racing && self.r.time >= 0.08 => Some("Startsignal"),
                3 if self.r.s >= 3.55 => Some("Ausfahrt"),
                _ => None,
            };
            if let Some(name) = start {
                self.draw(c);
                frame(&self.view, c, name);
                start_shot += 1;
            }
            if shot == 0 && self.r.s > 34. || shot == 1 && self.r.s > 376. {
                self.draw(c);
                frame(&self.view, c, if shot == 0 { "Duell" } else { "Kurve" });
                shot += 1;
            }
            if self.phase == Phase::Results {
                break;
            }
        }
        assert!(self.phase == Phase::Results && self.page == Page::Results);
        self.draw(c);
        frame(&self.view, c, "Ziel");
        for _ in 0..8 {
            for p in &mut peers {
                p.update(0.05, Input::default());
            }
            self.update(0.05, Input::default());
        }
        for p in peers {
            assert_eq!(p.phase, Phase::Results);
            for (a, b) in p.players.iter().zip(&self.net.as_ref().unwrap().players) {
                assert_eq!(a.rider, b.rider);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn changing_discipline_separates_ghosts_and_equipment() {
        Sport::Rodel.during(|| {
            Track::Streif.during(|| {
                let mut game = Game::new(false);
                let mut c = Canvas::new(1440, 810);
                game.draw(&mut c);
                game.mouse(vec2(327., 63.));
                game.click();
                assert_eq!(game.sport, Sport::Schi);
                game.preview_result();
                let ski_time = game.records.best("Gast").unwrap();
                game.key(Key::Escape, None);
                game.key(Key::KeyR, None);
                game.key(Key::ArrowRight, None);
                game.key(Key::Enter, None);
                let kit = game.setup.tune.kit;
                game.key(Key::KeyS, None);
                assert_eq!(game.sport, Sport::Rodel);
                assert_eq!(game.records.best("Gast"), None);
                assert_ne!(kit, game.setup.tune.kit);
                game.preview_result();
                let sled_time = game.records.best("Gast").unwrap();
                game.key(Key::Escape, None);
                game.key(Key::KeyS, None);
                assert_eq!(game.setup.tune.kit, kit);
                assert_eq!(game.records.best("Gast"), Some(ski_time));
                game.records.begin("Gast");
                assert!(game.records.ghost(ski_time).unwrap().finished());
                game.key(Key::KeyS, None);
                assert_eq!(game.records.best("Gast"), Some(sled_time));
            })
        })
    }
    #[test]
    fn lan_guest_follows_ski_host_then_returns_to_sled() {
        Sport::Rodel.during(|| {
            Track::Streif.during(|| {
                let (mut host, mut peers) = Session::local_grid(2).unwrap();
                host.sport = Sport::Schi;
                let mut guest = Game::new(false);
                guest.net = peers.pop();
                guest.go(Page::Waiting);
                for _ in 0..20 {
                    host.update(0.05, Input::default());
                    guest.update(0.05, Input::default());
                }
                assert_eq!(guest.active_sport(), Sport::Schi);
                guest.key(Key::KeyS, None);
                assert_eq!(guest.active_sport(), Sport::Schi);
                assert!(host.start());
                for _ in 0..100 {
                    host.update(0.05, Input::default());
                    guest.update(0.05, Input::default());
                }
                assert!(guest.r.s > 0. && guest.active_sport() == Sport::Schi);
                guest.act(Act::Leave);
                assert_eq!(guest.active_sport(), Sport::Rodel);
                assert!(!ski());
            })
        })
    }
    #[test]
    fn home_switches_models_without_changing_race_camera() {
        let mut game = Game::new(false);
        let mut canvas = Canvas::new(1440, 810);
        game.draw(&mut canvas);
        let with_rider = game.view.mesh.i.len();
        game.key(Key::KeyC, None);
        game.draw(&mut canvas);
        assert!(game.sled_only && !game.near && game.view.mesh.i.len() < with_rider);
        game.mouse(vec2(1220., 758.));
        game.click();
        game.draw(&mut canvas);
        assert!(!game.sled_only && !game.near);
        assert_eq!(game.view.mesh.i.len(), with_rider);
    }
    #[test]
    fn time_trial_from_menu_to_finish() {
        let mut game = Game::new(false);
        let mut canvas = Canvas::new(1366, 768);
        game.draw(&mut canvas);
        game.mouse(vec2(255., 395.));
        game.click();
        assert!(game.phase == Phase::Countdown);
        for _ in 0..100 {
            game.update(0.04, Input::default());
        }
        assert!(game.r.s > 0.);
        game.key(Key::Escape, None);
        let old = game.r;
        game.update(0.1, Input::default());
        assert_eq!(old, game.r);
        game.draw(&mut canvas);
        game.key(Key::Enter, None);
        for _ in 0..6500 {
            game.update(0.04, autopilot(&game.r));
            if game.page == Page::Results {
                break;
            }
        }
        assert!(game.page == Page::Results && game.r.finished());
        assert!(game.splits[0] > 0. && game.splits[1] > game.splits[0]);
        let best = game.records.best("Gast").unwrap();
        game.key(Key::KeyR, None);
        assert_eq!(game.r.time, 0.);
        assert!(game.records.ghost(best * 0.5).unwrap().s > 100.);
    }
    #[test]
    fn outfit_preview_can_be_cancelled_and_saved_by_name() {
        let mut game = Game::new(false);
        let mut canvas = Canvas::new(1440, 810);
        game.draw(&mut canvas);
        game.mouse(vec2(875., 758.));
        game.click();
        assert!(game.page == Page::Outfit);
        game.draw(&mut canvas);
        game.mouse(vec2(264., 242.));
        game.click();
        game.mouse(vec2(960., 400.));
        game.click();
        let angle = game.outfits.angle;
        game.mouse(vec2(1020., 400.));
        game.release();
        assert!(game.outfits.angle > angle && game.outfits.drag.is_none());
        game.key(Key::KeyC, None);
        assert!(game.outfits.zoom && !game.near);
        game.draw(&mut canvas);
        assert_eq!(game.view.looks[0].racer, 1);
        game.key(Key::Escape, None);
        assert!(game.page == Page::Home);
        assert_eq!(game.look, Look::default());
        game.key(Key::KeyF, None);
        assert!(!game.outfits.zoom);
        for k in [
            Key::ArrowRight,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowDown,
            Key::ArrowLeft,
            Key::ArrowDown,
            Key::ArrowLeft,
        ] {
            game.key(k, None);
        }
        let expected = Look::read([1, 9, 5, 4]).unwrap();
        assert_eq!(game.outfits.draft, expected);
        game.draw(&mut canvas);
        game.mouse(vec2(220., 704.));
        game.click();
        assert!(game.page == Page::Home);
        assert_eq!(game.look, expected);
        for (name, look) in [("Franz", Look::default()), ("Gast", expected)] {
            game.key(Key::KeyN, None);
            game.key(Key::Delete, None);
            game.key(Key::KeyF, Some(name));
            game.draw(&mut canvas);
            game.key(Key::Enter, None);
            assert!(game.page == Page::Home);
            assert_eq!(game.name, name);
            assert_eq!(game.look, look);
        }
        game.act(Act::Solo);
        game.draw(&mut canvas);
        assert_eq!(game.view.looks[0], expected);
        game.preview_result();
        game.draw(&mut canvas);
        assert_eq!(game.view.looks[0], expected);
    }
    #[test]
    fn full_grid_fits_gpu_buffers() {
        for weather in [Weather::Original, Weather::Snow, Weather::Night] {
            Setup {
                weather,
                tune: Tune::default(),
            }
            .during(check_full_grid);
        }
    }
    fn check_full_grid() {
        let mut v = View::new();
        // Achtmal die Figur mit den aufwendigen Zöpfen.
        v.looks.fill(Look {
            racer: 1,
            helmet: 4,
            ..Look::default()
        });
        // Volle Spuren und Schneefontänen aller acht Rodeln.
        for j in 0..110 {
            let r = Rider {
                s: 55. + 0.25 * j as f32,
                speed: 20.,
                lean: 1.,
                brake: 1.,
                ..Default::default()
            };
            v.camera(&r, 1., 16. / 9., Camera::Race { near: false });
            for id in 0..8 {
                v.model(
                    &Rider {
                        x: id as f32 - 3.5,
                        ..r
                    },
                    id,
                    1.,
                    id < 4,
                    true,
                    false,
                );
            }
        }
        assert!(
            v.mesh.v.len() <= MAX_DYNAMIC_VERTICES,
            "{} vertices",
            v.mesh.v.len()
        );
        assert!(
            v.mesh.i.len() + v.mesh.translucent.len() <= MAX_DYNAMIC_INDICES,
            "{} indices",
            v.mesh.i.len()
        );
        assert!(v
            .mesh
            .i
            .iter()
            .chain(&v.mesh.translucent)
            .all(|&id| (id as usize) < v.mesh.v.len()));
        assert!(v.mesh.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
    }
    #[test]
    fn full_start() {
        let mut game = Game::new(false);
        let mut canvas = Canvas::new(1440, 810);
        let mut scenes = 0;
        game.preview_start(&mut canvas, |v, _, _| {
            assert!(
                v.mesh.v.len() <= MAX_DYNAMIC_VERTICES && v.mesh.i.len() <= MAX_DYNAMIC_INDICES
            );
            scenes += 1;
        });
        assert_eq!(scenes, 6);
    }
    #[test]
    fn music_is_independent_of_sound_and_name_entry() {
        let mut game = Game::new(false);
        for selected in [1, 0, 2] {
            game.key(Key::KeyB, Some("b"));
            assert_eq!(game.music, selected);
            assert!(!game.muted);
        }
        game.key(Key::KeyM, None);
        assert!(game.muted);
        game.key(Key::KeyN, None);
        game.key(Key::KeyB, Some("b"));
        assert_eq!(game.music, 2);
        assert!(game.edit.ends_with("b"));
    }
    #[test]
    fn race_with_four_loopback_players() {
        let mut game = Game::new(false);
        let mut c = Canvas::new(1440, 810);
        let mut count = 0;
        game.preview_lan(&mut c, |v, c, _| {
            assert!(!v.mesh.i.is_empty() && !c.v.is_empty());
            assert!(
                v.mesh.v.len() <= MAX_DYNAMIC_VERTICES && v.mesh.i.len() <= MAX_DYNAMIC_INDICES
            );
            count += 1;
        });
        assert_eq!(count, 8);
    }
}

#[cfg(test)]
mod course_tests {
    use super::*;
    #[test]
    fn selector_mouse_key_cancel_and_ghost_isolation() {
        Track::Streif.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.preview_result();
            let kitz = g.records.best("Gast").unwrap();
            g.key(Key::Escape, None);
            g.draw(&mut c);
            g.mouse(vec2(112., 251.));
            g.click();
            assert!(g.page == Page::Courses);
            g.key(Key::ArrowDown, None);
            g.draw(&mut c);
            assert!(wengen());
            g.key(Key::Escape, None);
            assert!(g.page == Page::Home && !wengen());
            g.key(Key::KeyT, None);
            g.draw(&mut c);
            g.key(Key::ArrowRight, None);
            assert_eq!(g.draft_course, Track::Nationale);
            g.key(Key::ArrowLeft, None);
            assert_eq!(g.draft_course, Track::Streif);
            let mut records = vec![(Track::Streif, kitz, 3200.)];
            for (i, &track) in course::ALL.iter().enumerate().skip(1) {
                if i > 1 {
                    g.key(Key::KeyT, None);
                }
                g.draw(&mut c);
                g.mouse(vec2(
                    250. + 383. * (i / 6) as f32,
                    160. + 58. * (i % 6) as f32,
                ));
                g.click();
                g.draw(&mut c);
                g.mouse(vec2(226., 711.));
                g.click();
                assert!(g.page == Page::Home);
                assert_eq!(g.track, track);
                assert_eq!(g.records.best("Gast"), None);
                g.preview_result();
                assert_eq!(g.r.s, track.info().length);
                let score = g.records.best("Gast").unwrap();
                if track == Track::Lauberhorn {
                    assert!(score > kitz);
                }
                records.push((track, score, track.info().length));
                g.key(Key::Escape, None);
            }
            for (t, score, finish) in records {
                g.key(Key::KeyT, None);
                g.key(Key::ArrowDown, None);
                g.key(Key::Enter, None);
                assert_eq!(g.track, t);
                assert_eq!(g.records.best("Gast"), Some(score));
                g.records.begin("Gast");
                assert_eq!(g.records.ghost(score).unwrap().s, finish);
            }
        })
    }
    #[test]
    fn guests_follow_confirmed_course_switches() {
        Track::Streif.during(|| {
            let (host, mut peers) = Session::local_grid(2).unwrap();
            let mut a = Game::new(false);
            let mut b = Game::new(false);
            a.net = Some(host);
            b.net = peers.pop();
            let step = |a: &mut Game, b: &mut Game| {
                for _ in 0..15 {
                    a.update(0.05, Input::default());
                    b.update(0.05, Input::default());
                }
            };
            a.go(Page::Waiting);
            b.go(Page::Waiting);
            step(&mut a, &mut b);
            b.key(Key::KeyT, None);
            assert!(b.page == Page::Waiting);
            a.key(Key::KeyT, None);
            a.key(Key::ArrowDown, None);
            step(&mut a, &mut b);
            assert_eq!(b.active_course(), Track::Streif);
            a.key(Key::Enter, None);
            step(&mut a, &mut b);
            assert_eq!(b.active_course(), Track::Lauberhorn);
            a.key(Key::KeyT, None);
            a.key(Key::ArrowDown, None);
            a.key(Key::Enter, None);
            step(&mut a, &mut b);
            assert_eq!(b.active_course(), Track::Saslong);
            a.key(Key::KeyT, None);
            a.key(Key::ArrowDown, None);
            a.key(Key::Enter, None);
            step(&mut a, &mut b);
            assert_eq!(b.active_course(), Track::Stelvio);
            a.key(Key::KeyT, None);
            a.key(Key::ArrowDown, None);
            a.key(Key::Enter, None);
            step(&mut a, &mut b);
            assert_eq!(b.active_course(), Track::Kandahar);
            a.key(Key::KeyT, None);
            a.key(Key::ArrowDown, None);
            a.key(Key::Enter, None);
            step(&mut a, &mut b);
            assert_eq!(b.active_course(), Track::Corviglia);
            a.key(Key::KeyT, None);
            a.key(Key::ArrowDown, None);
            a.key(Key::Enter, None);
            step(&mut a, &mut b);
            assert_eq!(b.active_course(), Track::Nationale);
            for &track in &course::ALL[7..] {
                a.key(Key::KeyT, None);
                a.key(Key::ArrowDown, None);
                a.key(Key::Enter, None);
                step(&mut a, &mut b);
                assert_eq!(b.active_course(), track);
            }
            a.act(Act::Start);
            step(&mut a, &mut b);
            assert!(a.page == Page::Run && b.page == Page::Run);
            assert_eq!(b.active_course(), Track::Zauchensee);
            b.act(Act::Leave);
            assert_eq!(b.active_course(), Track::Streif);
        })
    }
    #[test]
    fn kandahar_lan_finish() {
        Track::Kandahar.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.preview_lan(&mut c, |_, _, _| {});
            let racers = &g.net.as_ref().unwrap().players;
            assert_eq!(racers.len(), 4);
            assert!((12. ..75.).contains(&g.flight.result.unwrap().0));
            assert!(racers
                .iter()
                .all(|p| p.rider.s == 3330. && p.rider.next_gate == 45));
        })
    }
    #[test]
    fn stelvio_lan_reaches_bormio() {
        Track::Stelvio.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.preview_lan(&mut c, |_, _, _| {});
            assert!(g
                .net
                .as_ref()
                .unwrap()
                .players
                .iter()
                .all(|p| p.rider.s == 3250. && p.rider.next_gate == 43));
        });
    }
    #[test]
    fn saslong_lan_finish_and_jump() {
        Track::Saslong.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.preview_lan(&mut c, |_, _, _| {});
            assert!(g
                .net
                .as_ref()
                .unwrap()
                .players
                .iter()
                .all(|p| p.rider.s == 3446. && p.rider.next_gate == 43));
            assert!((25. ..95.).contains(&g.flight.result.unwrap().0));
            g.new_run();
            assert!(g.flight.result.is_none());
        });
    }
    #[test]
    fn wengen_lan_finishes_after_streif_distance() {
        Track::Lauberhorn.during(|| {
            let mut g = Game::new(false);
            let mut c = Canvas::new(1440, 810);
            g.preview_lan(&mut c, |_, _, _| {});
            assert!(g
                .net
                .as_ref()
                .unwrap()
                .players
                .iter()
                .all(|p| p.rider.s == 4480. && p.rider.next_gate == 48));
        });
    }
}
