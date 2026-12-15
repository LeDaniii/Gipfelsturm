//! Optik und lokale Auswahl. Die Fahrphysik kennt weder Figur noch Kleidung.
use crate::geometry::COLORS;
use std::path::{Path, PathBuf};

pub const RACERS: [&str; 4] = ["Max", "Lena", "Toni", "Nora"];
pub const SUITS: [&str; 10] = [
    "Startfarbe",
    "Feuerrot",
    "Gletscherblau",
    "Sonnengelb",
    "Smaragd",
    "Violett",
    "Himbeere",
    "Schiefer",
    "Limette",
    "Eisweiß",
];
pub const HELMETS: [&str; 6] = [
    "Team",
    "Polarweiß",
    "Carbon",
    "Goldstreifen",
    "Zielflagge",
    "Rot-Weiß-Rot",
];
pub const LENSES: [(&str, u32); 5] = [
    ("Kupfer", 0xff7822),
    ("Eisblau", 0x28ddff),
    ("Gold", 0xffda28),
    ("Magenta", 0xff369e),
    ("Polargrün", 0x32f9a0),
];
pub const COUNTS: [usize; 4] = [RACERS.len(), SUITS.len(), HELMETS.len(), LENSES.len()];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Look {
    pub racer: u8,
    pub suit: u8,
    pub helmet: u8,
    pub lens: u8,
}
impl Look {
    pub fn bytes(self) -> [u8; 4] {
        [self.racer, self.suit, self.helmet, self.lens]
    }
    pub fn read(bytes: [u8; 4]) -> Option<Self> {
        if bytes.iter().zip(COUNTS).any(|(&n, max)| n as usize >= max) {
            return None;
        }
        let [racer, suit, helmet, lens] = bytes;
        Some(Self {
            racer,
            suit,
            helmet,
            lens,
        })
    }
    pub fn paint(self, id: u8) -> u32 {
        match self.suit {
            0 => COLORS[id as usize],
            9 => 0xe3f4ff,
            n => COLORS[n as usize - 1],
        }
    }
    // Helle Anzüge bekommen eine dunklere Box für die weiße Startnummer.
    pub fn marker(self, id: u8) -> u32 {
        if self.suit == 9 {
            0x57839f
        } else {
            self.paint(id)
        }
    }
    pub fn name(self) -> &'static str {
        RACERS[self.racer as usize]
    }
    fn file(root: &Path, name: &str) -> PathBuf {
        // Hexadezimal, damit auch Sonderzeichen keine Pfadbestandteile bilden.
        use std::fmt::Write;
        let mut stem = String::new();
        for b in name.to_lowercase().bytes() {
            write!(stem, "{b:02x}").unwrap();
        }
        root.join("Outfits").join(stem).with_extension("bin")
    }
    pub fn load(root: Option<&Path>, name: &str) -> Self {
        root.and_then(|dir| std::fs::read(Self::file(dir, name)).ok())
            .and_then(|b| Self::read(b.try_into().ok()?))
            .unwrap_or_default()
    }
    pub fn save(self, root: &Path, name: &str) -> std::io::Result<()> {
        let file = Self::file(root, name);
        std::fs::create_dir_all(file.parent().unwrap())?;
        let temp = file.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&temp, self.bytes())?;
        std::fs::rename(temp, file)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn separate_names_and_invalid_profiles() {
        let root = std::env::temp_dir().join(format!("gipfelsturm-looks-{}", std::process::id()));
        let style = Look::read([3, 9, 5, 4]).unwrap();
        let name = "../Bär:*";
        style.save(&root, name).unwrap();
        assert_eq!(Look::load(Some(&root), "Else"), Look::default());
        assert_eq!(Look::load(Some(&root), "../BÄR:*"), style);
        Look::default().save(&root, name).unwrap();
        assert_eq!(Look::load(Some(&root), name), Look::default());
        let file = Look::file(&root, name);
        for i in 0..4 {
            let mut data = [0; 4];
            data[i] = COUNTS[i] as u8;
            std::fs::write(&file, data).unwrap();
            assert_eq!(Look::load(Some(&root), name), Look::default());
        }
        let _ = std::fs::remove_file(file);
        let _ = std::fs::remove_dir(root.join("Outfits"));
        let _ = std::fs::remove_dir(root);
    }
}
