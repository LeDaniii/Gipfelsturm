//! Der Audiothread mischt Musik, Zuschauer und Fahrgeräusche. Das Spiel übergibt Fahrwerte
//! und Ereignisse, damit der Audiothread nie auf das nächste Bild warten muss.

mod announcer;
mod crowd;
mod foley;
mod mp3;
mod music;
mod perspective;
mod pole;
mod sample;
mod ski;
mod stadium;
mod volume;
use crate::race::Rider;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, FromSample, SampleFormat, SizedSample, Stream, StreamConfig};
pub use music::{Scene as MusicScene, Song};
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
}

#[derive(Default)]
struct Controls {
    listener: AtomicU64,
    action: ski::Controls,
    motion: AtomicU32,
    listening: AtomicU32,
    surface: AtomicU32,
    impact: AtomicU32,
    gate: AtomicU32,
    poles: pole::Contacts,
    gate_impact: AtomicBool,
    plant: AtomicBool,
    skate: AtomicU32,
    events: AtomicU32,
    music: AtomicU32,
    loaded_songs: AtomicU32,
    attenuation: AtomicU32,
    muted: AtomicBool,
}

pub struct Audio {
    _stream: Option<Stream>,
    controls: Arc<Controls>,
    last_impact: f32,
    pending_pole: Option<f32>,
}

impl Audio {
    pub fn offline() -> Self {
        Self {
            _stream: None,
            controls: Arc::default(),
            last_impact: 0.,
            pending_pole: None,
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
            pending_pole: None,
        }
    }

    pub fn loaded_songs(&self) -> u32 {
        self.controls.loaded_songs.load(Relaxed)
    }

    pub fn scene(&self, selected: Song, scene: MusicScene, countdown: f32, rider: &Rider) {
        self.controls
            .listener
            .store(crowd::listener(scene, rider), Relaxed);
        self.controls
            .music
            .store(music::control(selected, scene, countdown), Relaxed);
    }

    // Perspektive, Kopfhaltung und Abstand zum Starthaus im selben Bild.
    pub fn perspective(&self, helmet: bool, scene: MusicScene, rider: &Rider) {
        let summit = match scene {
            MusicScene::Countdown => 1.,
            MusicScene::Race if !rider.out() => 1. - crate::race::blend(2., 36., rider.s),
            _ => 0.,
        };
        // Position der zuletzt durchfahrenen Fahne im Tor. Nur der
        // Kontaktblock übernimmt dieses Panorama für den ganzen Luftstoß.
        let side = rider
            .next_gate
            .checked_sub(1)
            .and_then(|i| crate::course::gates().get(i))
            .map_or(0., |gate| {
                ((rider.x - gate.x) / gate.half.max(0.5)).clamp(-1., 1.)
            });
        self.controls.listening.store(
            u32::from_le_bytes([
                u8::from(helmet),
                (rider.tuck * 255.) as u8,
                (summit * 255.) as u8,
                (side * 127.) as i8 as u8,
            ]),
            Relaxed,
        );
    }

    pub fn set_volumes(&self, master: u8, music: u8, effects: u8) {
        // Drei Abzüge in einem Wort. Mit dem Standardwert Null bleiben alle
        // Regler auf 100 Prozent, auch bei Offline-Aufnahmen ohne Optionsmenü.
        let [m, song, fx] = [master, music, effects].map(|v| 100u8.saturating_sub(v));
        self.controls
            .attenuation
            .store(u32::from_le_bytes([m, song, fx, 0]), Relaxed);
    }

    #[cfg(test)]
    pub(crate) fn cue_pending(&self, cue: Cue) -> bool {
        self.controls.events.load(Relaxed) & (1 << cue as u32) != 0
    }

    pub fn play(&self, cue: Cue) {
        if !self.controls.muted.load(Relaxed) {
            // Go kann vor dem ersten Fahrzustand im Audiothread ankommen.
            // Die Art der Startvorrichtung daher mit dem Signal übergeben.
            let mut event = 1 << cue as u32;
            if matches!(cue, Cue::Go) && crate::sport::ski() {
                event |= SKI_START;
            }
            self.controls.events.fetch_or(event, Relaxed);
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

    pub fn slalom_hit(&self, side: f32, strength: f32, height: f32, speed: f32, time: f32) {
        if !self.controls.muted.load(Relaxed)
            && self
                .controls
                .poles
                .push(side, strength, height, speed, time)
        {
            self.controls.gate_impact.store(true, Relaxed);
        }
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
        let slalom = riding && crate::sport::ski() && crate::course::slalom();
        let pressure = slalom.then(|| crate::slalom::pressure(rider));
        let block = if slalom && !muted {
            crate::slalom::turn(rider).block
        } else {
            0.
        };
        self.controls.poles.approach(block);
        self.controls
            .action
            .update(riding && !muted, rider, pressure.as_ref());
        let motion = if riding {
            let ice = crate::race::ice(rider.s);
            let fresh = crate::weather::active().weather.at(rider.s).fresh;
            // Sportart und Last zusammen übertragen. Im Slalom kommt die
            // Kraft vom selben Außenbein, das im Bild einfedert.
            let load = if let Some(p) = &pressure {
                (p.load * 72.).round().clamp(0., 255.) as u8
            } else if crate::race::streif::active_ski()
                || crate::course::active() == crate::course::Track::Streif
            {
                1 + (72. * rider.streif_load()).round() as u8
            } else {
                0
            };
            self.controls.surface.store(
                u32::from_le_bytes([
                    (ice * 255.) as u8,
                    (fresh * 255.) as u8,
                    if slalom {
                        2
                    } else {
                        u8::from(crate::sport::ski())
                    },
                    load,
                ]),
                Relaxed,
            );
            let speed = (rider.speed / WIND_RANGE).clamp(0., 1.);
            let contact = if (slalom || load != 0) && rider.air > 0. {
                0.
            } else {
                (1. - 16. * rider.air).clamp(0., 1.)
            };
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
        let mut gate = self.controls.gate_impact.swap(false, Relaxed);
        // Der Handschutz schlägt vor der Torebene an. Erst wenn die Bindung
        // nachkommt, registriert die Physik eventuell noch einen Stoß am Schi.
        if !riding || muted || !crate::course::slalom() {
            self.pending_pole = None;
        } else if gate {
            self.pending_pole = crate::course::gates()
                .iter()
                .skip(rider.next_gate)
                .take(2)
                .flat_map(|g| [crate::slalom::post(g, g.x.signum()).s, g.s])
                .find(|s| *s >= rider.s && *s <= rider.s + crate::slalom::HAND_LEAD);
        } else if let Some(s) = self.pending_pole {
            if rider.s >= s || rider.s + crate::slalom::HAND_LEAD < s {
                gate = rider.s >= s && rider.s - s < 3.;
                self.pending_pole = None;
            }
        }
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
    controls.loaded_songs.store(
        mixer.music.as_ref().map_or(0, music::Music::loaded_songs),
        Relaxed,
    );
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

// Taster, Uhr, Freigabe, Lichtschranke, Fehler und Zielfotografen.
// Die Reihenfolge entspricht den Ereignisbits in Cue.
const CUES: [(&[u8], f32, f32); 6] = [
    (include_bytes!("../assets/ton/klick.mp3"), 0.098, 1.),
    (include_bytes!("../assets/ton/uhr.mp3"), 0.087, 1.),
    (include_bytes!("../assets/ton/start.mp3"), 0.102, 1.23),
    (include_bytes!("../assets/ton/tor.mp3"), 0.076, 0.93),
    (include_bytes!("../assets/ton/fehler.mp3"), 0.119, 1.),
    (include_bytes!("../assets/ton/ziel.mp3"), 0.17, 1.08),
];
const SKI_START: u32 = 1 << CUES.len();

#[derive(Default)]
struct Noise {
    seed: u32,
    rumble: f32,

    wind: f32,
    snow: f32,
    grit: f32,
}

impl Noise {
    fn white(&mut self) -> f32 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 17;
        self.seed ^= self.seed << 5;
        self.seed as i32 as f32 / i32::MAX as f32
    }
    fn sample(&mut self, bands: [f32; 4]) -> [f32; 3] {
        let white = self.white();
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
    action: ski::Action,
    field: perspective::Perspective,
    foley: foley::Foley,
    flag: sample::Hit,
    runners: sample::Loop,
    target: [f32; 7],
    motion: [f32; 7],
    downhill_pressure: bool,
    slalom: bool,
    muted: bool,
    ski: bool,
    volume: f32,
    levels: volume::Levels,
    stadium: bool,
    crowd_gain: f32,
    cues: [sample::Hit; CUES.len()],
    pass_age: f32,
    flag_side: f32,
    hit: f32,
    pole: pole::Pole,
    skate_age: f32,
    skate_power: f32,
    skate_pan: f32,
    phase: f32,
}

impl Mixer {
    fn new(rate: f32) -> Self {
        Self {
            crowd: None,
            music: None,
            dt: rate.recip(),
            action: ski::Action::new(rate),
            field: perspective::Perspective::new(rate),
            foley: foley::Foley::new(rate),
            flag: sample::Hit::new(include_bytes!("../assets/ton/fahne.mp3"), rate),
            runners: sample::Loop::new(include_bytes!("../assets/ton/schnee.mp3"), rate, 0.64),
            bands: [105., 540., 1100., 4700.].map(|hz| 1. - (-TAU * hz / rate).exp()),
            sides: [0x642195, 0x7d4be6].map(|seed| Noise {
                seed,
                ..Noise::default()
            }),
            target: [0.; 7],
            motion: [0.; 7],
            downhill_pressure: false,
            slalom: false,
            muted: false,
            ski: false,
            volume: 1.,
            levels: volume::Levels::new(rate),
            stadium: false,
            crowd_gain: 1.,
            cues: CUES.map(|(data, _, _)| sample::Hit::new(data, rate)),
            pass_age: 1.,
            flag_side: 0.,
            hit: 0.,
            pole: pole::Pole::new(rate),
            skate_age: 1.,
            skate_power: 0.,
            skate_pan: 0.,
            phase: 0.,
        }
    }

    fn sync(&mut self, controls: &Controls) {
        self.muted = controls.muted.load(Relaxed);
        self.levels.sync(controls.attenuation.load(Relaxed));
        self.action.sync(&controls.action, self.muted);
        let listening = controls.listening.load(Relaxed);
        self.field.sync(listening, self.muted);
        let listener = controls.listener.load(Relaxed);
        if let Some(c) = &mut self.crowd {
            c.sync(listener);
        }
        let stadium = crowd::stadium_position(listener);
        self.stadium = stadium.is_some();
        // Bei einer Pause nur die schon ausklingenden Stimmen dämpfen.
        if listener != 0 {
            self.crowd_gain = if matches!(stadium, Some((crate::course::Track::Schladming, _, _))) {
                stadium::PLANAI_GAIN
            } else {
                1.
            };
        }
        if let Some(m) = &mut self.music {
            m.sync(controls.music.load(Relaxed), stadium);
        }
        let events = controls.events.swap(0, Relaxed);
        let impact = controls.impact.swap(0, Relaxed) as f32 / 255.;
        self.hit = self.hit.max(impact);
        let gate = controls.gate.swap(0, Relaxed);
        self.pole.sync(
            &controls.poles,
            self.muted || events & (1 << Cue::Go as u32) != 0,
        );
        let plant = controls.plant.swap(false, Relaxed);
        let skate = controls.skate.swap(0, Relaxed);
        if skate != 0 && !self.muted {
            self.skate_age = 0.;
            self.skate_power = (skate >> 16) as f32 / 255.;
            self.skate_pan = (skate & 255) as f32 / 127.5 - 1.;
        }
        let [speed, contact, scrape, pan] = controls.motion.load(Relaxed).to_le_bytes();
        let [ice, fresh, ski, load] = controls.surface.load(Relaxed).to_le_bytes();
        self.ski = ski != 0;
        self.slalom = ski == 2;
        self.downhill_pressure = load != 0 && !self.slalom;
        self.target = [
            speed as f32 / 255.,
            contact as f32 / 255.,
            scrape as f32 / 255.,
            pan as f32 / 127. - 1.,
            ice as f32 / 255.,
            fresh as f32 / 255.,
            load.saturating_sub(u8::from(self.downhill_pressure)) as f32 / 72.,
        ];
        self.foley
            .sync(events, gate, plant, skate, impact, self.target, self.muted);
        if self.muted || events & (1 << Cue::Go as u32) != 0 {
            self.flag.stop();
            self.pass_age = 1.;
            for cue in &mut self.cues {
                cue.stop();
            }
        } else if events & (1 << Cue::Gate as u32) != 0 && self.downhill_pressure && self.ski {
            self.flag_side = listening.to_le_bytes()[3] as i8 as f32 / 127.;
            self.flag.play(0.82 + 0.62 * self.target[0]);
            self.pass_age = 0.;
        }
        if events != 0 && !self.muted {
            for (i, cue) in self.cues.iter_mut().enumerate() {
                if events & (1 << i) != 0
                    && !(i == Cue::Gate as usize && self.downhill_pressure && self.ski)
                {
                    cue.play(CUES[i].2);
                }
            }
        }
    }

    fn sample(&mut self) -> [f32; 2] {
        self.levels.advance();
        self.volume = if self.muted {
            (self.volume - 160. * self.dt).max(0.)
        } else {
            (self.volume + 160. * self.dt).min(1.)
        };
        // Auch stumm läuft der Zieljubel aus, sonst setzt er nach M erneut ein.
        let (fans, speech, duck) = if let Some(c) = &mut self.crowd {
            let (speech, duck) = c.speaker.sample();
            (c.sample(), speech, duck)
        } else {
            ([0.; 2], [0.; 2], 0.)
        };
        if self.volume == 0. {
            self.hit = 0.;
            self.pole.stop();
            self.skate_age = 1.;

            self.motion = self.target;
            return [0.; 2];
        }
        for (value, target) in self.motion.iter_mut().zip(self.target) {
            *value += (target - *value) * (32. * self.dt).min(1.);
            if (target - *value).abs() < 0.00005 {
                *value = target;
            }
        }
        let [velocity, contact, scrape, pan, ice, fresh, load] = self.motion;
        let speed = if self.downhill_pressure {
            // Die Schwingung steigt bis zum Zielschuss weiter an.
            velocity * (1.68 - 0.52 * velocity)
        } else {
            (velocity * (WIND_RANGE / 25.)).min(1.)
        };
        self.phase = (self.phase + self.dt * (56. + 78. * speed)).fract();
        let vibration = (TAU * self.phase).sin();
        let pressure = if self.downhill_pressure {
            1.17 * load.sqrt()
        } else if self.slalom {
            // Leises Gleiten zwischen zwei Lastspitzen, kräftiges Schaben
            // erst wenn der neue Außenschi wirklich gegen das Eis drückt.
            (0.24 + 0.62 * load).clamp(0.28, 1.58)
        } else {
            1.
        };
        let runner = speed * contact * pressure;
        let mut signal = vibration * (0.009 * runner * scrape + 0.058 * self.hit);
        for (cue, (_, gain, _)) in self.cues.iter_mut().zip(CUES) {
            signal += cue.next()[0] * gain;
        }
        // Windschatten der Torfahne dauert bei hoher Geschwindigkeit kürzer.
        let t = self.pass_age * (0.48 + 0.74 * speed);
        let pass = speed * (t * 54.).min(1.) * (1. - 5.2 * t).max(0.).powi(2);
        self.pass_age = (self.pass_age + self.dt).min(1.);
        let (action, skid, breath) = self.action.sample(self.dt, velocity, contact, ice, fresh);
        let (pole, tip) = self.pole.sample(self.dt);
        let mut out = [0.; 2];
        let score = self.music.as_mut().map_or([0.; 2], music::Music::sample);
        let airflow = self
            .field
            .wind(velocity, pan * contact, pass, self.downhill_pressure);
        let helmet = self.field.helmet;
        let foley = self.foley.sample();
        let flag = self.flag.next()[0] * velocity * (0.067 + 0.055 * helmet);
        let runner_sample = if !self.ski && runner > 0. {
            self.runners.next(0.57 + 0.54 * velocity)
        } else {
            [0.; 2]
        };
        let score = score.map(|x| {
            x * (1. - 0.46 * duck * self.levels.effects_gain())
                * (1. - helmet * if self.stadium { 0.09 } else { 0.29 })
        });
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
        for (i, side) in self.sides.iter_mut().enumerate() {
            let [bass, wind, grain] = side.sample(self.bands);
            // Auch in der Abfahrt müssen Laufgeräusch und Kantenrattern
            // vom selben Außenschi kommen. Die Rodel kippt zur Innenseite.
            let pan = if self.ski { -pan } else { pan };
            let weight = if i == 0 {
                1. - 0.42 * pan
            } else {
                1. + 0.42 * pan
            };
            // Eis betont das helle Kratzen der Kufen und Schikanten. Pulverschnee dämpft die Höhen.
            let rasp = grain * (1. + ice * (0.29 + 0.38 * scrape) - 0.67 * fresh);
            let powder = fresh * (0.76 * wind + 0.45 * bass);
            let mut snow = runner * weight * edge * (rasp + powder) * (1. + 2. * bass);
            if self.downhill_pressure {
                // In der Kompression hört man den tieferen Druck auch ohne
                // Lenkeinschlag. Auf Eis schnarrt die belastete Kante.
                let chatter = (0.25 + scrape) * ice * (1. - fresh);
                snow += runner
                    * weight
                    * (0.19 * (load - 1.).max(0.) * bass
                        + 0.045 * chatter * grain * (1. + 0.65 * vibration));
            }
            let push_pan = if i == 0 {
                -self.skate_pan
            } else {
                self.skate_pan
            };
            let push = (0.5 + 0.37 * push_pan).sqrt()
                * push_envelope
                * (0.19 * rasp + 0.055 * wind + 0.025 * bass)
                * (1. + 1.4 * bass);
            // Kufen und Kanten erhalten das Detail ihrer Aufnahmen. Das
            // vorhandene Reibungsmodell liefert den lokalen Untergrund.
            let surface = if self.ski {
                self.pole
                    .surface(i, action[i] + snow * 0.14 * (1. - 0.37 * skid))
            } else {
                (0.88 - 0.30 * ice * scrape) * snow + 0.023 * runner_sample[i] * runner * weight
            };
            let contact_fx = foley[i]
                + pole[i] * (1. - 0.13 * helmet)
                + 0.36 * push
                + self.hit * (0.16 * bass + 0.046 * grain);
            // Nur der erste Schlag kommt über die Schutzausrüstung ins Ohr.
            // Die Spitze trifft dicht hinter dem Fahrer auf, weit vor der Tribüne.
            let world = self.crowd_gain * (fans[i] * (1. - 0.22 * duck) + speech[i]);
            let ear = if i == 0 {
                -self.flag_side
            } else {
                self.flag_side
            };
            out[i] = signal
                + airflow[i]
                + flag * (1. + 0.66 * ear)
                + self.field.near(i, surface, contact_fx, breath, world)
                + tip[i] * (1. - 0.035 * helmet);
        }
        let out = self.levels.stadium_mix(score, out);
        self.skate_age = (self.skate_age + self.dt).min(1.);
        self.hit = if self.hit > 0.0001 {
            self.hit * (1. - 18. * self.dt)
        } else {
            0.
        };
        out.map(|sample| self.volume * sample)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slalom_edges_load_and_release_on_both_courses() {
        use crate::{course, sport::Sport};
        Sport::Schi.during(|| {
            for course in course::SLALOMS {
                course.during(|| {
                    for second in [false, true] {
                        course::set_second_run(second);
                        let gate = course::gates()[18];
                        let side = gate.x.signum();
                        let run = |s, lean: f32, air: f32| {
                            let mut a = Audio::offline();
                            let r = Rider {
                                s,
                                x: crate::slalom::line(s),
                                time: 12.,
                                speed: 13.2,
                                lean,
                                air,
                                vx: -side * 2.8,
                                ..Default::default()
                            };
                            a.update(true, &r, false);
                            let mut m = Mixer::new(48000.);
                            m.sync(&a.controls);
                            assert!(m.slalom && !m.downhill_pressure);
                            let mut power = [0.; 2];
                            for _ in 0..8700 {
                                for (p, x) in power.iter_mut().zip(m.sample()) {
                                    *p += x * x;
                                }
                            }
                            power
                        };
                        let under = run(gate.s, 0.75 * side, 0.);
                        let change = run(gate.s - 3., 0., 0.);
                        assert!(under[0] + under[1] > 2. * (change[0] + change[1]));
                        assert!(
                            (under[0] - under[1]) * side > 0.,
                            "{course:?} {second} {under:?} {side}"
                        );
                        assert_eq!(run(gate.s, 0.75 * side, 1.), run(gate.s, 0., 1.));
                    }
                    course::set_second_run(false);
                });
            }
        });
    }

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
    fn ski_start_switch_follows_the_wand_and_stops_before_the_sled_latch() {
        use crate::sport::Sport;
        let audio = Audio::offline();
        let mut mixer = Mixer::new(48000.);
        // Die Startuhr ist mittig. Nur das Gelenk liefert ein
        // seitliches Signal, ausschließlich bei der sichtbaren Auslösung.
        for sport in [Sport::Schi, Sport::Rodel] {
            sport.during(|| audio.play(Cue::Go));
            mixer.sync(&audio.controls);
            let mut onset = None;
            let mut end = 0.;
            for frame in 0..14400 {
                let [left, right] = mixer.sample();
                if (left - right).abs() > 0.0001 {
                    let t = (frame + 1) as f32 * mixer.dt;
                    onset.get_or_insert(t);
                    end = t;
                }
            }
            if sport == Sport::Schi {
                let delay = onset.unwrap() - crate::start::SKI_RELEASE;
                assert!((0. ..0.001).contains(&delay));
                assert!(end < crate::start::SKI_RELEASE + 0.055);
            } else {
                assert!(onset.unwrap() < 0.001 && end > 0.23);
            }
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
        let mut a = Audio::offline();
        let mut mix = Mixer::new(48000.);
        mix.crowd = Some(crowd::Crowd::new(48000.).unwrap());
        let music = music::Music::new(48000).unwrap();
        let loaded = music.loaded_songs();
        mix.music = Some(music);
        for (course, song) in [
            (Track::Corviglia, Song::Off),
            (Track::Corviglia, Song::Mix2),
            (Track::Corviglia, Song::for_course(Track::Corviglia, loaded)),
            (Track::Nationale, Song::for_course(Track::Nationale, loaded)),
        ] {
            course.during(|| {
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
                    a.scene(song, scene, -tick as f32 * STEP, &r);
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
                eprintln!("Musik {course:?} {song:?}: {frames} Frames, RMS {rms:?}, Peak {peak}");
                assert!(r.finished() && peak < 0.86);
                assert!(rms.iter().all(|v| (0.013..0.095).contains(v)));
                a.update(false, &r, true);
                mix.sync(&a.controls);
                for _ in 0..500 {
                    mix.sample();
                }
                assert_eq!(mix.sample(), [0.; 2]);
            });
        }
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
        a.scene(Song::Off, MusicScene::Finish, 0., &r);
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
        for track in [Song::Mix1, Song::Mix2, Song::Herzschlag] {
            a.scene(track, MusicScene::Race, 0., &Rider::default());
            a.update(false, &Rider::default(), false);
            m.sync(&a.controls);
            let mut energy = 0.;
            for _ in 0..88200 {
                let [l, r] = m.sample();
                energy += l * l + r * r;
            }
            let rms = (energy / 176400.).sqrt();
            eprintln!("Mix {track:?}, RMS {rms:.4}");
            assert!((0.002..0.12).contains(&rms));
            a.update(false, &Rider::default(), true);
            m.sync(&a.controls);
            for _ in 0..500 {
                m.sample();
            }
            assert_eq!(m.sample(), [0.; 2]);
        }
        a.scene(Song::Off, MusicScene::Race, 0., &Rider::default());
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
    fn streif_edges_follow_pressure_and_stop_at_takeoff() {
        let rms = |s, air| {
            let mut audio = Audio::offline();
            audio.update(
                true,
                &Rider {
                    s,
                    speed: 32.,
                    lean: 0.55,
                    air,
                    ..Rider::default()
                },
                false,
            );
            let mut mix = Mixer::new(48000.);
            mix.sync(&audio.controls);
            let power: f32 = (0..16000).map(|_| mix.sample()[1].powi(2)).sum();
            (power / 16000.).sqrt()
        };
        crate::course::Track::Streif.during(|| {
            let wind = rms(232., 0.01);
            assert!(wind > 0.01);
            assert_eq!(wind, rms(550., 1.));
            assert!(rms(232., 0.) > 1.3 * rms(160., 0.));
            crate::course::Track::Lauberhorn.during(|| {
                assert!(wind > rms(232., 1.) * 1.2);
            });
        });
    }

    #[test]
    fn downhill_ski_edges_use_local_pressure_and_release_immediately() {
        use crate::{course, sport::Sport};
        let mut audio = Audio::offline();
        let mut mix = Mixer::new(48000.);
        for track in course::ALL {
            track.during(|| {
                let mut r = Rider {
                    speed: 32.,
                    s: track.info().length * 0.5,
                    lean: 0.65,
                    ..Rider::default()
                };
                Sport::Schi.during(|| {
                    for air in [0., 0.01, 1., 0.] {
                        r.air = air;
                        audio.update(true, &r, false);
                        mix.sync(&audio.controls);
                        assert!(mix.ski && mix.downhill_pressure && !mix.slalom, "{track:?}");
                        assert_eq!(mix.target[1], if air > 0. { 0. } else { 1. });
                        assert!((mix.target[6] - r.streif_load()).abs() <= 0.5 / 72. + 1e-6);
                    }
                });
                Sport::Rodel.during(|| {
                    audio.update(true, &r, false);
                    mix.sync(&audio.controls);
                    assert!(!mix.ski);
                    assert_eq!(mix.downhill_pressure, track == course::Track::Streif);
                });
            });
        }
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
    #[test]
    fn changing_helmet_mid_run_crossfades_both_ways_on_every_ski_course() {
        use crate::{course, sport::Sport};
        Sport::Schi.during(|| {
            for track in course::ALL.into_iter().chain(course::SLALOMS) {
                track.during(|| {
                    let mut a = Audio::offline();
                    let mut m = Mixer::new(48000.);
                    let r = Rider {
                        s: 240.,
                        speed: 28.,
                        time: 24.,
                        lean: 0.54,
                        tuck: 0.5,
                        ..Rider::default()
                    };
                    a.update(true, &r, false);
                    a.perspective(true, MusicScene::Race, &r);
                    m.sync(&a.controls);
                    for i in 0..8000 {
                        let frame = m.sample();
                        assert!(frame.iter().all(|v| v.is_finite() && v.abs() <= 0.88));
                        if i == 3840 {
                            assert!((m.field.helmet - 0.5).abs() < 0.002);
                        }
                    }
                    assert_eq!(m.field.helmet, 1.);
                    a.perspective(false, MusicScene::Race, &r);
                    m.sync(&a.controls);
                    for _ in 0..8000 {
                        m.sample();
                    }
                    assert_eq!(m.field.helmet, 0.);
                });
            }
        });
    }

    #[test]
    fn start_hut_fades_and_helmet_respects_master_and_effects() {
        for rate in [44100., 48000., 96000.] {
            let mut a = Audio::offline();
            let mut mixer = Mixer::new(rate);
            let mut r = Rider::default();
            a.perspective(true, MusicScene::Countdown, &r);
            mixer.sync(&a.controls);
            let rms = |m: &mut Mixer| {
                (0..(rate as usize / 4))
                    .map(|_| m.sample()[0].powi(2))
                    .sum::<f32>()
            };
            assert!(rms(&mut mixer) > 0.01);
            a.perspective(false, MusicScene::Pause, &r);
            mixer.sync(&a.controls);
            rms(&mut mixer);
            assert_eq!(rms(&mut mixer), 0.);
            r.s = 72.;
            r.speed = 27.;
            r.tuck = 0.8;
            a.perspective(true, MusicScene::Race, &r);
            a.update(true, &r, false);
            mixer.sync(&a.controls);
            assert!(rms(&mut mixer) > 0.1);
            for (master, effects) in [(0, 100), (100, 0)] {
                a.set_volumes(master, 100, effects);
                mixer.sync(&a.controls);
                rms(&mut mixer);
                assert_eq!(rms(&mut mixer), 0.);
            }
        }
    }
}
