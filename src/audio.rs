//! Der Audiothread mischt Musik, Zuschauer und Fahrgeräusche. Das Spiel übergibt Fahrwerte
//! und Ereignisse, damit der Audiothread nie auf das nächste Bild warten muss.

mod crowd;
mod jump;
mod mp3;
mod music;
mod nordic;
use crate::race::Rider;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
pub use music::Scene as MusicScene;
use std::f32::consts::TAU;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};
use std::sync::Arc;

// Das Geschwindigkeitsbyte deckt auch die schnellen Zielschüsse bis 162 km/h ab.
const WIND_RANGE: f32 = 45.;

#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Click,
    Tick,
    Go,
    Gate,
    Miss,
    Finish,
    RhythmGood,
    RhythmMiss,
    Pulse,
    DoublePole,
}

#[derive(Default)]
struct Controls {
    listener: AtomicU64,
    motion: AtomicU32,
    surface: AtomicU32,
    impact: AtomicU32,
    gate: AtomicU32,
    gate_impact: AtomicBool,
    plant: AtomicBool,
    skate: AtomicU32,
    events: AtomicU32,
    music: AtomicU32,
    muted: AtomicBool,
}

pub struct Audio {
    _stream: Option<Stream>,
    controls: Arc<Controls>,
    last_impact: f32,
}

impl Audio {
    pub fn offline() -> Self {
        Self {
            _stream: None,
            controls: Arc::default(),
            last_impact: 0.,
        }
    }

    // Geräusche für die 30-fps-Bildfolge ohne Audiogerät und ohne Musik.
    pub fn record_effects() -> impl FnMut(&Self, &mut Vec<i16>) {
        let mut mixer = Mixer::new(48000.);
        move |audio, samples| {
            mixer.sync(&audio.controls);
            for _ in 0..1600 {
                samples.extend(mixer.sample().map(|v| (v * 32767.).round() as i16));
            }
        }
    }

    pub fn new() -> Self {
        let controls = Arc::new(Controls::default());
        Self {
            _stream: open(controls.clone()),
            controls,
            last_impact: 0.,
        }
    }

    pub fn scene(&self, selected: u8, scene: MusicScene, rider: &Rider) {
        self.set_scene(selected, scene, crowd::listener(scene, rider), 0);
    }

    fn set_scene(&self, selected: u8, scene: MusicScene, listener: u64, timing: u8) {
        self.controls.listener.store(listener, Relaxed);
        self.controls.music.store(
            u32::from_le_bytes([selected, scene as u8, timing, 0]),
            Relaxed,
        );
    }

    pub fn play(&self, cue: Cue) {
        if !self.controls.muted.load(Relaxed) {
            self.controls.events.fetch_or(1 << cue as u32, Relaxed);
        }
    }

    pub fn gate_hit(&self, side: f32, strength: f32) {
        if self.controls.muted.load(Relaxed) || !strength.is_finite() || strength <= 0. {
            return;
        }
        let level = (strength.clamp(0., 1.) * 255.).round().max(1.) as u32;
        let pan = ((side.clamp(-1., 1.) + 1.) * 127.5).round() as u32;
        // Bei mehreren Kontakten im selben Audioblock bleibt der kräftigste hörbar.
        self.controls.gate.fetch_max((level << 8) | pan, Relaxed);
        self.controls.gate_impact.store(true, Relaxed);
    }

    pub fn plant(&self) {
        if !self.controls.muted.load(Relaxed) {
            self.controls.plant.store(true, Relaxed);
        }
    }

    pub fn skate_push(&self, side: f32, power: f32, pole: f32) {
        if self.controls.muted.load(Relaxed)
            || !side.is_finite()
            || !power.is_finite()
            || !pole.is_finite()
            || power <= 0.
        {
            return;
        }
        let level = (power.clamp(0., 1.) * 255.).round().max(1.) as u32;
        let poles = (pole.clamp(0., 1.) * 255.).round() as u32;
        let pan = ((side.clamp(-1., 1.) + 1.) * 127.5).round() as u32;
        self.controls
            .skate
            .fetch_max((level << 16) | (poles << 8) | pan, Relaxed);
    }

    pub fn update(&mut self, riding: bool, rider: &Rider, muted: bool) {
        self.controls.muted.store(muted, Relaxed);
        let motion = if riding {
            let ice = crate::race::ice(rider.s);
            let fresh = crate::weather::active().weather.at(rider.s).fresh;
            self.controls.surface.store(
                u32::from_le_bytes([
                    (ice * 255.) as u8,
                    (fresh * 255.) as u8,
                    u8::from(crate::sport::ski()),
                    0,
                ]),
                Relaxed,
            );
            let speed = (rider.speed / WIND_RANGE).clamp(0., 1.);
            let contact = (1. - 16. * rider.air).clamp(0., 1.);
            let scrape = (0.65 * rider.lean.abs() + 0.06 * rider.vx.abs() + rider.brake).min(1.);
            u32::from_le_bytes([
                (speed * 255.) as u8,
                (contact * 255.) as u8,
                (scrape * 255.) as u8,
                (127. * rider.lean + 127.) as u8,
            ])
        } else {
            0
        };
        self.controls.motion.store(motion, Relaxed);
        let gate = self.controls.gate_impact.swap(false, Relaxed);
        // Das flexible Tor bekommt seinen eigenen Klang. Echte Stürze und
        // stärkere Landungen behalten auch bei gleichzeitigem Torkontakt den Einschlag.
        let gate_only = gate && !rider.out() && rider.impact <= 0.5;
        if riding && !muted && !gate_only && rider.impact > self.last_impact + 0.06 {
            self.controls
                .impact
                .fetch_max((rider.impact * 255.) as u32, Relaxed);
        }
        self.last_impact = rider.impact;
    }
}

fn open(controls: Arc<Controls>) -> Option<Stream> {
    let device = cpal::default_host().default_output_device()?;
    let output = device.default_output_config().ok()?;
    let cfg = output.config();
    if cfg.channels == 0 || cfg.sample_rate.0 == 0 {
        return None;
    }
    let stream = match output.sample_format() {
        SampleFormat::F32 => build::<f32>,
        SampleFormat::I16 => build::<i16>,
        SampleFormat::U16 => build::<u16>,
        SampleFormat::I32 => build::<i32>,
        SampleFormat::F64 => build::<f64>,
        _ => return None,
    }(&device, &cfg, controls)?;
    stream.play().ok()?;
    Some(stream)
}

fn build<T: SizedSample + FromSample<f32>>(
    device: &Device,
    cfg: &StreamConfig,
    controls: Arc<Controls>,
) -> Option<Stream> {
    let mut mixer = Mixer::new(cfg.sample_rate.0 as f32);
    mixer.crowd = crowd::Crowd::new(cfg.sample_rate.0 as f32).ok();
    mixer.music = music::Music::new(cfg.sample_rate.0).ok();
    let channels = cfg.channels as usize;
    device
        .build_output_stream(
            cfg,
            move |data: &mut [T], _| {
                mixer.sync(&controls);
                for frame in data.chunks_exact_mut(channels) {
                    let [left, right] = mixer.sample();
                    if channels == 1 {
                        frame[0] = T::from_sample(0.5 * (left + right));
                    } else {
                        frame[0] = T::from_sample(left);
                        frame[1] = T::from_sample(right);
                        frame[2..].fill(T::EQUILIBRIUM);
                    }
                }
            },
            |_| {},
            None,
        )
        .ok()
}

// Einsatz, Frequenz und Dauer der einzelnen Glockentöne in Sekunden und Hz.
type Note = (f32, f32, f32);
const SOUNDS: [&[Note]; 10] = [
    &[(0., 820., 0.046)],
    &[(0., 523.25, 0.19)],
    &[(0., 1046.5, 0.47), (0.045, 1568., 0.31)],
    &[(0., 880., 0.16), (0.057, 1318.5, 0.21)],
    &[(0., 311.13, 0.21), (0.112, 220., 0.28)],
    &[
        (0., 523.25, 0.35),
        (0.115, 659.25, 0.34),
        (0.23, 784., 0.42),
        (0.395, 1046.5, 0.8),
        (0.41, 1318.5, 0.68),
        (0.43, 1568., 0.62),
    ],
    &[
        (0., 1870., 0.032),
        (0.011, 1046.5, 0.43),
        (0.078, 1568., 0.32),
    ],
    &[(0., 392., 0.20), (0.081, 293.66, 0.34)],
    &[(0., 84., 0.107), (0.104, 67., 0.092)],
    &[(0., 1310., 0.041), (0.019, 1820., 0.032)],
];

#[derive(Default)]
struct Noise {
    seed: u32,
    rumble: f32,
    wind: f32,
    snow: f32,
    grit: f32,
}

impl Noise {
    fn sample(&mut self, bands: [f32; 4]) -> [f32; 3] {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        let white = self.seed as i32 as f32 / i32::MAX as f32;
        self.rumble += bands[0] * (white - self.rumble);
        self.wind += bands[1] * (white - self.wind);
        self.snow += bands[2] * (white - self.snow);
        self.grit += bands[3] * (white - self.grit);
        [self.rumble, self.wind - self.rumble, self.grit - self.snow]
    }
}

struct Mixer {
    crowd: Option<crowd::Crowd>,
    music: Option<music::Music>,
    dt: f32,
    bands: [f32; 4],
    sides: [Noise; 2],
    target: [f32; 7],
    motion: [f32; 7],
    muted: bool,
    ski: bool,
    jumping: bool,
    gust_phase: f32,
    timing: f32,
    audience: f32,
    volume: f32,
    age: [f32; SOUNDS.len()],
    hit: f32,
    gate_age: f32,
    gate_strength: f32,
    gate_pan: f32,
    plant_age: f32,
    skate_age: f32,
    skate_power: f32,
    skate_pan: f32,
    skate_pole: f32,
    phase: f32,
}

impl Mixer {
    fn new(rate: f32) -> Self {
        Self {
            crowd: None,
            music: None,
            dt: rate.recip(),
            bands: [105., 540., 1100., 4700.].map(|hz| 1. - (-TAU * hz / rate).exp()),
            sides: [0x642195, 0x7d4be6].map(|seed| Noise {
                seed,
                ..Noise::default()
            }),
            target: [0.; 7],
            motion: [0.; 7],
            muted: false,
            ski: false,
            jumping: false,
            gust_phase: 0.,
            timing: 0.,
            audience: 1.,
            volume: 1.,
            age: [2.; SOUNDS.len()],
            hit: 0.,
            gate_age: 1.,
            gate_strength: 0.,
            gate_pan: 0.,
            plant_age: 1.,
            skate_age: 1.,
            skate_power: 0.,
            skate_pan: 0.,
            skate_pole: 0.,
            phase: 0.,
        }
    }

    fn sync(&mut self, controls: &Controls) {
        self.muted = controls.muted.load(Relaxed);
        if let Some(c) = &mut self.crowd {
            c.sync(controls.listener.load(Relaxed));
        }
        let music = controls.music.load(Relaxed);
        self.timing = music.to_le_bytes()[2] as f32 / 255.;
        if let Some(m) = &mut self.music {
            m.sync(music);
        }
        let events = controls.events.swap(0, Relaxed);
        for (i, age) in self.age.iter_mut().enumerate() {
            if events & (1 << i) != 0 {
                *age = 0.;
            }
        }
        self.hit = self.hit.max(controls.impact.swap(0, Relaxed) as f32 / 255.);
        let gate = controls.gate.swap(0, Relaxed);
        if gate != 0 && !self.muted {
            self.gate_age = 0.;
            self.gate_strength = (gate >> 8) as f32 / 255.;
            self.gate_pan = (gate & 255) as f32 / 127.5 - 1.;
        }
        if controls.plant.swap(false, Relaxed) && !self.muted {
            self.plant_age = 0.;
        }
        let skate = controls.skate.swap(0, Relaxed);
        if skate != 0 && !self.muted {
            self.skate_age = 0.;
            self.skate_power = (skate >> 16) as f32 / 255.;
            self.skate_pole = ((skate >> 8) & 255) as f32 / 255.;
            self.skate_pan = (skate & 255) as f32 / 127.5 - 1.;
        }
        let [speed, contact, scrape, pan] = controls.motion.load(Relaxed).to_le_bytes();
        let [ice, fresh, ski, braking] = controls.surface.load(Relaxed).to_le_bytes();
        self.ski = ski != 0;
        self.jumping = ski == 2;
        self.target = [
            speed as f32 / 255.,
            contact as f32 / 255.,
            scrape as f32 / 255.,
            pan as f32 / 127. - 1.,
            ice as f32 / 255.,
            fresh as f32 / 255.,
            braking as f32 / 255.,
        ];
    }

    fn sample(&mut self) -> [f32; 2] {
        self.volume = if self.muted {
            (self.volume - 160. * self.dt).max(0.)
        } else {
            (self.volume + 160. * self.dt).min(1.)
        };
        // Auch stumm läuft der Zieljubel aus, sonst setzt er nach M erneut ein.
        let fans = self.crowd.as_mut().map_or([0.; 2], crowd::Crowd::sample);
        if self.volume == 0. {
            self.hit = 0.;
            self.gate_age = 1.;
            self.plant_age = 1.;
            self.skate_age = 1.;
            self.age.fill(2.);
            self.motion = self.target;
            return [0.; 2];
        }
        for (value, target) in self.motion.iter_mut().zip(self.target) {
            *value += (target - *value) * (32. * self.dt).min(1.);
            if (target - *value).abs() < 0.00005 {
                *value = target;
            }
        }
        let [velocity, contact, scrape, pan, ice, fresh, braking] = self.motion;
        let speed = (velocity * (WIND_RANGE / 25.)).min(1.);
        self.phase = (self.phase + self.dt * (56. + 78. * speed)).fract();
        let vibration = (TAU * self.phase).sin();
        let runner = speed * contact;
        let mut signal = vibration * (0.009 * runner * scrape + 0.058 * self.hit);
        // In der Pause zwischen den Versuchen tritt die Tribüne zurück.
        // Ein gelungener Versuch lässt den echten Applaus kurz anschwellen.
        if self.timing > 0. || self.audience != 1. {
            let t = self.age[Cue::RhythmGood as usize];
            let cheer = if t < self.age[Cue::RhythmMiss as usize] {
                crate::race::blend(0.06, 0.21, t) * (1. - crate::race::blend(0.23, 0.85, t))
            } else {
                0.
            };
            let goal = 1. - self.timing * (0.85 - 0.77 * cheer);
            self.audience += (goal - self.audience).clamp(-5. * self.dt, 5. * self.dt);
        }
        for (i, (age, score)) in self.age.iter_mut().zip(SOUNDS).enumerate() {
            if *age >= 2. {
                continue;
            }
            let gain = match i {
                i if i == Cue::RhythmMiss as usize => 0.055,
                i if i == Cue::Pulse as usize => 0.031,
                i if i == Cue::DoublePole as usize => 0.023,
                _ => 0.085,
            };
            for &(start, frequency, duration) in score {
                let t = *age - start;
                if (0.0..duration).contains(&t) {
                    let decay = 1. - t / duration;
                    let envelope = (t * 320.).min(1.) * decay * decay;
                    let phase = TAU * frequency * t;
                    signal +=
                        gain * envelope * (phase.sin() + 0.24 * decay * (2.013 * phase).sin());
                }
            }
            *age += self.dt;
        }
        let mut out = [0.; 2];
        let score = self.music.as_mut().map_or([0.; 2], music::Music::sample);
        let release = self.age[Cue::Go as usize];
        let strike = (1. - release / 0.067).max(0.).powi(2)
            + 0.63 * (1. - (release - 0.23).abs() / 0.052).max(0.).powi(2);
        let t = self.gate_age;
        // Kurzer hohler Kunststoff-Klack, ein weicher Rückschlag und Stoff am Tor.
        let gate_envelope = if t < 0.22 { (t * 1100.).min(1.) } else { 0. };
        let rebound = if t >= 0.032 {
            (-95. * (t - 0.032)).exp() * (TAU * 940. * (t - 0.032)).sin()
        } else {
            0.
        };
        let gate_tone = gate_envelope
            * self.gate_strength
            * (0.069 * (-58. * t).exp() * (TAU * (1420. * t - 650. * t * t)).sin()
                + 0.023 * (-140. * t).exp() * (TAU * 2870. * t).sin()
                + 0.018 * rebound);
        // Wind hängt allein vom Fahrttempo ab, auch wenn beide Schi in der Luft sind.
        // Bei 45 km/h ist er schon deutlich, die Höhen nehmen bis zur Abfahrtsspitze zu.
        self.gust_phase = (self.gust_phase + self.dt * 0.31).fract();
        let flight = if self.jumping { 1. - contact } else { 0. };
        let gust = 1.
            + flight
                * (0.23 * (TAU * self.gust_phase).sin()
                    + 0.12 * (TAU * 3. * self.gust_phase).sin());
        let wind_speed = velocity * (1.60 - 0.52 * velocity) * gust * (1. + 0.18 * flight);
        let edge = if self.ski {
            (0.037 + 0.174 * scrape.powf(1.35)) * (1. + 0.2 * ice)
        } else {
            0.045 + 0.082 * scrape
        };
        let push_t = self.skate_age;
        let push_duration = 0.19 + 0.09 * self.skate_power;
        let push_envelope = (push_t * 150.).min(1.)
            * (1. - push_t / push_duration).max(0.).powi(2)
            * self.skate_power;
        // Der Stockpick setzt mit der Kante ein und klingt deutlich kürzer aus.
        let pick_envelope = if push_t < 0.105 {
            (push_t * 1400.).min(1.) * (-72. * push_t).exp() * self.skate_power * self.skate_pole
        } else {
            0.
        };
        let pick_tone = 0.014 * (TAU * 2330. * push_t).sin() + 0.008 * (TAU * 3650. * push_t).sin();
        for (i, side) in self.sides.iter_mut().enumerate() {
            let [bass, wind, grain] = side.sample(self.bands);
            let weight = if i == 0 {
                1. - 0.42 * pan
            } else {
                1. + 0.42 * pan
            };
            let air =
                wind_speed * (0.16 * bass + 0.13 * wind) + 0.012 * velocity * velocity * grain;
            // Eis betont das helle Kratzen der Kufen und Schikanten. Pulverschnee dämpft die Höhen.
            let rasp = grain * (1. + ice * (0.29 + 0.38 * scrape) - 0.67 * fresh);
            let powder = fresh * (0.76 * wind + 0.45 * bass);
            // Das seitliche Schieben der Kanten bleibt bis kurz vor dem Halt hörbar.
            let drag =
                braking * (runner * 7.).min(1.) * (0.077 * rasp + 0.095 * wind + 0.046 * bass);
            let snow = (runner * weight * edge * (rasp + powder) + drag) * (1. + 2. * bass);
            let thump = self.hit * (0.62 * bass + 0.18 * grain);
            let latch = strike * (0.15 * grain + 0.33 * bass);
            let gate_pan = if i == 0 {
                -self.gate_pan
            } else {
                self.gate_pan
            };
            let gate = (0.5 + 0.43 * gate_pan).sqrt()
                * (gate_tone
                    + gate_envelope
                        * self.gate_strength
                        * (-27. * t).exp()
                        * (0.033 * grain + 0.011 * wind));
            let plant = if self.plant_age < 0.105 {
                (self.plant_age * 1400.).min(1.)
                    * (-72. * self.plant_age).exp()
                    * (0.031 * grain + 0.016 * bass)
            } else {
                0.
            };
            let push_pan = if i == 0 {
                -self.skate_pan
            } else {
                self.skate_pan
            };
            let push = (0.5 + 0.37 * push_pan).sqrt()
                * push_envelope
                * (0.19 * rasp + 0.055 * wind + 0.025 * bass)
                * (1. + 1.4 * bass);
            let pick = pick_envelope * (0.041 * grain + 0.022 * bass + pick_tone);
            out[i] = self.volume
                * (signal
                    + air
                    + snow
                    + thump
                    + score[i]
                    + fans[i] * self.audience
                    + latch
                    + gate
                    + plant
                    + push
                    + pick)
                    .clamp(-0.88, 0.88);
        }
        self.gate_age = (self.gate_age + self.dt).min(1.);
        self.plant_age = (self.plant_age + self.dt).min(1.);
        self.skate_age = (self.skate_age + self.dt).min(1.);
        self.hit = if self.hit > 0.0001 {
            self.hit * (1. - 18. * self.dt)
        } else {
            0.
        };
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skating_changes_sides_and_the_pole_pick_is_brief() {
        let render = |side: f32, poles: f32| {
            let audio = Audio::offline();
            let mut mixer = Mixer::new(48000.);
            audio.skate_push(side, 1., poles);
            mixer.sync(&audio.controls);
            (0..15000).map(|_| mixer.sample()).collect::<Vec<_>>()
        };
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let glide = render(side, 0.);
            let push = render(side, 1.);
            let energy = |ch: usize| glide.iter().map(|s| s[ch].powi(2)).sum::<f32>();
            assert!(energy(i) > 2. * energy(1 - i));
            assert_ne!(glide[..2000], push[..2000]);
            assert_eq!(glide[5500..], push[5500..]);
            assert_eq!(push.last(), Some(&[0., 0.]));
        }
    }

    #[test]
    fn gate_stereo_and_plant_decay() {
        for side in [-1., 0., 1.] {
            let audio = Audio::offline();
            let mut mixer = Mixer::new(48000.);
            if side == 0. {
                audio.plant();
            } else {
                audio.gate_hit(side, 0.87);
            }
            mixer.sync(&audio.controls);
            let mut energy = [0.; 2];
            for _ in 0..12000 {
                let [l, r] = mixer.sample();
                energy[0] += l * l;
                energy[1] += r * r;
            }
            assert!(energy[0] + energy[1] > 0.001);
            if side < 0. {
                assert!(energy[0] > 2. * energy[1]);
            }
            if side > 0. {
                assert!(energy[1] > 2. * energy[0]);
            }
            assert_eq!(mixer.sample(), [0.; 2]);
        }
    }

    #[test]
    fn cues_and_mute() {
        let mut audio = Audio::offline();
        let mut mixer = Mixer::new(44100.);
        for cue in [
            Cue::Click,
            Cue::Tick,
            Cue::Go,
            Cue::Gate,
            Cue::Miss,
            Cue::Finish,
        ] {
            audio.play(cue);
            mixer.sync(&audio.controls);
            let peak = (0..60000)
                .map(|_| mixer.sample()[0].abs())
                .fold(0., f32::max);
            assert!((0.05..0.32).contains(&peak));
            assert_eq!(mixer.sample(), [0.; 2]);
        }
        audio.play(Cue::Finish);
        audio.update(
            true,
            &Rider {
                speed: 20.,
                ..Rider::default()
            },
            true,
        );
        mixer.sync(&audio.controls);
        for _ in 0..400 {
            mixer.sample();
        }
        assert_eq!(mixer.sample(), [0.; 2]);
    }

    #[test]
    fn audience_race_mix() {
        use crate::{
            course::Track,
            race::{autopilot, STEP},
        };
        Track::Corviglia.during(|| {
            let mut a = Audio::offline();
            let mut mix = Mixer::new(48000.);
            mix.crowd = Some(crowd::Crowd::new(48000.).unwrap());
            mix.music = Some(music::Music::new(48000).unwrap());
            for song in [0, 2] {
                let mut r = Rider::new(0.);
                let mut peak = 0f32;
                let mut power = [0f64; 2];
                let mut frames = 0;
                for tick in -120..18000 {
                    let before = r;
                    if tick >= 0 && !r.finished() {
                        r.step(autopilot(&r));
                    }
                    assert!(!r.out());
                    let scene = if tick < 0 {
                        MusicScene::Countdown
                    } else if r.finished() {
                        MusicScene::Finish
                    } else {
                        MusicScene::Race
                    };
                    a.scene(song, scene, &r);
                    a.update(scene == MusicScene::Race, &r, false);
                    if tick == 0 {
                        a.play(Cue::Go);
                    }
                    if r.next_gate != before.next_gate {
                        a.play(Cue::Gate);
                    }
                    if r.finished() && !before.finished() {
                        a.play(Cue::Finish);
                    }
                    mix.sync(&a.controls);
                    for _ in 0..(48000. * STEP).round() as usize {
                        let sample = mix.sample();
                        for (i, v) in sample.into_iter().enumerate() {
                            assert!(v.is_finite());
                            peak = peak.max(v.abs());
                            power[i] += (v * v) as f64;
                        }
                        frames += 1;
                    }
                    if r.finished() && tick as f32 * STEP > r.time + 5.25 {
                        break;
                    }
                }
                let rms = power.map(|v| (v / frames as f64).sqrt());
                eprintln!("Musik {song}: {frames} Frames, RMS {rms:?}, Peak {peak}");
                assert!(r.finished() && peak < 0.86);
                assert!(rms.iter().all(|v| (0.013..0.095).contains(v)));
                a.update(false, &r, true);
                mix.sync(&a.controls);
                for _ in 0..500 {
                    mix.sample();
                }
                assert_eq!(mix.sample(), [0.; 2]);
            }
        });
    }
    #[test]
    fn muted_finish_does_not_resume_later() {
        let mut a = Audio::offline();
        let mut mix = Mixer::new(44100.);
        mix.crowd = Some(crowd::Crowd::new(44100.).unwrap());
        let r = Rider {
            s: crate::course::length(),
            ..Default::default()
        };
        a.scene(0, MusicScene::Finish, &r);
        a.update(false, &r, true);
        for _ in 0..230 {
            mix.sync(&a.controls);
            for _ in 0..1000 {
                mix.sample();
            }
        }
        a.update(false, &r, false);
        mix.sync(&a.controls);
        for _ in 0..5000 {
            assert_eq!(mix.sample(), [0.; 2]);
        }
    }

    #[test]
    fn music_and_sfx() {
        let mut a = Audio::offline();
        let mut m = Mixer::new(44100.);
        m.music = Some(music::Music::new(44100).unwrap());
        for track in [1, 2] {
            a.scene(track, MusicScene::Race, &Rider::default());
            a.update(false, &Rider::default(), false);
            m.sync(&a.controls);
            let mut energy = 0.;
            for _ in 0..88200 {
                let [l, r] = m.sample();
                energy += l * l + r * r;
            }
            let rms = (energy / 176400.).sqrt();
            eprintln!("Mix {track}, RMS {rms:.4}");
            assert!((0.002..0.12).contains(&rms));
            a.update(false, &Rider::default(), true);
            m.sync(&a.controls);
            for _ in 0..500 {
                m.sample();
            }
            assert_eq!(m.sample(), [0.; 2]);
        }
        a.scene(0, MusicScene::Race, &Rider::default());
        a.update(false, &Rider::default(), false);
        m.sync(&a.controls);
        for _ in 0..15000 {
            m.sample();
        }
        assert_eq!(m.sample(), [0.; 2]);
        a.play(Cue::Go);
        m.sync(&a.controls);
        assert!((0..4000).any(|_| m.sample()[0].abs() > 0.03));
    }
    #[test]
    fn wind_builds_from_slalom_to_downhill_speed() {
        let rms = |speed| {
            let mut audio = Audio::offline();
            audio.update(
                true,
                &Rider {
                    speed,
                    air: 1.,
                    ..Rider::default()
                },
                false,
            );
            let mut mix = Mixer::new(48000.);
            mix.sync(&audio.controls);
            let power: f32 = (0..24000).map(|_| mix.sample()[0].powi(2)).sum();
            (power / 24000.).sqrt()
        };
        let [rest, slow, slalom, fast, peak] = [0., 5., 12.5, 25., 40.].map(rms);
        assert_eq!(rest, 0.);
        assert!(slalom > slow * 2. && fast > slalom * 1.35 && peak > fast * 1.15);
        assert!(peak < 0.08);
    }

    #[test]
    fn runner_noise_tracks_surface_only_while_grounded() {
        use crate::weather::{Setup, Weather};
        let energy = |weather, air| {
            let mut audio = Audio::offline();
            let mut mixer = Mixer::new(48000.);
            let rider = Rider {
                air,
                s: 100.,
                speed: 24.,
                brake: 1.,
                ..Rider::default()
            };
            Setup {
                weather,
                ..Setup::default()
            }
            .during(|| audio.update(true, &rider, false));
            mixer.sync(&audio.controls);
            let mut last = 0.;
            let mut power = 0.;
            for _ in 0..24000 {
                let sample = mixer.sample()[0];
                power += (sample - last).powi(2);
                last = sample;
            }
            power
        };
        let packed = energy(Weather::Sunny, 0.);
        assert!(energy(Weather::Ice, 0.) > 1.5 * packed);
        assert!(energy(Weather::Powder, 0.) < 0.7 * packed);
        assert_eq!(energy(Weather::Ice, 1.), energy(Weather::Powder, 1.));
        let ice = energy(Weather::Ice, 0.);
        let air = energy(Weather::Ice, 1.);
        crate::sport::Sport::Schi.during(|| {
            assert!(energy(Weather::Ice, 0.) > 1.3 * ice);
            assert_eq!(energy(Weather::Ice, 1.), air);
        });
    }
    #[test]
    fn corner_and_jump() {
        let mut audio = Audio::offline();
        let mut mixer = Mixer::new(48000.);
        let mut rider = Rider {
            speed: 24.,
            lean: 1.,
            vx: 4.,
            ..Rider::default()
        };
        let mut rms = |rider: &Rider| {
            audio.update(true, rider, false);
            mixer.sync(&audio.controls);
            let mut sum = [0.; 2];
            for _ in 0..48000 {
                let frame = mixer.sample();
                for i in 0..2 {
                    sum[i] += frame[i] * frame[i];
                }
            }
            sum.map(|energy| (energy / 48000.).sqrt())
        };
        let corner = rms(&rider);
        rider.air = 0.5;
        let jump = rms(&rider);
        eprintln!("Effektivpegel Kurve {corner:?}, Sprung {jump:?}");
        assert!(corner[1] > 1.4 * corner[0]);
        assert!(corner[1] < 0.08 && jump[0] > 0.005 && jump[1] < corner[0]);
        rider.air = 0.;
        rider.impact = 0.8;
        audio.update(true, &rider, false);
        mixer.sync(&audio.controls);
        assert!(mixer.hit > 0.7);
        audio.update(true, &rider, false);
        assert_eq!(audio.controls.impact.load(Relaxed), 0);
    }
}
