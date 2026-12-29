//! Eigene Bestzeiten, weitere Zielfahrten und getrennte Duellgegner.
mod export;
mod history;
mod import;
mod removal;
mod transfer;
use crate::race::{splits, Rider, STEP};
use crate::weather::Weather;
pub use history::{Entry, Origin};
pub use removal::Removal;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

fn signature() -> &'static [u8] {
    use crate::course::Track;
    match crate::course::active() {
        Track::Streif => b"GST3200\x02",
        Track::Lauberhorn => b"GST4480\x01",
        Track::Saslong => b"GST3446\x01",
        Track::Stelvio => b"GST3250\x01",
        Track::Kandahar => b"GST3330\x01",
        Track::Corviglia => b"GST3050\x01",
        Track::Nationale => b"GST3600\x01",
        Track::Beaver => b"GST2623\x01",
        Track::Kvitfjell => b"GST3035\x01",
        Track::Cortina => b"GST2660\x01",
        Track::Eclipse => b"GST3100\x01",
        Track::Zauchensee => b"GST3005\x01",
        Track::Schladming => b"GSL0596\x01",
        Track::Ganslern => b"GSLGANS\x01",
        Track::Campiglio => b"GSLCAMP\x01",
        Track::Levi => b"GSLLEVI\x01",
        Track::Adelboden => b"GSLADEL\x01",
        Track::WengenSlalom => b"GSLWENG\x01",
        Track::Flachau => b"GSLFLAC\x01",
    }
}
const MAX_BYTES: u64 = 1024 * 1024;
const SAMPLE_BYTES: usize = 16 * 4;

pub const RIVAL: &str = "LeDaniii";

#[derive(Clone)]
pub struct Run {
    name: String,
    samples: Rc<[Rider]>,
}

impl Run {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn result(&self) -> f32 {
        self.samples.last().unwrap().result()
    }

    // Nur an der Bestzeiten-Tafel laden. Die Fahrt gehört nie zum
    // Spielerprofil, selbst wenn dessen Anzeigename identisch ist.
    pub fn rival(weather: Weather) -> Option<Self> {
        use crate::course::{self, Track::*};
        if !crate::sport::ski() || course::second_run() {
            return None;
        }
        let bytes: &[u8] = match (course::active(), weather) {
            (Streif, Weather::Original) => include_bytes!("../assets/duell/streif.gst"),
            (Lauberhorn, Weather::Original) => include_bytes!("../assets/duell/lauberhorn.gst"),
            (Saslong, Weather::Original) => include_bytes!("../assets/duell/saslong.gst"),
            (Stelvio, Weather::Original) => include_bytes!("../assets/duell/stelvio.gst"),
            (Kandahar, Weather::Original) => include_bytes!("../assets/duell/kandahar.gst"),
            (Corviglia, Weather::Original) => include_bytes!("../assets/duell/corviglia.gst"),
            (Nationale, Weather::Original) => include_bytes!("../assets/duell/nationale.gst"),
            (Beaver, Weather::Original) => include_bytes!("../assets/duell/beaver.gst"),
            (Kvitfjell, Weather::Original) => include_bytes!("../assets/duell/kvitfjell.gst"),
            (Cortina, Weather::Original) => include_bytes!("../assets/duell/cortina.gst"),
            (Eclipse, Weather::Original) => include_bytes!("../assets/duell/eclipse.gst"),
            (Zauchensee, Weather::Original) => include_bytes!("../assets/duell/zauchensee.gst"),
            (Schladming, Weather::Original) => include_bytes!("../assets/duell/schladming.gst"),
            (Ganslern, Weather::Original) => include_bytes!("../assets/duell/ganslern.gst"),
            (Streif, Weather::Powder) => include_bytes!("../assets/duell/streif-powder.gst"),
            (Schladming, Weather::Powder) => {
                include_bytes!("../assets/duell/schladming-powder.gst")
            }
            _ => return None,
        };
        let run = Self::decode(bytes)?;
        let last = run.samples.last()?;
        (run.name == RIVAL && last.next_gate == course::gates().len()).then_some(run)
    }

    fn encode(&self) -> Vec<u8> {
        let mut bytes = signature().to_vec();
        // Das obere Bit kennzeichnet die Erweiterung um Rodel und Sturzphase.
        bytes.push(self.name.len() as u8 | 0x80);
        // Bit 7 der Ausrüstung kündigt drei zusätzliche Zähler pro Bild an.
        // Bestehende Fahrten mit oder ohne Ausrüstung bleiben lesbar.
        let contacts = self.samples.iter().any(|r| r.contact != Default::default());
        bytes.push(self.samples.last().unwrap().kit.code() | ((contacts as u8) << 7));
        bytes.extend(self.name.as_bytes());
        for r in self.samples.iter() {
            for v in [
                r.s,
                r.x,
                r.speed,
                r.vx,
                r.lean,
                r.tuck,
                r.brake,
                r.air,
                r.vy,
                r.time,
                r.penalty,
                r.impact,
                r.shift,
                r.top_speed,
            ] {
                bytes.extend(v.to_le_bytes());
            }
            bytes.extend((r.next_gate as u32).to_le_bytes());
            bytes.extend(r.missed.to_le_bytes());
            bytes.extend(r.fall.to_le_bytes());
            if contacts {
                bytes.extend(r.contact.bytes());
            }
        }
        bytes.extend(checksum(&bytes).to_le_bytes());
        bytes
    }

    fn save(&self, dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dir)?;
        // Namen gelangen nie direkt in den Pfad. Erst die vollständig
        // geschriebene Datei ersetzt den bisherigen Rekord.
        let path = dir.join(format!(
            "{:016x}.gst",
            checksum(self.name.to_lowercase().as_bytes())
        ));
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, self.encode())?;
        fs::rename(tmp, path)
    }

    fn read(path: &Path) -> Option<Self> {
        let meta = fs::symlink_metadata(path).ok()?;
        if path.extension()?.to_str()? != "gst" || !meta.is_file() || meta.len() > MAX_BYTES {
            return None;
        }
        Self::decode(&fs::read(path).ok()?)
    }

    fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() as u64 > MAX_BYTES {
            return None;
        }
        let (body, hash) = bytes.split_at_checked(bytes.len().checked_sub(8)?)?;
        if checksum(body).to_le_bytes() != hash {
            return None;
        }
        // Frühere Crans-Geister lagen schon separat, trugen aber noch die Streif-Kennung.
        let payload = body.strip_prefix(signature()).or_else(|| {
            if crate::course::nationale() {
                body.strip_prefix(b"GST3200\x02")
            } else {
                None
            }
        })?;
        let (&len, body) = payload.split_first()?;
        let (kit, size, body) = if len & 0x80 != 0 {
            let (&code, bytes) = body.split_first()?;
            let extra = if code & 0x80 != 0 { 3 } else { 0 };
            (
                crate::kit::Kit::from_code(code & 0x7f)?,
                SAMPLE_BYTES + 2 + extra,
                bytes,
            )
        } else {
            (crate::kit::Kit::default(), SAMPLE_BYTES, body)
        };
        let (name, data) = body.split_at_checked((len & 0x7f) as usize)?;
        let name = std::str::from_utf8(name).ok()?.to_owned();
        if name != display_name(&name) || !data.len().is_multiple_of(size) {
            return None;
        }
        let mut samples = Vec::<Rider>::with_capacity(data.len() / size);
        for bytes in data.chunks_exact(size) {
            let mut chunks = bytes.chunks_exact(4);
            let mut number = || {
                let f = f32::from_le_bytes(chunks.next()?.try_into().ok()?);
                (f.is_finite() && f.abs() < 10000.).then_some(f)
            };
            let fall = if size > SAMPLE_BYTES {
                i16::from_le_bytes(bytes[SAMPLE_BYTES..SAMPLE_BYTES + 2].try_into().ok()?)
            } else {
                0
            };
            if fall.unsigned_abs() > crate::race::FALL_STEPS as u16 {
                return None;
            }
            let mut r = Rider {
                kit,
                fall,
                landing: Default::default(),
                rebound: Default::default(),
                contact: if size == SAMPLE_BYTES + 5 {
                    crate::race::piste::Contact::read(bytes[SAMPLE_BYTES + 2..].try_into().ok()?)?
                } else {
                    Default::default()
                },
                s: number()?,
                x: number()?,
                speed: number()?,
                vx: number()?,
                lean: number()?,
                tuck: number()?,
                brake: number()?,
                air: number()?,
                vy: number()?,
                time: number()?,
                penalty: number()?,
                impact: number()?,
                shift: number()?,
                top_speed: number()?,
                next_gate: u32::from_le_bytes(chunks.next()?.try_into().ok()?) as usize,
                missed: u32::from_le_bytes(chunks.next()?.try_into().ok()?),
                tips_inside: [None; 2],
            };
            if let Some(prev) = samples.last() {
                if r.time <= prev.time || r.s < prev.s || r.penalty < prev.penalty {
                    return None;
                }
                if crate::race::streif::active_ski() {
                    r.follow_landing(prev);
                } else if crate::sport::ski() && crate::course::slalom() {
                    r.follow_rebound(prev);
                }
            } else if r.time != 0. || r.s != 0. || r.penalty != 0. {
                return None;
            }
            samples.push(r);
        }
        if !samples.last()?.finished() {
            return None;
        }
        Some(Self {
            name,
            samples: samples.into(),
        })
    }
}

fn checksum(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325, |h, &b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}

fn display_name(name: &str) -> String {
    let value: String = name
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(24)
        .collect();
    if value.trim().is_empty() {
        "Gast".into()
    } else {
        value.trim().into()
    }
}

#[derive(Default)]
pub struct Records {
    dir: Option<PathBuf>,
    root: Option<PathBuf>,
    runs: BTreeMap<String, Run>,
    name: String,
    previous: Option<Run>,
    current: Vec<Rider>,
    last: Rider,
}

impl Records {
    pub fn load(weather: Weather) -> Self {
        crate::profile::data_dir()
            .map(|root| Self::load_at(&root, weather))
            .unwrap_or_default()
    }

    pub(crate) fn load_at(root: &Path, weather: Weather) -> Self {
        let mut table = Self::from_dir(Self::course_dir(root, weather));
        table.root = Some(root.to_owned());
        table
    }

    pub(crate) fn profile_root(&self) -> Option<&Path> {
        self.root.as_deref()
    }

    fn course_dir(root: &Path, weather: Weather) -> PathBuf {
        use crate::{course, sport};
        let base = if sport::ski() {
            "Bestzeiten-Schi"
        } else {
            "Bestzeiten"
        };
        let layout = if course::second_run() {
            "Haarnadeln2"
        } else if course::slalom() {
            "Haarnadeln"
        } else if sport::ski() {
            "Linienwahl"
        } else {
            ""
        };
        root.join(base)
            .join(course::info().name)
            .join(layout)
            .join(weather.folder())
    }

    fn from_dir(dir: PathBuf) -> Self {
        let mut runs = BTreeMap::new();
        if let Ok(files) = fs::read_dir(&dir) {
            for file in files.flatten() {
                if let Some(run) = Run::read(&file.path()) {
                    runs.insert(run.name.to_lowercase(), run);
                }
            }
        }
        Self {
            dir: Some(dir),
            runs,
            ..Self::default()
        }
    }

    pub fn begin(&mut self, name: &str, opponent: Option<&Run>) {
        self.name = display_name(name);
        self.previous = opponent
            .or_else(|| self.runs.get(&self.name.to_lowercase()))
            .cloned();
        self.current.clear();
        self.last = Rider::new(0.);
        self.current.push(self.last);
    }

    pub fn record(&mut self, r: &Rider) {
        if r.time == 0. && self.current.len() == 1 {
            self.current[0] = *r;
            self.last = *r;
            return;
        }
        if self.current.is_empty() || r.time <= self.last.time {
            return;
        }
        // 15 Hz. An Toren und Zwischenzeiten beide angrenzenden
        // Simulationsschritte erhalten, damit Strafzeiten exakt umspringen.
        let crossing = r.next_gate != self.last.next_gate
            || splits().iter().any(|&s| self.last.s < s && s <= r.s);
        let sample = self.current.last().unwrap();
        if crossing && sample.time < self.last.time {
            self.current.push(self.last);
            self.current.push(*r);
        } else if crossing || r.finished() || r.time - sample.time >= 7.5 * STEP {
            self.current.push(*r);
        }
        self.last = *r;
    }

    pub fn ghost(&self, time: f32) -> Option<Rider> {
        let samples = &self.previous.as_ref()?.samples;
        if !time.is_finite() || time < 0. {
            return None;
        }
        let i = samples.partition_point(|r| r.time < time);
        let b = samples.get(i)?;
        if i == 0 || time == b.time {
            return Some(*b);
        }
        let a = samples[i - 1];
        let t = (time - a.time) / (b.time - a.time);
        let blend = |x: f32, y: f32| x + (y - x) * t;
        Some(Rider {
            time,
            fall: if a.fall != 0 && a.fall.signum() == b.fall.signum() {
                blend(a.fall as f32, b.fall as f32).round() as i16
            } else {
                a.fall
            },
            s: blend(a.s, b.s),
            x: blend(a.x, b.x),
            speed: blend(a.speed, b.speed),
            vx: blend(a.vx, b.vx),
            lean: blend(a.lean, b.lean),
            tuck: blend(a.tuck, b.tuck),
            brake: blend(a.brake, b.brake),
            air: blend(a.air, b.air),
            vy: blend(a.vy, b.vy),
            impact: blend(a.impact, b.impact),
            rebound: b.rebound.interpolate(a.rebound, t),
            shift: if crate::course::slalom() || b.shift >= a.shift {
                blend(a.shift, b.shift)
            } else {
                a.shift
            },
            top_speed: blend(a.top_speed, b.top_speed),
            ..a
        })
    }

    pub fn split(&self, index: usize) -> Option<f32> {
        let s = *splits().get(index)?;
        let samples = &self.previous.as_ref()?.samples;
        let i = samples.partition_point(|r| r.s < s);
        let b = samples.get(i)?;
        let a = samples.get(i.checked_sub(1)?)?;
        Some(a.time + (b.time - a.time) * (s - a.s) / (b.s - a.s) + b.penalty)
    }

    // Dieselbe Fahrt wie bei den Zwischenzeiten, auch nach einem neuen Rekord.
    pub fn previous_result(&self) -> Option<f32> {
        self.previous.as_ref().map(Run::result)
    }

    pub fn best(&self, name: &str) -> Option<f32> {
        self.runs
            .get(&display_name(name).to_lowercase())
            .map(Run::result)
    }

    pub fn finish(&mut self, r: &Rider) -> Result<bool, String> {
        if self.current.is_empty() || !r.finished() || r.time <= 0. || !r.result().is_finite() {
            return Ok(false);
        }
        self.record(r);
        let run = Run {
            name: self.name.clone(),
            samples: std::mem::take(&mut self.current).into(),
        };
        // Die aktuelle Bestfahrt ist schon die erste Kopie. Beim Verbessern
        // erst die bisherige Fahrt sichern, dann den Rekord ersetzen.
        let key = self.name.to_lowercase();
        if let Some(previous) = self.runs.get(&key) {
            if previous.result() <= run.result() {
                if let Some(dir) = &self.dir {
                    run.archive(dir)?;
                }
                return Ok(false);
            }
            if let Some(dir) = &self.dir {
                previous.archive(dir)?;
            }
        }
        let stored = self.dir.as_ref().is_some_and(|path| run.save(path).is_ok());
        self.runs.insert(key, run);
        if !stored {
            return Err("Bestzeit nur für diese Sitzung gespeichert.".into());
        }
        Ok(true)
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::race::length;

    pub(crate) struct Temp(pub(crate) PathBuf);
    impl Temp {
        pub(crate) fn new() -> Self {
            let id = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir().join(format!(
                "gipfelsturm-{}-{id}-{}",
                std::process::id(),
                std::thread::current().name().unwrap().replace(':', "_")
            ));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn duels_use_real_finishes_only_for_the_recorded_course_and_weather() {
        use crate::course::{self, Track};
        use crate::sport::Sport;
        Sport::Schi.during(|| {
            for track in course::ALL.into_iter().chain(course::SLALOMS) {
                track.during(|| {
                    for weather in crate::weather::OPTIONS {
                        let available = (weather == Weather::Original
                            && (!track.is_slalom()
                                || matches!(track, Track::Schladming | Track::Ganslern)))
                            || (weather == Weather::Powder
                                && matches!(track, Track::Streif | Track::Schladming));
                        let target = Run::rival(weather);
                        assert_eq!(target.is_some(), available, "{track:?} {weather:?}");
                        let Some(run) = target else { continue };
                        let last = run.samples.last().unwrap();
                        assert!(last.finished());
                        assert_eq!(last.penalty, 2. * last.missed as f32);
                        let mut table = Records::default();
                        table.begin("Gast", Some(&run));
                        assert!(table.split(0).unwrap() < table.split(1).unwrap());
                        assert!(table.split(1).unwrap() < run.result());
                        assert_eq!(table.ghost(last.time).unwrap().result(), run.result());
                        assert_eq!(table.previous_result(), Some(run.result()));
                        assert!(table.best("Gast").is_none());
                        assert!(table.best(RIVAL).is_none());
                        if track == Track::Corviglia {
                            assert_eq!((run.result() * 100.).round(), 8393.);
                        }
                    }
                    Sport::Rodel.during(|| assert!(Run::rival(Weather::Original).is_none()));
                });
            }
        });
    }

    #[test]
    fn finish_keeps_slower_runs_and_retired_bests_available_for_export() {
        crate::sport::Sport::Schi.during(|| {
            crate::course::Track::Corviglia.during(|| {
                let dir = Temp::new();
                let rival = Run::rival(Weather::Original).unwrap();
                let mut records = Records::from_dir(dir.0.clone());
                for (scale, best) in [(1.02, true), (1.04, false), (1., true)] {
                    records.begin(RIVAL, None);
                    for mut rider in rival.samples.iter().copied() {
                        rider.time *= scale;
                        if rider.finished() {
                            assert_eq!(records.finish(&rider).unwrap(), best);
                        } else {
                            records.record(&rider);
                        }
                    }
                }
                let loaded = Records::from_dir(dir.0.clone());
                assert_eq!(loaded.best(RIVAL), Some(rival.result()));
                let rows = loaded.entries(None);
                assert_eq!(rows.len(), 3);
                assert_eq!(Entry::top(&rows), vec![0]);
                for row in &rows {
                    assert!(row.local);
                    let run = row.load().unwrap();
                    assert!(run.portable(Weather::Original).is_ok());
                    assert_eq!(row.time, run.result());
                }
            });
        });
    }

    #[test]
    fn duel_does_not_replace_a_personal_record_with_the_same_name() {
        crate::sport::Sport::Schi.during(|| {
            crate::course::Track::Corviglia.during(|| {
                let dir = Temp::new();
                let rival = Run::rival(Weather::Original).unwrap();
                rival.save(&dir.0).unwrap();
                let mut records = Records::from_dir(dir.0.clone());
                assert_eq!(records.entries(Some(rival.clone())).len(), 1);
                records.begin(RIVAL, Some(&rival));
                let faster = rival.result() - 0.5;
                assert!(records.finish(&goal(faster, 0.)).unwrap());
                assert_eq!(records.previous_result(), Some(rival.result()));
                let mut loaded = Records::from_dir(dir.0.clone());
                assert_eq!(loaded.best(RIVAL), Some(faster));
                assert_eq!(loaded.entries(Some(rival.clone())).len(), 2);
                assert!(loaded
                    .entries(Some(rival.clone()))
                    .iter()
                    .all(|row| row.local));
                loaded.begin(RIVAL, None);
                assert_eq!(loaded.previous_result(), Some(faster));
                loaded.begin(RIVAL, Some(&rival));
                assert_eq!(loaded.previous_result(), Some(rival.result()));
                assert_eq!(
                    Run::rival(Weather::Original).unwrap().result(),
                    rival.result()
                );
            });
        });
    }

    #[test]
    fn ski_ghost_keeps_independent_edge_and_knee_phases() {
        use crate::race::piste::Contact;
        let dir = Temp::new();
        let contact = Contact::read([22, 6, 14]).unwrap();
        let run = Run {
            name: "Spur".into(),
            samples: Rc::from([
                Rider::new(0.),
                Rider {
                    s: 114.,
                    time: 6.,
                    contact,
                    ..Rider::new(0.)
                },
                goal(90., 0.),
            ]),
        };
        run.save(&dir.0).unwrap();
        let path = fs::read_dir(&dir.0)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(Run::read(&path).unwrap().samples[1].contact, contact);
        assert!(Contact::read([255, 0, 0]).is_none());
    }

    #[test]
    fn ghosts_keep_equipment_and_falls_and_accept_legacy_runs() {
        let dir = Temp::new();
        let kit = crate::kit::Kit { sled: 2, rail: 1 };
        let run = Run {
            name: "Mira".into(),
            samples: Rc::from([
                Rider {
                    kit,
                    ..Rider::default()
                },
                Rider {
                    kit,
                    fall: -160,
                    s: 400.,
                    time: 24.,
                    ..Rider::default()
                },
                Rider {
                    kit,
                    ..goal(115., 0.)
                },
            ]),
        };
        run.save(&dir.0).unwrap();
        let path = fs::read_dir(&dir.0)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let restored = Run::read(&path).unwrap();
        assert_eq!(restored.samples[1].fall, -160);
        assert_eq!(restored.samples[1].kit, kit);
        let mut old = signature().to_vec();
        old.extend(b"\x04Mira");
        old.extend([0u8; SAMPLE_BYTES]);
        let mut last = [0u8; SAMPLE_BYTES];
        last[..4].copy_from_slice(&length().to_le_bytes());
        last[36..40].copy_from_slice(&115f32.to_le_bytes());
        old.extend(last);
        old.extend(checksum(&old).to_le_bytes());
        fs::write(&path, old).unwrap();
        let legacy = Run::read(&path).unwrap();
        assert_eq!(legacy.result(), 115.);
        assert_eq!(legacy.samples[1].kit, crate::kit::Kit::CLASSIC);
        assert_eq!(legacy.samples[1].fall, 0);
    }

    fn goal(time: f32, penalty: f32) -> Rider {
        Rider {
            s: length(),
            time,
            penalty,
            ..Default::default()
        }
    }

    #[test]
    fn ghost_roundtrip_with_real_physics() {
        let dir = Temp::new();
        let mut table = Records::from_dir(dir.0.clone());
        table.begin("Rödel", None);
        let mut r = Rider::new(0.);
        let mut times = [0.; 2];
        while !r.done() {
            let before = r;
            r.step(crate::race::autopilot(&r));
            table.record(&r);
            for (i, &s) in splits().iter().enumerate() {
                if before.s < s && s <= r.s {
                    times[i] = before.time + STEP * ((s - before.s) / (r.s - before.s)) + r.penalty;
                }
            }
        }
        assert!(table.current.len() < (r.time * 17.) as usize);
        assert!(table.finish(&r).unwrap());
        let mut loaded = Records::from_dir(dir.0.clone());
        loaded.begin(" rödel ", None);
        assert_eq!(loaded.best("RÖDEL"), Some(r.result()));
        assert_eq!(loaded.ghost(0.), Some(Rider::new(0.)));
        assert_eq!(loaded.ghost(r.time), Some(r));
        assert!(loaded.ghost(r.time + STEP).is_none());
        let halfway = loaded.ghost(4. * STEP).unwrap();
        assert_eq!(halfway.s, loaded.ghost(8. * STEP).unwrap().s * 0.5);
        for (i, t) in times.into_iter().enumerate() {
            assert!((loaded.split(i).unwrap() - t).abs() < 0.0001);
        }
        assert!(loaded.split(splits().len()).is_none());
        loaded.begin("Eva", None);
        assert!(loaded.ghost(0.).is_none());
    }

    #[test]
    fn alpine_ghost_roundtrip_with_real_physics() {
        let mut keys = std::collections::BTreeSet::new();
        for t in crate::course::ALL {
            assert!(keys.insert(t.during(signature)));
            t.during(ghost_roundtrip_with_real_physics);
        }
    }
    #[test]
    fn only_personal_bests_including_penalties() {
        let dir = Temp::new();
        let mut table = Records::from_dir(dir.0.clone());
        for i in 0..10 {
            table.begin(&format!("Gast {i}"), None);
            assert!(table.finish(&goal(70. + i as f32, 0.)).unwrap());
        }
        table.begin("Gast 1", None);
        assert!(!table.finish(&goal(68., 4.)).unwrap());
        assert!(!table.finish(&goal(69., 2.)).unwrap());
        table.begin("Gast 1", None);
        assert!(table.finish(&goal(66., 2.)).unwrap());
        assert_eq!(table.ghost(71.).unwrap().time, 71.);
        let loaded = Records::from_dir(dir.0.clone());
        let rows = loaded.entries(None);
        assert_eq!(Entry::top(&rows).len(), 8);
        assert_eq!((rows[0].name.as_str(), rows[0].time), ("Gast 1", 68.));
        assert_eq!(loaded.best("Gast 9"), Some(79.));
    }

    #[test]
    fn damaged_file_and_unwritable_directory() {
        let dir = Temp::new();
        let mut table = Records::from_dir(dir.0.clone());
        table.begin("Eva", None);
        table.finish(&goal(70., 0.)).unwrap();
        let path = fs::read_dir(&dir.0)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut data = fs::read(&path).unwrap();
        data[32] ^= 1;
        fs::write(&path, data).unwrap();
        table.begin("Eli", None);
        table.finish(&goal(74., 0.)).unwrap();
        let loaded = Records::from_dir(dir.0.clone());
        let rows = loaded.entries(None);
        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].name.as_str(), rows[0].time), ("Eli", 74.));
        let mut volatile = Records::from_dir(path);
        volatile.begin("Tom", None);
        assert!(volatile.finish(&goal(72., 0.)).is_err());
        assert_eq!(volatile.best("Tom"), Some(72.));
    }
}
