//! Persönliche Bestfahrten im Zeitfahren. Jede Datei enthält genau eine
//! Bestzeit samt Geist, damit bei einem Defekt die übrigen Fahrer bleiben.
use crate::race::{splits, Rider, STEP};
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

#[derive(Clone)]
struct Run {
    name: String,
    samples: Rc<[Rider]>,
}

impl Run {
    fn result(&self) -> f32 {
        self.samples.last().unwrap().result()
    }

    fn save(&self, dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dir)?;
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
        // Namen gelangen nie direkt in den Pfad. Erst die vollständig
        // geschriebene Datei ersetzt den bisherigen Rekord.
        let path = dir.join(format!(
            "{:016x}.gst",
            checksum(self.name.to_lowercase().as_bytes())
        ));
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, bytes)?;
        fs::rename(tmp, path)
    }

    fn read(path: &Path) -> Option<Self> {
        if path.extension()?.to_str()? != "gst" || fs::metadata(path).ok()?.len() > MAX_BYTES {
            return None;
        }
        let bytes = fs::read(path).ok()?;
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
    runs: BTreeMap<String, Run>,
    name: String,
    previous: Option<Run>,
    current: Vec<Rider>,
    last: Rider,
}

impl Records {
    pub fn load(weather: crate::weather::Weather) -> Self {
        crate::profile::data_dir()
            .map(|p| {
                Self::from_dir(
                    p.join(if crate::sport::ski() {
                        "Bestzeiten-Schi"
                    } else {
                        "Bestzeiten"
                    })
                    .join(crate::course::info().name)
                    // Alte Zeiten und Geister bleiben bei ihrer ursprünglichen Torsetzung.
                    .join(
                        if crate::course::active() == crate::course::Track::Schladming {
                            "Haarnadeln"
                        } else if crate::race::streif::active_ski() {
                            "Linienwahl"
                        } else {
                            ""
                        },
                    )
                    .join(weather.folder()),
                )
            })
            .unwrap_or_default()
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

    pub fn begin(&mut self, name: &str) {
        self.name = display_name(name);
        self.previous = self.runs.get(&self.name.to_lowercase()).cloned();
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

    pub fn best(&self, name: &str) -> Option<f32> {
        self.runs
            .get(&display_name(name).to_lowercase())
            .map(Run::result)
    }

    pub fn leaders(&self) -> Vec<(String, f32)> {
        let mut list: Vec<_> = self
            .runs
            .values()
            .map(|r| (r.name.clone(), r.result()))
            .collect();
        list.sort_by(|a, b| a.1.total_cmp(&b.1));
        list.truncate(8);
        list
    }

    pub fn finish(&mut self, r: &Rider) -> Result<bool, String> {
        if self.current.is_empty()
            || !r.finished()
            || r.time <= 0.
            || !r.result().is_finite()
            || self.best(&self.name).is_some_and(|best| best <= r.result())
        {
            return Ok(false);
        }
        self.record(r);
        let run = Run {
            name: self.name.clone(),
            samples: std::mem::take(&mut self.current).into(),
        };
        let stored = self.dir.as_ref().is_some_and(|path| run.save(path).is_ok());
        self.runs.insert(self.name.to_lowercase(), run);
        if !stored {
            return Err("Bestzeit nur für diese Sitzung gespeichert.".into());
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::race::length;

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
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
            for entry in fs::read_dir(&self.0).unwrap().flatten() {
                fs::remove_file(entry.path()).unwrap();
            }
            fs::remove_dir(&self.0).unwrap();
        }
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
        table.begin("Rödel");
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
        loaded.begin(" rödel ");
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
        loaded.begin("Eva");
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
            table.begin(&format!("Gast {i}"));
            assert!(table.finish(&goal(70. + i as f32, 0.)).unwrap());
        }
        table.begin("Gast 1");
        assert!(!table.finish(&goal(68., 4.)).unwrap());
        assert!(!table.finish(&goal(69., 2.)).unwrap());
        table.begin("Gast 1");
        assert!(table.finish(&goal(66., 2.)).unwrap());
        assert_eq!(table.ghost(71.).unwrap().time, 71.);
        let loaded = Records::from_dir(dir.0.clone());
        assert_eq!(loaded.leaders().len(), 8);
        assert_eq!(loaded.leaders()[0], ("Gast 1".into(), 68.));
        assert_eq!(loaded.best("Gast 9"), Some(79.));
    }

    #[test]
    fn damaged_file_and_unwritable_directory() {
        let dir = Temp::new();
        let mut table = Records::from_dir(dir.0.clone());
        table.begin("Eva");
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
        table.begin("Eli");
        table.finish(&goal(74., 0.)).unwrap();
        let loaded = Records::from_dir(dir.0.clone());
        assert_eq!(loaded.leaders(), vec![("Eli".into(), 74.)]);
        let mut volatile = Records::from_dir(path);
        volatile.begin("Tom");
        assert!(volatile.finish(&goal(72., 0.)).is_err());
        assert_eq!(volatile.best("Tom"), Some(72.));
    }
}
