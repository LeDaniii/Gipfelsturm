//! Schnee unter den beiden Bindungen. Die Kraft wirkt beim Kontakt mit der
//! Flanke einer Rille, nie in Richtung eines Tores. Nur die beiden kurzen
//! Lastwechsel brauchen einen Zustand über mehrere Physikschritte hinweg.
use super::{blend, ice, length, ski, surface, zone, Rider, SkiStance, STEP};
use crate::{course, weather};

// 120 Hz, auch in Wiederholungen und bei wechselnder Bildrate.
const RECOVERY: u8 = 96;
const SETTLED: u8 = 51;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Contact {
    knees: u8,
    slip: [u8; 2],
}

impl Contact {
    pub(crate) fn bytes(self) -> [u8; 3] {
        [self.knees, self.slip[0], self.slip[1]]
    }

    pub(crate) fn read([knees, left, right]: [u8; 3]) -> Option<Self> {
        (knees <= RECOVERY && left <= SETTLED && right <= SETTLED).then_some(Self {
            knees,
            slip: [left, right],
        })
    }

    fn ease(self) -> f32 {
        zone(self.knees as f32 * STEP, 0.105, 0.50, 0.105)
    }

    fn edge(self, i: usize) -> (f32, f32) {
        let age = self.slip[i] as f32;
        // Die Schaufel schmiert etwa eine Zehntelsekunde, dann fängt die
        // Kante in drei Schritten. Der Druckstoß klingt langsamer ab.
        (
            blend(0., 3., age) * (1. - blend(11., 14., age)),
            blend(11., 14., age) * (1. - blend(14., 24., age)),
        )
    }
}

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct SkiResponse {
    pub lift: f32,
    pub advance: f32,
    pub bend: f32,
    pub flutter: f32,
    pub chatter: f32,
    pub edge: f32,
    pub polish: f32,
    pub bank: f32,
    pub rut: f32,
    pub load: f32,
    pub rattle: f32,
    pub release: f32,
    pub catch: f32,
}

#[derive(Default, Debug)]
pub(super) struct Forces {
    pub loss: f32,
    pub damping: f32,
    pub side: f32,
    pub drag: f32,
}

struct Foot {
    snow: surface::Surface,
    weight: f32,
    slick: f32,
    edge: f32,
    crest: f32,
}

impl Rider {
    fn on_snow(&self) -> bool {
        ski()
            && self.air <= 0.
            && self.speed > 5.
            && !self.out()
            && self.s > if course::slalom() { 15. } else { 25. }
            && self.s < length()
    }

    pub(crate) fn wave_ahead(&self) -> bool {
        if !self.on_snow() {
            return false;
        }
        // Etwa eine halbe Sekunde zum Reagieren, auch im langsamen Abschnitt.
        let here = surface::sample(self.s, self.x);
        here.ahead > 0.63 && here.to_crest <= self.speed * 0.56
    }

    pub(crate) fn time_to_ease(&self) -> bool {
        if !self.on_snow() || self.contact.knees != 0 {
            return false;
        }
        let here = surface::sample(self.s, self.x);
        here.ahead > 0.63 && here.to_crest <= self.speed * 0.31
    }

    pub(crate) fn easing(&self) -> bool {
        self.contact.ease() > 0.20
    }

    fn foot(&self, side: f32, stance: &SkiStance, hardness: f32) -> Foot {
        let turn = stance.lean;
        let outside = -side * turn;
        let weight = 0.5 + 0.43 * outside;
        let s = self.s - side * 0.10 * turn;
        let x = self.x + side * stance.half_width;
        let snow = surface::sample(s, x);
        let slick = hardness + (1. - hardness) * 0.81 * snow.polish;
        let edge = blend(0.20, 0.91, outside) * (1. - 0.64 * self.brake);
        let crest = snow.wave.max(0.);
        Foot {
            snow,
            weight,
            slick,
            edge,
            crest,
        }
    }

    pub(super) fn snow_forces(&mut self, ease: bool, old_lean: f32) -> Forces {
        if !self.on_snow() {
            self.contact = Contact::default();
            return Forces::default();
        }
        let state = &mut self.contact;
        // Ein Tipp, ein Federweg. Gedrückthalten startet keine zweite Bewegung.
        state.knees = match state.knees {
            0 if !ease => 0,
            RECOVERY if !ease => 0,
            t => (t + 1).min(RECOVERY),
        };
        let pull = state.ease();
        let setup = weather::active();
        let hardness = ice(self.s);
        let fresh = setup.weather.at(self.s).fresh;
        let stance = SkiStance::new(self);
        let pace = blend(5., if course::slalom() { 12. } else { 24. }, self.speed);
        let switch = blend(1.8, 8., (old_lean - self.lean).abs() / STEP);
        let across = blend(0.65, 3.4, self.vx.abs()) * (1. - blend(0., 0.58, self.lean.abs()));
        let crossing = switch.max(across);
        let protection = (1.
            - 0.24 * setup.tune.edge()
            - 0.15 * setup.tune.stability()
            - if self.kit.rail == 1 { 0.16 } else { 0. })
        .clamp(0.60, 1.18);
        let mut f = Forces::default();
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let foot = self.foot(side, &stance, hardness);
            let ground = foot.snow;
            let polish = ground.polish * (1. - 0.64 * fresh);
            let bank = ground.bank * (1. + 0.54 * fresh);
            let hit = foot.crest * (1. - 0.86 * pull) * pace;
            let bite = foot.edge * foot.slick * (1. - 0.45 * fresh);
            let stress = (bite * (0.76 + 0.32 * polish + 0.30 * ground.rut)
                + hit * (0.38 + 0.66 * crossing + 0.30 * foot.edge))
                * protection
                * (1. - 0.56 * pull)
                * pace;
            let age = &mut self.contact.slip[i];
            *age = match *age {
                0 => u8::from(stress > 0.72),
                SETTLED if stress < 0.48 => 0,
                n => (n + 1).min(SETTLED),
            };
            let (release, catch) = self.contact.edge(i);
            let w = foot.weight * pace;
            let skid = release * (1. - 0.57 * pull);
            let crest = hit * (0.40 + 0.60 * crossing);
            // Kurz die bisherige Querbewegung behalten. Beim Wiederfassen
            // geht die Last sofort wieder auf den jeweils belasteten Ski.
            f.loss += w
                * (0.093 * polish * protection + 0.23 * crest + 0.34 * skid - 0.12 * catch
                    + 0.062 * pull);
            f.damping +=
                w * (0.10 * polish + 0.32 * crest + 0.39 * skid - 0.24 * catch - 0.09 * bank);
            f.side -= w
                * (1. - 0.75 * pull)
                * (2.65 * ground.slope + 0.52 * ground.rut * self.vx.clamp(-2., 2.));
            // Die blanke Linie gleitet besser. Verdrängter Schnee kostet
            // vor allem quer zur Fahrtrichtung Kraft.
            f.drag += w
                * (bank * (0.36 + 0.081 * self.vx.abs()) - 0.067 * polish
                    + 1.75 * hit * (1. + 0.52 * crossing)
                    + 0.31 * skid);
        }
        // Im Slalom arbeiten bereits die kurzen Mulden an den Drehstangen
        // mit. Die zusätzlichen Querkräfte der Oberfläche sanfter einleiten.
        if course::slalom() {
            f.loss *= 0.80;
            f.damping *= 0.80;
            f.side *= 0.80;
        }
        f
    }

    pub(crate) fn ski_response(&self, side: f32) -> SkiResponse {
        if !self.on_snow() {
            return SkiResponse::default();
        }
        let slalom = course::slalom();
        let pace = blend(5., if slalom { 12. } else { 24. }, self.speed);
        let foot = self.foot(side, &SkiStance::new(self), ice(self.s));
        let ground = foot.snow;
        let (release, catch) = self.contact.edge(usize::from(side > 0.));
        let ease = self.contact.ease();
        let pressure = if slalom {
            crate::slalom::pressure(self).load
        } else {
            self.streif_load()
        };
        let load = ((0.60 * foot.weight
            + 0.33 * (pressure - 1.).max(0.)
            + 0.40 * foot.crest
            + 0.23 * catch
            + 0.12 * foot.edge)
            * (1. - 0.55 * release)
            * (1. - 0.56 * ease)
            * pace)
            .clamp(0., 1.);
        let rattle = (foot.slick
            * foot.edge
            * (0.45 + load)
            * pace
            * (1. - 0.67 * release)
            * (1. - 0.68 * ease))
            .min(1.);
        // Die Rennuhr hält die Phase beim Beschleunigen und Pausieren stetig.
        // Der Außenski ist stärker gedämpft, bis seine Kante auf Eis rattert.
        let phase = self.time * std::f32::consts::TAU;
        let chatter = 0.014 * rattle * ((17.6 + 0.83 * side) * phase + side).sin();
        let flutter = blend(11., 37., self.speed)
            * (1. - 0.72 * load)
            * (0.022 * ((10.8 + side * 0.63) * phase).sin()
                + 0.012 * (self.s * 1.86 + side * 1.15).sin());
        let push = ground.runout * (1. - 0.79 * ease) * (1.12 - 0.24 * foot.weight);
        let advance = (pace * (0.158 * push + 0.03 * release)).min(0.18);
        let lift = (pace
            * (0.072 * foot.crest
                + 0.025 * ground.bank
                + 0.012 * ground.slope.max(0.)
                + 0.038 * ease))
            .min(0.10);
        let bend = (0.057 * load * load + 0.003 * pace).min(0.06);
        SkiResponse {
            lift,
            advance,
            bend,
            flutter,
            chatter,
            edge: -self.lean * (0.084 * release - 0.047 * catch) + 2.4 * chatter,
            polish: ground.polish,
            bank: ground.bank,
            rut: ground.rut,
            load,
            rattle,
            release,
            catch,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::Track,
        race::{racing_line, Input},
        sport::Sport,
        weather::{Setup, Weather},
    };

    #[test]
    fn one_press_absorbs_a_wave_and_keeps_steering_on_both_disciplines() {
        Sport::Schi.during(|| {
            for course in [Track::Streif, Track::Schladming] {
                course.during(|| {
                    let speed = if course.is_slalom() { 13. } else { 31. };
                    let at = (160..4600)
                        .map(|k| k as f32 * 0.1)
                        .find(|&s| surface::sample(s, racing_line(s)).wave > 0.87)
                        .unwrap();
                    let mut stiff = Rider {
                        time: 10.,
                        s: at - 0.31 * speed,
                        speed,
                        ..Rider::new(0.)
                    };
                    stiff.x = racing_line(stiff.s);
                    assert!(stiff.wave_ahead());
                    let mut soft = stiff;
                    let mut push = [0f32; 2];
                    let mut resistance = [0f32; 2];
                    for j in 0..150 {
                        let s = at + (j as f32 - 37.) * STEP * speed;
                        for (i, r) in [&mut stiff, &mut soft].into_iter().enumerate() {
                            r.s = s;
                            r.x = racing_line(s);
                            r.lean = 0.19;
                            r.vx = -2.7;
                            let force = r.snow_forces(i == 1, 0.08);
                            assert!(force.loss < 0.95);
                            if j < 60 {
                                resistance[i] += force.drag;
                                push[i] = push[i].max(r.ski_response(-1.).advance);
                            }
                        }
                    }
                    assert!(resistance[0] > resistance[1] + 1.);
                    assert!(
                        push[0] > 0.104 && push[1] < 0.5 * push[0],
                        "{course:?} {push:?}"
                    );
                    assert!(!soft.easing());
                    soft.snow_forces(false, 0.);
                    assert_eq!(soft.contact.knees, 0);
                });
            }
        });
    }

    #[test]
    fn ice_slips_then_bites_on_the_loaded_ski_only() {
        Sport::Schi.during(|| {
            Track::Streif.during(|| {
                Setup {
                    weather: Weather::Ice,
                    ..Default::default()
                }
                .during(|| {
                    for side in [-1., 1.] {
                        let mut r = Rider {
                            s: 208.,
                            x: racing_line(208.),
                            speed: 35.,
                            lean: side,
                            time: 7.23,
                            ..Rider::new(0.)
                        };
                        let outside = r.ski_response(-side);
                        let inside = r.ski_response(side);
                        assert!(outside.rattle > 0.8 && inside.rattle == 0.);
                        assert!(outside.load > inside.load && outside.bend > inside.bend);
                        assert_ne!(inside.flutter, outside.flutter);
                        let mut hold = Vec::new();
                        for i in 0..64 {
                            let f = r.snow_forces(false, side);
                            let ski = r.ski_response(-side);
                            hold.push(f.loss);
                            assert_eq!(r.ski_response(side).release, 0.);
                            if i == 4 {
                                assert_eq!(ski.release, 1.);
                            }
                            if i == 13 {
                                assert_eq!(ski.catch, 1.);
                            }
                            if i >= 24 {
                                assert_eq!(ski.release + ski.catch, 0.);
                            }
                        }
                        assert!(hold[4] > hold[13] + 0.18);
                    }
                });
            })
        });
    }

    #[test]
    fn rut_walls_change_transverse_force_and_bank_slows_glide() {
        Sport::Schi.during(|| {
            Track::Streif.during(|| {
                let mut limits = [0f32; 4];
                for i in -240..=240 {
                    let mut r = Rider {
                        s: 212.,
                        x: racing_line(212.) + i as f32 * 0.01,
                        speed: 32.,
                        time: 7.,
                        ..Rider::new(0.)
                    };
                    let f = r.snow_forces(false, 0.);
                    limits[0] = limits[0].min(f.side);
                    limits[1] = limits[1].max(f.side);
                    limits[2] = limits[2].min(f.drag);
                    limits[3] = limits[3].max(f.drag);
                }
                assert!(
                    limits[0] < -0.5 && limits[1] > 0.5 && limits[2] < 0. && limits[3] > 0.12,
                    "{limits:?}"
                );
            })
        });
    }

    #[test]
    fn ski_work_stays_off_in_flight_at_start_and_on_sleds() {
        Track::Streif.during(|| {
            for sport in [Sport::Schi, Sport::Rodel] {
                sport.during(|| {
                    for (s, air) in [(0., 0.), (20., 0.), (212., 1.5), (length(), 0.), (212., 0.)] {
                        if s == 212. && air == 0. && sport == Sport::Schi {
                            continue;
                        }
                        let mut r = Rider {
                            s,
                            speed: 30.,
                            air,
                            time: 12.,
                            ..Rider::new(0.)
                        };
                        let mut b = r;
                        r.step(Input {
                            ease: true,
                            ..Input::default()
                        });
                        b.step(Input::default());
                        assert_eq!(r, b);
                        assert_eq!(r.ski_response(-1.), SkiResponse::default());
                    }
                });
            }
        });
    }
}
