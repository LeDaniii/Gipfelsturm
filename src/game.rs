use crate::{
    audio::{Audio, Cue, Song},
    geometry::*,
    graphics::Quality,
    look::Look,
    race::*,
    records::{Records, Run},
    session::{Phase, Session},
    sport::{self, ski, Sport},
    ui::*,
    view::{Camera, Runout, View},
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
mod options;
use options::{Options, Setting};
mod scores;
mod screens;
mod steering;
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
    Sources,
    Name,
    Waiting,
    Run,
    Results,
    Scores,
    Pause,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act {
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
    Duel,
    Import,
    RemoveImport,
    RemoveDriverImports,
    ConfirmRemoval,
    Pack(bool),
    PickRun(usize),
    ChangeRun(isize),
    Layout,
    History(bool),
    Export,
    OpenExports,
    Help,
    Sources,
    Edit,
    Save,
    Start,
    Back,
    Resume,
    Leave,
    Ready,
    Scores,
    Quit,
    Sound,
    Music,
    Options,
    Setting(Setting),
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
    Some(crate::profile::data_dir()?.join("Fahrer.txt"))
}
fn clean(s: &str) -> String {
    s.trim()
        .chars()
        .filter(|c| (' '..='~').contains(c) || ('À'..='ÿ').contains(c))
        .take(16)
        .collect()
}
// Sprungweite entlang der Piste.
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

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum RaceView {
    Chase,
    Near,
    Helmet,
}
impl RaceView {
    fn next(self, helmet_available: bool) -> Self {
        match (self, helmet_available) {
            (Self::Chase, _) | (Self::Helmet, false) => Self::Near,
            (Self::Near, true) => Self::Helmet,
            (Self::Helmet, true) | (Self::Near, false) => Self::Chase,
        }
    }
}

pub struct Game {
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
    session: Option<Session>,
    r: Rider,
    phase: Phase,
    countdown: f32,
    grid: crate::start::Grid,
    time: f32,
    acc: f32,
    steering: steering::Steering,
    splits: [f32; 2],
    feedback: String,
    ttl: f32,
    gate_flash: f32,
    warning: Option<Warning>,
    personal: bool,
    audio: Option<Audio>,
    options: Options,
    muted: bool,
    // Ohne manuelle Auswahl folgt die Musik der angezeigten Strecke.
    music: Option<Song>,
    music_notice: f32,
    race_view: RaceView,
    sled_only: bool,
    ghost: bool,
    slalom_help: bool,
    records: Records,
    // Vorschau unter Bestzeiten, danach nur für das gewählte Duell behalten.
    rival: Option<Run>,
    scores: scores::Scores,
    exported: Option<std::path::PathBuf>,
    error: String,
    buttons: Vec<Button>,
    selected: usize,
    pub cursor: Vec2,
    pub view: View,
    pub render_quality: Quality,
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
        let mut game = Self {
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
            session: None,
            r: Rider::default(),
            phase: Phase::Ready,
            countdown: 0.,
            grid: Default::default(),
            time: 0.,
            acc: 0.,
            steering: Default::default(),
            splits: [0.; 2],
            feedback: String::new(),
            ttl: 0.,
            gate_flash: 0.,
            warning: None,
            personal: false,
            audio: interactive.then(Audio::new),
            options: Options::default(),
            muted: false,
            music: None,
            music_notice: 0.,
            race_view: RaceView::Chase,
            sled_only: false,
            ghost: true,
            slalom_help: true,
            rival: None,
            scores: scores::Scores::default(),
            exported: None,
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
            render_quality: Quality::Ultra,
        };
        game.load_options();
        game
    }
    fn selected_music(&self) -> Song {
        self.music.unwrap_or_else(|| {
            Song::for_course(
                self.active_course(),
                self.audio.as_ref().map_or(0, Audio::loaded_songs),
            )
        })
    }
    fn helmet_available(&self) -> bool {
        View::helmet_available(self.active_course(), self.active_sport())
    }
    pub fn select_helmet(&mut self) {
        if self.helmet_available() {
            self.race_view = RaceView::Helmet;
        }
    }
    fn helmet(&self) -> bool {
        self.race_view == RaceView::Helmet && self.helmet_available() && !self.r.out()
    }
    fn race_camera(&self, id: u8) -> Camera {
        if self.helmet() {
            Camera::Helmet(id)
        } else {
            Camera::Race {
                near: self.race_view == RaceView::Near,
            }
        }
    }
    fn active_sport(&self) -> Sport {
        self.session.as_ref().map_or(self.sport, |n| n.sport)
    }
    fn choose_sport(&mut self, sport: Sport) {
        if self.page != Page::Home || self.session.is_some() {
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
        if self.options.open {
            self.toggle_options();
        }
        self.active_sport().activate();
        self.selected = 0;
        self.buttons.clear();
        self.error.clear();
        self.exported = None;
        self.page = page;
        self.steering = Default::default();
        if !matches!(page, Page::Run | Page::Results | Page::Pause) {
            self.view.runout = None;
        }
        if page == Page::Home {
            self.rival = None;
            self.restore_scores();
        }
        self.outfits.drag = None;
        self.extras.drag = None;
        self.garage.drag = None;
    }
    fn sound(&self, cue: Cue) {
        if !self.muted {
            if let Some(a) = &self.audio {
                a.play(cue);
            }
        }
    }
    pub fn mouse_left(&mut self) {
        self.cursor = Vec2::splat(-10.);
    }
    pub fn cursor_visible(&self) -> bool {
        // Das Ergebnis steht schon fest, während der Fahrer noch ausschwingt.
        self.options.open
            || match self.page {
                Page::Run => false,
                Page::Results => self.view.runout.is_none(),
                _ => true,
            }
    }
    pub fn mouse(&mut self, p: Vec2) {
        self.cursor = p;
        if let Some(i) = self.options.drag {
            self.slide_volume(i);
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
    pub fn click(&mut self) {
        if let Some(b) = self.buttons.iter().find(|b| b.hit(self.cursor)) {
            if let Act::Setting(Setting::Volume(i)) = b.act {
                self.options.drag = Some(i);
                self.slide_volume(i);
            } else {
                self.act(b.act);
            }
        } else if self.page == Page::Workshop && self.cursor.x > 670. {
            self.extras.drag = Some(self.cursor.x);
        } else if self.page == Page::Outfit && self.cursor.x > 640. {
            self.outfits.drag = Some(self.cursor.x);
        }
    }
    pub fn release(&mut self) {
        self.finish_volume();
        self.outfits.drag = None;
        self.extras.drag = None;
        self.garage.drag = None;
    }
    pub fn key(&mut self, key: Key, txt: Option<&str>) {
        self.active_sport().activate();
        use Key::*;
        if self.options.open {
            self.options_key(key);
            return;
        }
        if self.view.runout.is_some() && matches!(key, Enter | NumpadEnter) {
            if self.page == Page::Results {
                self.view.runout = None;
                return;
            }
            if self.page == Page::Run && !self.cpu() {
                if let Some(run) = &mut self.view.runout {
                    run.skip(&self.r);
                }
                return;
            }
        }
        if key == Escape {
            let act = match self.page {
                Page::Home => Act::Quit,
                Page::Cup if self.season.confirm => Act::Cup(CupAction::Cancel),
                Page::Pause => Act::Resume,
                Page::Run => {
                    self.go(Page::Pause);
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
            self.view.runout = None;
            let session = self.session.as_mut().unwrap();
            session.finish_bots();
            if session.phase == Phase::Results {
                self.phase = Phase::Results;
                self.cup_finish();
                self.go(Page::Results);
            }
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
        if self.page == Page::Name {
            let target = &mut self.edit;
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
                    if target.chars().count() < 16
                        && ((' '..='~').contains(&ch) || ('À'..='ÿ').contains(&ch))
                    {
                        target.push(ch);
                    }
                }
                return;
            }
        }
        match key {
            Delete if self.page == Page::Scores => self.act(Act::RemoveImport),
            KeyX if self.page == Page::Scores => self.act(Act::RemoveDriverImports),
            KeyE if self.page == Page::Scores => self.act(Act::Export),
            KeyI if self.page == Page::Scores => self.act(Act::Import),
            KeyA if self.page == Page::Scores => self.act(Act::Pack(false)),
            KeyB if self.page == Page::Scores => self.act(Act::Pack(true)),
            ArrowLeft if self.page == Page::Scores => self.act(Act::ChangeRun(-1)),
            ArrowRight if self.page == Page::Scores => self.act(Act::ChangeRun(1)),
            PageUp if self.page == Page::Scores => self.act(Act::ChangeRun(-8)),
            PageDown if self.page == Page::Scores => self.act(Act::ChangeRun(8)),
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
            KeyO if matches!(self.page, Page::Home | Page::Pause) => self.act(Act::Options),
            KeyM => self.act(Act::Sound),
            KeyB => self.act(Act::Music),
            KeyC if self.page == Page::Home => self.act(Act::Showcase),
            KeyC => self.race_view = self.race_view.next(self.helmet_available()),
            KeyW if self.page == Page::Home => self.act(Act::Extra(Extra::Championship)),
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
            F1 if matches!(self.page, Page::Help | Page::Sources) => self.go(Page::Home),
            KeyR if matches!(self.page, Page::Run | Page::Pause | Page::Results)
                && (self.session.is_none()
                    || self.page != Page::Results && !self.r.done() && !self.r.out()) =>
            {
                self.act(Act::Solo)
            }
            Space if self.page == Page::Run => self.go(Page::Pause),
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
        if self.page == Page::Run {
            self.go(Page::Pause);
        }
    }
    fn discipline_label(&self) -> &'static str {
        if self.cup_session() {
            "WELTCUP"
        } else if self.cpu() {
            "KI-RENNEN"
        } else if self.rival.is_some() {
            "DUELL"
        } else {
            "ZEITFAHREN"
        }
    }

    // Die beiden angezeigten Zeiten einzeln auf Hundertstel runden.
    // Andernfalls kann eine sichtbare Hundertstel Differenz als 0,00 erscheinen.
    fn finish_gap(&self) -> Option<(&str, i32)> {
        if !self.r.finished() {
            return None;
        }
        let cs = |t: f32| (t * 100.).round() as i32;
        let Some(session) = &self.session else {
            return Some((
                self.rival.as_ref().map_or("BESTZEIT", Run::name),
                cs(self.r.result()) - cs(self.records.previous_result()?),
            ));
        };
        if let Some(cup) = &session.cup {
            // Im Weltcup ist das gesamte Feld vor uns gestartet. Nach Lauf
            // zwei zählt im Slalom die Summe, beim Rodeln der bessere Lauf.
            let stage = cup.current(true);
            let race = stage / cup.runs_per_race();
            let me = cup.index(&session.local()?.name)?;
            let best = (0..cup.field.len())
                .filter(|&i| i != me)
                .filter_map(|i| cup.race_time(i, race))
                .min()?;
            let label = if cup.runs_per_race() == 1 || stage % 2 == 0 {
                "BESTE KI"
            } else if cup.slalom() {
                "SUMME"
            } else {
                "BESTLAUF"
            };
            return Some((label, cup.race_time(me, race)? as i32 - best as i32));
        }
        // Im Einzelrennen treffen die Gegner auch während des Auslaufs ein.
        let (crate::session::TimingPoint::Finish, rows) = session.standings() else {
            return None;
        };
        let best = rows
            .iter()
            .filter(|row| row.player.id != session.me)
            .find_map(|row| row.time)?;
        Some(("BESTE KI", cs(self.r.result()) - best as i32))
    }

    fn new_run(&mut self) {
        self.view.runout = None;
        self.go(Page::Run);
        self.r = Rider::new(0.);
        self.r.kit = self.active_setup().tune.kit;
        self.phase = Phase::Countdown;
        self.countdown = self.session.as_ref().map_or(3., |n| n.local_clock(n.me).1);
        self.view.reset_gates();
        // Im Weltcup ist das übrige Feld schon im Ziel. Nur der eigene
        // Start bewegt den Bügel und die Tore der aktuellen Fahrt.
        self.grid.set(self.session.as_ref().and_then(|n| {
            let mut slots = n.start_slots()?;
            if n.cup.is_some() {
                let me = n.me as usize;
                let local = slots[me].map(|_| 0);
                slots.fill(None);
                slots[me] = local;
            }
            Some(slots)
        }));
        self.splits = [0.; 2];
        self.flight = Flight::default();
        self.ttl = 0.;
        self.gate_flash = 0.;
        self.acc = 0.;
        self.personal = false;
        if self.session.is_none() {
            self.records.begin(&self.name, self.rival.as_ref());
            self.records.record(&self.r);
        } else if self.interactive {
            self.records.begin_race(&self.name, &self.r);
        }
        if self
            .grid
            .delay(self.session.as_ref().map_or(0, |n| n.me))
            .is_some()
            && self.countdown <= 3.
        {
            self.sound(Cue::Tick);
        }
    }
    fn act(&mut self, a: Act) {
        if self.page == Page::Scores {
            if self.scores.busy() {
                return;
            }
            if self.scores.confirming() {
                if matches!(a, Act::Back | Act::ConfirmRemoval) {
                    self.score_action(a);
                }
                return;
            }
        }
        self.active_sport().activate();
        self.sound(Cue::Click);
        match a {
            Act::Sport(sport) => self.choose_sport(sport),
            Act::Slalom
                if self.page == Page::Home && self.session.is_none() && !self.track.is_slalom() =>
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
            Act::Back if self.page == Page::Sources => self.go(Page::Help),
            Act::Help => self.go(Page::Help),
            Act::Sources => self.go(Page::Sources),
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
            Act::Options => self.toggle_options(),
            Act::Setting(setting) => self.change_setting(setting, true),
            Act::Sound => self.muted = !self.muted,
            Act::Music => {
                self.music = match self.selected_music() {
                    Song::Herzschlag
                    | Song::Koana
                    | Song::RufInsTal
                    | Song::AlzaLaVoce
                    | Song::TremaLaValle
                    | Song::AboveTheDivide
                    | Song::FjelletKaller
                    | Song::VolaSulleTofane
                    | Song::TamboursEclipse
                    | Song::Eisenwind
                    | Song::Stahlkante
                    | Song::EngadinerSturm
                    | Song::VentDuValais
                    | Song::KitzKocht => Some(Song::Mix2),
                    Song::Mix2 => Some(Song::Mix1),
                    Song::Mix1 => Some(Song::Off),
                    Song::Off => None,
                };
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
            Act::Start => {
                if let Some(n) = &mut self.session {
                    if n.start() {
                        self.new_run();
                    }
                }
            }
            Act::Solo if self.cpu() => {
                if self.session.as_mut().unwrap().restart_computer() {
                    self.new_run();
                }
            }
            Act::Solo => {
                // R und „Noch einmal“ wiederholen das laufende Duell.
                if matches!(self.page, Page::Home | Page::Scores) {
                    self.rival = None;
                }
                self.new_run();
            }
            Act::Scores => self.open_scores(None),
            Act::Duel => {
                if self.page == Page::Scores && self.rival.is_some() && self.session.is_none() {
                    self.new_run();
                }
            }
            Act::Export
            | Act::Import
            | Act::RemoveImport
            | Act::RemoveDriverImports
            | Act::ConfirmRemoval
            | Act::Pack(_)
            | Act::PickRun(_)
            | Act::ChangeRun(_)
            | Act::History(_)
            | Act::Layout => self.score_action(a),
            Act::OpenExports => {
                if let Some(dir) = self.exported.as_ref().and_then(|path| path.parent()) {
                    let opener = if cfg!(target_os = "windows") {
                        "explorer.exe"
                    } else if cfg!(target_os = "macos") {
                        "open"
                    } else {
                        "xdg-open"
                    };
                    match std::process::Command::new(opener).arg(dir).spawn() {
                        Ok(mut child) => {
                            std::thread::spawn(move || {
                                let _ = child.wait();
                            });
                        }
                        Err(_) => self.error = format!("Exportordner   {}", dir.display()),
                    }
                }
            }
            Act::Resume => self.go(Page::Run),
            Act::Back | Act::Leave => {
                self.session = None;
                self.phase = Phase::Ready;
                self.track.activate();
                self.go(Page::Home);
            }
            Act::Ready => {
                if let Some(n) = &mut self.session {
                    n.prepare_grid();
                }
                self.phase = Phase::Ready;
                self.go(Page::Waiting);
            }
        }
    }
    pub fn update(&mut self, dt: f32, input: Input) {
        if self.page == Page::Scores {
            self.score_update();
        }
        self.active_sport().activate();
        self.active_course().activate();
        if matches!(self.page, Page::Courses | Page::Garage) {
            self.course_clock += dt;
        }
        self.time += dt;
        self.outfits.angle += (self.outfits.goal - self.outfits.angle) * (1. - (-17. * dt).exp());
        self.music_notice = (self.music_notice - dt).max(0.);
        let prev = self.r;
        let old_phase = self.phase;
        let old_count = self.countdown.ceil();
        if self.page == Page::Pause && self.cpu() {
            // Auch die KI wartet, solange ein lokales Rennen pausiert ist.
        } else if let Some(session) = &mut self.session {
            if self.interactive {
                session.update_player(dt, |r| {
                    // Nur der eigene Fahrer läuft durch diesen Callback, auch
                    // wenn mehrere Physikschritte in einem Bild liegen.
                    self.records.record(r);
                    self.steering.apply(self.options.essig, r, input)
                });
            } else {
                session.update(dt, input);
            }
            session.sport.activate();
            if self.page != Page::Courses {
                session.course.activate();
            }
            let (phase, count) = session.local_clock(session.me);
            let r = session.local().map(|p| p.rider).unwrap_or_default();
            // Sofort beim eigenen Zieleinlauf sichern. Das KI-Feld kann
            // noch unterwegs sein, die Solo-Bestzeit bleibt unberührt.
            let archive_error = if self.interactive && !prev.finished() && r.finished() {
                self.records.finish_race(&r, session.weather).err()
            } else {
                None
            };
            if phase != old_phase {
                match phase {
                    Phase::Ready => {
                        self.season.table = false;
                        self.go(Page::Waiting);
                    }
                    Phase::Countdown => self.new_run(),
                    Phase::Racing if self.page != Page::Run => self.go(Page::Run),
                    Phase::Results => {
                        self.cup_finish();
                        self.go(Page::Results);
                    }
                    _ => {}
                }
            }
            if let Some(message) = archive_error {
                self.error = message;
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
                let control = if self.interactive {
                    self.steering.apply(self.options.essig, &self.r, input)
                } else {
                    input
                };
                self.setup.during(|| self.r.step(control));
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
            self.gate_flash = (self.gate_flash - dt).max(0.);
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
            } else {
                if self.warning == Some(Warning::MissedGate) {
                    // In engen Torfolgen endet die vorige Warnung am nächsten Tor.
                    self.warning = None;
                    self.ttl = 0.;
                }
                // Ein passierter Torbogen darf keine Zwischenzeit verdrängen.
                // Im Slalom bleibt es wegen der kurzen Abstände beim Zähler am Rand.
                if self.options.gate_counter && !course::slalom() {
                    self.gate_flash = 0.74;
                }
                if self.options.gate_tone {
                    self.sound(Cue::Gate);
                }
            }
        }
        for (i, &s) in splits().iter().enumerate() {
            if !self.r.out() && prev.s < s && self.r.s >= s {
                let elapsed = self
                    .session
                    .as_ref()
                    .and_then(Session::local)
                    .and_then(|p| p.splits[i])
                    .map_or_else(
                        || self.r.result() - (self.r.s - s) / self.r.speed.max(0.01),
                        |cs| cs as f32 * 0.01,
                    );
                self.splits[i] = elapsed;
                self.feedback = format!("Z{}    {}", i + 1, stamp(elapsed));
                self.warning = None;
                let reference = match &self.session {
                    None => self.records.split(i),
                    Some(n) if n.cup.is_some() => n
                        .players
                        .iter()
                        .filter(|p| p.id != n.me && !p.rider.out())
                        .filter_map(|p| p.splits[i])
                        .min()
                        .map(|t| t as f32 * 0.01),
                    _ => None,
                };
                if let Some(p) = reference {
                    self.feedback += &format!("    {:+.2} S", elapsed - p).replace('.', ",");
                    self.warning = (elapsed > p).then_some(Warning::SlowerSplit);
                }
                self.ttl = 2.3;
            }
        }
        // Rekord und Geist verwenden weiter ausschließlich self.r.
        // Der Auslauf beginnt mit der lokalen Zielüberquerung, auch im KI-Feld.
        if self.r.finished() && !prev.finished() {
            self.sound(Cue::Finish);
            if (ski() || self.active_course() == Track::Streif)
                && matches!(self.page, Page::Run | Page::Results)
            {
                self.view.runout = Some(Runout::new(&self.r));
            }
        }
        if let Some(run) = &mut self.view.runout {
            if !self.r.finished() {
                self.view.runout = None;
            } else if self.page != Page::Pause {
                let elapsed = if prev.finished() {
                    dt
                } else {
                    (dt - (self.r.time - prev.time)).clamp(0., dt)
                };
                run.advance(&self.r, elapsed);
                if run.stopped() && self.page == Page::Results {
                    self.view.runout = None;
                }
            }
        }
        let setup = self.active_setup();
        let music = self.selected_music();
        let helmet = self.helmet() && (self.page == Page::Run || self.view.runout.is_some());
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
                // Die Beläge greifen beim Aufsetzen nach dem ersten Schub.
                let slide = SKI_TOUCHDOWN;
                if prev.time < slide && self.r.time >= slide && self.r.brake < 0.5 {
                    a.skate_push(0., 0.64 * (1. - self.r.brake), 0.);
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
                // Die obere Stange des zweiten Längstores folgt nur 90 cm
                // nach der ersten Drehstange. Auch ein langes Bild erfasst beide.
                for gate in gates().iter().skip(prev.next_gate).take(2) {
                    for side in [-1., 1.] {
                        let base = crate::slalom::post(gate, side);
                        let contact_s = if course::slalom() {
                            base.s - crate::slalom::HAND_LEAD
                        } else {
                            base.s
                        };
                        if prev.s > contact_s || self.r.s <= contact_s {
                            continue;
                        }
                        let u = (contact_s - prev.s) / (self.r.s - prev.s);
                        let r = self.r.at_fraction(&prev, u);
                        for &offset in gate_offsets() {
                            let post = Gate {
                                half: base.half + offset,
                                ..base
                            };
                            let contact = ski_gate_contact(&r, &post, side);
                            if contact.strength > 0. {
                                if course::slalom() {
                                    let time = prev.time + u * (self.r.time - prev.time);
                                    a.slalom_hit(
                                        side,
                                        contact.strength,
                                        contact.height,
                                        r.speed,
                                        time,
                                    );
                                } else {
                                    a.gate_hit(side, contact.strength);
                                }
                            }
                        }
                    }
                }
            }
            let music_scene = match self.page {
                Page::Pause if self.options.open => MusicScene::Menu,
                Page::Pause => MusicScene::Pause,
                Page::Results if self.r.out() => MusicScene::Pause,
                Page::Results => MusicScene::Finish,
                Page::Run if self.phase == Phase::Countdown => MusicScene::Countdown,
                Page::Run if self.r.finished() => MusicScene::Finish,
                Page::Run => MusicScene::Race,
                _ => MusicScene::Menu,
            };
            let rider = self.view.runout.as_ref().map_or(&self.r, |run| &run.rider);
            let moving = self
                .view
                .runout
                .as_ref()
                .map_or(self.phase == Phase::Racing && !self.r.done(), |run| {
                    !run.stopped()
                });
            a.perspective(helmet, music_scene, rider);
            a.scene(music, music_scene, self.countdown, rider);
            setup.during(|| a.update(moving && self.page != Page::Pause, rider, self.muted));
        }
    }
    pub fn draw(&mut self, c: &mut Canvas) {
        self.active_sport().activate();
        self.active_course().activate();
        self.active_setup().during(|| self.draw_scene(c));
        if !self.options.blur {
            self.view.scene.shutter = glam::Vec4::ZERO;
        }
        // Der Fahrer rollt nach der Zeitnahme weiter, seine Zielzeit bleibt stehen.
        if self.view.s > length() - 210. {
            match self.active_course() {
                Track::Streif => finish_clock(&mut self.view.mesh, self.r.result()),
                Track::Schladming => planai::display(
                    &mut self.view.mesh,
                    self.r.result(),
                    self.view.scene.eye.truncate(),
                    self.view.scene.daylight.y > 0.5,
                ),
                track if track.is_slalom() => {
                    crate::geometry::slalom_finish::clock(&mut self.view.mesh, self.r.result());
                }
                _ => crate::geometry::downhill::clock(&mut self.view.mesh, self.r.result()),
            }
        }
    }
    fn draw_scene(&mut self, c: &mut Canvas) {
        c.v.clear();
        self.buttons.clear();
        let menu = !matches!(self.page, Page::Run | Page::Pause | Page::Results);
        self.view.start_countdown =
            (!menu && self.phase == Phase::Countdown).then_some(self.countdown);
        let id = self.session.as_ref().map_or(0, |n| n.me).min(7);
        self.view.looks.fill(self.look);
        if let Some(n) = &self.session {
            for p in &n.players {
                self.view.looks[p.id as usize] = p.look;
            }
        }
        if self.page == Page::Outfit {
            self.view.looks[0] = self.outfits.draft;
        } else if self.page == Page::Waiting && self.cup_session() {
            self.view.looks[0] = self.look;
        }
        if let Some(run) = self.view.runout {
            let camera = self.race_camera(id);
            self.view.camera(&run.rider, self.time, c.w / c.h, camera);
            self.view
                .model(&run.rider, id, self.time, true, true, false);
            if matches!(self.page, Page::Pause) {
                self.view.scene.shutter = glam::Vec4::ZERO;
                if self.options.open {
                    self.options_screen(c);
                } else {
                    self.pause(c);
                }
            } else {
                self.runout_hud(c, &run);
            }
            return;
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
        } else if !menu && !self.helmet() && self.phase == Phase::Countdown && self.countdown > 2. {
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
            self.race_camera(id)
        };
        self.view.camera(&self.r, self.time, c.w / c.h, camera);
        if self.page != Page::Run || self.phase != Phase::Racing {
            self.view.scene.shutter = glam::Vec4::ZERO;
        }
        if self.slalom_help
            && course::slalom()
            && matches!(camera, Camera::Race { .. } | Camera::Helmet(_))
            && !self.r.done()
            && !self.r.out()
            && matches!(self.phase, Phase::Countdown | Phase::Racing)
        {
            // Die Fahrhilfe verändert nur die Darstellung der Strecke.
            self.view.scene.slalom_guide = match gates().get(self.r.next_gate) {
                Some(g) if crate::slalom::closed(g) => {
                    let side = g.x.signum();
                    let upper = crate::slalom::post(g, side);
                    // Negative Länge für eine Torlinie in Fahrtrichtung.
                    glam::vec4(self.r.s, g.s, upper.x + side * upper.half, upper.s - g.s)
                }
                Some(g) => glam::vec4(self.r.s, g.s, g.x, g.half),
                None => glam::vec4(self.r.s, length(), 0., 0.),
            };
        }
        // Nur echte Fahrer bewegen die Torstangen. Die Rennzeit friert bei Pause ein.
        let mut field = [(id, self.r); 8];
        let start = self.grid.delay(id);
        let race_clock = if self.phase == Phase::Countdown {
            start.unwrap_or(0.) - self.countdown
        } else if let Some(offset) = start.filter(|_| !self.r.done()) {
            self.r.time + offset
        } else {
            self.session.as_ref().map_or(self.r.time, |n| {
                n.players.iter().map(|p| p.rider.time).fold(0., f32::max)
            })
        };
        let count = if menu
            || !ski()
            || race_clock < 0.
            || !matches!(self.phase, Phase::Racing | Phase::Countdown)
        {
            0
        } else if let Some(session) = self.session.as_ref().filter(|n| n.cup.is_none()) {
            for (slot, p) in field.iter_mut().zip(&session.players) {
                *slot = (p.id, p.rider);
            }
            session.players.len().min(field.len())
        } else {
            1
        };
        self.view.gates(&field[..count], race_clock);
        if !menu && podium.is_none() && !matches!(camera, Camera::Awards(_)) {
            if self.r.s < 16. && start.is_some() {
                let elapsed = if self.phase == Phase::Countdown {
                    -self.countdown
                } else {
                    self.r.time
                };
                self.grid.draw(&mut self.view.mesh, elapsed);
            }
            if start.is_some() {
                // Im Helm und in der Nahaufnahme behalten Handschuhe und
                // Stockgriff auch auf Niedrig ihre vollständigen Modelle.
                let compact = match camera {
                    Camera::Race { near: false } => true,
                    Camera::Helmet(_) => ski() && !self.r.out(),
                    _ => false,
                };
                let detailed = self.render_quality != Quality::Low || !compact;
                self.view
                    .model(&self.r, id, self.time, detailed, true, false);
            }
            if let Some(n) = self.session.as_ref().filter(|n| n.cup.is_none()) {
                // Bevorzugt die nächsten drei sichtbaren Konkurrenten für die feinen Netze.
                let distance = |r: &Rider| (self.r.s - r.s).hypot(self.r.x - r.x);
                let mut nearby: Vec<_> = n.players.iter().collect();
                nearby.sort_by(|a, b| distance(&a.rider).total_cmp(&distance(&b.rider)));
                let mut budget = if self.render_quality.reduced() { 0 } else { 3 };
                for p in nearby {
                    let Some(delay) = self.grid.delay(p.id) else {
                        continue;
                    };
                    // Nur der eigene Fahrer steht im Starttor. Das übrige Feld
                    // erscheint erst nach dem individuellen Abstoß auf der Strecke.
                    if p.id == id
                        || self.phase == Phase::Countdown
                        || race_clock < delay
                        || p.rider.s < 3.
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
                    self.view.start_countdown = None;
                    self.view
                        .model(&p.rider, p.id, self.time, detailed, true, overlap);
                }
            } else if self.session.is_none()
                && self.ghost
                && !self.r.out()
                && self.page == Page::Run
            {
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
        if self.options.open {
            self.options_screen(c);
            return;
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
        } else if self.page == Page::Results {
            self.results(c);
        } else {
            self.pause(c);
        }
        if self.music_notice > 0. && self.page == Page::Run {
            c.plate(42., 196., 292., 39., DARK, 0.9);
            c.fit(self.music_label(), 61., 223., 19., 254., ICE);
        }
        if !matches!(self.page, Page::Garage | Page::Scores) && !self.error.is_empty() {
            c.plate(62., c.h - 118., 652., 39., 0x922410, 0.98);
            c.fit(&self.error, 82., c.h - 92., 19., 608., WHITE);
        }
        if self.selected >= self.buttons.len() {
            self.selected = 0;
        }
    }
    pub fn preview(&mut self, s: f32) {
        if self.page != Page::Run && self.session.is_none() {
            self.grid.set(None);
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
            if self.page == Page::Results && self.view.runout.is_none() {
                return;
            }
        }
        panic!("Zeitfahren hat das Ziel nicht erreicht.");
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
                    scene.vp = glam::Mat4::perspective_infinite_reverse_rh(
                        40_f32.to_radians(),
                        c.w / c.h,
                        0.15,
                    ) * glam::Mat4::look_at_rh(Vec3::ZERO, -offset, Vec3::Y);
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
        let mut solo = Self::new(false);
        solo.new_run();
        let mut step = 0;
        for (target, view, tag) in [
            (10, RaceView::Chase, "Starthaus"),
            (30, RaceView::Chase, "Einzelstart"),
            (47, RaceView::Near, "EinzelstartNah"),
            (58, RaceView::Chase, "Abdruck"),
            (64, RaceView::Chase, "Startstab"),
            (85, RaceView::Chase, "Ausfahrt"),
        ] {
            while step < target {
                solo.update(0.05, Input::default());
                step += 1;
            }
            solo.race_view = view;
            solo.draw(c);
            capture(&solo.view, c, tag);
        }
    }

    pub fn preview_ai(&mut self, c: &mut Canvas, mut frame: impl FnMut(&View, &Canvas, &str)) {
        self.go(Page::Bots);
        self.extras.field = crate::bots::Field::default();
        self.extra(Extra::Single);
        assert_eq!(self.session.as_ref().unwrap().players.len(), 4);
        self.draw(c);
        frame(&self.view, c, "Vorbereitung");
        self.act(Act::Start);
        assert!(self.phase == Phase::Countdown);
        let mut shot = 0;
        let mut start_shot = 0;
        for _ in 0..14000 {
            let input = self.setup.during(|| autopilot(&self.r));
            self.update(0.05, input);
            let start = match start_shot {
                0 if self.countdown <= 2.46 => Some("Starthaus"),
                1 if self.countdown <= 1.47 => Some("Startuhr"),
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
            if self.phase == Phase::Results && self.view.runout.is_none() {
                break;
            }
        }
        assert!(self.phase == Phase::Results && self.page == Page::Results);
        self.draw(c);
        frame(&self.view, c, "Ziel");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn help_sources_and_driver_name_return_to_the_right_menu() {
        let mut game = Game::new(false);
        let mut canvas = Canvas::new(1440, 810);
        game.key(Key::F1, None);
        game.draw(&mut canvas);
        assert!(game.page == Page::Help);
        let link = game.buttons.iter().find(|b| b.act == Act::Sources).unwrap();
        game.mouse(link.pos + link.size * 0.5);
        game.click();
        assert!(game.page == Page::Sources);
        game.key(Key::Escape, None);
        assert!(game.page == Page::Help);
        game.key(Key::Escape, None);
        assert!(game.page == Page::Home);
        game.draw(&mut canvas);
        game.mouse(vec2(120., 302.));
        game.click();
        assert!(game.page == Page::Name);
        game.key(Key::Delete, None);
        game.key(Key::KeyA, Some("Alina"));
        game.draw(&mut canvas);
        game.key(Key::Enter, None);
        assert!(game.page == Page::Home);
        assert_eq!(game.name, "Alina");
    }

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
                game.records.begin("Gast", None);
                assert!(game.records.ghost(ski_time).unwrap().finished());
                game.key(Key::KeyS, None);
                assert_eq!(game.records.best("Gast"), Some(sled_time));
            })
        })
    }
    #[test]
    fn helmet_is_a_local_streif_option() {
        for sport in [Sport::Schi, Sport::Rodel] {
            sport.during(|| {
                Track::Streif.during(|| {
                    let mut g = Game::new(false);
                    g.new_run();
                    let mut canvas = Canvas::new(1280, 720);
                    g.key(Key::KeyC, None);
                    assert_eq!(g.race_view, RaceView::Near);
                    g.key(Key::KeyC, None);
                    assert!(g.helmet());
                    g.draw(&mut canvas);
                    assert!(g.view.scene.eye.truncate().distance(frame(0.).p) < 1.6);
                    g.preview(160.);
                    let unchanged = g.r;
                    g.draw(&mut canvas);
                    assert!(g.view.mesh.v.iter().any(|v| v.kind == 46.));
                    let at = g.view.mesh.v.len();
                    g.view.model(&g.r, 7, g.r.time, true, true, false);
                    assert!(g.view.mesh.v.len() > at);
                    assert!(g.view.mesh.v[at..].iter().all(|v| v.kind != 46.));
                    let eye = g.view.scene.eye.truncate();
                    assert!(eye.distance(track(g.r.s, g.r.x) + Vec3::Y * g.r.air) < 1.7);
                    g.key(Key::KeyC, None);
                    assert_eq!(g.race_view, RaceView::Chase);
                    g.draw(&mut canvas);
                    assert!(g.view.scene.eye.truncate().distance(eye) > 2.);
                    assert!(g.view.mesh.v.iter().all(|v| v.kind != 46.));
                    assert_eq!(g.r, unchanged);
                    g.select_helmet();
                    g.r.fall = 1;
                    assert!(!g.helmet());
                    g.new_run();
                    assert!(g.helmet());
                })
            });
        }
    }
    #[test]
    fn camera_key_moves_the_listener_in_both_disciplines() {
        Sport::Schi.during(|| {
            for track in [Track::Streif, Track::Schladming] {
                track.during(|| {
                    let capture = |switches| {
                        let mut game = Game::new(false);
                        game.audio = Some(Audio::offline());
                        game.new_run();
                        game.preview(152.);
                        for _ in 0..switches {
                            game.key(Key::KeyC, None);
                        }
                        game.update(STEP, autopilot(&game.r));
                        let mut frames = Vec::new();
                        let mut write = Audio::record_effects();
                        for _ in 0..7 {
                            write(game.audio.as_ref().unwrap(), &mut frames);
                        }
                        frames
                    };
                    let chase = capture(0);
                    assert!(chase == capture(1));
                    assert!(chase != capture(2));
                    assert!(chase == capture(3));
                });
            }
        });
    }

    #[test]
    fn helmet_cycle_follows_discipline_and_course() {
        for sport in [Sport::Schi, Sport::Rodel] {
            sport.during(|| {
                for track in course::ALL.into_iter().chain(course::SLALOMS) {
                    track.during(|| {
                        let mut g = Game::new(false);
                        g.new_run();
                        let available = sport == Sport::Schi || track == Track::Streif;
                        g.select_helmet();
                        assert_eq!(g.helmet(), available, "{track:?} {sport:?}");
                        // Auf Rodelstrecken ohne Helmsicht greift die Verfolgerkamera.
                        g.race_view = RaceView::Helmet;
                        assert_eq!(g.race_camera(6) == Camera::Helmet(6), available);
                        if available {
                            g.key(Key::KeyC, None);
                            assert_eq!(g.race_view, RaceView::Chase);
                        }
                        assert!(g.race_camera(6) == Camera::Race { near: false });
                        g.key(Key::KeyC, None);
                        assert_eq!(g.race_view, RaceView::Near);
                        g.key(Key::KeyC, None);
                        assert_eq!(g.helmet(), available);
                        if available {
                            g.key(Key::KeyC, None);
                        }
                        assert_eq!(g.race_view, RaceView::Chase);
                        // Bei drei Ansichten geht es rückwärts direkt zum Helm.
                        g.key(Key::Escape, None);
                        assert!(g.page == Page::Pause);
                        g.change_setting(Setting::Camera, false);
                        assert_eq!(
                            g.race_view,
                            if available {
                                RaceView::Helmet
                            } else {
                                RaceView::Near
                            }
                        );
                        g.change_setting(Setting::Camera, true);
                        assert_eq!(g.race_view, RaceView::Chase);
                    })
                }
            })
        }
    }
    #[test]
    fn home_switches_models_without_changing_race_camera() {
        let mut game = Game::new(false);
        let mut canvas = Canvas::new(1440, 810);
        game.draw(&mut canvas);
        let with_rider = game.view.mesh.i.len();
        game.key(Key::KeyC, None);
        game.draw(&mut canvas);
        assert!(
            game.sled_only
                && game.race_view == RaceView::Chase
                && game.view.mesh.i.len() < with_rider
        );
        game.mouse(vec2(1220., 758.));
        game.click();
        game.draw(&mut canvas);
        assert!(!game.sled_only && game.race_view == RaceView::Chase);
        assert_eq!(game.view.mesh.i.len(), with_rider);
    }
    #[test]
    fn streif_runout_only_moves_the_local_model_after_timekeeping() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut g = Game::new(false);
                g.new_run();
                let mut c = Canvas::new(1280, 720);
                g.preview(length() - 0.7);
                g.r.penalty = 2.;
                g.update(0.05, Input::default());
                let finish = g.r;
                assert!(finish.finished());
                assert_eq!(g.records.best("Gast"), Some(finish.result()));
                g.draw(&mut c);
                assert!(g.buttons.is_empty());
                for view in [RaceView::Chase, RaceView::Near, RaceView::Helmet] {
                    g.race_view = view;
                    g.update(0.2, Input::default());
                    g.draw(&mut c);
                    assert!(g.view.s > length() && g.view.scene.eye.is_finite());
                    assert_eq!(g.r, finish);
                }
                for _ in 0..22 {
                    g.update(0.2, Input::default());
                }
                g.draw(&mut c);
                assert!(g.view.runout.is_none() && !g.buttons.is_empty());
                assert_eq!(g.r, finish);
                g.new_run();
                assert_eq!(g.records.ghost(finish.time), Some(finish));
                assert!(g.records.ghost(finish.time + STEP).is_none());
            })
        });
    }

    #[test]
    fn duel_from_scores_survives_restarts_and_does_not_leak_into_solo() {
        Sport::Schi.during(|| {
            Track::Corviglia.during(|| {
                let mut g = Game::new(false);
                let mut c = Canvas::new(1280, 720);
                g.act(Act::Scores);
                g.draw(&mut c);
                assert_eq!(g.buttons[0].act, Act::Duel);
                assert!(!g.buttons.iter().any(|b| b.act == Act::Export));
                g.key(Key::Enter, None);
                assert!(g.page == Page::Run && g.rival.is_some());
                let opponent = g.rival.as_ref().unwrap().result();
                assert_eq!(g.records.previous_result(), Some(opponent));
                assert!(g.records.ghost(12.).unwrap().s > 0.);
                g.key(Key::KeyG, None);
                g.key(Key::Escape, None);
                g.key(Key::KeyR, None);
                assert!(!g.ghost && g.records.split(1).is_some());
                g.phase = Phase::Racing;
                g.r.s = length() - 0.8;
                g.r.speed = 31.;
                g.r.time = 80.;
                g.r.next_gate = gates().len();
                g.update(0.1, Input::default());
                let best = g.r.result();
                let expected = (best * 100.).round() as i32 - 8393;
                assert!(g.page == Page::Results && expected < 0);
                assert_eq!(g.finish_gap(), Some((crate::records::RIVAL, expected)));
                assert_eq!(g.records.best("Gast"), Some(best));
                g.key(Key::KeyR, None);
                assert_eq!(g.records.previous_result(), Some(opponent));
                g.key(Key::Escape, None);
                g.act(Act::Leave);
                assert!(g.rival.is_none());
                g.act(Act::Scores);
                g.draw(&mut c);
                assert!(g.buttons.iter().any(|b| b.act == Act::Export));
                let solo = g.buttons.iter().find(|b| b.act == Act::Solo).unwrap();
                g.mouse(solo.pos + solo.size * 0.5);
                g.click();
                assert!(g.page == Page::Run && g.rival.is_none());
                assert_eq!(g.records.previous_result(), Some(best));
            })
        });
    }

    #[test]
    fn finish_gap_keeps_the_old_record_and_counts_penalties() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut g = Game::new(false);
                for (time, penalty, expected) in [
                    (95., 2., None),
                    (96., 0., Some(-100)),
                    (96., 0., Some(0)),
                    (95., 2., Some(100)),
                ] {
                    g.new_run();
                    assert_eq!(g.finish_gap(), None);
                    g.phase = Phase::Racing;
                    g.r.s = length() - 0.8;
                    g.r.speed = 31.;
                    g.r.time = time;
                    g.r.penalty = penalty;
                    g.r.next_gate = gates().len();
                    g.update(0.1, Input::default());
                    assert!(g.view.runout.is_some());
                    assert_eq!(g.finish_gap().map(|(_, cs)| cs), expected);
                    g.key(Key::Enter, None);
                    assert_eq!(g.finish_gap().map(|(_, cs)| cs), expected);
                }
            });
        });
    }

    #[test]
    fn finish_gap_excludes_unfinished_and_stopped_opponents() {
        let mut g = Game::new(false);
        let mut session = Session::computer("Gast", crate::bots::Field::default()).unwrap();
        let finish = Rider {
            s: length(),
            time: 70.,
            ..Rider::default()
        };
        g.r = finish;
        session.players[0].rider = finish;
        session.players[1].rider = Rider {
            time: 42.,
            fall: 1,
            ..finish
        };
        g.session = Some(session);
        assert_eq!(g.finish_gap(), None);
        g.session.as_mut().unwrap().players[2].rider = Rider {
            time: 71.,
            ..finish
        };
        assert_eq!(g.finish_gap(), Some(("BESTE KI", -100)));
        g.session.as_mut().unwrap().players[3].rider = Rider {
            time: 69.,
            ..finish
        };
        assert_eq!(g.finish_gap(), Some(("BESTE KI", 100)));
        g.r.time = 69.004;
        g.session.as_mut().unwrap().players[3].rider.time = 69.006;
        assert_eq!(g.finish_gap(), Some(("BESTE KI", -1)));
        g.r.time = 69.0055;
        assert_eq!(g.finish_gap(), Some(("BESTE KI", 0)));
        g.r.fall = 1;
        assert_eq!(g.finish_gap(), None);
    }

    #[test]
    fn finish_gap_in_second_slalom_run_uses_the_combined_time() {
        let mut g = Game::new(false);
        let mut session = Session::computer("Gast", crate::bots::Field::default()).unwrap();
        let mut cup = crate::cup::Cup::draw();
        cup.format = crate::cup::CupFormat::Slalom;
        for player in &session.players {
            cup.register(&player.name, player.look).unwrap();
        }
        cup.finish([4100, 4000, 3900, 4200, 0, 0, 0, 0]);
        cup.finish([4200, 4250, crate::cup::DNF, 4200, 0, 0, 0, 0]);
        session.cup = Some(cup);
        g.r.s = length();
        g.r.time = 42.;
        g.session = Some(session);
        assert_eq!(g.finish_gap(), Some(("SUMME", 50)));
    }

    #[test]
    fn enter_skips_runout_without_changing_result() {
        for sport in [Sport::Schi, Sport::Rodel] {
            sport.during(|| {
                for course in course::ALL
                    .into_iter()
                    .chain(course::SLALOMS.into_iter().filter(|_| sport == Sport::Schi))
                {
                    course.during(|| {
                        let mut g = Game::new(false);
                        g.new_run();
                        // Mit Strafzeit aus dem letzten Tor über die Ziellinie.
                        g.phase = Phase::Racing;
                        g.r.s = length() - 0.8;
                        g.r.speed = 31.;
                        g.r.time = 95.;
                        g.r.penalty = 2.;
                        g.r.next_gate = gates().len();
                        g.update(0.1, Input::default());
                        let finish = g.r;
                        assert!(finish.finished());
                        assert_eq!(
                            g.view.runout.is_some(),
                            sport == Sport::Schi || course == Track::Streif
                        );
                        if g.view.runout.is_some() {
                            assert!(!g.cursor_visible());
                            g.update(0.25, Input::default());
                            let moving = g.view.runout.as_ref().unwrap();
                            assert!(moving.rider.s > finish.s && moving.rider.speed < finish.speed);
                            assert_eq!(g.r, finish);
                            g.key(Key::Enter, None);
                        }
                        assert!(g.page == Page::Results && g.view.runout.is_none());
                        assert!(g.cursor_visible());
                        assert_eq!(g.r, finish);
                        assert_eq!(g.records.best("Gast"), Some(finish.result()));
                    });
                }
            });
        }
    }

    #[test]
    fn pointer_returns_on_reentry_and_pause() {
        let mut game = Game::new(false);
        let mut c = Canvas::new(1440, 810);
        game.draw(&mut c);
        let start = vec2(255., 384.);
        for _ in 0..3 {
            game.mouse(start);
            assert!(game.buttons[game.selected].hit(start));
            assert!(game.cursor_visible());
            game.mouse_left();
            game.focus_lost();
            assert!(game.cursor_visible());
            assert!(!game.buttons.iter().any(|b| b.hit(game.cursor)));
        }
        game.mouse(start);
        game.click();
        assert!(!game.cursor_visible());
        game.key(Key::Space, None);
        game.draw(&mut c);
        let resume = vec2(700., 375.);
        game.mouse_left();
        game.focus_lost();
        game.mouse(resume);
        assert!(game.buttons[game.selected].hit(resume));
        assert!(game.cursor_visible());
        game.click();
        assert!(!game.cursor_visible());
        game.focus_lost();
        assert!(game.cursor_visible());
    }

    #[test]
    fn cursor_follows_the_menu_even_without_mouse_motion() {
        let mut game = Game::new(false);
        assert!(game.cursor_visible());
        game.new_run();
        assert!(!game.cursor_visible());
        game.mouse(vec2(255., 384.));
        assert!(!game.cursor_visible());
        game.key(Key::Escape, None);
        assert!(game.cursor_visible());
        game.key(Key::KeyO, None);
        assert!(game.options.open && game.cursor_visible());
        game.key(Key::Escape, None);
        assert!(game.cursor_visible());
        game.key(Key::Escape, None);
        assert!(!game.cursor_visible());
        game.focus_lost();
        assert!(game.cursor_visible());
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
        assert!(game.outfits.zoom && game.race_view == RaceView::Chase);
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
    fn snow_falls_before_the_start_and_pauses_with_the_countdown() {
        Sport::Schi.during(|| {
            for (track, weather) in [
                (Track::Streif, Weather::Snow),
                (Track::Schladming, Weather::Powder),
            ] {
                track.during(|| {
                    let mut game = Game::new(false);
                    game.setup.weather = weather;
                    game.new_run();
                    let mut canvas = Canvas::new(1280, 720);
                    let mut flakes = |game: &mut Game| {
                        game.draw(&mut canvas);
                        // Je ein Mittelpunkt pro Flocke, unabhängig von der Perspektive.
                        game.view
                            .mesh
                            .v
                            .iter()
                            .filter(|v| v.kind == 35. && v.col[..3] == [1.46, 1.39, 1.28])
                            .step_by(4)
                            .map(|v| v.p)
                            .collect::<Vec<_>>()
                    };
                    game.update(0.95, Input::default());
                    let before = flakes(&mut game);
                    assert!(before.len() > 500);
                    game.update(0.1, Input::default());
                    let chase = flakes(&mut game);
                    assert_ne!(before, chase);
                    game.select_helmet();
                    assert_eq!(flakes(&mut game), chase);
                    game.update(0.1, Input::default());
                    let helmet = flakes(&mut game);
                    assert!(
                        chase.iter().zip(&helmet).filter(|(a, b)| b.y < a.y).count()
                            > chase.len() * 8 / 10
                    );
                    assert_eq!(game.r.time, 0.);
                    game.key(Key::Escape, None);
                    game.update(0.2, Input::default());
                    assert_eq!(flakes(&mut game), helmet);
                    game.key(Key::Escape, None);
                    game.update(0.1, Input::default());
                    assert_ne!(flakes(&mut game), helmet);
                    assert_eq!(game.r.time, 0.);
                });
            }
        });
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
    fn music_follows_preview_and_respects_manual_selection() {
        Track::Streif.during(|| {
            let mut game = Game::new(false);
            game.act(Act::Courses);
            for course in course::ALL.into_iter().chain(course::SLALOMS) {
                game.act(Act::Preview(course));
                let expected = if course == Track::Streif {
                    Song::Herzschlag
                } else {
                    Song::Mix2
                };
                assert_eq!(game.selected_music(), expected);
            }
            game.act(Act::Back);
            assert_eq!(game.selected_music(), Song::Herzschlag);
            game.track = Track::Lauberhorn;
            game.act(Act::Music);
            assert_eq!(game.selected_music(), Song::Mix1);
            game.act(Act::Music);
            game.track = Track::Streif;
            assert_eq!(game.selected_music(), Song::Off);
            game.act(Act::Music);
            assert_eq!(game.selected_music(), Song::Herzschlag);
        });
    }

    #[test]
    fn music_is_independent_of_sound_and_name_entry() {
        let mut game = Game::new(false);
        game.track = Track::Streif;
        assert_eq!(game.selected_music(), Song::Herzschlag);
        for selected in [Song::Mix2, Song::Mix1, Song::Off, Song::Herzschlag] {
            game.key(Key::KeyB, Some("b"));
            assert_eq!(game.selected_music(), selected);
            assert!(!game.muted);
        }
        game.key(Key::KeyM, None);
        assert!(game.muted);
        game.key(Key::KeyN, None);
        game.key(Key::KeyB, Some("b"));
        assert_eq!(game.selected_music(), Song::Herzschlag);
        assert!(game.edit.ends_with("b"));
    }
    #[test]
    fn local_race_with_three_opponents() {
        let mut game = Game::new(false);
        let mut c = Canvas::new(1440, 810);
        let mut count = 0;
        game.preview_ai(&mut c, |v, c, _| {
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
                g.records.begin("Gast", None);
                assert_eq!(g.records.ghost(score).unwrap().s, finish);
            }
        })
    }
    #[test]
    fn home_buttons_reach_all_local_modes_by_mouse() {
        Track::Beaver.during(|| {
            Sport::Schi.during(|| {
                for (position, expected) in [
                    ((255., 384.), Page::Run),
                    ((255., 469.), Page::Bots),
                    ((255., 556.), Page::Cup),
                    ((169., 627.), Page::Scores),
                ] {
                    let mut g = Game::new(false);
                    let mut canvas = Canvas::new(1440, 810);
                    g.draw(&mut canvas);
                    g.mouse(vec2(position.0, position.1));
                    assert!(g.cursor_visible() && g.buttons[g.selected].hit(g.cursor));
                    g.click();
                    assert!(g.page == expected);
                }
            })
        });
    }

    #[test]
    fn worldcup_shortcut_always_opens_a_local_season() {
        for track in [Track::Beaver, Track::Schladming] {
            track.during(|| {
                Sport::Schi.during(|| {
                    let mut g = Game::new(false);
                    let mut canvas = Canvas::new(1440, 810);
                    g.key(Key::KeyW, None);
                    assert!(g.page == Page::Cup);
                    g.draw(&mut canvas);
                    g.key(Key::Enter, None);
                    let race = g.session.as_ref().unwrap();
                    assert!(race.cup.as_ref().unwrap().computer.is_some());
                    assert_eq!(race.course.is_slalom(), track.is_slalom());
                    assert!(race.players.iter().all(|p| p.rider.x == 0.));
                })
            });
        }
    }
}
