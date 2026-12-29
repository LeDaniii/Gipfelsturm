//! Gemeinsame Grafikprofile für Spielfenster, Bildtests und Benchmarks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Quality {
    #[default]
    Auto,
    Low,
    Medium,
    High,
    Ultra,
}

impl Quality {
    pub const ALL: [Self; 5] = [Self::Auto, Self::Low, Self::Medium, Self::High, Self::Ultra];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::Low => "Niedrig",
            Self::Medium => "Mittel",
            Self::High => "Hoch",
            Self::Ultra => "Ultra",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Ultra => "ultra",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|q| {
            q.key().eq_ignore_ascii_case(s.trim()) || q.label().eq_ignore_ascii_case(s.trim())
        })
    }

    pub fn from_args(args: impl Iterator<Item = String>) -> Option<Self> {
        let mut choice = None;
        for arg in args {
            if let Some(value) = arg.strip_prefix("--grafik=") {
                if let Some(q) = Self::parse(value) {
                    choice = Some(q);
                } else {
                    eprintln!("Unbekannte Grafikstufe {value}. Auswahl: auto, niedrig, mittel, hoch, ultra.");
                }
            } else if arg == "--sparmodus" {
                choice = Some(Self::Low);
            }
        }
        choice
    }

    pub fn resolve(self, integrated: bool) -> Self {
        match self {
            Self::Auto if integrated => Self::Low,
            Self::Auto => Self::Ultra,
            fixed => fixed,
        }
    }

    pub fn reduced(self) -> bool {
        matches!(self, Self::Low | Self::Medium)
    }

    pub fn samples(self) -> u32 {
        if self == Self::Ultra {
            4
        } else {
            1
        }
    }

    pub fn shadow_size(self) -> u32 {
        match self {
            Self::Low => 1024,
            Self::Medium => 1536,
            Self::High => 2048,
            Self::Ultra => 3072,
            Self::Auto => unreachable!("Grafikstufe zuerst für die GPU bestimmen"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Quality::{self, *};

    #[test]
    fn overrides_and_saved_names() {
        for quality in Quality::ALL {
            assert_eq!(Quality::parse(quality.key()), Some(quality));
            assert_eq!(Quality::parse(quality.label()), Some(quality));
            assert_eq!(
                quality.resolve(true),
                if quality == Auto { Low } else { quality }
            );
            assert_eq!(
                quality.resolve(false),
                if quality == Auto { Ultra } else { quality }
            );
        }
        let cli = |args: &str| Quality::from_args(args.split_whitespace().map(str::to_owned));
        assert_eq!(cli("--schi --sparmodus"), Some(Low));
        assert_eq!(cli("--grafik=hoch --benchmark"), Some(High));
        assert_eq!(cli("--grafik=auto"), Some(Auto));
        assert_eq!(cli("--grafik=unknown"), None);
        assert_eq!(cli("--benchmark"), None);
    }

    #[test]
    fn high_keeps_full_filters_without_msaa() {
        assert!(High.samples() == 1 && !High.reduced());
        assert_eq!(Ultra.samples(), 4);
        for pair in Quality::ALL[1..].windows(2) {
            assert!(pair[0].shadow_size() < pair[1].shadow_size());
        }
    }
}
