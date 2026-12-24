//! Lautstärkeregler im Audiothread. Ein Schritt pro Stereobild, damit
//! beide Kanäle auch während des Verschiebens gleich weit überblenden.
pub(super) struct Levels {
    current: [f32; 3],
    target: [f32; 3],
    initialized: bool,
    duration: u32,
    remaining: u32,
}

impl Levels {
    pub fn new(rate: f32) -> Self {
        Self {
            current: [1.; 3],
            target: [1.; 3],
            initialized: false,
            duration: (rate * 0.012).ceil() as u32,
            remaining: 0,
        }
    }

    pub fn sync(&mut self, attenuation: u32) {
        let [master, music, effects, _] = attenuation.to_le_bytes();
        let target = [master, music, effects].map(|v| (100 - v) as f32 / 100.);
        if !self.initialized {
            // Gespeicherte Einstellungen gelten ab dem ersten Sample.
            self.initialized = true;
            self.current = target;
        } else if target != self.target {
            self.remaining = self.duration;
        }
        self.target = target;
    }

    pub fn advance(&mut self) {
        if self.remaining == 0 {
            return;
        }
        if self.remaining == 1 {
            self.current = self.target;
        } else {
            let step = (self.remaining as f32).recip();
            for (gain, target) in self.current.iter_mut().zip(self.target) {
                *gain += (target - *gain) * step;
            }
        }
        self.remaining -= 1;
    }

    pub fn effects_gain(&self) -> f32 {
        self.current[2]
    }

    // Spitzen aus Jubel, PA und Stangenschlag gemeinsam abfangen. Beide
    // Kanäle behalten ihr Verhältnis, die Ortung bleibt auch im Ziel stabil.
    pub fn stadium_mix(&self, score: [f32; 2], effects: [f32; 2]) -> [f32; 2] {
        let [master, music_gain, effects_gain] = self.current;
        let mix: [f32; 2] =
            std::array::from_fn(|i| music_gain * score[i] + effects_gain * effects[i]);
        let peak = mix[0].abs().max(mix[1].abs());
        let gain = if peak > 0.62 {
            let excess = (peak - 0.62) / 0.26;
            (0.62 + 0.26 * excess / (1. + excess * excess).sqrt()) / peak
        } else {
            1.
        };
        mix.map(|v| master * gain * v)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Audio, Cue, Mixer, Rider};

    #[test]
    fn planai_peaks_keep_their_direction_and_respect_all_three_sliders() {
        let audio = Audio::offline();
        let mix = |master, song, fx, v| {
            audio.set_volumes(master, song, fx);
            let mut mixer = Mixer::new(48000.);
            mixer.sync(&audio.controls);
            mixer.levels.stadium_mix([v, -0.5 * v], [v, -0.5 * v])
        };
        assert_eq!(mix(100, 100, 100, 0.25), [0.5, -0.25]);
        assert_eq!(mix(100, 0, 100, 0.25), [0.25, -0.125]);
        assert_eq!(mix(100, 100, 0, 0.25), [0.25, -0.125]);
        let loud = mix(100, 100, 100, 0.71);
        assert!(loud[0] > 0.8 && loud[0] < 0.88);
        assert_eq!(loud[1], -0.5 * loud[0]);
        assert_eq!(mix(50, 100, 100, 0.71), loud.map(|x| 0.5 * x));
        assert_eq!(mix(0, 100, 100, 0.71), [0.; 2]);
    }

    #[test]
    fn music_and_effects_have_independent_levels_before_master() {
        let audio = Audio::offline();
        for (master, music, effects, expected) in [
            (100, 100, 100, 0.75),
            (100, 0, 100, 0.5),
            (100, 100, 0, 0.25),
            (50, 100, 50, 0.25),
            (0, 100, 100, 0.),
            (255, 101, 150, 0.75),
        ] {
            audio.set_volumes(master, music, effects);
            let mut mixer = Mixer::new(48000.);
            mixer.sync(&audio.controls);
            assert_eq!(
                mixer.levels.stadium_mix([0.125; 2], [0.25; 2]),
                [0.5 * expected; 2]
            );
        }
    }

    #[test]
    fn offline_recording_obeys_effects_and_master_even_for_the_first_hit() {
        let render = |volumes: Option<[u8; 3]>| {
            let audio = Audio::offline();
            if let Some([master, music, effects]) = volumes {
                audio.set_volumes(master, music, effects);
            }
            audio.slalom_hit(-1., 1., 0.9, 17., 0.);
            audio.play(Cue::Tick);
            let mut samples = Vec::new();
            Audio::record_effects()(&audio, &mut samples);
            samples
        };
        let normal = render(None);
        assert!(normal.iter().any(|&v| v != 0));
        assert_eq!(normal, render(Some([100, 0, 100])));
        for levels in [[0, 100, 100], [100, 100, 0]] {
            assert!(render(Some(levels)).iter().all(|&v| v == 0));
        }
    }

    #[test]
    fn changing_levels_takes_twelve_ms_and_never_overrides_mute() {
        let mut audio = Audio::offline();
        let mut mixer = Mixer::new(48000.);
        mixer.sync(&audio.controls);
        audio.set_volumes(100, 0, 100);
        for block in 0..9 {
            mixer.sync(&audio.controls);
            for _ in 0..64 {
                mixer.sample();
            }
            let value = mixer.levels.stadium_mix([0.5; 2], [0.; 2])[0];
            assert!((value - 0.5 * (8 - block) as f32 / 9.).abs() < 0.0001);
        }
        assert_eq!(mixer.levels.stadium_mix([0.5; 2], [0.; 2])[0], 0.);
        audio.update(false, &Rider::default(), true);
        audio.set_volumes(100, 100, 100);
        mixer.sync(&audio.controls);
        for _ in 0..640 {
            mixer.sample();
        }
        audio.play(Cue::Go);
        mixer.sync(&audio.controls);
        assert_eq!(mixer.levels.stadium_mix([0.5; 2], [0.; 2])[0], 0.5);
        assert!((0..400).all(|_| mixer.sample() == [0.; 2]));
    }
}
