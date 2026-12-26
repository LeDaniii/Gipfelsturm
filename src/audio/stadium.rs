//! Die Lautsprecher der Slalomrennen stehen im Ziel. Der Titel bleibt im Takt,
//! während sich Pegel, Luftdämpfung und Richtung mit dem Fahrer ändern.
use super::MusicScene;
use crate::{course::Track, race::blend};
use std::f32::consts::TAU;

// Ort und Position kommen gemeinsam aus der laufenden Fahrt. Der Audiothread
// hat keine eigene Streckenauswahl.
pub(super) type Position = (Track, f32, f32);

pub(super) struct Approach {
    pub slope: f32,
    pub stands: f32,
    pub finale: f32,
    pub crowd: f32,
    reflection: f32,
}

// Hinter Rücken und Steilhängen öffnet sich die Sicht auf die Tribünen
// unterschiedlich früh. Auf der Planai gilt weiter die eigene Mischung.
pub(super) fn approach(track: Track, s: f32) -> Option<Approach> {
    // Freier Blick ins Tal, Einfahrt zum Zielhang, Publikumspegel und Echo.
    let (open, entry, crowd, reflection) = match track {
        Track::Ganslern => (340., 426., 0.135, 0.82), // Stadl-Kurve, Talei
        Track::Campiglio => (243., 351., 0.144, 0.98), // Miramonti
        Track::Levi => (320., 459., 0.112, 0.53),     // offener Black-Steilhang
        Track::Adelboden => (324., 391., 0.149, 0.91), // Giisbrunni
        Track::WengenSlalom => (402., 506., 0.121, 0.73), // Geländeschulter
        Track::Flachau => (430., 524., 0.153, 0.87),  // unterer Rücken, Zielkurve
        _ => return None,
    };
    let end = track.info().length;
    Some(Approach {
        slope: blend(open - 115., entry + 15., s),
        stands: blend(entry, end - 38., s),
        finale: blend(end - 110., end - 34., s),
        crowd,
        reflection,
    })
}

// Erst die seitlichen Ränge, dann die volle Lautstärke der Zielarena.
// Die letzten drei Tore beider Kurssetzungen liegen schon im Maximum.
pub(super) fn final_gates(s: f32) -> f32 {
    0.35 * blend(454., 534., s) + 0.65 * blend(505., 566., s)
}

// Sprecher und Musik kommen aus denselben Boxen über den Tribünen.
pub(super) fn speaker_pan(x: f32, slope: f32, stands: f32) -> f32 {
    (x / 20.).clamp(-0.54, 0.54) * (0.09 * slope + 0.39 * stands)
}

// −4,5 dB auf der Planai für Zielmusik, Tribünen und Sprecher.
pub(super) const PLANAI_GAIN: f32 = 0.595_662_1;
const FINAL_GAIN: f32 = 1.90;

fn filter(hz: f32, rate: f32) -> f32 {
    1. - (-TAU * hz / rate).exp()
}

pub(super) struct Stadium {
    rate: f32,
    slew: f32,
    active: bool,
    wet: f32,
    current: [f32; 5],
    target: [f32; 5],
    finish: Option<f32>,
    hold: f32,
    direct: [f32; 2],
    reflected: f32,
    wall_filter: f32,
    echoes: Vec<f32>,
    taps: [[usize; 3]; 2],
    cursor: usize,
    valid: usize,
}

impl Stadium {
    pub fn new(rate: f32) -> Self {
        // Verschiedene Umwege über Tribünen, Zielhaus und Gegenhang.
        // Ein gemeinsamer Ring pro Anlage, keine Allokation im Audiothread.
        let taps = [[0.037, 0.096, 0.174], [0.049, 0.079, 0.203]]
            .map(|side| side.map(|s| (s * rate).round().max(1.) as usize));
        Self {
            rate,
            slew: filter(4., rate),
            active: false,
            wet: 0.,
            current: [0.; 5],
            target: [0.; 5],
            finish: None,
            hold: 1.45,
            direct: [0.; 2],
            reflected: 0.,
            wall_filter: filter(2450., rate),
            echoes: vec![0.; taps[1][2] + 1],
            taps,
            cursor: 0,
            valid: 0,
        }
    }

    pub fn silence(&mut self) {
        self.wet = if self.active { 1. } else { 0. };
        self.valid = 0;
        self.direct = [0.; 2];
        self.reflected = 0.;
    }

    pub fn sync(&mut self, position: Option<Position>, scene: MusicScene, reset: bool) {
        // Beim Pausieren die Anlage mitsamt der Musik ausblenden. Ein Wechsel
        // auf den ungedämpften Menüton würde das Lied oben kurz aufdrehen.
        if scene == MusicScene::Pause {
            return;
        }
        let Some((track, s, x)) = position else {
            self.active = false;
            self.finish = None;
            return;
        };
        let progress = (s / track.info().length).clamp(0., 1.);
        let (slope, stands, gain, hz, reflections) = if let Some(a) = approach(track, s) {
            self.hold = 2.85;
            let gain = 0.14 + 0.35 * progress + 0.42 * a.slope + 0.54 * a.stands + 0.48 * a.finale;
            let hz = 380. + 1040. * progress + 2090. * a.slope + 5500. * a.stands;
            (
                a.slope,
                a.stands,
                gain,
                hz,
                a.reflection * (0.58 + 0.42 * a.stands),
            )
        } else {
            self.hold = 1.45;
            // Die Musik ist vom Starthaus aus als ferner Puls zu hören. Bis
            // zum Rücken öffnet sich die Anlage, der Jubel bleibt unten.
            let upper = blend(0., 126., s);
            let slope = blend(212., 528., s);
            let stands = blend(451., track.info().length, s);
            let gain = PLANAI_GAIN
                * (0.42 + 0.50 * progress + 0.48 * upper + 0.16 * slope + 0.39 * stands)
                * (1. + (FINAL_GAIN - 1.) * final_gates(s));
            let hz = 540. + 1180. * upper + 850. * progress + 1250. * slope + 5470. * stands;
            (slope, stands, gain, hz, 0.58 + 0.42 * stands)
        };
        let width = 0.08 + 0.21 * progress + 0.37 * stands;
        let pan = speaker_pan(x, slope, stands);
        self.target = [gain, filter(hz, self.rate), width, pan, reflections];
        if !self.active {
            self.silence();
            self.current = self.target;
        } else if reset {
            // Der alte Titel blendet noch aus, seine Echos dürfen aber
            // nicht mit auf die neue Startposition wandern.
            self.valid = 0;
        }
        self.active = true;
        self.finish = (scene == MusicScene::Finish).then_some(self.finish.unwrap_or(0.));
    }

    pub fn sample(&mut self, input: [f32; 2]) -> [f32; 2] {
        if !self.active && self.wet == 0. {
            return input;
        }
        // Kurze Überblendung bei Menüwechseln, getrennt von den Reglern.
        let step = 12. / self.rate;
        self.wet = (self.wet + if self.active { step } else { -step }).clamp(0., 1.);
        for (now, goal) in self.current.iter_mut().zip(self.target) {
            *now += self.slew * (goal - *now);
        }
        let [mut gain, cutoff, width, pan, send] = self.current;
        if let Some(t) = &mut self.finish {
            // Im Ergebnis gilt wieder der bisherige, ruhige Pegel.
            gain *= 1. - (1. - 0.44 / FINAL_GAIN) * blend(self.hold, 5., *t);
            *t = (*t + self.rate.recip()).min(5.);
        }
        for (low, v) in self.direct.iter_mut().zip(input) {
            *low += cutoff * (v - *low);
        }
        let mono = 0.5 * (self.direct[0] + self.direct[1]);
        self.reflected += self.wall_filter * (mono - self.reflected);
        self.echoes[self.cursor] = self.reflected;
        let n = self.echoes.len();
        let echo = |dt| {
            if dt > self.valid {
                0.
            } else {
                let pos = self.cursor + n - dt;
                self.echoes[if pos >= n { pos - n } else { pos }]
            }
        };
        let output = std::array::from_fn(|i| {
            let [a, b, c] = self.taps[i];
            let wall = 0.21 * echo(a) + 0.13 * echo(b) + 0.075 * echo(c);
            let direct = mono + width * (self.direct[i] - mono);
            let side = if i == 0 { 1. - pan } else { 1. + pan };
            let speaker = gain * (side * direct + send * wall);
            input[i] + self.wet * (speaker - input[i])
        });
        self.valid = (self.valid + 1).min(n);
        self.cursor = if self.cursor + 1 == n {
            0
        } else {
            self.cursor + 1
        };
        output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use MusicScene::*;

    #[test]
    fn both_planai_courses_reach_full_volume_before_the_last_three_turns() {
        let track = crate::course::Track::Schladming;
        for gates in [track.info().gates, crate::slalom::second(track)] {
            let at = |i: usize| final_gates(gates[gates.len() - i].s);
            assert_eq!(at(18), 0.);
            assert!(at(12) < at(8) && at(8) < at(5));
            assert!(at(5) > 0.85);
            assert_eq!(at(3), 1.);
            assert_eq!(at(1), 1.);
        }
    }

    #[test]
    fn planai_music_reaches_the_upper_slope_without_the_old_peak() {
        let mut pa = Stadium::new(48000.);
        let mut level = |s| {
            pa.sync(Some((Track::Schladming, s, 0.)), Race, false);
            pa.target
        };
        let start = level(0.);
        let upper = level(58.);
        let ridge = level(126.);
        let end = level(596.);
        assert!(start[0] > 0.24 && upper[0] > 0.38 && ridge[0] > 0.59);
        assert!(start[1] < upper[1] && upper[1] < ridge[1] && ridge[1] < end[1]);
        assert!((end[0] / (1.95 * FINAL_GAIN) - PLANAI_GAIN).abs() < 0.0001);
    }

    #[test]
    fn each_slalom_has_a_spatial_pa_with_both_sides_open_at_the_last_gates() {
        for track in crate::course::SLALOMS {
            if track == Track::Schladming {
                continue;
            }
            let end = track.info().length;
            let mut pa = Stadium::new(24000.);
            let mut at = |s, x| {
                pa.sync(Some((track, s, x)), Race, false);
                pa.target
            };
            let top = at(0., 0.);
            let opening = at(end - 140., 0.);
            let left = at(end - 30., -6.);
            let right = at(end - 30., 6.);
            for i in 0..3 {
                assert!(
                    top[i] < opening[i] && opening[i] < right[i],
                    "{track:?} {i}"
                );
            }
            assert!(left[3] < 0. && right[3] == -left[3]);
            assert_eq!(approach(track, end - 30.).unwrap().finale, 1.);
            pa.sync(Some((track, end + 16., 0.)), Finish, false);
            assert!(pa.target[0] >= left[0]);
        }
    }

    #[test]
    fn music_rises_and_high_frequencies_arrive_at_the_stands() {
        let level = |s: f32, hz: f32| {
            let mut pa = Stadium::new(48000.);
            pa.sync(Some((Track::Schladming, s, 0.)), Race, false);
            let mut energy = 0.;
            for i in 0..24000 {
                let v = (TAU * hz * i as f32 / 48000.).sin();
                let [l, r] = pa.sample([v; 2]);
                if i >= 12000 {
                    energy += l * l + r * r;
                }
            }
            (energy / 24000.).sqrt()
        };
        let mut last = 0.;
        for s in [0., 160., 315., 405., 480., 525., 575., 596.] {
            let bass = level(s, 100.);
            assert!(bass > last, "Bei {s} m: {bass} nach {last}");
            last = bass;
        }
        let clarity = |s| level(s, 4500.) / level(s, 100.);
        assert!(clarity(596.) > 5. * clarity(0.));
    }

    #[test]
    fn speakers_follow_the_rider_and_the_echo_stays_in_the_arena() {
        for rate in [44100., 48000.] {
            let mut pa = Stadium::new(rate);
            let dry = [0.27, -0.5];
            pa.sync(None, Race, false);
            assert_eq!(pa.sample(dry), dry);
            pa.sync(Some((Track::Schladming, 590., 9.)), Race, false);
            for _ in 0..(rate * 0.1) as usize {
                pa.sample([0.; 2]);
            }
            let [l, r] = pa.sample([1.; 2]);
            assert!(r > l * 1.2);
            let [a, b, _] = pa.taps[0];
            let mut left = [0.; 2];
            let mut right = [0.; 2];
            for i in 1..b {
                let out = pa.sample([0.; 2]);
                if i == a {
                    left = out;
                }
                if i == pa.taps[1][0] {
                    right = out;
                }
            }
            assert!(left[0] > 0.01 && left[1].abs() < 0.0001);
            assert!(right[1] > 0.01 && right[0].abs() < 0.0001);
            pa.sync(Some((Track::Schladming, 0., 0.)), Countdown, true);
            for _ in 0..(rate * 0.25) as usize {
                assert!(pa.sample([0.; 2]).iter().all(|v| v.abs() < 0.0001));
            }
            pa.sync(None, Menu, false);
            for _ in 0..(rate * 0.1) as usize {
                pa.sample(dry);
            }
            assert_eq!(pa.sample(dry), dry);
        }
    }

    #[test]
    fn crossing_the_line_keeps_the_music_up_through_the_first_cheers() {
        let mut pa = Stadium::new(24000.);
        pa.sync(Some((Track::Schladming, 596., 0.)), Race, false);
        let mut hold = |seconds: f32, scene| {
            pa.sync(Some((Track::Schladming, 596., 0.)), scene, false);
            let mut level = 0.;
            for _ in 0..(24000. * seconds) as usize {
                level = pa.sample([0.1; 2])[0];
            }
            level
        };
        let before = hold(0.5, Race);
        let at_line = hold(0.25, Finish);
        let runout = hold(1., Finish);
        let result = hold(4., Finish);
        assert_eq!(before, at_line);
        assert_eq!(before, runout);
        assert!((0.4..0.5).contains(&(result * FINAL_GAIN / before)));
    }
}
