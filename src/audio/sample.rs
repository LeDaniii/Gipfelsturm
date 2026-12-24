//! Eingebettete Aufnahmen. Das Dekodieren und der Cache liegen ausschließlich
//! im Konstruktor. Abspielköpfe besitzen im Audiothread nur noch Leserechte.
use std::sync::{Arc, Mutex};

struct Clip {
    audio: Vec<[i16; 2]>,
    hz: f64,
    energy: f32,
    peak: f32,
    onset: usize,
}

impl Clip {
    fn load(bytes: &'static [u8]) -> Arc<Self> {
        type Cache = Vec<(&'static [u8], Arc<Clip>)>;
        static BANK: Mutex<Cache> = Mutex::new(Vec::new());
        let mut bank = BANK.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, clip)) = bank.iter().find(|(b, _)| std::ptr::eq(*b, bytes)) {
            return clip.clone();
        }
        let (audio, hz) = super::mp3::decode(bytes).expect("Fahrton fehlt");
        let mut energy = 0f64;
        let mut peak = 1f32;
        for &s in audio.iter().flatten() {
            energy += (s as f64).powi(2);
            peak = peak.max((s as f32).abs());
        }
        let energy = (energy / (audio.len() * 2) as f64).sqrt().max(1.) as f32;
        // Leerraum und Encoder-Vorlauf bei kurzen Schlägen überspringen.
        let onset = audio
            .iter()
            .position(|f| f.iter().any(|&v| (v as f32).abs() >= peak * 0.045))
            .unwrap_or(0)
            .saturating_sub((hz * 0.00025) as usize);
        let clip = Arc::new(Clip {
            audio,
            hz,
            energy,
            peak,
            onset,
        });
        bank.push((bytes, clip.clone()));
        clip
    }

    fn at(&self, pos: f64) -> [f32; 2] {
        let i = pos as usize;
        let frac = (pos - i as f64) as f32;
        let [a, b] = [self.audio[i], self.audio[i + 1]];
        std::array::from_fn(|ch| a[ch] as f32 + frac * (b[ch] as f32 - a[ch] as f32))
    }
}

pub(super) struct Hit {
    clip: Arc<Clip>,
    pos: f64,
    step: f64,
    ratio: f64,
}

impl Hit {
    pub fn new(data: &'static [u8], rate: f32) -> Self {
        let clip = Clip::load(data);
        Self {
            pos: clip.audio.len() as f64,
            step: 0.,
            ratio: clip.hz / rate as f64,
            clip,
        }
    }
    pub fn stop(&mut self) {
        self.pos = self.clip.audio.len() as f64;
    }
    pub fn play(&mut self, pitch: f32) {
        self.pos = self.clip.onset as f64;
        self.step = self.ratio * pitch.clamp(0.35, 2.) as f64;
    }
    pub fn next(&mut self) -> [f32; 2] {
        if self.pos >= (self.clip.audio.len() - 1) as f64 {
            return [0.; 2];
        }
        let signal = self.clip.at(self.pos);
        self.pos += self.step;
        signal.map(|v| v / self.clip.peak)
    }
}

pub(super) struct Loop {
    clip: Arc<Clip>,
    pos: f64,
    first: f64,
    end: f64,
    blend: f64,
    ratio: f64,
}

impl Loop {
    pub fn new(data: &'static [u8], rate: f32, start_fraction: f32) -> Self {
        let clip = Clip::load(data);
        // Die Dateiränder (MP3-Delay und Padding) liegen außerhalb der Schleife.
        let first = 0.070 * clip.hz;
        let end = (clip.audio.len() - 1) as f64 - first;
        let blend = (0.32 * clip.hz).min((end - first) * 0.20);
        assert!(blend > 1.);
        Self {
            pos: first + blend + (end - first - blend) * start_fraction.fract() as f64,
            first,
            end,
            blend,
            ratio: clip.hz / rate as f64,
            clip,
        }
    }

    pub fn next(&mut self, pitch: f32) -> [f32; 2] {
        let mut y = self.clip.at(self.pos);
        let into = self.pos - (self.end - self.blend);
        if into > 0. {
            // Überblendung mit konstanter Leistung, auch bei veränderlichem Tempo.
            let start = self.clip.at(self.first + into);
            let u = (into / self.blend) as f32;
            let a = (1. - u).sqrt();
            let b = u.sqrt();
            y = std::array::from_fn(|i| a * y[i] + b * start[i]);
        }
        self.pos += self.ratio * pitch.clamp(0.35, 2.) as f64;
        if self.pos >= self.end {
            self.pos -= self.end - self.first - self.blend;
        }
        y.map(|v| v / self.clip.energy)
    }
}
