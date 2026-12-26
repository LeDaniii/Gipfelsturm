//! Schiabfahrt mit einem Lauf, Slalom und Rodel mit je zwei Läufen. Zeiten enthalten die Torstrafen.
//! Hundertstel sind die kleinste sichtbare und gewertete Zeiteinheit.
use crate::{
    course::{Track, ALL},
    look::Look,
    weather::{Weather, OPTIONS},
};
use std::{cmp::Reverse, fs, io, path::Path};

// 0 = nicht gestartet. DNF bleibt von einer regulären Zeit unterscheidbar.
pub const DNF: u32 = u32::MAX;
pub const RUNS: usize = ALL.len() * 2;
pub const POINTS: [u16; 8] = [100, 80, 60, 50, 45, 40, 36, 32];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub kit: crate::kit::Kit,
    pub name: String,
    pub look: Look,
    pub times: [u32; RUNS],
}
// Das Kalenderbyte älterer Spielstände kennzeichnete nur den Slalom.
// Schi und Rodel lagen schon damals in getrennten Profilordnern.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CupFormat {
    Sled = 0,
    Downhill = 0x40,
    Slalom = 0x80,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cup {
    pub format: CupFormat,
    pub computer: Option<crate::bots::Field>,
    pub plan: [Weather; ALL.len()],
    pub done: usize,
    pub field: Vec<Entry>,
}
impl Entry {
    pub fn best(&self, race: usize) -> Option<u32> {
        self.times[race * 2..race * 2 + 2]
            .iter()
            .copied()
            .filter(|v| *v != 0 && *v != DNF)
            .min()
    }
}
impl Cup {
    pub fn draw() -> Self {
        use std::hash::BuildHasher;
        let mut bag = OPTIONS[1..].to_vec();
        let seed = std::collections::hash_map::RandomState::new();
        let mut previous = Weather::Original;
        let plan = std::array::from_fn(|i| {
            if bag.is_empty() {
                bag.extend_from_slice(&OPTIONS[1..]);
            }
            let mut j = seed.hash_one(i) as usize % bag.len();
            if bag[j] == previous {
                j = (j + 1) % bag.len();
            }
            previous = bag.swap_remove(j);
            previous
        });
        Self {
            format: CupFormat::Sled,
            plan,
            done: 0,
            computer: None,
            field: Vec::new(),
        }
    }
    pub fn slalom(&self) -> bool {
        self.format == CupFormat::Slalom
    }
    pub fn runs_per_race(&self) -> usize {
        if self.format == CupFormat::Downhill {
            1
        } else {
            2
        }
    }
    pub fn runs(&self) -> usize {
        self.tracks().len() * self.runs_per_race()
    }
    pub fn completed_races(&self) -> usize {
        self.done / self.runs_per_race()
    }
    pub fn second_run(&self) -> bool {
        self.runs_per_race() == 2 && self.done % 2 == 1
    }
    // Nur beim Laden aus Weltcup-Schi. Alte Paare behalten ihre gewertete
    // Zeit. Ein schon gefahrener erster Lauf schließt auch sein Rennen ab.
    pub fn migrate_downhill(&mut self) {
        if self.format != CupFormat::Sled {
            return;
        }
        let races = self.done.div_ceil(2);
        for f in &mut self.field {
            for r in 0..races {
                f.times[r] = f.best(r).unwrap_or_else(|| {
                    if f.times[2 * r..2 * r + 2].contains(&DNF) {
                        DNF
                    } else {
                        0
                    }
                });
            }
            f.times[races..].fill(0);
        }
        self.done = races;
        self.format = CupFormat::Downhill;
    }
    pub fn tracks(&self) -> &'static [Track] {
        if self.slalom() {
            &crate::course::SLALOMS
        } else {
            &ALL
        }
    }

    pub fn race_time(&self, i: usize, race: usize) -> Option<u32> {
        let f = &self.field[i];
        match self.format {
            CupFormat::Downhill => {
                let t = f.times[race];
                return (t != 0 && t != DNF).then_some(t);
            }
            CupFormat::Sled => return f.best(race),
            CupFormat::Slalom => {}
        }
        let first = f.times[2 * race];
        if first == 0 || first == DNF {
            return None;
        }
        if self.done == 2 * race + 1 {
            return Some(first);
        }
        let second = f.times[2 * race + 1];
        (second != 0 && second != DNF).then(|| first + second)
    }

    pub fn start_order(&self, names: impl Iterator<Item = usize>) -> Vec<usize> {
        let mut order: Vec<_> = names.collect();
        if self.slalom() && self.done % 2 == 1 {
            order.retain(|&i| self.race_time(i, self.completed_races()).is_some());
            order.sort_by_key(|&i| Reverse(self.field[i].times[self.done - 1]));
        }
        order
    }

    pub fn finished(&self) -> bool {
        self.done == self.runs()
    }
    pub fn current(&self, results: bool) -> usize {
        self.done
            .saturating_sub(results as usize)
            .min(self.runs() - 1)
    }
    pub fn event(&self, results: bool) -> (Track, Weather) {
        let n = self.current(results) / self.runs_per_race();
        (self.tracks()[n], self.plan[n])
    }
    pub fn index(&self, name: &str) -> Option<usize> {
        let id = name.to_lowercase();
        self.field.iter().position(|f| f.name.to_lowercase() == id)
    }
    pub fn register(&mut self, name: &str, look: Look) -> Result<usize, &'static str> {
        if name.trim().is_empty()
            || name.trim() != name
            || name.chars().count() > 16
            || name.chars().any(|c| c.is_control() || c as u32 > 255)
        {
            return Err("Bitte mit N einen gültigen Fahrernamen setzen.");
        }
        if let Some(i) = self.index(name) {
            self.field[i].look = look;
            return Ok(i);
        }
        if self.field.len() >= POINTS.len() {
            return Err("Das Startfeld ist voll.");
        }
        self.field.push(Entry {
            name: name.to_string(),
            kit: crate::kit::Kit::default(),
            look,
            times: [0; RUNS],
        });
        Ok(self.field.len() - 1)
    }
    pub fn finish(&mut self, times: [u32; 8]) {
        assert!(!self.finished());
        for (f, time) in self.field.iter_mut().zip(times) {
            f.times[self.done] = time;
        }
        self.done += 1;
    }
    pub fn place(&self, i: usize, race: usize) -> Option<usize> {
        let best = self.race_time(i, race)?;
        Some(
            1 + (0..self.field.len())
                .filter(|&j| self.race_time(j, race).is_some_and(|v| v < best))
                .count(),
        )
    }
    pub fn points(&self, i: usize, race: usize) -> u16 {
        if race >= self.completed_races() {
            return 0;
        }
        self.place(i, race).map_or(0, |p| POINTS[p - 1])
    }
    pub fn total(&self, i: usize) -> u16 {
        (0..self.completed_races())
            .map(|race| self.points(i, race))
            .sum()
    }
    // Bei Punktegleichstand entscheiden Siege, dann die weiteren Platzierungen.
    fn key(&self, i: usize) -> (u16, [u8; 8]) {
        let mut places = [0; 8];
        for r in 0..self.completed_races() {
            if let Some(p) = self.place(i, r) {
                places[p - 1] += 1;
            }
        }
        (self.total(i), places)
    }
    pub fn rank(&self, i: usize) -> usize {
        let key = self.key(i);
        1 + (0..self.field.len()).filter(|&j| self.key(j) > key).count()
    }
    pub fn standings(&self) -> Vec<usize> {
        let mut order: Vec<_> = (0..self.field.len()).collect();
        order.sort_by_cached_key(|&i| Reverse(self.key(i)));
        order
    }
    // Kompakter Saisonstand für die lokalen Spielstände.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = vec![
            self.done as u8 | 0xc0,
            0x80 | self.field.len() as u8,
            ALL.len() as u8 | self.format as u8,
        ];
        out.extend(
            self.computer
                .map_or([0, 0], |a| [a.count as u8, a.level as u8]),
        );
        out.extend(self.plan.map(|w| w as u8));
        for f in &self.field {
            out.push(f.name.chars().count() as u8);
            out.extend(f.name.chars().map(|ch| ch as u8));
            out.extend(f.look.bytes());
            out.push(f.kit.code());
            for v in &f.times[..self.done] {
                // Verlustfreie 24-Bit-Zeiten; 0xffffff bleibt DNF.
                let value = if *v > 1_000_000 { 0x00ff_ffff } else { *v };
                out.extend(&value.to_le_bytes()[..3]);
            }
        }
        out
    }
    pub fn decode(mut bytes: &[u8]) -> Option<Self> {
        // Frühere Saisons haben weder KI noch ein gespeichertes Rodelmodell.
        let tag = *bytes.split_off_first()?;
        let done = usize::from(tag & 0x3f);
        let legacy_races = if tag & 0x40 != 0 { 6 } else { 5 };
        let extended = tag & 0x80 != 0;
        let count_tag = *bytes.split_off_first()?;
        let count = usize::from(count_tag & 0x7f);
        let calendar = if count_tag & 0x80 != 0 {
            usize::from(*bytes.split_off_first()?)
        } else {
            legacy_races
        };
        let format = match calendar & 0xc0 {
            0 => CupFormat::Sled,
            0x40 => CupFormat::Downhill,
            0x80 => CupFormat::Slalom,
            _ => return None,
        };
        let races = calendar & 0x3f;
        if format == CupFormat::Slalom
            && (races != ALL.len() || done > crate::course::SLALOMS.len() * 2)
            || format == CupFormat::Downhill && done > races
        {
            return None;
        }
        if !(5..=ALL.len()).contains(&races) || done > races * 2 || !(1..=8).contains(&count) {
            return None;
        }
        let computer = if extended {
            let ids: [u8; 2] = bytes.split_off(..2)?.try_into().ok()?;
            if ids == [0, 0] {
                None
            } else {
                Some(crate::bots::Field::read(ids)?)
            }
        } else {
            None
        };
        if computer.is_some_and(|field| field.count + 1 != count) {
            return None;
        }
        let mut plan = [Weather::Original; ALL.len()];
        for i in 0..races {
            let w = Weather::from_id(*bytes.split_off_first()?)?;
            let first = i - i % (OPTIONS.len() - 1);
            if w == Weather::Original || plan[first..i].contains(&w) || (i > 0 && plan[i - 1] == w)
            {
                return None;
            }
            plan[i] = w;
        }
        // Frühere Spielstände behalten ihre Ergebnisse und erhalten die fehlenden Rennen.
        for i in races..ALL.len() {
            let first = i - i % (OPTIONS.len() - 1);
            plan[i] = *OPTIONS[1..]
                .iter()
                .find(|w| !plan[first..i].contains(w) && plan[i - 1] != **w)?;
        }
        let mut cup = Self {
            format,
            computer,
            done,
            plan,
            field: Vec::new(),
        };
        for i in 0..count {
            let n = usize::from(*bytes.split_off_first()?);
            let name: String = bytes
                .split_off(..n)?
                .iter()
                .copied()
                .map(char::from)
                .collect();
            let look = Look::read(bytes.split_off(..4)?.try_into().ok()?)?;
            if cup.register(&name, look).ok()? != i {
                return None;
            }
            if extended {
                cup.field[i].kit = crate::kit::Kit::from_code(*bytes.split_off_first()?)?;
            }
            for t in &mut cup.field[i].times[..done] {
                *t = if count_tag & 0x80 != 0 {
                    let value = bytes.split_off(..3)?;
                    let value = u32::from_le_bytes([value[0], value[1], value[2], 0]);
                    if value == 0x00ff_ffff {
                        DNF
                    } else {
                        value
                    }
                } else {
                    u32::from_le_bytes(bytes.split_off(..4)?.try_into().ok()?)
                };
                if *t > 1_000_000 && *t != DNF {
                    return None;
                }
            }
        }
        (bytes.is_empty() && (0..done).all(|n| cup.field[0].times[n] > 0)).then_some(cup)
    }

    pub fn load(path: &Path) -> io::Result<Self> {
        let invalid =
            || io::Error::new(io::ErrorKind::InvalidData, "Weltcup-Spielstand beschädigt");
        let bytes = fs::read(path)?;
        let data = bytes.strip_prefix(b"GSWC01").ok_or_else(invalid)?;
        let (body, hash) = data
            .split_at_checked(data.len().saturating_sub(4))
            .ok_or_else(invalid)?;
        if hash != checksum(body).to_le_bytes() {
            return Err(invalid());
        }
        Self::decode(body).ok_or_else(invalid)
    }
    pub fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let data = self.encode();
        let mut bytes = b"GSWC01".to_vec();
        bytes.extend(&data);
        bytes.extend(checksum(&data).to_le_bytes());
        let next = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&next, bytes)?;
        fs::rename(next, path)
    }
}
fn checksum(body: &[u8]) -> u32 {
    body.iter().fold(2166136261, |h, &v| {
        (h ^ u32::from(v)).wrapping_mul(16777619)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn season() -> Cup {
        let mut cup = Cup::draw();
        for name in ["Hütte", "Éva", "Toni", "Max"] {
            cup.register(name, Look::default()).unwrap();
        }
        cup
    }
    #[test]
    fn downhill_scores_each_finish_once_and_advances_even_on_dnf() {
        let mut cup = season();
        cup.format = CupFormat::Downhill;
        assert_eq!(cup.runs(), ALL.len());
        for (r, track) in ALL.into_iter().enumerate() {
            assert_eq!(cup.event(false).0, track);
            assert!(!cup.second_run());
            assert!(!cup.finished());
            cup.finish([12100, 12100, DNF, 12500, 0, 0, 0, 0]);
            assert_eq!(cup.points(0, r), 100);
            assert_eq!(cup.points(1, r), 100);
            assert_eq!(cup.points(2, r), 0);
            assert_eq!(cup.points(3, r), 60);
            assert_eq!(cup.event(true).0, track);
            assert_eq!(cup.completed_races(), r + 1);
            assert_eq!(Cup::decode(&cup.encode()).as_ref(), Some(&cup));
        }
        assert!(cup.finished());
        assert_eq!(cup.total(0), 1200);
        assert_eq!(cup.event(false).0, *ALL.last().unwrap());
        let mut bytes = cup.encode();
        bytes[2] |= 0x80;
        assert!(Cup::decode(&bytes).is_none());
    }
    #[test]
    fn old_downhill_results_and_unpaired_start_survive_conversion() {
        let mut old = season();
        old.finish([12200, 11900, DNF, 0, 0, 0, 0, 0]);
        old.finish([12100, DNF, DNF, 0, 0, 0, 0, 0]);
        old.finish([DNF, 13200, 14100, 0, 0, 0, 0, 0]);
        let mut cup = Cup::decode(&old.encode()).unwrap();
        cup.migrate_downhill();
        assert_eq!(cup.done, 2);
        assert_eq!(cup.event(false).0, ALL[2]);
        assert_eq!(&cup.field[0].times[..3], &[12100, DNF, 0]);
        assert_eq!(&cup.field[1].times[..3], &[11900, 13200, 0]);
        assert_eq!(&cup.field[2].times[..3], &[DNF, 14100, 0]);
        assert_eq!(&cup.field[3].times[..3], &[0; 3]);
        assert_eq!(cup.total(1), 200);
        let mut restored = Cup::decode(&cup.encode()).unwrap();
        restored.migrate_downhill();
        assert_eq!(restored, cup);
    }
    #[test]
    fn points_only_after_both_runs_and_equal_times_share_place() {
        let mut cup = season();
        let event = cup.event(false);
        cup.finish([12100, 12810, 12203, 0, 0, 0, 0, 0]);
        assert_eq!(cup.event(false), event);
        assert_eq!(cup.total(0), 0);
        cup.finish([12520, 12100, 0, 0, 0, 0, 0, 0]);
        assert_eq!(cup.total(0), 100);
        assert_eq!(cup.total(1), 100);
        assert_eq!(cup.total(2), 60);
        assert_eq!(cup.total(3), 0);
        assert_eq!(cup.rank(0), cup.rank(1));
        assert_eq!(cup.event(true), event);
        assert_ne!(cup.event(false).1, event.1);
        assert_eq!(cup.event(false).0, Track::Lauberhorn);
        assert_eq!(cup.register("éVA", Look::default()).unwrap(), 1);
        assert_eq!(cup.field[1].best(0), Some(12100));
        assert_eq!(cup.field.len(), 4);
    }
    #[test]
    fn dnf_has_no_place_and_does_not_replace_a_clean_run() {
        let mut cup = season();
        cup.finish([DNF, 12000, DNF, 0, 0, 0, 0, 0]);
        cup.finish([DNF, DNF, 11000, 0, 0, 0, 0, 0]);
        assert_eq!(cup.place(0, 0), None);
        assert_eq!(cup.points(0, 0), 0);
        assert_eq!(cup.field[1].best(0), Some(12000));
        assert_eq!(cup.points(1, 0), 80);
        assert_eq!(cup.points(2, 0), 100);
        assert_eq!(Cup::decode(&cup.encode()), Some(cup));
    }
    #[test]
    fn five_race_save_keeps_results_and_adds_st_moritz() {
        let mut bytes = vec![0x80 | 10, 1, 0, 0];
        bytes.extend(OPTIONS[1..6].iter().map(|w| *w as u8));
        bytes.extend([3, b'M', b'a', b'x']);
        bytes.extend(Look::default().bytes());
        bytes.push(crate::kit::Kit::default().code());
        let times = [
            11000, DNF, 12900, 13000, DNF, DNF, 14300, 14400, 15100, 15200,
        ];
        for t in times {
            bytes.extend(t.to_le_bytes());
        }
        let cup = Cup::decode(&bytes).unwrap();
        assert_eq!(&cup.field[0].times[..10], &times);
        assert_eq!(cup.total(0), 400);
        assert_eq!(cup.event(false), (Track::Corviglia, OPTIONS[6]));
        assert!(!cup.finished());
        assert_eq!(Cup::decode(&cup.encode()), Some(cup));
    }
    #[test]
    fn six_race_save_keeps_results_and_adds_crans_montana() {
        let mut bytes = vec![0xc0 | 12, 1, 0, 0];
        bytes.extend(OPTIONS[1..7].iter().map(|w| *w as u8));
        bytes.extend([3, b'M', b'a', b'x']);
        bytes.extend(Look::default().bytes());
        bytes.push(crate::kit::Kit::default().code());
        for _ in 0..12 {
            bytes.extend(12000u32.to_le_bytes());
        }
        let cup = Cup::decode(&bytes).unwrap();
        assert_eq!(&cup.field[0].times[..12], &[12000; 12]);
        assert_eq!(cup.total(0), 600);
        assert_eq!(cup.event(false), (Track::Nationale, OPTIONS[7]));
        assert!(!cup.finished());
        assert_eq!(Cup::decode(&cup.encode()), Some(cup));
    }
    #[test]
    fn seven_race_save_retains_a_finished_season_and_continues_in_colorado() {
        let mut bytes = vec![0xc0 | 14, 0x81, 7, 0, 0];
        bytes.extend(OPTIONS[1..].iter().rev().map(|w| *w as u8));
        bytes.extend([3, b'M', b'a', b'x']);
        bytes.extend(Look::default().bytes());
        bytes.push(crate::kit::Kit::default().code());
        for i in 0..14u32 {
            bytes.extend(&(12340 + i).to_le_bytes()[..3]);
        }
        let cup = Cup::decode(&bytes).unwrap();
        assert_eq!(cup.total(0), 700);
        assert_eq!(cup.field[0].times[13], 12353);
        assert_eq!(cup.event(false).0, Track::Beaver);
        assert_eq!(Cup::decode(&cup.encode()), Some(cup));
    }
    #[test]
    fn weather_deck_refills_without_adjacent_repeats() {
        for _ in 0..50 {
            let cup = season();
            assert!(cup.plan.windows(2).all(|p| p[0] != p[1]));
            for group in cup.plan.chunks(OPTIONS.len() - 1) {
                for (i, w) in group.iter().enumerate() {
                    assert!(*w != Weather::Original && !group[..i].contains(w));
                }
            }
            assert_eq!(Cup::decode(&cup.encode()), Some(cup));
        }
    }
    #[test]
    fn wins_break_a_points_tie() {
        let mut cup = season();
        for _ in 0..2 {
            cup.finish([10000, 10500, 11000, 0, 0, 0, 0, 0]);
        }
        for _ in 0..2 {
            cup.finish([11000, 10500, 10000, 0, 0, 0, 0, 0]);
        }
        assert_eq!(cup.total(0), cup.total(1));
        assert_eq!(cup.rank(0), 1);
        assert_eq!(cup.rank(2), 1);
        assert_eq!(cup.rank(1), 3);
    }
    #[test]
    fn restore_a_complete_or_partial_season_and_reject_corruption() {
        let mut cup = season();
        let dir = std::env::temp_dir().join(format!("Gipfelsturm-Cup-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let file = dir.join("Hütte.cup");
        for n in 0..=RUNS {
            if n > 0 {
                cup.finish([12000 + n as u32, 13200, 0, 11900, 0, 0, 0, 0]);
            }
            cup.save(&file).unwrap();
            let reloaded = Cup::load(&file).unwrap();
            assert_eq!(reloaded, cup);
            assert_eq!(reloaded.finished(), n == RUNS);
            if n < RUNS {
                assert_eq!(reloaded.current(false), n);
            }
        }
        let bytes = cup.encode();
        for n in 0..bytes.len() {
            assert!(Cup::decode(&bytes[..n]).is_none());
        }
        let mut bad = fs::read(&file).unwrap();
        bad[13] ^= 1;
        fs::write(&file, bad).unwrap();
        assert!(Cup::load(&file).is_err());
        fs::remove_file(file).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
