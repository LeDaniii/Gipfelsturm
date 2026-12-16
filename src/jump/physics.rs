use super::{Hill, Resultat};
use crate::race::Input;
use std::sync::OnceLock;

pub(super) const DT: f32 = 1. / 120.;
pub(super) const GATE: f32 = 2.4;

// Integral eines linearen Gefällewechsels. An den Übergängen bleiben Höhe und Neigung stetig.
fn ramp(s: f32, len: f32) -> f32 {
    if s <= 0. {
        0.
    } else if s < len {
        s * s / (2. * len)
    } else {
        s - len * 0.5
    }
}
impl Hill {
    pub fn k(self) -> f32 {
        if self == Self::Kulm {
            200.
        } else {
            120.
        }
    }
    pub fn hs(self) -> f32 {
        if self == Self::Kulm {
            235.
        } else {
            128.
        }
    }
    pub fn start(self) -> f32 {
        if self == Self::Kulm {
            -103.
        } else {
            -85.
        }
    }
    pub fn end(self) -> f32 {
        if self == Self::Kulm {
            360.
        } else {
            230.
        }
    }
    pub fn y(self, s: f32) -> f32 {
        if s <= 0. {
            -0.19 * s + 0.51 * ramp(-s, 42.)
        } else {
            self.landing(s)
        }
    }
    pub fn landing(self, s: f32) -> f32 {
        -3. - 0.18 * s - 0.56 * ramp(s, self.k() * 0.43)
            + 0.74 * ramp(s - self.k() * 0.8, self.k() * 0.56)
    }
    pub fn slope(self, s: f32) -> f32 {
        if s <= 0. {
            -0.19 - 0.51 * (-s / 42.).min(1.)
        } else {
            -0.18 - 0.56 * (s / (self.k() * 0.43)).min(1.)
                + 0.74 * ((s / self.k() - 0.8) / 0.56).clamp(0., 1.)
        }
    }
    // Messlinien und Wertung benutzen dieselbe Bogenlänge am Aufsprunghang.
    fn lengths(self) -> &'static [f32] {
        static TABLES: [OnceLock<Vec<f32>>; 2] = [OnceLock::new(), OnceLock::new()];
        TABLES[self as usize].get_or_init(|| {
            let mut rows = vec![0.];
            for i in 1..=self.end() as usize * 4 {
                let s = i as f32 * 0.25;
                rows.push(rows[i - 1] + 0.25f32.hypot(self.landing(s) - self.landing(s - 0.25)));
            }
            rows
        })
    }
    pub fn distance(self, s: f32) -> f32 {
        if s <= 0. {
            return s;
        }
        let a = self.lengths();
        let i = ((s * 4.) as usize).min(a.len() - 2);
        a[i] + (a[i + 1] - a[i]) * (s * 4. - i as f32)
    }
    pub fn at(self, d: f32) -> f32 {
        let a = self.lengths();
        let i = a
            .partition_point(|v| *v <= d)
            .saturating_sub(1)
            .min(a.len() - 2);
        (i as f32 + (d - a[i]) / (a[i + 1] - a[i])) * 0.25
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stage {
    Gate,
    Inrun,
    Air,
    Out,
    Done,
}

#[derive(Clone, Copy)]
pub(super) struct Run {
    pub hill: Hill,
    pub stage: Stage,
    pub s: f32,
    pub y: f32,
    pub x: f32,
    pub speed: f32,
    pub vy: f32,
    pub time: f32,
    pub air: f32,
    pub out: f32,
    pub tuck: f32,
    pub lean: f32,
    pub roll: f32,
    pub wind: f32,
    pub pop: Option<f32>,
    pub tele: Option<f32>,
    pub eta: f32,
    pub result: Resultat,
    gust: f32,
    error: f32,
    hurt: f32,
    brake_start: f32,
}
impl Run {
    pub fn new(hill: Hill, seed: u32, round: usize) -> Self {
        let bits = seed.wrapping_add(round as u32).wrapping_mul(2654435761);
        let s = hill.start();
        Self {
            hill,
            s,
            y: hill.y(s),
            time: -GATE,
            stage: Stage::Gate,
            air: 0.,
            out: 0.,
            x: 0.,
            speed: 0.,
            vy: 0.,
            lean: 0.,
            roll: 0.,
            tuck: 0.,
            pop: None,
            tele: None,
            eta: 99.,
            result: Resultat::default(),
            gust: (bits & 65535) as f32 * 0.000096,
            wind: ((bits >> 16) as f32 / 65535. - 0.5) * 2.4,
            error: 0.,
            hurt: 0.,
            brake_start: 0.,
        }
    }
    pub fn trigger(&mut self) {
        match self.stage {
            Stage::Inrun if self.s >= -14. && self.pop.is_none() => {
                self.pop = Some((1. - ((self.s + 2.35).abs() - 0.8).max(0.) / 6.4).max(0.));
            }
            Stage::Air if self.eta < 1.25 && self.tele.is_none() => self.tele = Some(self.eta),
            _ => {}
        }
    }
    pub fn telemark(&self) -> bool {
        self.tele.is_some_and(|t| (0.055..=0.56).contains(&t))
    }
    pub fn braking(&self) -> f32 {
        if self.out > 0. {
            ((self.out - 0.6) / 1.45).clamp(0., 1.)
        } else {
            0.
        }
    }
    pub fn step(&mut self, input: Input) {
        self.time += DT;
        let h = self.hill;
        match self.stage {
            Stage::Gate => {
                if self.time >= 0. {
                    self.stage = Stage::Inrun;
                    self.speed = 1.5;
                }
            }
            Stage::Inrun => {
                self.tuck += (f32::from(input.tuck as u8) - self.tuck) * DT * 7.;
                let a = -h.slope(self.s).atan();
                let drag = if h == Hill::Kulm { 0.0031 } else { 0.00365 };
                self.speed += (9.81 * a.sin()
                    - 0.19
                    - (drag + (1. - self.tuck) * 0.0026) * self.speed.powi(2))
                    * DT;
                self.s += DT * self.speed * a.cos();
                if self.s >= 0. {
                    self.stage = Stage::Air;
                    self.result.speed = self.speed * 3.6;
                    self.s = 0.;
                    self.vy = -self.speed * a.sin() + self.pop.unwrap_or_default() * 2.7;
                    self.speed *= a.cos();
                    self.estimate();
                }
                self.y = h.y(self.s);
            }
            Stage::Air => {
                // Böen verändern die Querlage. Große Korrekturen kosten Auftrieb.
                let side = (self.air * 2.15 + self.gust).sin() * 0.62
                    + (self.air * 0.87 + self.gust * 2.).cos() * 0.33;
                self.roll += (side + input.steer * 2.25 - self.roll * 2.9 - self.lean * 0.24) * DT;
                self.lean = (self.lean + self.roll * DT * 2.6).clamp(-1.25, 1.25);
                self.x += DT * self.lean * 1.7;
                self.error += self.lean.abs() * DT;
                self.hurt += self.lean.powi(2) * DT;
                let old = self.y - h.landing(self.s);
                let acc = self.gravity();
                self.s += DT * self.speed;
                self.y += DT * (self.vy - acc * DT * 0.5);
                self.vy -= acc * DT;
                self.air += DT;
                let gap = self.y - h.landing(self.s);
                if gap <= 0. {
                    let rewind = DT * (-gap / (old - gap)).clamp(0., 1.);
                    self.s -= rewind * self.speed;
                    self.air -= rewind;
                    self.y = h.landing(self.s);
                    self.touch();
                } else {
                    self.estimate()
                }
            }
            Stage::Out => {
                self.out += DT;
                let max = h.end() - 9.;
                let u = ((self.s - self.brake_start) / (max - self.brake_start)).clamp(0., 1.);
                let factor = if self.result.crash { 2.7 } else { 1. };
                self.speed =
                    (self.speed - DT * factor * (1.9 + 6.6 * self.braking() + 8. * u * u)).max(0.);
                self.s = (self.s + self.speed * DT * (h.slope(self.s).atan()).cos()).min(max);
                if self.s >= max {
                    self.speed = 0.;
                }
                self.y = h.landing(self.s);
                self.lean *= 1. - DT * 3.;
                if self.out > 4.5 && self.speed < 0.2 {
                    self.stage = Stage::Done;
                }
            }
            Stage::Done => {}
        }
    }
    fn gravity(&self) -> f32 {
        let base = if self.hill == Hill::Kulm { 3.82 } else { 5.75 };
        base + 0.9 * (1. - self.pop.unwrap_or_default()) + self.lean.powi(2) * 1.95
            - self.wind * 0.15
    }
    fn estimate(&mut self) {
        // Vorhersage mit dem aktuellen Auftrieb, bei jeder Steuerbewegung neu.
        let mut lo = 0.;
        let mut hi = 11.;
        let acc = self.gravity();
        for _ in 0..11 {
            let t = (lo + hi) * 0.5;
            if self.y + t * (self.vy - 0.5 * t * acc) > self.hill.landing(self.s + self.speed * t) {
                lo = t
            } else {
                hi = t
            }
        }
        self.eta = hi;
    }
    fn touch(&mut self) {
        let h = self.hill;
        self.stage = Stage::Out;
        self.eta = 0.;
        self.brake_start = self.s;
        let meters = (h.distance(self.s) * 2.).round() * 0.5;
        let crash = self.lean.abs() > 1.04 || self.hurt / self.air > 0.88;
        let telemark = self.telemark() && !crash;
        let style = (59.
            - 8. * self.error / self.air
            - 4. * (1. - self.pop.unwrap_or_default())
            - self.lean.abs() * 4.
            - if telemark { 0. } else { 8. })
        .clamp(0., 60.);
        let style = if crash {
            0.
        } else {
            (style * 2.).round() * 0.5
        };
        let (base, per, coef) = if h == Hill::Kulm {
            (120., 1.2, 12.)
        } else {
            (60., 1.8, 7.)
        };
        let wind = (-coef * self.wind * 10.).round() * 0.1;
        let points = if crash {
            0.
        } else {
            ((base + per * (meters - h.k()) + style + wind) * 10.)
                .round()
                .max(0.)
                * 0.1
        };
        self.result = Resultat {
            meters,
            points,
            style,
            wind,
            speed: self.result.speed,
            telemark,
            crash,
        };
        self.speed = self.speed.hypot(self.vy) * 0.91;
    }
    // In der Luft ist speed die horizontale Komponente der Fluggeschwindigkeit.
    pub fn velocity(&self) -> f32 {
        if self.stage == Stage::Air {
            self.speed.hypot(self.vy)
        } else {
            self.speed
        }
    }
    pub fn correction(&self) -> f32 {
        (-self.lean * 2.4 - self.roll * 1.55).clamp(-1., 1.)
    }
    pub fn rival(&self, id: usize) -> Resultat {
        let mut r = Self::new(self.hill, 1, 0);
        r.gust = self.gust;
        r.wind = self.wind;
        let offset = (id as f32 * 12.73 + self.gust * 3.2).sin();
        let error = 1.05 + id as f32 * 0.57 + offset * 1.35;
        for _ in 0..3000 {
            if (r.stage == Stage::Inrun && r.s >= -2.35 - error)
                || (r.stage == Stage::Air && r.eta < 0.31 + offset * 0.32)
            {
                r.trigger();
            }
            r.step(Input {
                steer: r.correction() * (0.84 - 0.11 * id as f32),
                tuck: true,
                ..Default::default()
            });
            if r.stage == Stage::Out {
                break;
            }
        }
        r.result
    }
}
