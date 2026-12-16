//! Die beiden MP3-Dateien werden vor dem Öffnen des Ausgabestreams dekodiert.
//! Der Audiothread benötigt weder Dateizugriffe noch neue Speicherblöcke.
use symphonia::core::errors::Error;

const TRACKS: [&[u8]; 2] = [
    include_bytes!("../../assets/hundertvierzig-1.mp3"),
    include_bytes!("../../assets/hundertvierzig-2.mp3"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Scene {
    Menu,
    Countdown,
    Race,
    Finish,
    Pause,
}

struct Track {
    audio: Vec<[i16; 2]>,
    rate: f64,
    scale: f32,
}
impl Track {
    fn decode(bytes: &'static [u8]) -> Result<Self, Error> {
        let (audio, rate) = super::mp3::decode(bytes)?;
        let energy: f64 = audio.iter().flatten().map(|&x| (x as f64).powi(2)).sum();
        if audio.len() < (rate * 30.) as usize {
            return Err(Error::DecodeError("Titel unvollständig"));
        }
        let rms = (energy / (2. * audio.len() as f64)).sqrt() as f32;
        // Beide Fassungen mit gleichem mittlerem Pegel einmischen.
        Ok(Self {
            audio,
            rate,
            scale: 0.038 / rms.max(2000.),
        })
    }
    fn frame(&self, at: f64) -> [f32; 2] {
        let i = at as usize;
        let t = at.fract() as f32;
        let a = self.audio[i];
        let b = self.audio[i + 1];
        std::array::from_fn(|j| (a[j] as f32 * (1. - t) + b[j] as f32 * t) * self.scale)
    }
}

#[derive(Default, Clone, Copy)]
struct Voice {
    index: usize,
    pos: f64,
    gain: f32,
}
pub struct Music {
    tracks: [Track; 2],
    dt: f64,
    playing: Voice,
    tail: Voice,
    selected: u8,
    scene: Scene,
    target: f32,
}
impl Music {
    pub fn new(rate: u32) -> Result<Self, Error> {
        Ok(Self {
            tracks: [Track::decode(TRACKS[0])?, Track::decode(TRACKS[1])?],
            dt: 1. / rate as f64,
            playing: Voice::default(),
            tail: Voice::default(),
            selected: 0,
            scene: Scene::Menu,
            target: 0.,
        })
    }

    pub fn sync(&mut self, control: u32) {
        let [selected, area, timing, _] = control.to_le_bytes();
        let scene = match area {
            1 => Scene::Countdown,
            2 => Scene::Race,
            3 => Scene::Finish,
            4 => Scene::Pause,
            _ => Scene::Menu,
        };
        let entering =
            scene == Scene::Countdown && !matches!(self.scene, Scene::Countdown | Scene::Pause);
        if selected != self.selected || entering {
            self.tail = self.playing;
            self.playing = Voice::default();
            if selected != 0 {
                let index = usize::from(selected - 1);
                // Der erste volle Schlag folgt auf die drei Starttöne.
                let start = match scene {
                    Scene::Countdown => [5., 2.][index],
                    Scene::Race => [8., 5.][index],
                    _ => [8., 25.][index],
                };
                self.playing = Voice {
                    index,
                    pos: start * self.tracks[index].rate,
                    gain: 0.,
                };
            }
        }
        self.selected = selected;
        self.scene = scene;
        self.target = if selected == 0 {
            0.
        } else {
            match scene {
                Scene::Menu => 0.62,
                Scene::Countdown => 0.58,
                Scene::Race if timing != 0 => 0.33,
                Scene::Race => 1.,
                Scene::Finish => 0.72,
                Scene::Pause => 0.,
            }
        };
    }

    pub fn sample(&mut self) -> [f32; 2] {
        let mut out = [0., 0.];
        let step = self.dt as f32 * 3.6;
        for (voice, target) in [(&mut self.playing, self.target), (&mut self.tail, 0.)] {
            voice.gain += (target - voice.gain).clamp(-step, step);
            if voice.gain <= 0. {
                continue;
            }
            let track = &self.tracks[voice.index];
            let jump = [8., 25.][voice.index] * track.rate;
            let end = (track.audio.len() - 2) as f64;
            let blend = track.rate * 1.6;
            // Die Ausblendung mit einem vollen Abschnitt des Titels überlappen.
            let mut sample = track.frame(voice.pos);
            if voice.pos > end - blend {
                let time = voice.pos - (end - blend);
                let next = track.frame(jump + time);
                let w = (time / blend) as f32;
                for (s, n) in sample.iter_mut().zip(next) {
                    *s += w * (n - *s);
                }
            }
            voice.pos += track.rate * self.dt;
            if voice.pos >= end {
                voice.pos = jump + blend + (voice.pos - end);
            }
            for (s, n) in out.iter_mut().zip(sample) {
                *s += voice.gain * n;
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_tracks_loop_switch_and_pause() {
        let mut m = Music::new(48000).unwrap();
        for n in [2, 1] {
            m.sync(u32::from_le_bytes([n, Scene::Countdown as u8, 0, 0]));
            let track = &m.tracks[m.playing.index];
            let seconds = track.audio.len() as f64 / track.rate;
            assert!((136. ..141.).contains(&seconds));
            let end = track.audio.len() as f64;
            let rate = track.rate;
            m.sync(u32::from_le_bytes([n, Scene::Race as u8, 0, 0]));
            let energy: f32 = (0..192000).map(|_| m.sample()[0].powi(2)).sum();
            assert!(energy > 2.);
            m.playing.pos = end - rate;
            for _ in 0..96000 {
                assert!(m.sample().iter().all(|v| v.abs() < 0.8));
            }
            assert!(m.playing.pos < rate * 30.);
            m.sync(u32::from_le_bytes([n, Scene::Pause as u8, 0, 0]));
            for _ in 0..20000 {
                m.sample();
            }
            let pos = m.playing.pos;
            assert_eq!(m.sample(), [0.; 2]);
            assert_eq!(m.playing.pos, pos);
        }
        m.sync(0);
        assert_eq!(m.sample(), [0.; 2]);
    }
}
