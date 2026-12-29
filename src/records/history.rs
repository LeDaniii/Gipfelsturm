//! Getrennte Ablage für angetretene Zeitfahrten, Rennen und importierte Duelle.
use super::{checksum, Records, Run, Weather};
use crate::race::Rider;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origin {
    Personal,
    BuiltIn,
    History,
    Import,
}

// Im Menü bleiben von archivierten Fahrten nur die Eckdaten im Speicher.
pub struct Entry {
    pub name: String,
    pub time: f32,
    pub id: u64,
    pub origin: Origin,
    pub local: bool,
    pub imported: bool,
    source: Source,
}
enum Source {
    Loaded(Run),
    File(PathBuf),
}

impl Entry {
    fn new(run: Run, origin: Origin, file: Option<PathBuf>) -> Self {
        Self {
            name: run.name.clone(),
            time: run.result(),
            id: checksum(&run.encode()),
            origin,
            local: matches!(origin, Origin::Personal | Origin::History),
            imported: origin == Origin::Import,
            source: match file {
                Some(path) => Source::File(path),
                None => Source::Loaded(run),
            },
        }
    }

    pub fn load(&self) -> Option<Run> {
        match &self.source {
            Source::Loaded(run) => Some(run.clone()),
            Source::File(path) => {
                Run::read(path).filter(|r| checksum(&r.encode()) == self.id && r.valid_for_import())
            }
        }
    }

    pub fn top(entries: &[Self]) -> Vec<usize> {
        let mut names = BTreeSet::new();
        entries
            .iter()
            .enumerate()
            .filter(|(_, row)| match row.origin {
                Origin::History => false,
                Origin::Personal | Origin::BuiltIn => true,
                Origin::Import => names.insert(row.name.to_lowercase()),
            })
            .take(8)
            .map(|(i, _)| i)
            .collect()
    }
}

impl Run {
    pub(super) fn archive(&self, base: &Path) -> Result<(), String> {
        self.store_copy(&base.join("Fahrten")).map(|_| ())
    }

    pub(super) fn store_copy(&self, dir: &Path) -> Result<Option<PathBuf>, String> {
        let bytes = self.encode();
        let key = checksum(&bytes);
        let path = dir.join(format!("{key:016x}.gst"));
        fs::create_dir_all(dir).map_err(|_| "Fahrtenordner nicht verfügbar.")?;
        let mut file = match fs::File::create_new(&path) {
            Ok(f) => f,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {
                if fs::symlink_metadata(&path)
                    .is_ok_and(|m| m.is_file() && m.len() == bytes.len() as u64)
                    && fs::read(&path).is_ok_and(|b| b == bytes)
                {
                    return Ok(None);
                }
                return Err("Konflikt mit vorhandener Fahrt.".into());
            }
            Err(_) => return Err("Fahrt konnte nicht angelegt werden.".into()),
        };
        if file.write_all(&bytes).is_err() {
            drop(file);
            let _ = fs::remove_file(path);
            return Err("Fahrt konnte nicht gespeichert werden.".into());
        }
        Ok(Some(path))
    }
}

impl Records {
    pub fn personal(&self, name: &str) -> Option<&Run> {
        self.runs.get(&super::display_name(name).to_lowercase())
    }

    pub fn begin_race(&mut self, name: &str, rider: &Rider) {
        self.begin(name, None);
        self.previous = None;
        self.record(rider);
    }

    pub fn finish_race(&mut self, rider: &Rider, weather: Weather) -> Result<(), String> {
        if self.current.is_empty() || !rider.finished() {
            return Ok(());
        }
        let root = crate::profile::data_dir().ok_or("Kein Profilordner verfügbar.")?;
        self.record(rider);
        let run = Run {
            name: self.name.clone(),
            samples: std::mem::take(&mut self.current).into(),
        };
        run.archive(&Self::course_dir(&root, weather))
    }

    pub fn entries(&self, builtin: Option<Run>) -> Vec<Entry> {
        let mut entries = Vec::<Entry>::new();
        let mut seen = BTreeMap::<u64, usize>::new();
        let mut insert = |entry: Entry| {
            if let Some(&i) = seen.get(&entry.id) {
                // Ein Duell kann gleichzeitig eine eigene, frühere Bestfahrt sein.
                entries[i].local |= entry.local;
                entries[i].imported |= entry.imported;
            } else {
                seen.insert(entry.id, entries.len());
                entries.push(entry);
            }
        };
        if let Some(run) = builtin {
            insert(Entry::new(run, Origin::BuiltIn, None));
        }
        for r in self.runs.values() {
            insert(Entry::new(r.clone(), Origin::Personal, None));
        }
        if let Some(dir) = &self.dir {
            for (folder, origin) in [("Importe", Origin::Import), ("Fahrten", Origin::History)] {
                let Ok(files) = fs::read_dir(dir.join(folder)) else {
                    continue;
                };
                for file in files.flatten() {
                    let path = file.path();
                    if let Some(r) = Run::read(&path).filter(Run::valid_for_import) {
                        insert(Entry::new(r, origin, Some(path)));
                    }
                }
            }
        }
        entries.sort_by(|a, b| a.time.total_cmp(&b.time).then(a.id.cmp(&b.id)));
        entries
    }
}
