//! Der Bürosprint berechnet Langlauf und den Reaktionstest auf derselben Rennuhr.
mod net;
mod screen;
mod session;
#[cfg(test)]
mod tests;
mod world;
use crate::hochfilzen::{grade, LAP, PENALTY};
pub use session::Biathlon;
use std::cell::Cell;

thread_local! { static IN_ARENA: Cell<bool> = const { Cell::new(false) }; }
pub fn active() -> bool {
    IN_ARENA.get()
}
pub fn activate(on: bool) {
    IN_ARENA.set(on);
}

const SKATE: u8 = 0;
const STOP: u8 = 1;
const EXTRA: u8 = 2;
const FINISHED: u8 = 3;
const EXIT: u8 = 4;
const ENTRY: f32 = LAP - 49.;
const OUT: f32 = 34.;
const SETTLE: f32 = 1.35;
const PACK: f32 = 1.6;
const STEP: f32 = 1. / 120.;
const CENTRE: f32 = 0.62;

#[derive(Clone, Copy, Debug, Default)]
struct Controls {
    left: bool,
    right: bool,
    pole: bool,
    sprint: bool,
    tuck: bool,
    push: u16,
    right_push: bool,
    tap: u16,
    tap_time: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Runner {
    pub time: f32,
    pub s: f32,
    pub x: f32,
    pub speed: f32,
    pub energy: f32,
    pub pulse: f32,
    pub stride: f32,
    pub pole: f32,
    pub tuck: f32,
    pub effort: f32,
    pub last_push: f32,
    pub since: f32,
    pub beat: f32,
    pub finish: f32,
    pub lap: u8,
    pub state: u8,
    pub loops: u8,
    pub attempts: u8,
    pub hits: u16,
    lane: f32,
    last_pole: f32,
    cadence: f32,
    last_side: Option<bool>,
    spent: bool,
    seen_tap: u16,
    seen_push: u16,
    last_input: f32,
    last_side_input: bool,
    cycle_start: f32,
}
impl Runner {
    fn new(id: u8, count: usize) -> Self {
        // Vom Zentrum nach außen auffüllen, die erste Startnummer steht in der Mitte.
        let lane = ((id as usize + count / 2) % count) as f32;
        let lane = (lane - (count as f32 - 1.) * 0.5) * 1.62;
        Self {
            x: lane,
            lane,
            energy: 1.,
            pulse: 101.,
            last_push: -2.,
            last_pole: -2.,
            last_input: -2.,
            ..Self::default()
        }
    }
    fn finished(&self) -> bool {
        self.state == FINISHED
    }
    fn approaching(&self) -> bool {
        self.state == SKATE && self.lap < 2 && self.s >= ENTRY
    }
    fn changing(&self) -> bool {
        self.state == STOP && self.time - self.since < SETTLE
    }
    fn distance_limit(&self) -> f32 {
        match self.state {
            EXIT => OUT,
            EXTRA => PENALTY,
            _ => LAP,
        }
    }
    fn complete_set(&self) -> bool {
        self.state == STOP && self.attempts >= (self.lap + 1) * 5
    }
    fn misses(&self) -> u8 {
        self.attempts.saturating_sub(self.hits.count_ones() as u8)
    }
    fn progress(&self) -> f32 {
        let base = self.lap as f32 * LAP;
        match self.state {
            FINISHED => 3. * LAP,
            STOP => base + LAP - 0.7 + 0.035 * self.attempts.saturating_sub(self.lap * 5) as f32,
            EXIT => base + LAP - 0.52 + 0.09 * self.s / OUT,
            EXTRA => base + LAP - 0.085 * (self.loops as f32 - self.s / PENALTY),
            _ => base + self.s * 0.9988,
        }
    }
    fn intensity(&self) -> f32 {
        ((self.pulse - 112.) / 76.).clamp(0., 1.)
    }
    fn window(&self) -> f32 {
        0.166 - 0.067 * self.intensity()
    }
    fn rate(&self) -> f32 {
        0.61 + 0.52 * self.intensity()
    }
    fn rhythm(&self) -> f32 {
        self.beat.fract()
    }
    fn in_window(&self, beat: f32) -> bool {
        (beat.fract() - CENTRE).abs() <= self.window()
    }
    fn start_skiing(&mut self) {
        self.state = EXIT;
        self.s = 0.;
        self.speed = 0.;
        self.since = self.time;
        self.cadence = 0.;
        self.last_side = None;
        self.last_pole = self.time - 2.;
    }
    fn challenge(&mut self, dt: f32, c: Controls) {
        self.energy = (self.energy + dt * 0.048).min(1.);
        self.pulse += (99. - self.pulse) * dt * 0.125;
        if self.changing() {
            self.seen_tap = c.tap;
            return;
        }
        if self.complete_set() {
            if self.time - self.cycle_start >= PACK {
                self.start_skiing();
            }
            self.seen_tap = c.tap;
            return;
        }
        let rate = self.rate();
        self.beat += dt * rate;
        let tap = c.tap != self.seen_tap;
        self.seen_tap = c.tap;
        // Begrenzter Ausgleich für die Laufzeit des letzten LAN-Bildes.
        let age = (self.time - c.tap_time).clamp(0., 0.18);
        let valid = tap && c.tap_time >= self.cycle_start && self.time - self.cycle_start > 0.15;
        if valid || self.time - self.cycle_start >= 6. {
            if valid && self.in_window((self.beat - rate * age).max(0.)) {
                self.hits |= 1 << self.attempts;
            } else {
                self.loops += 1;
            }
            self.attempts += 1;
            self.beat = 0.;
            self.cycle_start = self.time;
        }
    }
    fn step(&mut self, dt: f32, c: Controls) {
        if self.finished() {
            return;
        }
        self.time += dt;
        if self.state == STOP {
            self.seen_push = c.push;
            self.challenge(dt, c);
            return;
        }
        let penalty = self.state == EXTRA;
        let hill = if self.state == EXIT {
            0.
        } else {
            grade(self.s, penalty)
        };
        let braking = self.approaching() && self.s >= LAP - 16.;
        let c = if braking {
            Controls {
                push: c.push,
                ..Controls::default()
            }
        } else {
            c
        };
        let coast = c.tuck && self.speed > 4.5;
        let fresh = c.push != self.seen_push;
        self.seen_push = c.push;
        let side = if fresh { c.right_push } else { c.right };
        if !coast && (fresh || (c.left != c.right && side != self.last_side_input)) {
            self.last_side_input = side;
            let gap = self.time - self.last_input;
            self.last_input = self.time;
            if self.last_side != Some(side) && gap > 0.22 {
                let interval =
                    (0.53 - hill * 0.75 - 0.06 * c.sprint as u8 as f32).clamp(0.36, 0.64);
                let quality = (1. - (gap - interval).abs() * 1.45).clamp(0.18, 1.);
                self.cadence = (self.cadence * 0.46 + 0.26 + quality * 0.35).min(1.);
                self.last_push = self.time;
                self.last_side = Some(side);
                self.speed += 0.12 + quality * 0.18;
            } else if fresh {
                self.cadence *= 0.65;
            }
        }
        if self.time - self.last_push > 0.65 {
            self.cadence *= (-2.2 * dt).exp();
        }
        if self.energy < 0.015 {
            self.spent = true;
        }
        if self.energy > 0.22 {
            self.spent = false;
        }
        let sprint = c.sprint && !coast && !self.spent;
        if c.pole && !coast && self.time - self.last_pole > 1.05 {
            self.last_pole = self.time;
        }
        let p = (self.time - self.last_pole) / 0.80;
        self.pole = if !coast && p < 1. { p } else { 0. };
        let thrust = (1. - ((self.pole - 0.42) / 0.29).abs()).max(0.);
        self.tuck += ((coast as u8 as f32) - self.tuck) * dt * 6.4;
        let work = if coast {
            0.04
        } else {
            0.20 + self.cadence * 0.49 + 0.13 * c.pole as u8 as f32 + 0.32 * sprint as u8 as f32
        };
        self.effort += (work.min(1.) - self.effort) * dt * 4.3;
        let effort = self.effort;
        let cost = if sprint { 0.061 } else { 0. };
        self.energy = (self.energy + dt * (0.039 - 0.041 * effort - cost - hill.max(0.) * 0.056))
            .clamp(0., 1.);
        let goal = (98. + 85. * effort + hill.max(0.) * 125. + 9. * (1. - self.energy)).min(194.);
        self.pulse += (goal - self.pulse) * dt * if goal > self.pulse { 0.35 } else { 0.16 };
        let power = if coast {
            0.05
        } else {
            1.05 + 1.85 * self.cadence + 1.25 * thrust + 1.8 * sprint as u8 as f32
        };
        // Im Gefälle lohnt sich die Hocke. Am Anstieg kostet das Gleiten Tempo.
        let drag = 0.0205 - 0.017 * self.tuck;
        let gravity = if hill < 0. { 19. } else { 15. };
        let acceleration = power * (0.82 + 0.18 * self.energy)
            - (0.37 - 0.18 * self.tuck)
            - hill * gravity
            - drag * self.speed * self.speed;
        let mut limit: f32 = if penalty { 10.2 } else { 22. };
        let mut floor: f32 = 2.5;
        if self.approaching() {
            // Ein gemeinsames Bremsprofil hält die Einfahrt auf allen acht Bahnen fair.
            limit = limit.min((9. * (LAP - self.s).max(0.)).sqrt().max(0.35));
            floor = floor.min(limit);
        } else if self.state == EXIT {
            floor = ((self.time - self.since) * 4.8).min(floor);
        }
        self.speed = (self.speed + acceleration * dt).clamp(floor, limit);
        self.stride += dt * (0.72 + 0.24 * effort + (hill * 1.65).clamp(-0.1, 0.19));
        let end = self.distance_limit();
        let wide = if penalty || (self.state == EXIT && self.loops > 0) {
            0.43
        } else if self.state == EXIT {
            1.
        } else if self.approaching() {
            0.69
        } else {
            0.69 + 0.31 * (1. - self.s.min(LAP - self.s) / 38.).clamp(0., 1.)
        };
        let goal_x = self.lane * wide;
        self.x += (goal_x - self.x) * (dt * 3.).min(1.);
        self.s += dt * self.speed;
        if self.s < end {
            return;
        }
        let crossing = self.time - (self.s - end) / self.speed;
        self.s = end;
        if penalty || self.state == EXIT {
            if penalty {
                self.loops -= 1;
            }
            if self.loops == 0 {
                self.state = SKATE;
                self.lap += 1;
            } else {
                self.state = EXTRA;
            }
            self.s = 0.;
            self.since = self.time;
        } else if self.lap < 2 {
            self.speed = 0.;
            self.pole = 0.;
            self.tuck = 0.;
            self.effort = 0.;
            self.state = STOP;
            self.since = self.time;
            self.cycle_start = self.time + SETTLE;
            self.seen_tap = c.tap;
            self.beat = 0.;
        } else {
            self.finish = crossing;
            self.state = FINISHED;
            self.speed = 0.;
            self.since = self.time;
        }
    }
}

fn cpu(r: &Runner, id: u8, level: u8) -> Controls {
    let mut c = Controls {
        tap: r.seen_tap,
        push: r.seen_push,
        ..Controls::default()
    };
    let seed = id as f32 * 2.15;
    if r.state == STOP {
        let variation = (seed + r.attempts as f32 * 4.19 + r.lap as f32 * 2.1).sin();
        let accuracy = 0.182 - level as f32 * 0.045;
        let goal = CENTRE + accuracy * variation;
        if !r.complete_set() && r.beat >= goal {
            c.tap = c.tap.wrapping_add(1);
            c.tap_time = r.time;
        }
    } else {
        let hill = grade(r.s, r.state == EXTRA);
        c.tuck = hill < -0.035 && r.speed > 8.;
        c.pole = level > 0 || (r.time * 0.5 + seed).sin() > 0.;
        c.sprint = (r.energy > 0.36
            && (r.time * 0.21 + seed).sin() > 1.0 - 0.18 * level as f32
            && r.s < LAP - 60.)
            || (r.lap == 2 && r.s > LAP - 95.);
        if r.time - r.last_push
            > 0.74 - 0.104 * level as f32 + 0.054 * (r.time + seed).cos() - hill * 0.55
        {
            c.push = c.push.wrapping_add(1);
            c.right_push = !r.last_side.unwrap_or(false);
        }
    }
    c
}

// Reproduzierbare Aufnahmen ohne den persönlichen Spielstand zu berühren.
pub fn pictures(low: bool) {
    use crate::{game::Game, gpu::Gpu, ui::Canvas};
    use winit::keyboard::KeyCode;
    std::fs::create_dir_all("captures/Biathlon").unwrap();
    activate(false);
    let mut c = Canvas::new(1440, 810);
    let mut gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, low)).unwrap();
    let mut g = Game::new(false);
    let mut shot = |g: &mut Game, name: &str| {
        g.draw(&mut c);
        gpu.sync_course();
        let v = &g.view;
        eprintln!(
            "{name}  {} vertices  {} indices  {} ui",
            v.mesh.v.len(),
            v.mesh.i.len(),
            c.v.len()
        );
        gpu.capture(
            &format!("captures/Biathlon/{name}.png"),
            &v.scene,
            &v.mesh,
            &c,
            v.s,
        );
    };
    shot(&mut g, "Hauptmenue");
    g.key(KeyCode::Digit4, None);
    shot(&mut g, "Menue");
    g.biathlon.as_mut().unwrap().count = 7;
    g.key(KeyCode::Enter, None);
    shot(&mut g, "Start");
    let mut stage = 0;
    let marks = [8., 97., 179., 263., 344., 463., 548., 575., 640., 686.];
    let mut stop = false;
    let mut range = 0;
    let mut exit = false;
    let mut second = false;
    let mut penalty = false;
    let mut sprint = false;
    for _ in 0..11000 {
        let b = g.biathlon.as_mut().unwrap();
        let r = b.local().runner;
        let mut ctrl = cpu(&r, 0, 2);
        if r.state == STOP && r.attempts == 1 && r.beat >= 0.26 {
            ctrl.tap = r.seen_tap.wrapping_add(1);
            ctrl.tap_time = r.time;
        }
        b.controls = ctrl;
        g.update(
            0.05,
            crate::race::Input {
                tuck: ctrl.pole,
                press: ctrl.sprint,
                brake: ctrl.tuck,
                steer: 0.,
            },
        );
        if stage < marks.len() && r.s >= marks[stage] {
            shot(&mut g, &format!("Loipe-{stage}"));
            stage += 1;
        } else if r.approaching() && r.lap == 0 && range < 3 && r.s >= [663., 692., 699.][range] {
            shot(&mut g, &format!("Einfahrt-{range}"));
            range += 1;
        } else if r.state == EXIT && !exit && r.s > 7. {
            shot(&mut g, "Ausfahrt");
            exit = true;
        } else if r.state == STOP && !second && r.attempts == 7 && r.beat > 0.51 {
            shot(&mut g, "Stehend");
            g.key(KeyCode::KeyC, None);
            shot(&mut g, "Stehend-Nah");
            g.key(KeyCode::KeyC, None);
            second = true;
        } else if r.state == STOP && !stop && r.attempts == 3 && r.beat > 0.52 {
            shot(&mut g, "Stopp");
            g.key(KeyCode::KeyC, None);
            shot(&mut g, "Liegend-Nah");
            g.key(KeyCode::KeyC, None);
            stop = true;
        } else if r.state == EXTRA && !penalty && r.s > 31. {
            shot(&mut g, "Strafrunde");
            penalty = true;
        } else if r.lap == 2 && !sprint && r.s > 647. {
            shot(&mut g, "Zielsprint");
            sprint = true;
        }
        if g.biathlon.as_ref().unwrap().phase == net::Phase::Results {
            shot(&mut g, "Ergebnis");
            break;
        }
    }
    assert!(
        stop && range == 3
            && exit
            && second
            && penalty
            && sprint
            && g.biathlon.as_ref().unwrap().phase == net::Phase::Results
    );
    g.key(KeyCode::Escape, None);
    g.key(KeyCode::Escape, None);
    shot(&mut g, "Zurueck");
    assert!(!active());
}

pub fn benchmark(low: bool) {
    use crate::{gpu::Gpu, ui::Canvas, view::View};
    activate(true);
    let mut c = Canvas::new(1440, 810);
    let mut view = View::new();
    let gpu = pollster::block_on(Gpu::new(None, 1440, 810, &c, low)).unwrap();
    let mut b = Biathlon::new("Mira", Default::default(), false);
    b.count = 7;
    b.race();
    b.countdown = 0.;
    eprintln!("Hochfilzen · Massenstart mit acht Läufern");
    gpu.benchmark(|render| {
        let r = b.local().runner;
        b.controls = cpu(&r, 0, 2);
        b.update(
            1. / 60.,
            crate::race::Input {
                tuck: true,
                ..Default::default()
            },
            None,
            false,
            0,
        );
        b.draw(&mut c, &mut view, gpu.reduced());
        render(&view.scene, &view.mesh, &c, view.s);
    });
    activate(false);
}
