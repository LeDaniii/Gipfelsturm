//! Nur eigene Kopien unter „Importe“ löschen. Die Bestätigung gilt für
//! die erfassten Dateien und umfasst keine später hinzugekommenen Geister.
use super::{checksum, transfer::Field, Records, Run, MAX_BYTES};
use crate::{course::Track, sport::Sport, weather::Weather};
use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    time::SystemTime,
};

const READ_ERROR: &str = "Importe konnten nicht gelesen werden.";
const CHANGED: &str = "Importe haben sich geändert. Bitte erneut auswählen.";

pub struct Removal {
    root: PathBuf,
    driver: String,
    items: Vec<Item>,
}

struct Item {
    path: PathBuf,
    field: Field,
    stamp: Stamp,
}

#[derive(PartialEq, Eq)]
struct Stamp {
    modified: SystemTime,
    created: Option<SystemTime>,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
}

fn stamp(path: &Path) -> Option<Stamp> {
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() || m.len() > MAX_BYTES {
        return None;
    }
    #[cfg(unix)]
    if m.nlink() != 1 {
        return None;
    }
    Some(Stamp {
        modified: m.modified().ok()?,
        created: m.created().ok(),
        #[cfg(unix)]
        identity: (m.dev(), m.ino(), m.ctime(), m.ctime_nsec()),
    })
}

// Auch ein verlinkter übergeordneter Streckenordner ist kein Löschziel.
fn import_dir(root: &Path, dir: &Path) -> Result<bool, String> {
    let relative = dir.strip_prefix(root).map_err(|_| READ_ERROR)?;
    let mut path = PathBuf::new();
    for component in std::iter::once(root).chain(relative.iter().map(Path::new)) {
        path.push(component);
        match fs::symlink_metadata(&path) {
            Ok(m) if m.is_dir() => {
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if m.file_attributes() & 0x400 != 0 {
                        return Ok(false);
                    }
                }
            }
            Ok(_) => return Ok(false),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            Err(_) => return Err(READ_ERROR.into()),
        }
    }
    Ok(true)
}

// Nur das unveränderte Speicherformat und der Dateiname aus Run::store_copy
// identifizieren die Importkopie. Der Fahrername stammt aus der Fahrt.
fn matches_driver(path: &Path, driver: &str) -> Option<Stamp> {
    let before = stamp(path)?;
    let bytes = fs::read(path).ok()?;
    let run = Run::decode(&bytes)?;
    if run.name != driver
        || !run.valid_for_import()
        || run.encode() != bytes
        || path.file_name()?.to_str()? != format!("{:016x}.gst", checksum(&bytes))
        || stamp(path)? != before
    {
        return None;
    }
    Some(before)
}

impl Records {
    pub fn plan_removal(
        root: &Path,
        name: &str,
        single: Option<(Sport, Track, Weather, bool, u64)>,
    ) -> Result<Removal, String> {
        let driver = name.to_owned();
        let mut items = Vec::new();
        let filename = single.map(|(_, _, _, _, id)| format!("{id:016x}.gst"));
        for field in Field::all() {
            if single.is_some_and(|(sport, track, weather, second, _)| {
                (field.sport, field.track, field.weather, field.second)
                    != (sport, track, weather, second)
            }) {
                continue;
            }
            field.during(|| -> Result<(), String> {
                let dir = Self::course_dir(root, field.weather).join("Importe");
                if !import_dir(root, &dir)? {
                    return Ok(());
                }
                for file in fs::read_dir(dir).map_err(|_| READ_ERROR)? {
                    let path = file.map_err(|_| READ_ERROR)?.path();
                    if path.extension().is_none_or(|x| x != "gst")
                        || filename.as_ref().is_some_and(|n| {
                            path.file_name().and_then(|s| s.to_str()) != Some(n.as_str())
                        })
                    {
                        continue;
                    }
                    if let Some(stamp) = matches_driver(&path, &driver) {
                        items.push(Item { field, path, stamp });
                    }
                }
                Ok(())
            })?;
        }
        if items.is_empty() {
            return Err("Keine passenden Importe gefunden.".into());
        }
        Ok(Removal {
            root: root.into(),
            driver,
            items,
        })
    }
}

impl Removal {
    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn apply(self) -> Result<usize, String> {
        // Vor dem ersten Löschen die komplette bestätigte Auswahl prüfen.
        for item in &self.items {
            if !import_dir(&self.root, item.path.parent().ok_or(CHANGED)?)?
                || item
                    .field
                    .during(|| matches_driver(&item.path, &self.driver))
                    .as_ref()
                    != Some(&item.stamp)
            {
                return Err(CHANGED.into());
            }
        }
        for (i, item) in self.items.iter().enumerate() {
            if !import_dir(&self.root, item.path.parent().ok_or(CHANGED)?)?
                || stamp(&item.path).as_ref() != Some(&item.stamp)
                || fs::remove_file(&item.path).is_err()
            {
                return Err(format!("{i} von {} Importen gelöscht.", self.len()));
            }
        }
        Ok(self.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::race::{autopilot, Rider};

    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let time = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir()
                .join(format!("gipfelsturm-remove-{}-{time}", std::process::id()));
            fs::create_dir(&dir).unwrap();
            Self(dir)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    const COURSE: Field = Field {
        sport: Sport::Schi,
        track: Track::Corviglia,
        weather: Weather::Original,
        second: false,
    };
    fn add(root: &Path, field: Field, name: &str) -> (PathBuf, u64) {
        field.during(|| {
            let mut run = Run::rival(Weather::Original).unwrap_or_else(|| {
                let mut records = Records::default();
                records.begin(name, None);
                let mut rider = Rider::new(0.);
                for _ in 0..50000 {
                    rider.step(autopilot(&rider));
                    records.record(&rider);
                    if rider.done() {
                        break;
                    }
                }
                Run {
                    name: name.into(),
                    samples: records.current.into(),
                }
            });
            run.name = name.into();
            let dir = Records::course_dir(root, field.weather);
            let path = run.store_copy(&dir.join("Importe")).unwrap().unwrap();
            (path, checksum(&run.encode()))
        })
    }

    #[test]
    fn one_import_leaves_other_conditions_personal_record_and_history() {
        let temp = Temp::new();
        let (file, id) = add(&temp.0, COURSE, "Mira");
        let (powder, _) = add(
            &temp.0,
            Field {
                weather: Weather::Powder,
                ..COURSE
            },
            "Mira",
        );
        let dir = file.parent().unwrap().parent().unwrap();
        COURSE.during(|| {
            let run = Run::read(&file).unwrap();
            run.save(dir).unwrap();
            run.archive(dir).unwrap();
        });
        let selection = Some((COURSE.sport, COURSE.track, COURSE.weather, false, id));
        assert!(Records::plan_removal(&temp.0, "mira", selection).is_err());
        let plan = Records::plan_removal(&temp.0, "Mira", selection).unwrap();
        assert_eq!(plan.len(), 1);
        assert!(file.exists());
        assert_eq!(plan.apply().unwrap(), 1);
        assert!(!file.exists() && powder.exists());
        assert!(dir
            .join("Fahrten")
            .join(file.file_name().unwrap())
            .is_file());
        COURSE.during(|| assert!(Records::from_dir(dir.into()).personal("Mira").is_some()));
    }

    #[test]
    fn driver_removal_uses_confirmed_files_and_exact_name_across_disciplines() {
        let temp = Temp::new();
        let wanted = [
            COURSE,
            Field {
                track: Track::Schladming,
                second: true,
                ..COURSE
            },
            Field {
                sport: Sport::Rodel,
                track: Track::Streif,
                ..COURSE
            },
            Field {
                weather: Weather::Powder,
                ..COURSE
            },
        ]
        .map(|field| add(&temp.0, field, "Mira").0);
        let other = add(&temp.0, COURSE, "mira").0;
        let unrelated = other.with_file_name("backup.gst");
        fs::copy(&wanted[0], &unrelated).unwrap();
        let plan = Records::plan_removal(&temp.0, "Mira", None).unwrap();
        let later = add(
            &temp.0,
            Field {
                track: Track::Lauberhorn,
                ..COURSE
            },
            "Mira",
        )
        .0;
        assert_eq!(plan.len(), wanted.len());
        assert_eq!(
            std::thread::spawn(move || plan.apply())
                .join()
                .unwrap()
                .unwrap(),
            wanted.len()
        );
        assert!(wanted.iter().all(|p| !p.exists()));
        assert!(other.exists() && later.exists() && unrelated.exists());
    }

    #[test]
    fn replacing_an_import_cancels_the_whole_selection() {
        let temp = Temp::new();
        let first = add(&temp.0, COURSE, "Mira").0;
        let second = add(
            &temp.0,
            Field {
                track: Track::Schladming,
                ..COURSE
            },
            "Mira",
        )
        .0;
        let plan = Records::plan_removal(&temp.0, "Mira", None).unwrap();
        fs::write(&second, b"changed").unwrap();
        assert!(plan.apply().is_err());
        assert!(first.exists() && second.exists());
    }

    #[cfg(unix)]
    #[test]
    fn linked_import_folders_and_files_are_ignored() {
        use std::os::unix::fs::symlink;
        let temp = Temp::new();
        let path = add(&temp.0, COURSE, "Mira").0;
        let dir = path.parent().unwrap();
        let real = dir.with_file_name("Fahrten");
        let plan = Records::plan_removal(&temp.0, "Mira", None).unwrap();
        fs::rename(dir, &real).unwrap();
        symlink(&real, dir).unwrap();
        assert!(plan.apply().is_err());
        assert!(Records::plan_removal(&temp.0, "Mira", None).is_err());
        fs::remove_file(dir).unwrap();
        fs::create_dir(dir).unwrap();
        let actual = real.join(path.file_name().unwrap());
        symlink(&actual, &path).unwrap();
        assert!(Records::plan_removal(&temp.0, "Mira", None).is_err());
        assert!(actual.exists() && path.is_symlink());
    }
}
