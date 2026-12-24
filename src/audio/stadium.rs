//! Die Lautsprecher der Planai stehen im Ziel. Der Titel bleibt im Takt,
//! während sich Pegel, Luftdämpfung und Richtung mit dem Fahrer ändern.
use super::MusicScene;
use crate::race::blend;
use std::f32::consts::TAU;

// Erst die seitlichen Ränge, dann die volle Lautstärke der Zielarena.
// Die letzten drei Tore beider Kurssetzungen liegen schon im Maximum.
pub(super) fn final_gates(s: f32) -> f32 {
    0.35 * blend(454., 534., s) + 0.65 * blend(505., 566., s)
}

// Sprecher und Musik kommen aus denselben Boxen über den Tribünen.
pub(super) fn speaker_pan(x: f32, slope: f32, stands: f32) -> f32 {
    (x / 20.).clamp(-0.54, 0.54) * (0.09 * slope + 0.39 * stands)
}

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

    pub fn sync(&mut self, planai: Option<(f32, f32)>, scene: MusicScene, reset: bool) {
        // Beim Pausieren die Anlage mitsamt der Musik ausblenden. Ein Wechsel
        // auf den ungedämpften Menüton würde das Lied oben kurz aufdrehen.
        if scene == MusicScene::Pause {
            return;
        }
        let Some((s, x)) = planai else {
            self.active = false;
            self.finish = None;
            return;
        };
        let end = crate::schladming::INFO.length;
        let progress = (s / end).clamp(0., 1.);
        let slope = blend(212., 528., s);
        let stands = blend(451., end, s);
        // Über dem Rücken dringt nur der dumpfe Puls hinauf. Ab dem
        // Zielhang wird die Melodie klar, unten trennen sich die Boxen.
        let gain = (0.11 + 0.54 * progress + 0.43 * slope + 0.87 * stands)
            * (1. + (FINAL_GAIN - 1.) * final_gates(s));
        let hz = 340. + 850. * progress + 1650. * slope + 6450. * stands;
        let width = 0.08 + 0.21 * progress + 0.37 * stands;
        let pan = speaker_pan(x, slope, stands);
        let reflections = 0.58 + 0.42 * stands;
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
            gain *= 1. - (1. - 0.44 / FINAL_GAIN) * blend(1.45, 5., *t);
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
    fn music_rises_and_high_frequencies_arrive_at_the_stands() {
        let level = |s: f32, hz: f32| {
            let mut pa = Stadium::new(48000.);
            pa.sync(Some((s, 0.)), Race, false);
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
            pa.sync(Some((590., 9.)), Race, false);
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
            pa.sync(Some((0., 0.)), Countdown, true);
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
        pa.sync(Some((596., 0.)), Race, false);
        let mut hold = |seconds: f32, scene| {
            pa.sync(Some((596., 0.)), scene, false);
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
