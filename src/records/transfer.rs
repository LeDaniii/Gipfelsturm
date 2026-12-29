//! Ein GSP-Paket enthält nur längenmarkierte, selbstbeschreibende GSX-Fahrten.
//! Die Quelle legt niemals Verzeichnis- oder Dateinamen für den Import fest.
use super::{checksum, display_name, export, Records, Run};
use crate::{
    course::{self, Track},
    sport::Sport,
    weather::{self, Weather},
};
use std::{
    collections::HashSet,
    fs::{self, File},
    io::{ErrorKind, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

const PACK: &[u8; 4] = b"GSP\x01";
const BAD_PACK: &str = "Unvollständiges oder beschädigtes Fahrtenpaket.";
const WRITE_ERROR: &str = "Fahrten konnten nicht gespeichert werden.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Field {
    pub sport: Sport,
    pub track: Track,
    pub weather: Weather,
    pub second: bool,
}

impl Field {
    pub fn all() -> impl Iterator<Item = Self> {
        [Sport::Schi, Sport::Rodel].into_iter().flat_map(|sport| {
            course::ALL
                .into_iter()
                .chain(course::SLALOMS)
                .filter(move |t| sport == Sport::Schi || !t.is_slalom())
                .flat_map(move |track| {
                    [false, true]
                        .into_iter()
                        .filter(move |&second| !second || track.is_slalom())
                        .flat_map(move |second| {
                            weather::OPTIONS.into_iter().map(move |weather| Self {
                                sport,
                                track,
                                weather,
                                second,
                            })
                        })
                })
        })
    }

    pub fn during<T>(self, f: impl FnOnce() -> T) -> T {
        self.sport.during(|| {
            self.track.during(|| {
                if !self.track.is_slalom() {
                    return f();
                }
                let old = course::second_run();
                course::set_second_run(self.second);
                let result = f();
                course::set_second_run(old);
                result
            })
        })
    }
}

impl Run {
    pub fn export_one(&self, root: &Path, weather: Weather) -> Result<PathBuf, String> {
        let data = self.portable(weather)?;
        export::create(root, &self.export_stem(weather), "gst", |file| {
            file.write_all(&data).map_err(|_| WRITE_ERROR.to_owned())
        })
        .map(|(path, ())| path)
    }
}

type Selection = (Sport, Track, Weather, bool, u64);

impl Records {
    pub fn export_all(
        root: &Path,
        name: &str,
        best_only: bool,
    ) -> Result<(PathBuf, usize, usize), String> {
        let name = display_name(name);
        let mode = if best_only {
            "Bestzeiten"
        } else {
            "Alle-Fahrten"
        };
        let stem = format!("Gipfelsturm_{mode}_{}", export::driver(&name));
        let player = name.to_lowercase();
        let mut skipped = 0;
        let (file, count) = export::create(root, &stem, "gstpack", |file| {
            file.write_all(PACK)
                .and_then(|_| file.write_all(&0u32.to_le_bytes()))
                .map_err(|_| WRITE_ERROR)?;
            let mut count = 0u32;
            for field in Field::all() {
                field.during(|| -> Result<(), String> {
                    let dir = Self::course_dir(root, field.weather);
                    let mut seen = HashSet::new();
                    for folder in [dir.clone(), dir.join("Fahrten")]
                        .into_iter()
                        .take(if best_only { 1 } else { 2 })
                    {
                        let entries = match fs::read_dir(folder) {
                            Ok(entries) => entries,
                            Err(e) if e.kind() == ErrorKind::NotFound => continue,
                            Err(_) => return Err("Fahrtenordner nicht lesbar.".into()),
                        };
                        for entry in entries {
                            let entry = entry.map_err(|_| "Fahrt nicht lesbar.")?;
                            if entry.path().extension().is_none_or(|x| x != "gst")
                                || !entry.file_type().is_ok_and(|t| t.is_file())
                            {
                                continue;
                            }
                            let Some(run) = Run::read(&entry.path()) else {
                                skipped += 1;
                                continue;
                            };
                            if run.name.to_lowercase() != player {
                                continue;
                            }
                            let Ok(data) = run.portable(field.weather) else {
                                skipped += 1;
                                continue;
                            };
                            // Eine persönliche Bestfahrt kann zugleich im Verlauf liegen.
                            let id = checksum(&data[..data.len() - 8]);
                            if !seen.insert(id) {
                                continue;
                            }
                            let len = data.len() as u32;
                            file.write_all(&len.to_le_bytes())
                                .and_then(|_| file.write_all(&data))
                                .map_err(|_| WRITE_ERROR)?;
                            count = count.checked_add(1).ok_or("Zu viele Fahrten.")?;
                        }
                    }
                    Ok(())
                })?;
            }
            if count == 0 {
                if skipped > 0 {
                    return Err("Keine lesbaren eigenen Fahrten gefunden.".into());
                }
                return Err("Noch keine eigenen Fahrten gespeichert.".into());
            }
            file.seek(SeekFrom::Start(4))
                .and_then(|_| file.write_all(&count.to_le_bytes()))
                .map_err(|_| WRITE_ERROR)?;
            Ok(count as usize)
        })?;
        Ok((file, count, skipped))
    }

    pub fn import_path(
        root: &Path,
        path: &Path,
    ) -> Result<(usize, usize, Option<Selection>), String> {
        let ext = path.extension().unwrap_or_default();
        let package = ext.eq_ignore_ascii_case("gstpack");
        if !package && !ext.eq_ignore_ascii_case("gst") {
            return Err("Bitte .gst oder .gstpack wählen.".into());
        }
        let meta = path.metadata().map_err(|_| "Datei nicht verfügbar.")?;
        if !meta.is_file() || (!package && meta.len() > export::MAX_ENTRY) {
            return Err("Keine gültige Fahrten-Datei.".into());
        }
        let mut file = File::open(path).map_err(|_| "Datei nicht lesbar.")?;
        let mut created = Vec::new();
        let (mut known, mut selection) = (0, None);
        let mut save = |field: Field, run: Run| {
            field.during(|| -> Result<(), String> {
                let dir = Self::course_dir(root, field.weather).join("Importe");
                let fresh = run.store_copy(&dir)?;
                if selection.is_none() || (fresh.is_some() && created.is_empty()) {
                    selection = Some((
                        field.sport,
                        field.track,
                        field.weather,
                        field.second,
                        checksum(&run.encode()),
                    ));
                }
                if let Some(path) = fresh {
                    created.push(path);
                } else {
                    known += 1;
                }
                Ok(())
            })
        };
        if package {
            // Im ersten Durchlauf alles prüfen, erst danach speichern. So
            // hinterlässt ein abgebrochenes Paket keine halbe Importliste.
            read_pack(&mut file, |_, _| Ok(()))?;
            file.rewind().map_err(|_| BAD_PACK)?;
            if let Err(error) = read_pack(&mut file, save) {
                // Nur von diesem Import exklusiv angelegte Dateien entfernen.
                for new in created {
                    let _ = fs::remove_file(new);
                }
                return Err(error);
            }
        } else {
            let mut bytes = Vec::new();
            file.take(export::MAX_ENTRY + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| "Datei nicht lesbar.")?;
            let (field, run) = Run::unpack(&bytes, path.file_name().and_then(|n| n.to_str()))?;
            save(field, run)?;
        }
        Ok((created.len(), known, selection))
    }
}

// Nur eine Fahrt im Speicher halten. Der Zähler aus der Datei bestimmt
// keine Speicherreservierung, jede einzelne Länge ist begrenzt.
fn read_pack(
    file: &mut File,
    mut visit: impl FnMut(Field, Run) -> Result<(), String>,
) -> Result<(), String> {
    let mut word = [0u8; 4];
    file.read_exact(&mut word).map_err(|_| BAD_PACK)?;
    if &word != PACK {
        return Err("Unbekanntes Fahrtenpaket.".into());
    }
    file.read_exact(&mut word).map_err(|_| BAD_PACK)?;
    let count = u32::from_le_bytes(word);
    if count == 0 {
        return Err(BAD_PACK.into());
    }
    let mut buf = Vec::new();
    for _ in 0..count {
        file.read_exact(&mut word).map_err(|_| BAD_PACK)?;
        let len = u32::from_le_bytes(word);
        if u64::from(len) > export::MAX_ENTRY {
            return Err(BAD_PACK.into());
        }
        buf.resize(len as usize, 0);
        file.read_exact(&mut buf).map_err(|_| BAD_PACK)?;
        let (field, run) = Run::unpack(&buf, None)?;
        visit(field, run)?;
    }
    if file.read(&mut word).map_err(|_| BAD_PACK)? != 0 {
        return Err(BAD_PACK.into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::race::{autopilot, Rider};
    use std::{
        rc::Rc,
        time::{SystemTime, UNIX_EPOCH},
    };
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let folder = std::env::temp_dir().join(format!(
                "gipfelsturm-transfer-{}-{}",
                std::process::id(),
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir(&folder).unwrap();
            Self(folder)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn individual_and_legacy_files_survive_renaming_and_keep_personal_record() {
        let temp = Temp::new();
        let other = temp.0.join("other");
        Sport::Schi.during(|| {
            Track::Corviglia.during(|| {
                let w = Weather::Original;
                let run = Run::rival(w).unwrap();
                let id = checksum(&run.encode());
                let expected = Some((Sport::Schi, Track::Corviglia, w, false, id));
                let original = temp
                    .0
                    .join("Schi_Corviglia_Linienwahl_Original_01-23-93_LeDaniii.gst");
                fs::write(&original, run.encode()).unwrap();
                let dir = Records::course_dir(&other, w);
                let mut local = run.clone();
                for point in Rc::make_mut(&mut local.samples) {
                    point.time *= 1.08;
                }
                local.save(&dir).unwrap();
                assert_eq!(
                    Records::import_path(&other, &original).unwrap(),
                    (1, 0, expected)
                );
                let first = run.export_one(&temp.0, w).unwrap();
                let next = run.export_one(&temp.0, w).unwrap();
                assert_ne!(first, next);
                let renamed = temp.0.join("Geschickt.GST");
                fs::rename(&first, &renamed).unwrap();
                assert_eq!(
                    Records::import_path(&other, &renamed).unwrap(),
                    (0, 1, expected)
                );
                assert_eq!(
                    Records::from_dir(dir.clone()).best(&run.name),
                    Some(local.result())
                );
                let files: Vec<_> = fs::read_dir(dir.join("Importe")).unwrap().collect();
                assert_eq!(files.len(), 1);
                let stored = Run::read(&files[0].as_ref().unwrap().path()).unwrap();
                assert_eq!(stored.encode(), run.encode());
                let mut broken = fs::read(&next).unwrap();
                broken[7] ^= 1;
                fs::write(&next, broken).unwrap();
                assert!(Records::import_path(&other, &next).is_err());
            })
        });
    }

    #[test]
    fn all_recorded_courses_and_history_transfer_between_two_profiles() {
        let temp = Temp::new();
        let src = temp.0.join("source");
        let target = temp.0.join("target");
        let mut n = 0;
        for field in Field::all() {
            field.during(|| {
                let Some(run) = Run::rival(field.weather) else {
                    return;
                };
                let directory = Records::course_dir(&src, field.weather);
                run.save(&directory).unwrap();
                run.store_copy(&directory.join("Fahrten")).unwrap();
                let mut slower = run.clone();
                for point in Rc::make_mut(&mut slower.samples) {
                    point.time *= 1.08;
                }
                slower.store_copy(&directory.join("Fahrten")).unwrap();
                slower.name = "Gast".into();
                slower.store_copy(&directory.join("Fahrten")).unwrap();
                slower.name = "Fremd".into();
                slower.store_copy(&directory.join("Importe")).unwrap();
                n += 1;
            });
        }
        assert_eq!(n, 16);
        let (best, best_count, skipped) = Records::export_all(&src, " LeDANiii ", true).unwrap();
        assert_eq!(skipped, 0);
        Sport::Schi.during(|| {
            Track::Streif.during(|| {
                let dir = Records::course_dir(&src, Weather::Original);
                fs::write(dir.join("Fahrten/defekt.gst"), b"GST").unwrap();
            })
        });
        let (all, all_count, skipped) = Records::export_all(&src, "ledaniii", false).unwrap();
        assert_eq!(skipped, 1);
        assert_eq!((best_count, all_count), (16, 32));
        assert_eq!(Records::export_all(&src, "Gast", false).unwrap().1, 16);
        assert!(Records::export_all(&src, "Gast", true).is_err());
        assert!(Records::export_all(&src, "Fremd", false).is_err());
        let mut bytes = fs::read(&all).unwrap();
        let damaged = temp.0.join("broken.gstpack");
        *bytes.last_mut().unwrap() ^= 1;
        fs::write(&damaged, &bytes).unwrap();
        assert!(Records::import_path(&target, &damaged).is_err());
        assert!(!target.exists());
        bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        fs::write(&damaged, &bytes).unwrap();
        assert!(Records::import_path(&target, &damaged).is_err());
        assert!(!target.exists());
        let (n, d, old) = Records::import_path(&target, &best).unwrap();
        assert_eq!((n, d), (16, 0));
        let (n, d, new) = Records::import_path(&target, &all).unwrap();
        assert_eq!((n, d), (16, 16));
        assert_ne!(old, new);
        let (n, d, _) = Records::import_path(&target, &all).unwrap();
        assert_eq!((n, d), (0, 32));
        for field in Field::all() {
            field.during(|| {
                let Some(run) = Run::rival(field.weather) else {
                    return;
                };
                let directory = Records::course_dir(&target, field.weather);
                let table = Records::from_dir(directory);
                assert!(table.best(&run.name).is_none());
                let entries = table.entries(None);
                assert_eq!(entries.len(), 2);
                assert_eq!(entries[0].load().unwrap().encode(), run.encode());
                assert!(entries[1].time > entries[0].time);
            });
        }
    }

    #[test]
    fn storage_error_does_not_leave_half_a_package_or_remove_existing_ghosts() {
        let temp = Temp::new();
        let target = temp.0.join("target");
        let weather = Weather::Original;
        Sport::Schi.during(|| {
            for track in [Track::Streif, Track::Lauberhorn] {
                track.during(|| {
                    Run::rival(weather)
                        .unwrap()
                        .save(&Records::course_dir(&temp.0, weather))
                        .unwrap()
                });
            }
            let (pack, count, _) = Records::export_all(&temp.0, "LeDaniii", true).unwrap();
            assert_eq!(count, 2);
            let first =
                Track::Streif.during(|| Records::course_dir(&target, weather).join("Importe"));
            let blocked = Track::Lauberhorn.during(|| Records::course_dir(&target, weather));
            fs::create_dir_all(&blocked).unwrap();
            fs::write(blocked.join("Importe"), b"block").unwrap();
            fs::create_dir_all(&first).unwrap();
            fs::write(first.join("existing.gst"), b"keep").unwrap();
            assert!(Records::import_path(&target, &pack).is_err());
            assert_eq!(fs::read_dir(&first).unwrap().count(), 1);
            assert_eq!(fs::read(first.join("existing.gst")).unwrap(), b"keep");
        });
    }

    #[test]
    fn sled_and_second_slalom_layout_have_their_own_slots() {
        let temp = Temp::new();
        for (sport, track, second) in [
            (Sport::Schi, Track::Schladming, true),
            (Sport::Rodel, Track::Streif, false),
        ] {
            let weather = Weather::Original;
            let field = Field {
                sport,
                track,
                second,
                weather,
            };
            let path = field.during(|| {
                let mut records = Records::default();
                records.begin("Test", None);
                let mut rider = Rider::new(0.);
                for _ in 0..50000 {
                    rider.step(autopilot(&rider));
                    records.record(&rider);
                    if rider.done() {
                        break;
                    }
                }
                assert!(rider.finished());
                let run = Run {
                    name: "Test".into(),
                    samples: records.current.into(),
                };
                run.export_one(&temp.0, weather).unwrap()
            });
            let (_, _, selection) = Records::import_path(&temp.0, &path).unwrap();
            assert!(
                matches!(selection,Some((s,t,w,b,_)) if (s,t,w,b)==(sport,track,weather,second))
            );
            assert!(!course::second_run());
            field.during(|| {
                let path = Records::course_dir(&temp.0, weather).join("Importe");
                assert_eq!(fs::read_dir(path).unwrap().count(), 1);
            });
        }
    }
}
