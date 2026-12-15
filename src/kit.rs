//! Rodel und Stahlprofile. Der klassische Holzschlitten mit Standardkufen
//! behält die ursprüngliche Fahrphysik.
use crate::weather::Weather;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kit {
    pub sled: usize,
    pub rail: usize,
}
pub const MODELS: [(&str, &str); 3] = [
    ("Klassik", "Esche, handgeflochtener Sitz. Direkte Lenkung."),
    (
        "Tourenrodel",
        "Breite Spur und langer Radstand. Ruhige Landungen.",
    ),
    (
        "Rennrodel",
        "Flacher Bug, schmale Spur. Schnell, aber nervöser.",
    ),
];
pub const RAILS: [(&str, &str); 3] = [
    (
        "Universal",
        "Ausgewogener Schliff für wechselnde Bedingungen.",
    ),
    (
        "Eiskante",
        "Mehr Halt und Bremskraft auf Eis. Weniger Gleittempo.",
    ),
    (
        "Pulver",
        "Breite Auflage im Neuschnee. Weniger Halt auf Eis.",
    ),
];
impl Kit {
    pub const CLASSIC: Self = Self { sled: 0, rail: 0 };
    pub fn from_code(n: u8) -> Option<Self> {
        (n < 9).then_some(Self {
            sled: n as usize / 3,
            rail: n as usize % 3,
        })
    }
    pub fn code(self) -> u8 {
        (self.sled * 3 + self.rail) as u8
    }
    pub fn for_weather(w: Weather) -> Self {
        match w {
            Weather::Ice => Self { sled: 0, rail: 1 },
            Weather::Snow | Weather::Powder => Self { sled: 1, rail: 2 },
            Weather::Sunny => Self { sled: 2, rail: 0 },
            Weather::Fog | Weather::Alpine => Self { sled: 1, rail: 0 },
            _ => Self::CLASSIC,
        }
    }
    pub fn stability(self) -> f32 {
        [0., 0.20, -0.13][self.sled]
    }
    pub fn grip(self, ice: f32, fresh: f32) -> f32 {
        1. + [0., -0.035, 0.055][self.sled]
            + [
                0.,
                0.027 + 0.19 * ice - 0.08 * fresh,
                -0.055 - 0.14 * ice + 0.12 * fresh,
            ][self.rail]
    }
    pub fn resistance(self, ice: f32, fresh: f32) -> f32 {
        [0., 0.000115, -0.000145][self.sled]
            + [0., 0.000135 - 0.00008 * ice, 0.00011 - 0.00036 * fresh][self.rail]
    }
}
