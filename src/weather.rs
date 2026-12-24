//! Feste Wetterabschnitte pro Rennmeter. Die Uhr oder die Bildrate ändern den Belag nicht.
use crate::{course, kit::Kit};
use std::cell::Cell;
use std::hash::BuildHasher;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Weather {
    #[default]
    Original,
    Sunny,
    Ice,
    Snow,
    Fog,
    Powder,
    Night,
    Alpine,
}
pub const OPTIONS: [Weather; 8] = [
    Weather::Original,
    Weather::Sunny,
    Weather::Ice,
    Weather::Snow,
    Weather::Fog,
    Weather::Powder,
    Weather::Night,
    Weather::Alpine,
];
#[derive(Clone, Copy, Default, Debug)]
pub struct Surface {
    pub frost: f32,
    pub fresh: f32,
    pub fog: f32,
    pub snow: f32,
    pub sun: f32,
    pub night: bool,
}
impl Weather {
    pub fn from_id(id: u8) -> Option<Self> {
        OPTIONS.get(id as usize).copied()
    }
    pub fn title(self) -> &'static str {
        self.title_for(course::active())
    }
    pub fn title_for(self, track: course::Track) -> &'static str {
        if track.floodlit() {
            match self {
                Self::Original => return "Flutlicht",
                Self::Sunny => return "Klare Nacht",
                Self::Night => return "Nachtfrost",
                _ => {}
            }
        }
        match self {
            Self::Original => "Original",
            Self::Sunny => "Sonnig",
            Self::Ice => "Vereist",
            Self::Snow => "Schneefall",
            Self::Fog => "Nebel",
            Self::Powder => "Tiefschnee",
            Self::Night => "Flutlicht",
            Self::Alpine => "Dynamisch",
        }
    }
    pub fn folder(self) -> &'static str {
        match self {
            Self::Original => "",
            Self::Sunny => "Sonne",
            Self::Ice => "Eis",
            Self::Snow => "Schneefall",
            Self::Fog => "Nebel",
            Self::Powder => "Tiefschnee",
            Self::Night => "Nacht",
            Self::Alpine => "Dynamisch",
        }
    }
    pub fn roll(self) -> Self {
        let choices: Vec<_> = OPTIONS.into_iter().skip(1).filter(|w| *w != self).collect();
        choices[std::collections::hash_map::RandomState::new().hash_one(self as u8) as usize
            % choices.len()]
    }
    pub fn recommended(self, track: course::Track) -> Tune {
        use course::Track::*;
        Tune::plain(match self {
            Self::Original | Self::Night if track.is_slalom() => [25, 55, 20],
            Self::Original => return Tune::BALANCED,
            Self::Sunny if track == Lauberhorn => [60, 25, 15],
            Self::Sunny if track == Saslong => [45, 20, 35],
            Self::Sunny => [50, 30, 20],
            Self::Ice if matches!(track, Streif | Stelvio) => [30, 50, 20],
            Self::Ice => [25, 55, 20],
            Self::Snow if track == Lauberhorn => [55, 20, 25],
            Self::Snow => [45, 25, 30],
            Self::Fog => [30, 40, 30],
            Self::Powder => [45, 10, 45],
            Self::Night => [35, 40, 25],
            Self::Alpine if matches!(track, Saslong | Kandahar) => [35, 30, 35],
            Self::Alpine => [40, 35, 25],
        })
    }
    pub fn at(self, s: f32) -> Surface {
        let mut a = Surface::default();
        match self {
            Self::Original => {
                a.night = course::stelvio();
                if course::kandahar() {
                    a.snow = (0.52 + 0.42 * (s * 0.0048 + 0.4).sin()).max(0.1);
                }
            }
            Self::Sunny => a.sun = 1.,
            Self::Ice => {
                a.frost = 1.;
                a.fog = 0.075;
            }
            Self::Snow => {
                a.fresh = 0.41;
                a.fog = 0.29;
                a.snow = 1.;
            }
            Self::Fog => {
                a.fog = 1.;
                a.frost = 0.23;
            }
            Self::Powder => {
                a.fresh = 1.;
                a.fog = 0.12;
                a.snow = 0.39;
            }
            Self::Night => a.night = true,
            Self::Alpine => {
                let u = (s / course::length()).clamp(0., 1.);
                let ramp = |start: f32, end: f32| {
                    let v = ((u - start) / (end - start)).clamp(0., 1.);
                    v * v * (3. - 2. * v)
                };
                let cloud = ramp(0.22, 0.42) * (1. - ramp(0.53, 0.72));
                let valley = ramp(0.54, 0.82);
                a.sun = 1. - ramp(0.17, 0.36);
                a.fog = 0.93 * cloud + 0.34 * valley;
                a.frost = 0.6 * cloud;
                a.snow = valley * (0.89 + 0.11 * (s * 0.01).cos());
                a.fresh = 0.59 * valley;
            }
        }
        if course::active().floodlit() {
            a.night = true;
            if self == Self::Night {
                a.frost = 0.48;
            }
        }
        a
    }
    // Die Vorschau zeigt einen Lauf im Zeitraffer, die Fahrt selbst hängt nur von s ab.
    pub fn preview_distance(seconds: f32) -> f32 {
        course::length() * (seconds / 15.).fract()
    }
    pub fn stage(self, s: f32) -> &'static str {
        if self != Self::Alpine {
            return self.title();
        }
        let u = s / course::length();
        if u < 0.31 {
            if course::active().floodlit() {
                "Klar"
            } else {
                "Sonne"
            }
        } else if u < 0.65 {
            "Nebelbank"
        } else {
            "Schneefall"
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tune {
    points: [u8; 3],
    pub kit: Kit,
}
pub const PRESETS: [(&str, Tune); 5] = [
    ("Allround", Tune::BALANCED),
    ("Tempo", Tune::plain([60, 25, 15])),
    ("Eis", Tune::plain([25, 55, 20])),
    ("Sprünge", Tune::plain([25, 20, 55])),
    ("Tiefschnee", Tune::plain([45, 10, 45])),
];
impl Default for Tune {
    fn default() -> Self {
        Self::BALANCED
    }
}
impl Tune {
    pub const BALANCED: Self = Self::plain([35, 35, 30]);
    const fn plain(points: [u8; 3]) -> Self {
        Self {
            points,
            kit: Kit::CLASSIC,
        }
    }
    pub fn equip(self, kit: Kit) -> Self {
        Self { kit, ..self }
    }
    pub fn read(bytes: [u8; 3]) -> Option<Self> {
        (bytes.iter().all(|v| v.is_multiple_of(5))
            && bytes.iter().map(|&v| u16::from(v)).sum::<u16>() == 100)
            .then_some(Self::plain(bytes))
    }
    pub fn bytes(self) -> [u8; 3] {
        self.points
    }
    pub fn glide(self) -> f32 {
        (self.points[0] as f32 - 35.) / 65.
    }
    pub fn edge(self) -> f32 {
        (self.points[1] as f32 - 35.) / 65.
    }
    pub fn stability(self) -> f32 {
        (self.points[2] as f32 - 30.) / 70.
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Setup {
    pub weather: Weather,
    pub tune: Tune,
}
thread_local! {static ACTIVE:Cell<Setup>=const{Cell::new(Setup{weather:Weather::Original,tune:Tune::BALANCED})};}
pub fn active() -> Setup {
    ACTIVE.get()
}
impl Setup {
    // Die Simulation wechselt die Einstellung für jeden einzelnen Fahrer im selben Simulationsschritt.
    pub fn during<T>(self, f: impl FnOnce() -> T) -> T {
        struct Restore(Setup);
        impl Drop for Restore {
            fn drop(&mut self) {
                ACTIVE.set(self.0);
            }
        }
        let _restore = Restore(ACTIVE.replace(self));
        f()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::race::{autopilot, racing_line, Input, Rider};

    #[test]
    fn every_course_and_weather_reaches_the_finish() {
        for track in course::ALL {
            track.during(|| {
                for weather in OPTIONS {
                    let tune = weather.recommended(track);
                    assert_eq!(Tune::read(tune.bytes()), Some(tune));
                    Setup { weather, tune }.during(|| {
                        let mut r = Rider::new(0.);
                        while !r.done() {
                            let before = r.s;
                            r.step(autopilot(&r));
                            assert!(
                                r.s > before && r.time < 300. && r.x.is_finite(),
                                "{track:?} {weather:?}"
                            );
                        }
                        assert!(r.finished());
                        assert_eq!(r.missed, 0, "{track:?} {weather:?}");
                        eprintln!(
                            "{track:?} {weather:?} {:.2}s {:.1}km/h {} Tore verpasst",
                            r.time,
                            r.top_speed * 3.6,
                            r.missed
                        );
                    });
                }
            });
        }
    }

    #[test]
    fn valid_profiles_and_fixed_weather_sections() {
        for (_, tune) in PRESETS {
            assert_eq!(Tune::read(tune.bytes()), Some(tune));
        }
        for invalid in [
            [0, 0, 0],
            [33, 33, 34],
            [255, 100, 1],
            [50, 35, 10],
            [100, 100, 100],
        ] {
            assert!(Tune::read(invalid).is_none());
        }
        for track in course::ALL {
            track.during(|| {
                let w = Weather::Alpine;
                assert_eq!(w.at(0.).sun, 1.);
                let mid = w.at(course::length() * 0.46);
                assert!(mid.fog > 0.9 && mid.frost > 0.5 && mid.snow == 0.);
                let end = w.at(course::length());
                assert!(end.snow > 0.75 && end.fresh > 0.5 && end.sun == 0.);
                assert_eq!(
                    Weather::Original.at(0.).night,
                    track == course::Track::Stelvio
                );
            });
        }
    }

    #[test]
    fn glide_grip_braking_powder_and_landings() {
        use Weather::*;
        let s = 120.;
        let base = Rider {
            s,
            x: racing_line(s),
            speed: 30.,
            ..Rider::new(0.)
        };
        let run = |weather, i: usize, mut r: Rider, input: Input| {
            Setup {
                weather,
                tune: PRESETS[i].1,
            }
            .during(|| r.step(input));
            r
        };
        let coast = Input::default();
        assert!(run(Sunny, 1, base, coast).speed > run(Sunny, 0, base, coast).speed);
        assert!(run(Ice, 0, base, coast).speed > run(Snow, 0, base, coast).speed);
        let side = Rider {
            x: base.x - 5.,
            ..base
        };
        assert!(run(Powder, 4, side, coast).speed < run(Powder, 4, base, coast).speed);
        let turning = Rider { lean: 1., ..base };
        let steer = Input { steer: 1., ..coast };
        assert!(run(Ice, 2, turning, steer).vx > run(Ice, 1, turning, steer).vx);
        let brake = Input {
            brake: true,
            ..coast
        };
        let braking = Rider { brake: 1., ..base };
        assert!(run(Ice, 1, braking, brake).speed > run(Ice, 2, braking, brake).speed);
        assert!(run(Ice, 0, braking, brake).speed > run(Sunny, 0, braking, brake).speed);
        let landing = Rider {
            air: 0.01,
            vy: -9.,
            ..base
        };
        assert!(run(Sunny, 3, landing, coast).speed > run(Sunny, 1, landing, coast).speed);
        assert!(run(Sunny, 3, landing, coast).impact < run(Sunny, 1, landing, coast).impact);
    }
}
