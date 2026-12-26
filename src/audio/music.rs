//! Die MP3-Dateien werden vor dem Öffnen des Ausgabestreams dekodiert.
//! Der Audiothread benötigt weder Dateizugriffe noch neue Speicherblöcke.
use super::stadium::{Position, Stadium};
use symphonia::core::errors::Error;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Song {
    Off,
    Mix1,
    Mix2,
    Herzschlag,
    Koana,
    RufInsTal,
    AlzaLaVoce,
    TremaLaValle,
    AboveTheDivide,
    FjelletKaller,
    VolaSulleTofane,
    TamboursEclipse,
    Eisenwind,
    Stahlkante,
    EngadinerSturm,
    VentDuValais,
    KitzKocht,
}

impl Song {
    fn bit(self) -> u32 {
        1 << (self as u8)
    }

    pub fn for_course(course: crate::course::Track, loaded: u32) -> Self {
        match course {
            crate::course::Track::Streif => Self::Herzschlag,
            crate::course::Track::Schladming if loaded & Self::Koana.bit() != 0 => Self::Koana,
            crate::course::Track::Lauberhorn if loaded & Self::RufInsTal.bit() != 0 => {
                Self::RufInsTal
            }
            crate::course::Track::Saslong if loaded & Self::AlzaLaVoce.bit() != 0 => {
                Self::AlzaLaVoce
            }
            crate::course::Track::Stelvio if loaded & Self::TremaLaValle.bit() != 0 => {
                Self::TremaLaValle
            }
            crate::course::Track::Beaver if loaded & Self::AboveTheDivide.bit() != 0 => {
                Self::AboveTheDivide
            }
            crate::course::Track::Kvitfjell if loaded & Self::FjelletKaller.bit() != 0 => {
                Self::FjelletKaller
            }
            crate::course::Track::Cortina if loaded & Self::VolaSulleTofane.bit() != 0 => {
                Self::VolaSulleTofane
            }
            crate::course::Track::Eclipse if loaded & Self::TamboursEclipse.bit() != 0 => {
                Self::TamboursEclipse
            }
            crate::course::Track::Zauchensee if loaded & Self::Eisenwind.bit() != 0 => {
                Self::Eisenwind
            }
            crate::course::Track::Kandahar if loaded & Self::Stahlkante.bit() != 0 => {
                Self::Stahlkante
            }
            crate::course::Track::Corviglia if loaded & Self::EngadinerSturm.bit() != 0 => {
                Self::EngadinerSturm
            }
            crate::course::Track::Nationale if loaded & Self::VentDuValais.bit() != 0 => {
                Self::VentDuValais
            }
            crate::course::Track::Ganslern if loaded & Self::KitzKocht.bit() != 0 => {
                Self::KitzKocht
            }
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
    song: Song,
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
    fn local_mp3(name: &str) -> Option<Vec<u8>> {
        // Im Cargo-Projekt neben src, bei einer ausgelieferten Version
        // neben der ausführbaren Datei. Keine Suche im Arbeitsverzeichnis.
        let exe = std::env::current_exe().ok()?;
        let project = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let root = if exe.starts_with(project.join("target")) {
            project
        } else {
            exe.parent()?
        };
        let path = root.join("assets").join(name);
        let meta = path.metadata().ok()?;
        if !meta.is_file() || meta.len() > 16 * 1024 * 1024 {
            return None;
        }
        std::fs::read(path).ok()
    }

    fn ruf_ins_tal() -> Option<Self> {
        // Erster kräftiger Takt auf Grün, letzter voller Takt vor dem Ausklang.
        const START: f64 = 3.433;
        let track = Self::decode(
            Song::RufInsTal,
            Self::local_mp3("lauberhorn-ruf-ins-tal.mp3")?,
            0.,
            START,
            START - CROSSFADE_SECS,
            Some(138.440),
        )
        .ok()?;
        // Kein vorzeitiger Loop bei einer abgebrochenen Datei.
        (track.audio.len() as f64 >= 138.4 * track.rate).then_some(track)
    }

    fn alza_la_voce() -> Option<Self> {
        // Fassung 2: Der Sänger fragt im Countdown, die Fans antworten auf Grün.
        // Für die Schleife unter dem letzten Gesang das instrumentale Intro einblenden.
        let track = Self::decode(
            Song::AlzaLaVoce,
            Self::local_mp3("saslong-alza-la-voce.mp3")?,
            0.,
            12.486,
            0.197,
            None,
        )
        .ok()?;
        let duration = track.audio.len() as f64 / track.rate;
        ((duration - 146.76).abs() < 1.).then_some(track)
    }

    fn trema_la_valle() -> Option<Self> {
        // Fassung 2, inklusive MP3-Vorlauf. Der Ruf endet auf dem Startschlag.
        const START: f64 = 14.521;
        let mut track = Self::decode(
            Song::TremaLaValle,
            Self::local_mp3("stelvio-trema-la-valle.mp3")?,
            6.522,
            START,
            START - CROSSFADE_SECS,
            None,
        )
        .ok()?;
        let duration = track.audio.len() as f64 / track.rate;
        if (duration - 144.).abs() >= 1. {
            return None;
        }
        // Beim Wiederholen vor dem leisen Ausklang auf den Starttakt überblenden.
        track
            .audio
            .truncate((140.212 * track.rate).round() as usize);
        Some(track)
    }

    // Vollständiges Intro im Menü, Start und Schleife auf demselben Takt.
    fn local_course(song: Song, file: &str, start: f64, expected_secs: f64) -> Option<Self> {
        let track = Self::decode(
            song,
            Self::local_mp3(file)?,
            0.,
            start,
            start - CROSSFADE_SECS,
            None,
        )
        .ok()?;
        let duration = track.audio.len() as f64 / track.rate;
        ((duration - expected_secs).abs() < 1.).then_some(track)
    }

    fn koana() -> Option<Self> {
        let track = Self::decode(
            Song::Koana,
            Self::local_mp3("wer-geht-heit-hoam.mp3")?,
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
        song: Song,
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
            song,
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
                Song::Mix1,
                include_bytes!("../../assets/hundertvierzig-1.mp3"),
                8.,
                8.,
                8.,
                None,
            )?,
            Track::decode(
                Song::Mix2,
                include_bytes!("../../assets/hundertvierzig-2.mp3"),
                25.,
                5.,
                25.,
                None,
            )?,
            // Der letzte Takt geht wieder in den Einsatz am Start über.
            Track::decode(
                Song::Herzschlag,
                include_bytes!("../../assets/herzschlag-am-hahnenkamm.mp3"),
                8.339,
                HERZSCHLAG_START,
                HERZSCHLAG_START - CROSSFADE_SECS,
                Some(147.939),
            )?,
        ];
        tracks.extend(Track::koana());
        // Ganslern, Fassung 1. Mit dem zweiten B-Teil auf Grün setzt
        // das Finale bei 70,73 s nach rund 44 s Fahrzeit ein.
        tracks.extend(Track::local_course(
            Song::KitzKocht,
            "ganslern-kitz-kocht.mp3",
            26.578,
            89.96,
        ));
        tracks.extend(Track::ruf_ins_tal());
        tracks.extend(Track::alza_la_voce());
        tracks.extend(Track::trema_la_valle());
        // Beaver Creek, Fassung 5. Erster kräftiger Einsatz samt MP3-Vorlauf.
        tracks.extend(Track::local_course(
            Song::AboveTheDivide,
            "beaver-creek-above-the-divide.mp3",
            6.578,
            146.12,
        ));
        // Kvitfjell, Fassung 2. Zweiter kräftiger Einsatz.
        tracks.extend(Track::local_course(
            Song::FjelletKaller,
            "kvitfjell-fjellet-kaller.mp3",
            6.638,
            148.16,
        ));
        // Cortina, Fassung 2. Der erste Ruf beginnt beim Startsignal.
        tracks.extend(Track::local_course(
            Song::VolaSulleTofane,
            "cortina-vola-sulle-tofane.mp3",
            11.151,
            138.76,
        ));
        // Courchevel, Fassung 4. Kräftiger Takt nach dem leisen Auftakt.
        tracks.extend(Track::local_course(
            Song::TamboursEclipse,
            "courchevel-les-tambours-de-leclipse.mp3",
            6.928,
            122.,
        ));
        // Zauchensee, Fassung 26. Kräftiger Einsatz nach dem kurzen Break samt MP3-Vorlauf.
        tracks.extend(Track::local_course(
            Song::Eisenwind,
            "zauchensee-eisenwind.mp3",
            24.747,
            142.76,
        ));
        // Garmisch, Rennfassung 10. Kräftiger Takt bei 14,277 s plus MP3-Vorlauf.
        tracks.extend(Track::local_course(
            Song::Stahlkante,
            "kandahar-stahlkante.mp3",
            14.300,
            137.60,
        ));
        // St. Moritz, Fassung 5. Takt auf Grün bei 7,651 s plus MP3-Vorlauf.
        tracks.extend(Track::local_course(
            Song::EngadinerSturm,
            "corviglia-engadiner-sturm.mp3",
            7.675,
            134.68,
        ));
        // Crans-Montana, Walliser Fassung 4. Takt bei 18,765 s plus MP3-Vorlauf.
        tracks.extend(Track::local_course(
            Song::VentDuValais,
            "nationale-vent-du-valais.mp3",
            18.788,
            135.,
        ));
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

    pub fn loaded_songs(&self) -> u32 {
        self.tracks.iter().fold(0, |mask, t| mask | t.song.bit())
    }

    // Optionale Dateien können unabhängig fehlen. Die Song-ID ist kein Index.
    fn index_of(&self, id: u8) -> Option<usize> {
        self.tracks.iter().position(|t| t.song as u8 == id)
    }

    pub fn sync(&mut self, control: u32, position: Option<Position>) {
        let [mut selected, area, lo, hi] = control.to_le_bytes();
        let mut index = self.index_of(selected);
        if selected != Song::Off as u8 && index.is_none() {
            selected = Song::Mix2 as u8;
            index = self.index_of(selected);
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
            .sync(position, scene, entering || selected != self.selected);
        self.countdown_ms = countdown_ms;
        if selected != self.selected || entering {
            self.cue_pending = selected == Song::Koana as u8;
            self.tail = self.playing;
            self.playing = Voice::default();
            if let Some(index) = index {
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
        if self.cue_pending
            && scene == Scene::Race
            && matches!(position, Some((crate::course::Track::Schladming, s, _)) if s >= 528.)
        {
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
                Scene::Finish if position.is_some() => 1.,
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
    fn course_music_respects_each_optional_file_independently() {
        use crate::course::{Track::*, ALL, SLALOMS};
        let optional = [
            Song::Koana,
            Song::RufInsTal,
            Song::AlzaLaVoce,
            Song::TremaLaValle,
            Song::AboveTheDivide,
            Song::FjelletKaller,
            Song::VolaSulleTofane,
            Song::TamboursEclipse,
            Song::Eisenwind,
            Song::Stahlkante,
            Song::EngadinerSturm,
            Song::VentDuValais,
            Song::KitzKocht,
        ];
        for files in 0..(1 << optional.len()) {
            let mut loaded = 0;
            for (slot, song) in optional.iter().enumerate() {
                if files & (1 << slot) != 0 {
                    loaded |= song.bit();
                }
            }
            for course in ALL.into_iter().chain(SLALOMS) {
                let expected = match course {
                    Streif => Song::Herzschlag,
                    Schladming if files & 1 != 0 => Song::Koana,
                    Lauberhorn if files & 2 != 0 => Song::RufInsTal,
                    Saslong if files & 4 != 0 => Song::AlzaLaVoce,
                    Stelvio if files & 8 != 0 => Song::TremaLaValle,
                    Beaver if files & 16 != 0 => Song::AboveTheDivide,
                    Kvitfjell if files & 32 != 0 => Song::FjelletKaller,
                    Cortina if files & 64 != 0 => Song::VolaSulleTofane,
                    Eclipse if files & 128 != 0 => Song::TamboursEclipse,
                    Zauchensee if files & 256 != 0 => Song::Eisenwind,
                    Kandahar if files & 512 != 0 => Song::Stahlkante,
                    Corviglia if files & 1024 != 0 => Song::EngadinerSturm,
                    Nationale if files & 2048 != 0 => Song::VentDuValais,
                    Ganslern if files & 4096 != 0 => Song::KitzKocht,
                    _ => Song::Mix2,
                };
                assert_eq!(
                    Song::for_course(course, loaded),
                    expected,
                    "{course:?} {files:013b}"
                );
            }
        }
    }

    #[test]
    fn course_start_loop_and_missing_file_fallback() {
        let mut m = Music::new(48000).unwrap();
        m.tracks.retain(|t| t.song != Song::Koana);
        for song in [
            Song::RufInsTal,
            Song::AlzaLaVoce,
            Song::TremaLaValle,
            Song::AboveTheDivide,
            Song::FjelletKaller,
            Song::VolaSulleTofane,
            Song::TamboursEclipse,
            Song::Eisenwind,
            Song::Stahlkante,
            Song::EngadinerSturm,
            Song::VentDuValais,
            Song::KitzKocht,
        ] {
            let race = control(song, Scene::Race, 0.);
            if m.index_of(song as u8).is_some() {
                m.sync(control(song, Scene::Menu, 0.), None);
                let preview = &m.tracks[m.playing.index];
                assert_eq!(preview.song, song);
                assert_eq!(m.playing.pos, preview.menu * preview.rate);
                m.sync(control(song, Scene::Countdown, 3.), None);
                let t = &m.tracks[m.playing.index];
                assert_eq!(t.song, song);
                let (start, rate, end) = (t.downbeat, t.rate, t.audio.len() as f64);
                let loop_start = t.repeat + CROSSFADE_SECS;
                assert!((m.playing.pos / rate + 3. - start).abs() < 0.001);
                for _ in 0..144000 {
                    m.sample();
                }
                m.sync(race, None);
                assert!(!m.cue_pending);
                assert!((m.playing.pos / rate - start).abs() < 0.001);
                assert!((0..48000).map(|_| m.sample()[0].powi(2)).sum::<f32>() > 1.);
                m.playing.pos = end - 2. * rate;
                for _ in 0..144000 {
                    assert!(m.sample().iter().all(|v| v.is_finite()));
                }
                assert!((m.playing.pos / rate - loop_start - 1.).abs() < 0.001);
                m.sync(control(Song::Koana, Scene::Race, 0.), None);
                assert_eq!(m.selected, Song::Mix2 as u8);
                // Vor dem Entfernen die ausklingende Stimme ausblenden.
                for _ in 0..16000 {
                    m.sample();
                }
                m.tracks.retain(|t| t.song != song);
            }
            m.sync(race, None);
            assert_eq!(m.tracks[m.playing.index].song, Song::Mix2);
            assert!(!m.cue_pending);
        }
    }

    #[test]
    fn koana_corrects_fast_and_slow_runs_once_on_whole_bars() {
        let mut m = Music::new(48000).unwrap();
        let song = if let Some(index) = m.index_of(Song::Koana as u8) {
            m.tracks.remove(index)
        } else {
            // Für die Positionsprüfung genügt ein Teil des dekodierten Mix 1.
            let t = &mut m.tracks[0];
            Track {
                song: Song::Koana,
                audio: t.audio.split_off((40. * t.rate) as usize),
                downbeat: KOANA_START,
                repeat: KOANA_START - CROSSFADE_SECS,
                ..*t
            }
        };
        let rate = song.rate;
        let race = control(Song::Koana, Scene::Race, 0.);
        m.sync(race, Some((crate::course::Track::Schladming, 530., 0.)));
        assert_eq!(m.selected, Song::Mix2 as u8);
        assert!(!m.cue_pending);
        m.tracks.push(song);

        for elapsed in [39., 45., 53.] {
            m.sync(
                control(Song::Koana, Scene::Countdown, 3.),
                Some((crate::course::Track::Schladming, 0., 0.)),
            );
            assert!((m.playing.pos / rate - (KOANA_START - 3.)).abs() < 0.001);
            let before = (KOANA_START + elapsed) * rate;
            m.playing.pos = before;
            m.playing.gain = 1.;
            m.sync(race, Some((crate::course::Track::Schladming, 527., 0.)));
            assert_eq!(m.playing.pos, before);
            m.sync(race, Some((crate::course::Track::Schladming, 528., 0.)));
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
            m.sync(race, Some((crate::course::Track::Schladming, 569., 0.)));
            assert_eq!(m.playing.pos, later);
        }
    }

    #[test]
    fn ganslern_plays_the_local_song_through_the_stadium_on_both_runs() {
        use crate::course::{set_second_run, Track as Hill};
        if Track::local_mp3("ganslern-kitz-kocht.mp3").is_none() {
            return;
        }
        let mut m = Music::new(24000).unwrap();
        Hill::Ganslern.during(|| {
            for second in [false, true] {
                set_second_run(second);
                let hill = crate::course::active();
                let song = Song::for_course(hill, m.loaded_songs());
                assert_eq!(song, Song::KitzKocht);
                m.sync(control(song, Scene::Countdown, 3.), Some((hill, 0., 0.)));
                for _ in 0..72000 {
                    m.sample();
                }
                let t = &m.tracks[m.playing.index];
                assert_eq!(t.song, song);
                let (start, rate) = (t.downbeat, t.rate);
                assert!((m.playing.pos / rate - start).abs() < 0.001);
                for sec in 0..49 {
                    let s = hill.info().length * sec as f32 / 49.;
                    m.sync(control(song, Scene::Race, 0.), Some((hill, s, 0.)));
                    let power: f32 = (0..24000).map(|_| m.sample()[0].powi(2)).sum();
                    assert!(power.is_finite() && power > 0.001, "Ganslern bei {s} m");
                }
                assert!((m.playing.pos / rate - start - 49.).abs() < 0.001);
            }
            set_second_run(false);
        });
    }

    #[test]
    fn schladming_plays_from_the_countdown_into_the_upper_slope_without_seeking() {
        let mut m = Music::new(24000).unwrap();
        let hill = crate::course::Track::Schladming;
        let song = Song::for_course(hill, m.loaded_songs());
        m.sync(control(song, Scene::Countdown, 3.), Some((hill, 0., 0.)));
        for _ in 0..72000 {
            m.sample();
        }
        let title = &m.tracks[m.playing.index];
        assert!((title.downbeat - m.playing.pos / title.rate).abs() < 0.001);
        let start = m.playing.pos;
        let rate = title.rate;
        for meter in 0..=126 {
            m.sync(
                control(song, Scene::Race, 0.),
                Some((hill, meter as f32, 0.)),
            );
            let power: f32 = (0..2400).map(|_| m.sample()[0].powi(2)).sum();
            if meter == 58 || meter == 126 {
                assert!(power > 0.001, "Oberhang bei {meter} m");
            }
        }
        assert!(((m.playing.pos - start) / rate - 12.7).abs() < 0.001);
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
