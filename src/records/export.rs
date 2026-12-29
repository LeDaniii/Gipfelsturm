//! GSX umschließt die lokale GST mit dem Kontext der Fahrt. Der Dateiname
//! dient nur noch als Lesehilfe und darf sich beim Weitergeben ändern.
use super::{checksum, Run, MAX_BYTES};
use crate::{course, sport, weather::Weather};
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

pub(super) const MAGIC: &[u8; 4] = b"GSX\x01";
pub(super) const MAX_ENTRY: u64 = MAX_BYTES + 16;

pub(super) fn layout() -> u8 {
    if course::second_run() {
        3
    } else if course::slalom() {
        2
    } else if sport::ski() {
        1
    } else {
        0
    }
}

pub(super) fn export_prefix(weather: Weather) -> String {
    let course_set = match layout() {
        3 => "Haarnadeln2",
        2 => "Haarnadeln",
        1 => "Linienwahl",
        _ => "Standard",
    };
    let weather = match weather.folder() {
        "" => "Original",
        folder => folder,
    };
    format!(
        "{}_{}_{}_{}_",
        sport::active().name(),
        course::info().name.replace(' ', "-"),
        course_set,
        weather
    )
}

pub(super) fn driver(name: &str) -> String {
    name.replace(|c: char| !c.is_alphanumeric() && c != '-', "_")
}

impl Run {
    pub(super) fn portable(&self, weather: Weather) -> Result<Vec<u8>, String> {
        let payload = self.encode();
        if payload.len() as u64 > MAX_BYTES || !self.valid_for_import() {
            return Err("Diese Fahrt lässt sich nicht exportieren.".into());
        }
        let mut bytes = Vec::with_capacity(payload.len() + 16);
        bytes.extend(MAGIC);
        bytes.extend([
            sport::active() as u8,
            course::active() as u8,
            layout(),
            weather as u8,
        ]);
        bytes.extend(payload);
        bytes.extend(checksum(&bytes).to_le_bytes());
        Ok(bytes)
    }

    pub(super) fn export_stem(&self, weather: Weather) -> String {
        let cs = (self.result() * 100.).round() as u32;
        format!(
            "{}{:02}-{:02}-{:02}_{}",
            export_prefix(weather),
            cs / 6000,
            cs / 100 % 60,
            cs % 100,
            driver(&self.name)
        )
    }
}

// Erst exklusiv anlegen, auch wenn zwei Exporte gleichzeitig starten.
// Nach einem Fehler bleibt keine unvollständige Austauschdatei zurück.
pub(super) fn create<T>(
    root: &Path,
    stem: &str,
    extension: &str,
    write: impl FnOnce(&mut fs::File) -> Result<T, String>,
) -> Result<(PathBuf, T), String> {
    let dir = root.join("Exporte");
    fs::create_dir_all(&dir).map_err(|_| "Exportordner nicht verfügbar.")?;
    for i in 1..=u32::MAX {
        let suffix = if i == 1 {
            String::new()
        } else {
            format!("_{i}")
        };
        let path = dir.join(format!("{stem}{suffix}.{extension}"));
        let mut file = match fs::File::create_new(&path) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(_) => return Err("Exportdatei konnte nicht angelegt werden.".into()),
        };
        let result = write(&mut file).and_then(|value| {
            file.flush()
                .and_then(|_| file.sync_all())
                .map_err(|_| "Export konnte nicht gespeichert werden.")?;
            Ok(value)
        });
        if result.is_err() {
            drop(file);
            let _ = fs::remove_file(&path);
        }
        return result.map(|value| (path, value));
    }
    Err("Kein freier Dateiname.".into())
}
