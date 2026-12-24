//! Die MP3-Dateien werden vor dem Öffnen des Ausgabestreams dekodiert.
//! Der Audiothread benötigt weder Dateizugriffe noch neue Speicherblöcke.
use super::stadium::Stadium;
use symphonia::core::errors::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Song {
    Off,
    Mix1,
    Mix2,
    Herzschlag,
    Koana,
}

impl Song {
    pub fn for_course(course: crate::course::Track, koana: bool) -> Self {
        match course {
            crate::course::Track::Streif => Self::Herzschlag,
            crate::course::Track::Schladming if koana => Self::Koana,
            _ => Self::Mix2,
        }
    }
}

// Die Restzeit gehört zum selben Bild wie Titel und Spielphase.
// Auch bei einem Neustart im Countdown soll der Einsatz auf Grün fallen.
pub(super) fn control(song: Song, scene: Scene, countdown: f32) -> u32 {
    let ms = (countdown * 1000.).round() as u16;
    let [lo, hi] = ms.to_le_bytes();
    u32::from_le_bytes([song as u8, scene as u8, lo, hi])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Scene {
    Menu,
    Countdown,
    Race,
    Finish,
    Pause,
}

const CROSSFADE_SECS: f64 = 1.6;

struct Track {
    audio: Vec<[i16; 2]>,
    rate: f64,
    scale: f32,
    menu: f64,
    downbeat: f64,
    repeat: f64,
}
// Taktanfänge der ersten Suno-Fassung. Im Referenzlauf beginnt der Ruf
// nach 46,78 s bei den letzten fünf Toren, die Antwort kurz vor der Linie.
const KOANA_START: f64 = 29.470;
const KOANA_LEAD_IN: f64 = 74.024;
const KOANA_BAR: f64 = 1.645;

impl Track {
    fn koana() -> Option<Self> {
        // Im Cargo-Projekt neben src, bei einer ausgelieferten Version
        // neben der ausführbaren Datei. Keine Suche im Arbeitsverzeichnis.
        let exe = std::env::current_exe().ok()?;
        let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = if exe.starts_with(project.join("target")) {
            project
        } else {
            exe.parent()?
        };
        let path = root.join("assets/wer-geht-heit-hoam.mp3");
        let meta = path.metadata().ok()?;
        if !meta.is_file() || meta.len() > 16 * 1024 * 1024 {
            return None;
        }
        let track = Self::decode(
            std::fs::read(path).ok()?,
            6.233,
            KOANA_START,
            KOANA_START - CROSSFADE_SECS,
            None,
        )
        .ok()?;
        // Die zweite Aufnahme ist kürzer und hat andere Einsätze.
        let duration = track.audio.len() as f64 / track.rate;
        ((duration - 167.16).abs() < 1.).then_some(track)
    }

    // Alle Einsätze in Sekunden. Das optionale Ende spart das leise Outro aus.
    fn decode(
        bytes: impl AsRef<[u8]> + Send + Sync + 'static,
        menu: f64,
        downbeat: f64,
        repeat: f64,
        end: Option<f64>,
    ) -> Result<Self, Error> {
        let (mut audio, rate) = super::mp3::decode(bytes)?;
        if let Some(end) = end {
            audio.truncate((end * rate).round() as usize);
        }
        let energy: f64 = audio.iter().flatten().map(|&x| (x as f64).powi(2)).sum();
        if audio.len() < (rate * 30.) as usize
            || (menu.max(downbeat).max(repeat) + 2.) * rate >= audio.len() as f64
        {
            return Err(Error::DecodeError("Titel unvollständig"));
        }
        let rms = (energy / (2. * audio.len() as f64)).sqrt() as f32;
        // Gleicher mittlerer Pegel für alle Titel.
        Ok(Self {
            audio,
            rate,
            scale: 0.038 / rms.max(2000.),
            menu,
            downbeat,
            repeat,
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
    tracks: Vec<Track>,
    cue_pending: bool,
    stadium: Stadium,
    dt: f64,
    playing: Voice,
    tail: Voice,
    selected: u8,
    countdown_ms: u16,
    scene: Scene,
    target: f32,
}
impl Music {
    pub fn new(rate: u32) -> Result<Self, Error> {
        // Der erste volle Schlag nach der ruhigen Passage, mit MP3-Vorlauf.
        const HERZSCHLAG_START: f64 = 32.521;
        let mut tracks = vec![
            Track::decode(
                include_bytes!("../../assets/hundertvierzig-1.mp3"),
                8.,
                8.,
                8.,
                None,
            )?,
            Track::decode(
                include_bytes!("../../assets/hundertvierzig-2.mp3"),
                25.,
                5.,
                25.,
                None,
            )?,
            // Der letzte Takt geht wieder in den Einsatz am Start über.
            Track::decode(
                include_bytes!("../../assets/herzschlag-am-hahnenkamm.mp3"),
                8.339,
                HERZSCHLAG_START,
                HERZSCHLAG_START - CROSSFADE_SECS,
                Some(147.939),
            )?,
        ];
        if let Some(song) = Track::koana() {
            tracks.push(song);
        }
        Ok(Self {
            tracks,
            cue_pending: false,
            stadium: Stadium::new(rate as f32),
            dt: 1. / rate as f64,
            playing: Voice::default(),
            tail: Voice::default(),
            selected: 0,
            countdown_ms: 0,
            scene: Scene::Menu,
            target: 0.,
        })
    }

    pub fn has_koana(&self) -> bool {
        self.tracks.len() >= Song::Koana as usize
    }

    pub fn sync(&mut self, control: u32, planai: Option<(f32, f32)>) {
        let [mut selected, area, lo, hi] = control.to_le_bytes();
        if selected == Song::Koana as u8 && !self.has_koana() {
            selected = Song::Mix2 as u8;
        }
        let countdown_ms = u16::from_le_bytes([lo, hi]);
        let scene = match area {
            1 => Scene::Countdown,
            2 => Scene::Race,
            3 => Scene::Finish,
            4 => Scene::Pause,
            _ => Scene::Menu,
        };
        let entering = scene == Scene::Countdown
            && (self.scene != Scene::Countdown
                || countdown_ms > self.countdown_ms.saturating_add(100));
        self.stadium
            .sync(planai, scene, entering || selected != self.selected);
        self.countdown_ms = countdown_ms;
        if selected != self.selected || entering {
            self.cue_pending = selected == Song::Koana as u8;
            self.tail = self.playing;
            self.playing = Voice::default();
            if selected != 0 {
                let index = usize::from(selected - 1);
                let track = &self.tracks[index];
                let start = match scene {
                    Scene::Countdown => (track.downbeat - f64::from(countdown_ms) / 1000.).max(0.),
                    Scene::Race => track.downbeat,
                    _ => track.menu,
                };
                self.playing = Voice {
                    index,
                    pos: start * track.rate,
                    gain: 0.,
                };
            }
        }
        // Bei stark abweichender Laufzeit einmal vor der Schlusskombination
        // taktgleich überblenden. Bei normalem Tempo läuft der Titel durch.
        if self.cue_pending && scene == Scene::Race && planai.is_some_and(|(s, _)| s >= 528.) {
            self.cue_pending = false;
            let rate = self.tracks[self.playing.index].rate;
            let bars = ((KOANA_LEAD_IN - self.playing.pos / rate) / KOANA_BAR).round();
            if bars != 0. {
                if self.playing.gain > 0. {
                    self.tail = self.playing;
                    self.playing.gain = 0.;
                }
                self.playing.pos += bars * KOANA_BAR * rate;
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
                Scene::Race => 1.,
                // Im Stadion lässt erst der Auslauf den Pegel zurückgehen.
                Scene::Finish if planai.is_some() => 1.,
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
            let jump = track.repeat * track.rate;
            let end = (track.audio.len() - 2) as f64;
            let blend = track.rate * CROSSFADE_SECS;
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
        if self.playing.gain == 0. && self.tail.gain == 0. {
            self.stadium.silence();
            return [0.; 2];
        }
        self.stadium.sample(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn koana_is_optional_and_only_selected_for_schladming() {
        use crate::course::Track::*;
        assert_eq!(Song::for_course(Schladming, false), Song::Mix2);
        assert_eq!(Song::for_course(Schladming, true), Song::Koana);
        assert_eq!(Song::for_course(Streif, true), Song::Herzschlag);
        assert_eq!(Song::for_course(Flachau, true), Song::Mix2);
    }

    #[test]
    fn koana_corrects_fast_and_slow_runs_once_on_whole_bars() {
        let mut m = Music::new(48000).unwrap();
        let song = if m.has_koana() {
            m.tracks.pop().unwrap()
        } else {
            // Für die Positionsprüfung genügt ein Teil des dekodierten Mix 1.
            let t = &mut m.tracks[0];
            Track {
                audio: t.audio.split_off((40. * t.rate) as usize),
                downbeat: KOANA_START,
                repeat: KOANA_START - CROSSFADE_SECS,
                ..*t
            }
        };
        let rate = song.rate;
        let race = control(Song::Koana, Scene::Race, 0.);
        m.sync(race, Some((530., 0.)));
        assert_eq!(m.selected, Song::Mix2 as u8);
        assert!(!m.cue_pending);
        m.tracks.push(song);

        for elapsed in [39., 45., 53.] {
            m.sync(control(Song::Koana, Scene::Countdown, 3.), Some((0., 0.)));
            assert!((m.playing.pos / rate - (KOANA_START - 3.)).abs() < 0.001);
            let before = (KOANA_START + elapsed) * rate;
            m.playing.pos = before;
            m.playing.gain = 1.;
            m.sync(race, Some((527., 0.)));
            assert_eq!(m.playing.pos, before);
            m.sync(race, Some((528., 0.)));
            let bars = (m.playing.pos - before) / (rate * KOANA_BAR);
            assert!((bars - bars.round()).abs() < 0.001);
            assert!((m.playing.pos / rate - KOANA_LEAD_IN).abs() <= KOANA_BAR / 2.);
            if elapsed == 45. {
                assert_eq!(m.playing.pos, before);
            } else {
                assert_eq!(m.tail.pos, before);
                assert_eq!(m.playing.gain, 0.);
            }
            assert!(m.sample().iter().all(|v| v.is_finite()));
            m.playing.pos += 3. * rate;
            let later = m.playing.pos;
            m.sync(race, Some((569., 0.)));
            assert_eq!(m.playing.pos, later);
        }
    }

    #[test]
    fn streif_start_follows_the_local_countdown_and_restart() {
        let mut m = Music::new(48000).unwrap();
        let remaining = |m: &Music| {
            let t = &m.tracks[m.playing.index];
            t.downbeat - m.playing.pos / t.rate
        };
        m.sync(control(Song::Herzschlag, Scene::Menu, 0.), None);
        m.sync(control(Song::Herzschlag, Scene::Countdown, 2.75), None);
        for _ in 0..36000 {
            m.sample();
        }
        m.sync(control(Song::Herzschlag, Scene::Countdown, 2.), None);
        assert!((remaining(&m) - 2.).abs() < 0.001);
        m.sync(control(Song::Herzschlag, Scene::Countdown, 3.), None);
        assert!((remaining(&m) - 3.).abs() < 0.001);
        for _ in 0..144000 {
            m.sample();
        }
        let pos = m.playing.pos;
        m.sync(control(Song::Herzschlag, Scene::Race, 0.), None);
        assert_eq!(m.playing.pos, pos);
        assert!(remaining(&m).abs() < 0.001);
    }

    #[test]
    fn all_tracks_loop_switch_and_pause() {
        let mut m = Music::new(48000).unwrap();
        for n in [Song::Mix2, Song::Mix1, Song::Herzschlag] {
            m.sync(control(n, Scene::Countdown, 3.), None);
            let track = &m.tracks[m.playing.index];
            let seconds = track.audio.len() as f64 / track.rate;
            if n == Song::Herzschlag {
                assert!((147. ..148.).contains(&seconds));
            } else {
                assert!((136. ..141.).contains(&seconds));
            }
            let end = track.audio.len() as f64;
            let rate = track.rate;
            let loop_start = if n == Song::Herzschlag {
                track.downbeat
            } else {
                track.repeat + CROSSFADE_SECS
            };
            m.sync(control(n, Scene::Race, 0.), None);
            let energy: f32 = (0..192000).map(|_| m.sample()[0].powi(2)).sum();
            assert!(energy > 2.);
            m.playing.pos = end - rate;
            for _ in 0..96000 {
                assert!(m.sample().iter().all(|v| v.abs() < 0.8));
            }
            assert!((m.playing.pos / rate - (loop_start + 1.)).abs() < 0.001);
            m.sync(control(n, Scene::Pause, 0.), None);
            for _ in 0..20000 {
                m.sample();
            }
            let pos = m.playing.pos;
            assert_eq!(m.sample(), [0.; 2]);
            assert_eq!(m.playing.pos, pos);
        }
        m.sync(0, None);
        assert_eq!(m.sample(), [0.; 2]);
    }
}
