//! Die Aufnahmen enthalten bereits das Echo der gegenüberliegenden Ränge.
//! Abstand, Richtung und Durchsagen folgen der Zielanlage des aktuellen Laufs.
use super::mp3;
use crate::{course::Track, race::blend};
use symphonia::core::errors::Error;

struct Call {
    audio: Vec<[i16; 2]>,
    rate: f64,
    scale: f32,
}

impl Call {
    fn decode(bytes: &'static [u8], start: f64) -> Result<Self, Error> {
        let (mut audio, rate) = mp3::decode(bytes)?;
        let offset = (start * rate) as usize;
        if audio.len() < offset + 2 {
            return Err(Error::DecodeError("Ansage unvollständig"));
        }
        audio.drain(..offset);
        let power = audio
            .iter()
            .flatten()
            .map(|&v| (v as f64).powi(2))
            .sum::<f64>();
        let rms = (power / (2 * audio.len()) as f64).sqrt() as f32;
        Ok(Self {
            audio,
            rate,
            scale: 1. / rms.max(780.),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Line {
    Ready,
    YourTurn,
    StandUp,
    Hopp,
    Run,
    Noise,
}

// Zeit zum Sprechen vor der nächsten Passage lassen, auch auf der Abfahrt.
// Die drei Rufe mit Ortsnamen bleiben der Planai vorbehalten.
fn cue(track: Track, s: f32, finish: bool, lap: usize) -> Option<(u8, Line, f32)> {
    use Line::*;
    let even = lap.is_multiple_of(2);
    if track == Track::Schladming {
        return if finish {
            Some((4, if even { Noise } else { Run }, 0.19))
        } else if s >= 514. {
            Some((3, Hopp, 0.137))
        } else if s >= 431. {
            Some((2, if even { StandUp } else { Noise }, 0.106))
        } else if s >= 328. {
            Some((1, if even { Ready } else { YourTurn }, 0.066))
        } else {
            None
        };
    }
    let german = matches!(
        track,
        Track::Streif
            | Track::Lauberhorn
            | Track::Kandahar
            | Track::Corviglia
            | Track::Zauchensee
            | Track::Ganslern
            | Track::Adelboden
            | Track::WengenSlalom
            | Track::Flachau
    );
    let remaining = track.info().length - s;
    let (outer, inner) = if track.is_slalom() {
        (155., 72.)
    } else {
        (285., 138.)
    };
    if finish {
        german.then_some((4, Run, 0.104))
    } else if remaining <= inner {
        Some((3, Hopp, 0.083))
    } else if remaining <= outer && german && (lap + track as usize).is_multiple_of(2) {
        Some((2, YourTurn, 0.051))
    } else {
        None
    }
}

pub(super) struct Announcer {
    calls: [Call; 6],
    stage: u8,
    slot: Line,
    pos: f64,
    dt: f64,
    level: f32,
    low: [f32; 2],
    cutoff: f32,
    pan: f32,
    target_pan: f32,
    airing: bool,
    playing: bool,
    duck: f32,
    reply: bool,
}

impl Announcer {
    pub fn new(rate: f32) -> Result<Self, Error> {
        Ok(Self {
            calls: [
                Call::decode(include_bytes!("../../assets/planai/bereit.mp3"), 0.)?,
                // Schnitt in der Pause vor „Jetzt seid ihr dran!“ – passt zu allen Fahrern.
                Call::decode(include_bytes!("../../assets/planai/zielhang.mp3"), 1.63)?,
                Call::decode(include_bytes!("../../assets/planai/aufstehen.mp3"), 0.)?,
                Call::decode(include_bytes!("../../assets/planai/hopp.mp3"), 0.)?,
                Call::decode(include_bytes!("../../assets/planai/lauf.mp3"), 0.)?,
                Call::decode(include_bytes!("../../assets/planai/ziel.mp3"), 0.)?,
            ],
            stage: 0,
            slot: Line::Ready,
            pos: 0.,
            dt: 1. / rate as f64,
            level: 0.,
            low: [0.; 2],
            cutoff: 0.,
            pan: 0.,
            target_pan: 0.,
            airing: false,
            playing: false,
            duck: 0.,
            reply: false,
        })
    }

    pub fn sync(&mut self, track: Track, position: Option<(f32, f32)>, finish: bool, lap: usize) {
        let Some((s, x)) = position else {
            // In der Pause die schon erreichten Ansagen merken.
            self.airing = false;
            self.reply = false;
            return;
        };
        if s < 10. {
            self.stage = 0;
            self.airing = false;
            self.reply = false;
            return;
        }
        let end = track.info().length;
        let close = blend(end - 300., end - 12., s);
        self.cutoff =
            1. - (-std::f32::consts::TAU * (1550. + 4700. * close) * self.dt as f32).exp();
        self.target_pan = super::stadium::speaker_pan(x, close, blend(end - 136., end, s));
        let Some((stage, slot, level)) = cue(track, s, finish, lap) else {
            return;
        };
        if stage <= self.stage {
            return;
        }
        self.stage = stage;
        self.slot = slot;
        self.level = level;
        self.playing = true;
        self.airing = true;
        self.low = [0.; 2];
        self.duck = 0.;
        self.pan = self.target_pan;
        self.pos = if finish {
            -0.17 * self.calls[slot as usize].rate
        } else {
            0.
        };
    }

    // Ein Impuls pro vollständig ausgespieltem Ruf.
    pub fn take_reply(&mut self) -> bool {
        std::mem::take(&mut self.reply)
    }

    pub fn sample(&mut self) -> ([f32; 2], f32) {
        if !self.playing {
            return ([0.; 2], 0.);
        }
        let call = &self.calls[self.slot as usize];
        let pos = self.pos;
        self.pos += self.dt * call.rate;
        if pos < 0. {
            return ([0.; 2], 0.);
        }
        let end = (call.audio.len() - 1) as f64;
        let remaining = (end - pos) / call.rate;
        // Die Musik tritt nur beim Sprechen zurück, nicht beim letzten Echo.
        let change = if !self.airing {
            -65.
        } else if remaining > 0.46 {
            24.
        } else {
            -2.6
        };
        self.duck = (self.duck + change * self.dt as f32).clamp(0., 1.);
        if pos >= end || (!self.airing && self.duck == 0.) {
            self.playing = false;
            self.duck = 0.;
            self.reply = self.airing;
            return ([0.; 2], 0.);
        }
        let i = pos as usize;
        let t = pos.fract() as f32;
        let fade = if self.airing { 1. } else { self.duck };
        self.pan += (self.target_pan - self.pan) * (42. * self.dt as f32).min(1.);
        let voice = std::array::from_fn(|ch| {
            let a = call.audio[i][ch] as f32;
            let b = call.audio[i + 1][ch] as f32;
            let v = (a + t * (b - a)) * call.scale * self.level;
            self.low[ch] += self.cutoff * (v - self.low[ch]);
            let x = self.low[ch];
            let gain = if ch == 0 {
                1. - self.pan
            } else {
                1. + self.pan
            };
            fade * gain * x / (1. + 2. * x * x).sqrt()
        });
        (voice, self.duck)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_planai_uses_local_names_and_every_course_has_a_final_chant() {
        for t in crate::course::ALL.into_iter().chain(crate::course::SLALOMS) {
            let end = t.info().length;
            let mut heard = false;
            for lap in [0, 1] {
                assert!(cue(t, 11., false, lap).is_none());
                for remaining in [280., 250., 150., 125., 70., 20., 0.] {
                    if let Some((_, line, _)) = cue(t, end - remaining, remaining == 0., lap) {
                        if t != Track::Schladming {
                            assert!(
                                matches!(line, Line::YourTurn | Line::Hopp | Line::Run),
                                "{t:?}"
                            );
                        }
                        heard |= line == Line::Hopp;
                    }
                }
            }
            assert!(heard, "{t:?}");
        }
    }

    #[test]
    fn speaker_moves_and_only_a_complete_call_prompts_a_reply() {
        let mut a = Announcer::new(24000.).unwrap();
        let track = Track::Streif;
        let s = track.info().length - 35.;
        a.sync(track, Some((s, -10.)), false, 1);
        assert!(a.pan < -0.15);
        a.sync(track, Some((s, 10.)), false, 1);
        for _ in 0..3000 {
            a.sample();
        }
        assert!(a.pan > 0.15 && !a.take_reply());
        for _ in 0..72000 {
            a.sample();
        }
        assert!(a.take_reply());
        assert!(!a.take_reply());
        a.sync(track, Some((s, 10.)), false, 1);
        assert!(!a.playing);
    }

    #[test]
    fn spoken_once_per_section_with_a_gap_at_the_line() {
        let mut a = Announcer::new(48000.).unwrap();
        let energy = |a: &mut Announcer, n| (0..n).map(|_| a.sample().0[0].powi(2)).sum::<f32>();
        for lap in [1, 2] {
            a.sync(Track::Schladming, Some((0., 0.)), false, lap);
            a.sync(Track::Schladming, Some((315., 0.)), false, lap);
            assert_eq!(energy(&mut a, 4800), 0.);
            for s in [330., 440., 515.] {
                a.sync(Track::Schladming, Some((s, 0.)), false, lap);
                assert!(energy(&mut a, 192000) > 1.);
                a.sync(Track::Schladming, Some((s + 1., 0.)), false, lap);
                assert_eq!(energy(&mut a, 2400), 0.);
            }
            a.sync(Track::Schladming, Some((586., 0.)), false, lap);
            assert_eq!(energy(&mut a, 4800), 0.);
            a.sync(Track::Schladming, Some((596., 0.)), true, lap);
            assert_eq!(energy(&mut a, 6000), 0.);
            assert!(energy(&mut a, 192000) > 10.);
            a.sync(Track::Schladming, Some((610., 0.)), true, lap);
            assert_eq!(energy(&mut a, 4800), 0.);
        }
    }

    #[test]
    fn pausing_interrupts_the_call_without_repeating_it() {
        let mut a = Announcer::new(44100.).unwrap();
        a.sync(Track::Schladming, Some((440., 0.)), false, 1);
        for _ in 0..8000 {
            a.sample();
        }
        a.sync(Track::Schladming, None, false, 1);
        for _ in 0..900 {
            a.sample();
        }
        assert_eq!(a.sample(), ([0.; 2], 0.));
        assert!(!a.take_reply());
        a.sync(Track::Schladming, Some((445., 0.)), false, 1);
        assert!(!a.playing);
    }
}
