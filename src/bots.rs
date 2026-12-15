//! KI-Fahrer lesen die Strecke und geben normale Lenk-, Brems- und Hockbefehle.
use crate::course::Track;
use crate::{
    kit::Kit,
    look::Look,
    race::{self, Input, Rider},
    weather::{Tune, Weather},
};

pub const LEVELS: [(&str, &str); 3] = [
    (
        "Einsteiger",
        "Bremst früh, fährt weite Linien und lässt sich Zeit.",
    ),
    ("Sport", "Zieht in die Hocke und nimmt Kuppen mit Reserve."),
    (
        "Profi",
        "Späte Bremspunkte, enge Linie und aktiver Kantendruck.",
    ),
];
const NAMES: [&str; 7] = [
    "KI · Ida",
    "KI · Felix",
    "KI · Vera",
    "KI · Leo",
    "KI · Anja",
    "KI · Ben",
    "KI · Tessa",
];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Field {
    pub count: usize,
    pub level: usize,
}
impl Default for Field {
    fn default() -> Self {
        Self { count: 3, level: 1 }
    }
}
impl Field {
    pub fn interval(self) -> u32 {
        if crate::course::slalom() {
            [7, 5, 3][self.level]
        } else {
            [13, 7, 3][self.level]
        }
    }
    pub fn read(bytes: [u8; 2]) -> Option<Self> {
        let [count, level] = bytes;
        ((1..=7).contains(&count) && level < 3).then_some(Self {
            count: count as usize,
            level: level as usize,
        })
    }
    pub fn label(self) -> String {
        format!("{} KI   /   {}", self.count, LEVELS[self.level].0)
    }
    pub fn name(self, i: usize) -> &'static str {
        NAMES[i]
    }
    pub fn look(self, i: usize) -> Look {
        Look {
            racer: [1, 2, 3, 0, 1, 2, 3][i],
            suit: [2, 3, 4, 5, 6, 7, 8][i],
            helmet: [1, 4, 3, 5, 0, 2, 4][i],
            lens: (i % 5) as u8,
        }
    }
    pub fn tune(self, track: Track, w: Weather, id: u8) -> Tune {
        let mut kit = Kit::for_weather(w);
        if self.level == 0 {
            kit = Kit { sled: 1, rail: 0 };
        } else if id % 3 == 2 {
            kit.sled = 0;
        } else if id.is_multiple_of(3) {
            kit.sled = 2;
        }
        w.recommended(track).equip(kit)
    }
    pub fn control(self, id: u8, r: &Rider, run: usize) -> Input {
        if r.finished() || r.fall != 0 {
            return Input::default();
        }
        let seed = id as f32 * 2.83 + run as f32 * 1.79;
        let phase = r.s * 0.016 + seed;
        let rhythm = 0.58 * phase.sin() + 0.42 * (phase * 1.91).cos();
        let style = 0.5 + 0.5 * (seed * 3.1).cos();
        if crate::course::slalom() {
            let pace = [0.71, 0.84, 0.975][self.level] + 0.043 * style;
            let bias = [0.21, 0.12, 0.05][self.level] * (phase * 2.1).sin();
            return crate::slalom::drive(r, pace, bias);
        }
        let mut ctl = race::autopilot(r);
        // Linienspielraum und Bremsreserve werden mit zunehmender Erfahrung kleiner.
        let error = [0.185, 0.088, 0.031][self.level];
        ctl.steer = (ctl.steer + error * rhythm).clamp(-1., 1.);
        let (cap, _) = race::approach(r.s);
        let target = cap
            * [
                0.79 + 0.04 * style,
                0.90 + 0.05 * style,
                0.982 + 0.017 * style,
            ][self.level];
        let limit = [26. + 2.5 * style, 33. + 3.4 * style, 46.][self.level];
        let brake = target.min(limit + 1.6 * rhythm);
        ctl.brake |= r.speed > brake;
        ctl.tuck &=
            !ctl.brake && r.speed < brake - 0.65 && rhythm < [-0.14, 0.41, 0.90][self.level];
        // Vor der Landung die Kufen gerade stellen. Einsteiger drücken die Kante später.
        if r.air > 0. {
            ctl.steer *= [0.18, 0.28, 0.48][self.level];
        }
        if self.level == 0 && ctl.press {
            ctl.press = race::lips()
                .iter()
                .any(|&at| at > r.s && at - r.s < r.speed * 0.19);
        }
        if r.s < 34. + style * 12. {
            ctl.steer = 0.;
        }
        ctl
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course, weather::Setup};
    #[test]
    fn pace_by_level_on_every_hill() {
        for track in course::ALL {
            track.during(|| {
                let mut times = [0f32; 3];
                for (level, time) in times.iter_mut().enumerate() {
                    let field = Field { level, count: 3 };
                    for id in 1..=3 {
                        let w = Weather::Original;
                        let setup = Setup {
                            weather: w,
                            tune: field.tune(track, w, id),
                        };
                        let mut r = Rider::new(id as f32 - 2.);
                        let mut ctl = Input::default();
                        setup.during(|| {
                            for tick in 0..40000 {
                                if tick % [13, 7, 3][level] == 0 {
                                    ctl = field.control(id, &r, 0);
                                }
                                r.step(ctl);
                                if r.done() {
                                    break;
                                }
                            }
                        });
                        assert!(
                            r.finished() && r.result().is_finite(),
                            "{track:?} level {level} id {id} bei {}",
                            r.s
                        );
                        *time += r.result() / 3.;
                    }
                }
                eprintln!("{track:?} Einsteiger / Sport / Profi {times:.2?}");
                assert!(
                    times[0] > times[1] + 3. && times[1] > times[2] + 2.,
                    "{track:?} {times:?}"
                );
            })
        }
    }
}
