//! Ortsfeste Zuschauer. Das Bild liefert nur den Zustand der eigenen Figur.
//! Im Audiothread laufen alle Gruppen mit eigener Abspielposition weiter.
use super::{mp3, MusicScene};
use crate::{
    audience,
    course::{self, Track},
    race::{half_width, Rider},
};
use glam::{vec2, Vec2};
use std::f32::consts::TAU;
use symphonia::core::errors::Error;

const START: u8 = 1;
const RUN: u8 = 2;
const FINISH: u8 = 3;
const ARENA: u8 = 0xfc;
const JUMP: u8 = 0xf8;

// Der relative K-Punkt hält die Tribünen bei allen Schanzengrößen am Auslauf.
pub(super) fn jump_listener(scene: MusicScene, progress: f32, speed: f32) -> u64 {
    let mode = match scene {
        MusicScene::Countdown => START,
        MusicScene::Race => RUN,
        MusicScene::Finish => FINISH,
        _ => return 0,
    };
    let [a, b] = ((progress.clamp(-3., 4.) * 1400.).round() as i16).to_le_bytes();
    u64::from_le_bytes([
        JUMP | mode,
        a,
        b,
        0,
        0,
        (speed.clamp(0., 51.) * 5.) as u8,
        0,
        0,
    ])
}

// Auf der kleinen Runde dreht sich die Tribüne einmal vollständig um den
// Läufer. Dafür übertragen wir Position und Blickrichtung in der XZ-Ebene.
pub(super) fn arena_listener(scene: MusicScene, r: &crate::biathlon::Runner, id: u8) -> u64 {
    let mode = match scene {
        MusicScene::Countdown => START,
        MusicScene::Race => RUN,
        MusicScene::Finish if r.state == 3 => FINISH,
        _ => return 0,
    };
    let (p, dir) = r.position(id);
    let [a, b] = ((p.x * 100.).round() as i16).to_le_bytes();
    let [x, y] = ((p.z * 100.).round() as i16).to_le_bytes();
    u64::from_le_bytes([
        ARENA | mode,
        a,
        b,
        x,
        y,
        (r.speed * 5.).round() as u8,
        (dir.x * 127.).round() as i8 as u8,
        (dir.z * 127.).round() as i8 as u8,
    ])
}

fn arena_groups() -> [(Vec2, bool); 6] {
    let fans = |s: f32, side: f32| {
        let p = crate::hochfilzen::pose(s, false, 8. * side).0;
        (vec2(p.x, p.z), false)
    };
    [
        (vec2(-15., -33.), true),
        (vec2(-15., -10.), true),
        (vec2(-15., 10.), true),
        (vec2(-15., 33.), true),
        fans(222., 1.),
        fans(524., -1.),
    ]
}

// Ein gemeinsames Wort verhindert, dass die Tonausgabe nach einem Neustart
// noch das Tempo des alten Laufs mit dem neuen Standort kombiniert.
pub(super) fn listener(scene: MusicScene, r: &Rider) -> u64 {
    let mode = match scene {
        MusicScene::Countdown => START,
        MusicScene::Race if !r.out() => RUN,
        MusicScene::Finish if r.finished() => FINISH,
        _ => return 0,
    };
    let [a, b] = ((r.s * 10.).round() as u16).to_le_bytes();
    let [x, y] = ((r.x * 100.).round() as i16).to_le_bytes();
    u64::from_le_bytes([
        mode | ((course::active() as u8) << 2),
        a,
        b,
        x,
        y,
        (r.speed * 5.).round() as u8,
        (r.vx * 5.).round() as i8 as u8,
        (half_width(r.s) * 10.).round() as u8,
    ])
}

struct Clip {
    audio: Vec<f32>,
    rate: f64,
}
impl Clip {
    fn new(data: &'static [u8], start: f64, stop: f64) -> Result<Self, Error> {
        let (frames, rate) = mp3::decode(data)?;
        let part = frames
            .get((rate * start) as usize..(rate * stop) as usize)
            .ok_or(Error::DecodeError("Zuschaueraufnahme unvollständig"))?;
        // Rumpeln aus den Außenaufnahmen entfernen. Der Pegel hängt dann
        // von der Position der Gruppe ab und nicht vom Aufnahmegerät.
        let mut low = 0.;
        let cut = 1. - (-TAU * 135. / rate as f32).exp();
        let mut audio: Vec<f32> = part
            .iter()
            .map(|f| {
                let x = (f[0] as f32 + f[1] as f32) * 0.5;
                low += cut * (x - low);
                x - low
            })
            .collect();
        let rms = (audio.iter().map(|&v| (v as f64).powi(2)).sum::<f64>() / audio.len() as f64)
            .sqrt() as f32;
        for v in &mut audio {
            *v = (*v / (rms.max(1.) * 4.)).tanh() * 4.;
        }
        Ok(Self { audio, rate })
    }

    fn sample(&self, pos: &mut f64, dt: f64) -> f32 {
        let at = |p: f64| {
            let i = p as usize;
            let x = self.audio[i];
            x + (self.audio[i + 1] - x) * p.fract() as f32
        };
        let end = (self.audio.len() - 1) as f64;
        let overlap = 0.16 * self.rate;
        let mut v = at(*pos);
        let fade = *pos - (end - overlap);
        if fade > 0. {
            v += (at(fade) - v) * (fade / overlap) as f32;
        }
        *pos += self.rate * dt;
        if *pos >= end {
            *pos -= end - overlap;
        }
        v
    }
}

struct Sounds {
    fans: Clip,
    applause: Clip,
    alpine: Clip,
    bell: Clip,
    finish: Clip,
}

#[derive(Default, Clone, Copy)]
struct Spatial {
    level: [f32; 2],
    pitch: f32,
    filter: f32,
}

impl Spatial {
    fn at(forward: f32, right: f32, speed: f32, lateral: f32, rate: f32) -> Self {
        let d = (forward * forward + right * right + 2.25).sqrt();
        let pan = (right / d).clamp(-1., 1.) * 0.92;
        let behind = (-forward / d).max(0.);
        // Die Schallquelle steht. Nur die Geschwindigkeitskomponente der
        // Rodel in Richtung der Gruppe verschiebt die Tonhöhe.
        let radial = (speed * forward + lateral * right) / d;
        let gain =
            (18. / d).min(1.32) * (1. - (d / 106.).powi(2)).max(0.).powi(2) * (1. - 0.41 * behind);
        let hz = 11500. / (1. + d * d * 0.00055 + 2.95 * behind);
        Self {
            level: [gain * (1. - pan).sqrt(), gain * (1. + pan).sqrt()],
            pitch: 1. + (radial / 330.).clamp(-0.16, 0.16),
            filter: 1. - (-TAU * hz / rate).exp(),
        }
    }
    fn approach(&mut self, goal: Self, alpha: f32) {
        self.pitch += alpha * (goal.pitch - self.pitch);
        self.filter += alpha * (goal.filter - self.filter);
        for (v, g) in self.level.iter_mut().zip(goal.level) {
            *v += (g - *v) * alpha;
        }
    }
}

#[derive(Default, Clone)]
struct Voice {
    goal: Spatial,
    current: Spatial,
    human: f64,
    metal: f64,
    timbre: f64,
    stadium: bool,
    single: bool,
    low: f32,
}

impl Voice {
    fn begin(stand: bool, seed: usize, spatial: Spatial, sounds: &Sounds) -> Self {
        let stadium = if stand {
            seed % 3 != 1
        } else {
            seed.is_multiple_of(3)
        };
        let single = seed.is_multiple_of(2);
        let cheers = if stadium {
            &sounds.applause
        } else {
            &sounds.fans
        };
        let bells = if single { &sounds.bell } else { &sounds.alpine };
        Self {
            current: Spatial {
                level: [0.; 2],
                ..spatial
            },
            goal: spatial,
            human: (seed * 53 % 137) as f64 * 0.1 * cheers.rate,
            metal: (seed * 17 % 83) as f64 * 0.1 * bells.rate,
            timbre: 0.80 + (seed * 13 % 36) as f64 * 0.01,
            stadium,
            single,
            low: 0.,
        }
    }

    fn sample(&mut self, sounds: &Sounds, dt: f64, alpha: f32) -> f32 {
        self.current.approach(self.goal, alpha);
        let tick = dt * self.current.pitch as f64;
        let crowd = if self.stadium {
            &sounds.applause
        } else {
            &sounds.fans
        };
        let bell = if self.single {
            &sounds.bell
        } else {
            &sounds.alpine
        };
        let shout = crowd.sample(&mut self.human, tick);
        let ring = bell.sample(&mut self.metal, tick * self.timbre);
        let dry = 0.039 * shout + (if self.single { 0.016 } else { 0.022 }) * ring;
        self.low += self.current.filter * (dry - self.low);
        self.low
    }
}

pub(super) struct Crowd {
    clips: Sounds,
    arena: [(Vec2, bool); 6],
    voices: Vec<Voice>,
    audible: Vec<usize>,
    dt: f64,
    alpha: f32,
    mode: u8,
    lap: usize,
    finish_time: f64,
    cheer_gain: f32,
}

impl Crowd {
    pub fn new(rate: f32) -> Result<Self, Error> {
        let n = course::ALL
            .into_iter()
            .chain(course::SLALOMS)
            .map(|t| audience::groups(t).len())
            .max()
            .unwrap();
        Ok(Self {
            arena: arena_groups(),
            clips: Sounds {
                finish: Clip::new(include_bytes!("../../assets/zieljubel.mp3"), 0.08, 6.6)?,
                fans: Clip::new(include_bytes!("../../assets/fans.mp3"), 0.22, 23.9)?,
                applause: Clip::new(include_bytes!("../../assets/applaus.mp3"), 0.24, 17.4)?,
                alpine: Clip::new(include_bytes!("../../assets/glocken.mp3"), 54.9, 78.5)?,
                bell: Clip::new(include_bytes!("../../assets/schelle.mp3"), 6.95, 20.05)?,
            },
            voices: vec![Voice::default(); n],
            audible: Vec::with_capacity(n),
            dt: 1. / rate as f64,
            alpha: 1. - (-72. / rate).exp(),
            mode: 0,
            lap: 0,
            finish_time: 5.,
            cheer_gain: 0.,
        })
    }

    pub fn sync(&mut self, word: u64) {
        let [tag, a, b, x, y, v, vx, w] = word.to_le_bytes();
        let mode = tag & 3;
        let arena = tag & ARENA == ARENA;
        let jumping = tag & ARENA == JUMP;
        let jump_s = i16::from_le_bytes([a, b]) as f32 * 0.1;
        let track = Track::from_id(tag >> 2).unwrap_or_default();
        let groups = audience::groups(track);
        let s = u16::from_le_bytes([a, b]) as f32 * 0.1;
        let lateral = i16::from_le_bytes([x, y]) as f32 * 0.01;
        let pos = vec2(i16::from_le_bytes([a, b]) as f32 * 0.01, lateral);
        let dir = vec2(vx as i8 as f32, w as i8 as f32) / 127.;
        let (speed, drift) = if mode == RUN {
            (
                v as f32 * 0.2,
                if arena { 0. } else { vx as i8 as f32 * 0.2 },
            )
        } else {
            (0., 0.)
        };
        if mode == START && self.mode != START {
            self.lap = (self.lap + 1) % 997;
        }
        if mode == FINISH && self.mode != FINISH {
            self.finish_time = 0.;
            self.cheer_gain = 0.;
        }
        self.mode = mode;
        self.audible.clear();
        for (i, voice) in self.voices.iter_mut().enumerate() {
            let near = if jumping {
                // Sechs Gruppen auf beiden Seiten des Aufsprunghügels.
                // Lange Flüge tragen den Hörer mitten durch die Glocken.
                let group = i % 6;
                let along = [82., 105., 128., 151., 174., 197.][group];
                let side = if i % 2 == 0 { -1. } else { 1. };
                let forward = along - jump_s;
                (i < 6 && forward.abs() < 106.).then_some((
                    forward,
                    side * (14. + group as f32 * 1.7),
                    true,
                ))
            } else if arena {
                self.arena.get(i).and_then(|&(p, stand)| {
                    let delta = p - pos;
                    (delta.length_squared() < 106. * 106.)
                        .then(|| (delta.dot(dir), delta.dot(dir.perp()), stand))
                })
            } else {
                groups.get(i).filter(|g| (g.s - s).abs() < 106.).map(|g| {
                    let x = (w as f32 * 0.1 + if g.stand { 4. } else { 2.1 }) * g.side - lateral;
                    (g.s - s, x, g.stand)
                })
            };
            if let Some((forward, x, stand)) =
                near.filter(|_| mode != 0 && (mode != FINISH || self.finish_time < 4.8))
            {
                let mut goal = Spatial::at(forward, x, speed, drift, self.dt.recip() as f32);
                if mode == START {
                    goal.level = goal.level.map(|v| v * 0.37);
                }
                if voice.timbre == 0. {
                    *voice = Voice::begin(
                        stand,
                        i + 19 * track as usize + 7 * self.lap,
                        goal,
                        &self.clips,
                    );
                }
                voice.goal = goal;
            } else {
                voice.goal.level = [0.; 2];
                if voice.current.level.iter().all(|v| *v < 0.0001) {
                    *voice = Voice::default();
                    continue;
                }
            }
            self.audible.push(i);
        }
    }

    pub fn sample(&mut self) -> [f32; 2] {
        let mut out = [0.; 2];
        let mut energy = 0.;
        for &i in &self.audible {
            let voice = &mut self.voices[i];
            let v = voice.sample(&self.clips, self.dt, self.alpha);
            for (value, gain) in out.iter_mut().zip(voice.current.level) {
                *value += gain * v;
                energy += gain * gain;
            }
        }
        // Mehrere dicht aufeinanderfolgende Blöcke im Ziel bleiben verständlich.
        let scale = (1. + 0.19 * (energy - 2.).max(0.)).sqrt().recip();
        let mut out = out.map(|v| v * scale);
        if self.finish_time < 5. {
            let time = self.finish_time;
            self.finish_time += self.dt;
            // Ein eigener Jubel direkt auf der Linie. Beim schnellen Verlassen
            // des Ergebnisses den Ausklang auf wenige Millisekunden verkürzen.
            let entering = self.mode == FINISH;
            let step = self.dt as f32 * 36.;
            self.cheer_gain = (self.cheer_gain + if entering { step } else { -step }).clamp(0., 1.);
            if !entering && self.cheer_gain == 0. {
                self.finish_time = 5.;
                return out;
            }
            let fade = ((5. - time) * 0.4).min(1.) as f32;
            let burst = (time * 8.).min(1.) as f32 * self.cheer_gain;
            let mut voice = time * self.clips.finish.rate;
            let shout = self.clips.finish.sample(&mut voice, self.dt);
            for (n, x) in out.iter_mut().enumerate() {
                let mut at = (time + 0.65 + 0.13 * n as f64) * self.clips.applause.rate;
                let applause = self.clips.applause.sample(&mut at, self.dt);
                if entering {
                    *x *= fade * (1. - 0.65 * burst);
                }
                *x += fade * burst * (0.036 * applause + 0.026 * shout);
            }
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approach_pass_and_recede() {
        let at = |forward, right, speed| Spatial::at(forward, right, speed, 0., 48000.);
        let near = at(0., -13., 36.);
        let incoming = at(39., -13., 36.);
        let leaving = at(-39., -13., 36.);
        assert!(incoming.pitch > 1.10 && leaving.pitch < 0.90);
        assert_eq!(near.pitch, 1.);
        assert_eq!(at(36., -13., 0.).pitch, 1.);
        assert!(near.level[0] > 4. * near.level[1]);
        assert_eq!(near.level[0], at(0., 13., 36.).level[1]);
        assert!(near.level[0] > incoming.level[0] && incoming.level[0] > leaving.level[0]);
        assert!(incoming.filter > leaving.filter);
        assert_eq!(at(110., 13., 40.).level, [0.; 2]);
    }
    #[test]
    fn every_course_has_stereo_fans_and_a_valid_finish_only() {
        let mut c = Crowd::new(44100.).unwrap();
        for t in course::ALL {
            t.during(|| {
                let groups = audience::groups(t);
                assert!(groups.windows(2).all(|p| p[0].s < p[1].s));
                assert!(
                    groups[0].s < 50. && (groups.last().unwrap().s - t.info().length).abs() < 15.
                );
                let mut r = Rider::new(0.);
                c.sync(listener(MusicScene::Countdown, &r));
                for g in groups {
                    r.s = g.s;
                    c.sync(listener(MusicScene::Race, &r));
                    assert!(!c.audible.is_empty());
                    assert!(c.audible.iter().any(|&i| {
                        let [l, r] = c.voices[i].goal.level;
                        (r - l) * g.side > 0.5
                    }));
                    for _ in 0..600 {
                        assert!(c.sample().iter().all(|v| v.is_finite()));
                    }
                }
                r.s = t.info().length;
                r.fall = 1;
                assert_eq!(listener(MusicScene::Finish, &r), 0);
                assert_eq!(listener(MusicScene::Race, &r), 0);
                r.fall = 0;
                for scene in [MusicScene::Pause, MusicScene::Menu] {
                    assert_eq!(listener(scene, &r), 0);
                }
                let finish = listener(MusicScene::Finish, &r);
                for _ in 0..225 {
                    c.sync(finish);
                    for _ in 0..1000 {
                        c.sample();
                    }
                }
                assert_eq!(c.sample(), [0.; 2]);
                assert!(c.audible.is_empty());
                c.sync(0);
            });
        }
    }
}
