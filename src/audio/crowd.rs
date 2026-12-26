//! Ortsfeste Zuschauer. Das Bild liefert nur den Zustand der eigenen Fahrt.
//! Im Audiothread laufen alle Gruppen mit eigener Abspielposition weiter.
use super::{mp3, stadium, MusicScene};
use crate::{
    audience::{self, Group},
    course::{self, Track},
    race::{blend, half_width, Rider},
};
use std::f32::consts::TAU;
use symphonia::core::errors::Error;

const START: u8 = 1;
const RUN: u8 = 2;
const FINISH: u8 = 3;
// Sport und Strecke sind threadlokal. Neben zwei Modusbits und fünf
// Streckenbits bleibt das oberste Bit für die Schiabfahrt.
const DOWNHILL_SKI: u8 = 1 << 7;
const _: () = assert!(course::TRACK_COUNT <= 32);

fn track_id(tag: u8) -> u8 {
    (tag & !DOWNHILL_SKI) >> 2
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
    let sport = if crate::race::streif::active_ski() {
        DOWNHILL_SKI
    } else {
        0
    };
    u64::from_le_bytes([
        mode | ((course::active() as u8) << 2) | sport,
        a,
        b,
        x,
        y,
        (r.speed * 5.).round() as u8,
        (r.vx * 5.).round() as i8 as u8,
        (half_width(r.s) * 10.).round() as u8,
    ])
}

// Für die Stadionlautsprecher dieselbe Momentaufnahme wie für die Tribünen
// verwenden. Der Audiothread hat keine eigene aktive Strecke.
pub(super) fn stadium_position(word: u64) -> Option<stadium::Position> {
    let [tag, a, b, x, y, ..] = word.to_le_bytes();
    let track = Track::from_id(track_id(tag))?;
    (tag & 3 != 0 && track.is_slalom()).then(|| {
        (
            track,
            u16::from_le_bytes([a, b]) as f32 * 0.1,
            i16::from_le_bytes([x, y]) as f32 * 0.01,
        )
    })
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
        // Fahrt in Richtung der Gruppe verschiebt die Tonhöhe.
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
    fn begin(group: Group, seed: usize, spatial: Spatial, sounds: &Sounds) -> Self {
        let stadium = if group.stand {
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

    fn sample(&mut self, sounds: &Sounds, dt: f64, alpha: f32, bells: bool) -> f32 {
        self.current.approach(self.goal, alpha);
        let tick = dt * self.current.pitch as f64;
        let crowd = if self.stadium {
            &sounds.applause
        } else {
            &sounds.fans
        };
        let mut dry = 0.039 * crowd.sample(&mut self.human, tick);
        if bells {
            let (clip, gain) = if self.single {
                (&sounds.bell, 0.016)
            } else {
                (&sounds.alpine, 0.022)
            };
            dry += gain * clip.sample(&mut self.metal, tick * self.timbre);
        }
        self.low += self.current.filter * (dry - self.low);
        self.low
    }
}

// Das Tal liefert zunächst nur einen schmalen, dumpfen Fernklang.
// Vor der Linie öffnen sich beide Tribünen und einzelne Rufe lösen sich ab.
struct Stands {
    bed: super::sample::Loop,
    current: Spatial,
    goal: Spatial,
    width: f32,
    target_width: f32,
    fans: [f64; 2],
    applause: f64,
    low: [f32; 2],
    reply_age: f32,
}

impl Stands {
    fn new(rate: f32, clips: &Sounds) -> Self {
        Self {
            bed: super::sample::Loop::new(
                include_bytes!("../../assets/ton/tribuene.mp3"),
                rate,
                0.12,
            ),
            current: Spatial::default(),
            goal: Spatial::default(),
            width: 0.,
            target_width: 0.,
            fans: [2.41 * clips.fans.rate, 13.72 * clips.fans.rate],
            applause: 6.83 * clips.applause.rate,
            low: [0.; 2],
            reply_age: 2.,
        }
    }

    // Die Sicht auf den Zielhang öffnet sich auf der Abfahrt früher.
    // Auf der Planai ist die Tribüne schon vom Starthaus aus zu hören.
    fn approach(&mut self, track: Track, s: f32, x: f32, speed: f32, dt: f32) -> f32 {
        let end = track.info().length;
        let (progress, arena, finale, gain, local) = if track == Track::Schladming {
            let progress = (s / end).min(1.);
            let arena = blend(330., 590., s);
            let finale = super::stadium::final_gates(s);
            let gain = (0.006 + progress * (0.020 + 0.031 * progress) + 0.023 * arena)
                * (1. + 0.12 * arena + 0.90 * finale);
            let local = 0.23 + 0.38 * progress + 0.33 * arena + 0.42 * finale;
            (progress, arena, finale, gain, local)
        } else if let Some(a) = stadium::approach(track, s) {
            let gain = 0.004 + a.crowd * (0.21 * a.slope + 0.35 * a.stands + 0.44 * a.finale);
            let local = 0.38 + 0.26 * a.slope + 0.27 * a.stands + 0.30 * a.finale;
            (a.slope, a.stands, a.finale, gain, local)
        } else {
            let span = 715.;
            let progress = blend(end - span, end, s);
            let arena = blend(end - span * 0.49, end - span * 0.12, s);
            let finale = blend(end - span * 0.24, end - span * 0.044, s);
            let peak = match track {
                Track::Streif => 0.132,
                Track::Lauberhorn => 0.116,
                t if t.floodlit() => 0.120,
                _ => 0.085,
            };
            let gain = peak * (0.17 * progress + 0.38 * arena + 0.45 * finale);
            (progress, arena, finale, gain, 1. + 0.23 * finale)
        };
        let hz = 640. + 4700. * progress * progress + 3600. * arena;
        // Vorderste Reihe dicht am Fahrer, der Gegenhang bleibt in Stereo stehen.
        let pan = (x / 20.).clamp(-1., 1.) * (0.08 * arena + 0.13 * finale);
        self.target_width = 0.15 + 0.54 * progress + 0.31 * arena;
        self.goal = Spatial {
            level: [gain * (1. - pan), gain * (1. + pan)],
            pitch: 1. + speed / 340. * (1. - finale),
            filter: 1. - (-TAU * hz * dt).exp(),
        };
        local
    }

    fn mix(&mut self, out: &mut [f32; 2], sounds: &Sounds, dt: f64, alpha: f32) {
        if self.goal.level[0] == 0. && self.current.level[0] < 0.000001 {
            self.low = [0.; 2];
            self.current = Spatial::default();
            self.reply_age = 2.;
            return;
        }
        if self.current.pitch == 0. {
            self.current.pitch = self.goal.pitch;
            self.width = self.target_width;
        }
        self.current.approach(self.goal, alpha);
        self.width += alpha * (self.target_width - self.width);
        let tick = dt * self.current.pitch as f64;
        let stereo = self.bed.next(self.current.pitch);
        let center = 0.5 * (stereo[0] + stereo[1]);
        // Zeitversetzte Antwort der Ränge auf die letzte Silbe der Durchsage.
        let response = if self.reply_age < 2. {
            let t = self.reply_age;
            self.reply_age += dt as f32;
            blend(0., 0.32, t) * (1. - blend(0.65, 2., t))
        } else {
            0.
        };
        let clap = if response > 0. {
            response * sounds.applause.sample(&mut self.applause, tick)
        } else {
            0.
        };
        for (i, sample) in out.iter_mut().enumerate() {
            let bed = center + self.width * (stereo[i] - center);
            let shout = sounds.fans.sample(&mut self.fans[i], tick);
            let dry = self.current.level[i]
                * ((0.89 + 0.19 * response) * bed + 0.44 * self.width * shout + 0.66 * clap);
            self.low[i] += self.current.filter * (dry - self.low[i]);
            *sample += self.low[i];
        }
    }
}

pub(super) struct Crowd {
    pub(super) speaker: super::announcer::Announcer,
    clips: Sounds,
    stands: Stands,
    slalom_finish: bool,
    bells: bool,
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
            .map(|t| audience::with_finish(t, true).count())
            .max()
            .unwrap();
        let clips = Sounds {
            finish: Clip::new(include_bytes!("../../assets/zieljubel.mp3"), 0.08, 6.6)?,
            fans: Clip::new(include_bytes!("../../assets/fans.mp3"), 0.22, 23.9)?,
            applause: Clip::new(include_bytes!("../../assets/applaus.mp3"), 0.24, 17.4)?,
            alpine: Clip::new(include_bytes!("../../assets/glocken.mp3"), 54.9, 78.5)?,
            bell: Clip::new(include_bytes!("../../assets/schelle.mp3"), 6.95, 20.05)?,
        };
        Ok(Self {
            speaker: super::announcer::Announcer::new(rate)?,
            stands: Stands::new(rate, &clips),
            clips,
            slalom_finish: false,
            bells: true,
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
        let track = Track::from_id(track_id(tag)).unwrap_or_default();
        let downhill_ski = tag & DOWNHILL_SKI != 0;
        let mut groups = audience::with_finish(track, downhill_ski);
        let s = u16::from_le_bytes([a, b]) as f32 * 0.1;
        let lateral = i16::from_le_bytes([x, y]) as f32 * 0.01;
        let moving = mode == RUN
            || (mode == FINISH
                && (downhill_ski || track == Track::Streif || track.is_slalom())
                && s > track.info().length);
        let (speed, drift) = if moving {
            (v as f32 * 0.2, vx as i8 as f32 * 0.2)
        } else {
            (0., 0.)
        };
        if mode == START && self.mode != START {
            self.lap = (self.lap + 1) % 997;
        }
        if mode == FINISH && self.mode != FINISH {
            self.finish_time = 0.;
            self.cheer_gain = 0.;
            self.slalom_finish = track.is_slalom();
        }
        self.speaker.sync(
            track,
            (mode != 0).then_some((s, lateral)),
            mode == FINISH,
            self.lap,
        );
        // In St. Moritz nur die Fans einmischen. Beim Ausblenden im Menü
        // enthält das Steuerwort keine Strecke mehr.
        if mode != 0 {
            self.bells = track != Track::Corviglia;
        }
        self.mode = mode;
        let active = mode != 0 && (mode != FINISH || self.finish_time < 4.8);
        let local = if active {
            self.stands
                .approach(track, s, lateral, speed, self.dt as f32)
        } else {
            self.stands.goal.level = [0.; 2];
            self.stands.reply_age = 2.;
            1.
        };
        self.audible.clear();
        for (i, voice) in self.voices.iter_mut().enumerate() {
            let near = groups.next().filter(|g| active && (g.s - s).abs() < 106.);
            if let Some(g) = near {
                let x = (w as f32 * 0.1 + if g.stand { 4. } else { 2.1 }) * g.side - lateral;
                let mut goal = Spatial::at(g.s - s, x, speed, drift, self.dt.recip() as f32);
                goal.level = goal.level.map(|v| v * local);
                if mode == START {
                    goal.level = goal.level.map(|v| v * 0.37);
                }
                if voice.timbre == 0. {
                    *voice =
                        Voice::begin(g, i + 19 * track as usize + 7 * self.lap, goal, &self.clips);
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
            let v = voice.sample(&self.clips, self.dt, self.alpha, self.bells);
            for (value, gain) in out.iter_mut().zip(voice.current.level) {
                *value += gain * v;
                energy += gain * gain;
            }
        }
        // Mehrere dicht aufeinanderfolgende Blöcke im Ziel bleiben verständlich.
        let scale = (1. + 0.19 * (energy - 2.).max(0.)).sqrt().recip();
        let mut out = out.map(|v| v * scale);
        if self.speaker.take_reply() {
            self.stands.reply_age = 0.;
        }
        self.stands.mix(&mut out, &self.clips, self.dt, self.alpha);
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
            // Die Slalomtribünen reichen auf beiden Seiten über die Ziellinie hinaus.
            // Den Zieljubel auf die vollen Ränge legen, ohne sie wegzublenden.
            let (duck, claps, cheers) = if self.slalom_finish {
                (0.04, 0.073, 0.088)
            } else {
                (0.21, 0.044, 0.051)
            };
            for (n, x) in out.iter_mut().enumerate() {
                let mut at = (time + 0.65 + 0.13 * n as f64) * self.clips.applause.rate;
                let applause = self.clips.applause.sample(&mut at, self.dt);
                if entering {
                    *x *= fade * (1. - duck * burst);
                }
                *x += fade * burst * (claps * applause + cheers * shout);
            }
        } else if self.mode == FINISH {
            // Auch bei sehr großen Audioblöcken bleibt das Ergebnis leise,
            // bis die nächste Position vom Spiel eintrifft.
            return [0.; 2];
        }
        out
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn planai_listener_tracks_only_the_current_run_and_runout() {
        let mut r = Rider::new(-3.25);
        Track::Schladming.during(|| {
            let at =
                |scene, r: &Rider| stadium_position(listener(scene, r)).map(|(_, s, x)| (s, x));
            assert_eq!(at(MusicScene::Countdown, &r), Some((0., -3.25)));
            r.s = 317.5;
            assert_eq!(at(MusicScene::Race, &r), Some((317.5, -3.25)));
            assert_eq!(at(MusicScene::Pause, &r), None);
            assert_eq!(at(MusicScene::Menu, &r), None);
            assert_eq!(at(MusicScene::Finish, &r), None);
            r.s = course::length() + 16.;
            assert_eq!(at(MusicScene::Finish, &r), Some((r.s, -3.25)));
            r.fall = 1;
            assert_eq!(at(MusicScene::Finish, &r), None);
        });
        r.fall = 0;
        Track::Streif.during(|| {
            assert_eq!(stadium_position(listener(MusicScene::Race, &r)), None);
        });
    }

    #[test]
    fn slalom_stands_follow_the_rider_after_crossing_the_line() {
        let mut crowd = Crowd::new(24000.).unwrap();
        for track in course::SLALOMS {
            let end = track.info().length;
            let rider = Rider {
                s: end + 17.,
                speed: 13.,
                vx: 4.,
                ..Rider::new(-2.)
            };
            let packet = track.during(|| listener(MusicScene::Finish, &rider));
            let (id, s, x) = stadium_position(packet).unwrap();
            assert_eq!((id, x), (track, rider.x));
            assert!((s - rider.s).abs() < 0.051);
            crowd.sync(packet);
            assert!(
                crowd
                    .audible
                    .iter()
                    .any(|&i| (crowd.voices[i].goal.pitch - 1.).abs() > 0.01),
                "{track:?}"
            );
            assert!(crowd.stands.goal.level[0] > 0.10);
            crowd.sync(0);
        }
    }

    #[test]
    fn planai_stands_swell_then_fade_during_runout() {
        Track::Schladming.during(|| {
            let mut c = Crowd::new(24000.).unwrap();
            let mut r = Rider::new(0.);
            r.speed = 14.;
            // Jeweils 0,2 s zum Einschwingen, dann 0,5 s über beide Ohren messen.
            let mut level = |scene, s| {
                r.s = s;
                let mut power = 0.;
                for block in 0..70 {
                    c.sync(listener(scene, &r));
                    for _ in 0..240 {
                        let [l, r] = c.sample();
                        if block >= 20 {
                            power += l * l + r * r;
                        }
                    }
                }
                (power / 24000.).sqrt()
            };
            let top = level(MusicScene::Race, 15.);
            let slope = level(MusicScene::Race, 298.);
            let arena = level(MusicScene::Race, 570.);
            let finish = level(MusicScene::Finish, 601.);
            assert!(top > 0.001 && slope > top * 1.25, "{top} {slope}");
            assert!(
                arena > slope * 1.8 && finish > arena * 0.85,
                "{slope} {arena} {finish}"
            );
            for _ in 0..8 {
                level(MusicScene::Finish, 614.);
            }
            assert_eq!(level(MusicScene::Finish, 614.), 0.);
            assert!(level(MusicScene::Countdown, 0.) < top);
            assert_eq!(level(MusicScene::Pause, 0.), 0.);
        });
    }

    #[test]
    fn the_valley_opens_before_the_finish_on_all_nineteen_courses() {
        let mut crowd = Crowd::new(24000.).unwrap();
        for t in course::ALL.into_iter().chain(course::SLALOMS) {
            let end = t.info().length;
            let mut at = |s, x| {
                let r = Rider {
                    s,
                    x,
                    speed: 20.,
                    ..Rider::new(x)
                };
                let word = t.during(|| listener(MusicScene::Race, &r));
                crowd.sync(word);
                (crowd.stands.goal, crowd.stands.target_width)
            };
            let (top, narrow) = at(12., 0.);
            let (middle, _) = at(end - if t.is_slalom() { 140. } else { 295. }, 0.);
            let (left, wide) = at(end - 20., -8.);
            let (right, _) = at(end - 20., 8.);
            assert!(
                top.level[0] < middle.level[0] && middle.level[0] < left.level[0],
                "{t:?}"
            );
            assert!(
                top.filter < middle.filter && middle.filter < left.filter && narrow < wide,
                "{t:?}"
            );
            assert!(left.level[0] > left.level[1] && left.level[0] == right.level[1]);
            assert!(middle.pitch > left.pitch);
            assert!(left.level[0] > 0.08, "{t:?}");
        }
    }

    #[test]
    fn corviglia_keeps_fans_without_cowbells() {
        let mut c = Crowd::new(24000.).unwrap();
        let mut rider = Rider::new(0.);
        for track in [Track::Corviglia, Track::Kandahar, Track::Corviglia] {
            rider.s = audience::groups(track)[0].s;
            c.sync(track.during(|| listener(MusicScene::Race, &rider)));
            let metal = c.voices[0].metal;
            let human = c.voices[0].human;
            for _ in 0..2400 {
                c.sample();
            }
            assert_ne!(c.voices[0].human, human);
            assert_eq!(c.voices[0].metal == metal, track == Track::Corviglia);
        }
    }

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
    fn check_outrun_voices(c: &mut Crowd, t: Track) {
        use crate::sport::Sport;

        let base = audience::groups(t).len();
        let n = audience::OUTRUN_STANDS.len();
        assert_eq!(audience::with_finish(t, false).count(), base);
        if t.is_slalom() || t == Track::Streif {
            assert_eq!(audience::with_finish(t, true).count(), base);
            return;
        }

        assert_eq!(audience::with_finish(t, true).count(), base + n);
        assert!(c.voices.len() >= base + n);
        // Wie im Audiothread: Zum Mischen ist die Auswahl des Spiels
        // nicht mehr gesetzt. Die Momentaufnahme muss allein ausreichen.
        let word = |sport: Sport, offset| {
            t.during(|| {
                sport.during(|| {
                    let mut r = Rider::new(0.);
                    r.s = t.info().length + offset;
                    r.speed = 22.;
                    listener(MusicScene::Finish, &r)
                })
            })
        };
        c.sync(0);
        for at in [35., 60., 86.] {
            let ski = word(Sport::Schi, at);
            assert_eq!(stadium_position(ski), None);
            c.sync(ski);
            for (i, (stand, side)) in audience::OUTRUN_STANDS.into_iter().enumerate() {
                let goal = c.voices[base + i].goal;
                let [left, right] = goal.level;
                assert!((right - left) * side > 0., "{t:?} {stand}m bei {at}m");
                assert!(
                    (goal.pitch - 1.) * (stand - at) > 0.,
                    "{t:?} {stand}m bei {at}m"
                );
            }
        }
        c.sync(word(Sport::Rodel, 60.));
        assert!(c.voices[base..base + n]
            .iter()
            .all(|voice| voice.goal.level == [0.; 2]));
        c.sync(0);
    }

    #[test]
    fn every_course_has_stereo_fans_and_a_valid_finish_only() {
        let mut c = Crowd::new(44100.).unwrap();
        for t in course::ALL.into_iter().chain(course::SLALOMS) {
            check_outrun_voices(&mut c, t);
        }
        for t in course::ALL {
            t.during(|| {
                let groups = audience::groups(t);
                assert!(groups.windows(2).all(|p| p[0].s < p[1].s));
                assert!(groups[0].s < 50.);
                let end = t.info().length;
                if t == Track::Streif {
                    assert!(groups.iter().any(|g| (g.s - end).abs() < 2.));
                    for side in [-1., 1.] {
                        assert!(groups
                            .iter()
                            .any(|g| g.stand && g.side == side && (g.s - end - 70.).abs() < 12.));
                    }
                } else {
                    assert!((groups.last().unwrap().s - end).abs() < 15.);
                }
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
