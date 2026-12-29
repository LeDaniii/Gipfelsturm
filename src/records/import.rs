//! Nur der Inhalt der Datei und bei alten Einzeldateien der bekannte
//! Rennpräfix bestimmen das Ziel. Nie einen fremden Pfad übernehmen.
use super::{checksum, export, signature, transfer::Field, Run};
use crate::{
    course::{self, Track},
    sport::Sport,
    weather::Weather,
};

const BAD_DATA: &str = "Ungültige oder beschädigte Fahrt.";
const WRONG_COURSE: &str = "Andere Strecke oder Torsetzung.";

impl Run {
    pub(super) fn unpack(bytes: &[u8], legacy_name: Option<&str>) -> Result<(Field, Self), String> {
        if bytes.len() as u64 > export::MAX_ENTRY {
            return Err(BAD_DATA.into());
        }
        let (field, payload) = if bytes.starts_with(b"GSX") {
            if !bytes.starts_with(export::MAGIC) {
                return Err("Unbekannte GST-Version.".into());
            }
            if bytes.len() < 16 {
                return Err(BAD_DATA.into());
            }
            let (body, hash) = bytes.split_at(bytes.len() - 8);
            if checksum(body).to_le_bytes() != hash {
                return Err(BAD_DATA.into());
            }
            let sport = match body[4] {
                0 => Sport::Rodel,
                1 => Sport::Schi,
                _ => return Err(BAD_DATA.into()),
            };
            let track = Track::from_id(body[5]).ok_or(BAD_DATA)?;
            let weather = Weather::from_id(body[7]).ok_or(BAD_DATA)?;
            let field = Field {
                sport,
                track,
                weather,
                second: body[6] == 3,
            };
            if (track.is_slalom() && sport != Sport::Schi)
                || field.during(export::layout) != body[6]
            {
                return Err(WRONG_COURSE.into());
            }
            (field, &body[8..])
        } else {
            // Der erste Export hatte die Rennbedingungen nur im Dateinamen.
            let name = legacy_name.ok_or(BAD_DATA)?;
            let field = Field::all()
                .find(|f| {
                    !f.second && f.during(|| name.starts_with(&export::export_prefix(f.weather)))
                })
                .ok_or("Älterer Export – bitte den ursprünglichen Dateinamen verwenden.")?;
            (field, bytes)
        };
        let run = field.during(|| {
            // Keine historische Streif-Kennung im heutigen Crans akzeptieren.
            if !payload.starts_with(signature()) {
                return Err(WRONG_COURSE.to_owned());
            }
            Self::decode(payload)
                .filter(Self::valid_for_import)
                .ok_or_else(|| BAD_DATA.to_owned())
        })?;
        Ok((field, run))
    }

    pub(super) fn valid_for_import(&self) -> bool {
        let gates = course::gates();
        let length = course::length();
        let Some(last) = self.samples.last() else {
            return false;
        };
        if self.samples.len() < 2 || last.s != length || last.next_gate != gates.len() {
            return false;
        }
        let first = &self.samples[0];
        if first.s != 0. || first.time != 0. || first.next_gate != 0 {
            return false;
        }
        // Lokale GST enthalten ca. 15 Bilder/s und zusätzliche Messpunkte an Toren.
        for pair in self.samples.windows(2) {
            let (a, b) = (&pair[0], &pair[1]);
            let dt = b.time - a.time;
            if a.s >= length
                || b.s < a.s
                || dt <= 0.
                || dt > 0.1
                || b.s - a.s > 100. * dt + 0.02
                || b.next_gate < a.next_gate
                || b.missed < a.missed
                || (b.missed - a.missed) as usize > b.next_gate - a.next_gate
            {
                return false;
            }
        }
        self.samples.iter().all(|r| {
            !r.out()
                && r.next_gate <= gates.len()
                && r.missed as usize <= r.next_gate
                && r.penalty == 2. * r.missed as f32
                && r.x.abs() <= 100.
                && r.lean.abs() <= 1.
                && (0.0..=1.).contains(&r.brake)
                && (0.0..=1.).contains(&r.tuck)
                && (0.0..=1.05).contains(&r.shift)
                && (0.0..=1.).contains(&r.impact)
                && (0.0..=100.).contains(&r.air)
                && (0.0..=100.).contains(&r.speed)
                && (0.0..=100.).contains(&r.top_speed)
                && r.vx.abs() <= 100.
                && r.vy.abs() <= 100.
        })
    }
}
