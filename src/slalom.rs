//! Die nächste Kurve beginnt schon vor dem Kontakt mit der Drehstange.
use crate::race::{blend, demand, Gate, Input, Rider};

// Der Handschutz kommt vor den Bindungen an der Stange an.
pub(crate) const HAND_LEAD: f32 = 0.72;

// Ein Schritt pro halber Sekunde. Die Rennuhr hält Physik, Geist, LAN und
// Animation im selben Takt, auch wenn Shift nur kurz losgelassen wird.
const STEP_TIME: f32 = 0.50;
const PLANT: f32 = 0.12;
pub(crate) const SKATE_LIMIT: f32 = 40. / 3.6;
pub(crate) const LAUNCH_END: f32 = 2.64;

// Positionen der engen Kombinationen und der beiden verzögerten Schwünge
// in Prozent der Torfolge. Steile Hänge öffnen wir zum Beschleunigen,
// auf den flacheren Passagen folgt die nächste Kante schon nach wenigen Metern.
pub const fn set<const N: usize>(length: f32, course: u32, second: bool) -> [Gate; N] {
    let (verticals, delays, offset) = match course {
        1 => ([15, 42, 75], [29, 66], 0.71), // Ganslern, Doppelwelle
        2 => ([11, 34, 79], [23, 58], 0.76), // Canalone, Ausfahrt aus der Mauer
        3 => ([24, 39, 84], [16, 73], 0.57), // Levi, Tempo im oberen Flachstück
        4 => ([18, 50, 64], [34, 81], 0.70), // Adelboden, langer Zug in den Zielhang
        5 => ([9, 37, 76], [25, 55], 0.73),  // Innerwengen, Einfahrt Steilhang
        6 => ([14, 53, 82], [38, 71], 0.60), // Flachau, schneller Auslauf
        _ => ([12, 46, 74], [31, 62], 0.68),
    };
    let mut list = [gate(0., 1.); N];
    let mut side = if (course % 2 == 0) != second { 1. } else { -1. };
    let mut total = 0.;
    let mut i = 0;
    while i < N {
        let k = if second { N - 1 - i } else { i };
        let mut tight = false;
        let mut j = 0;
        while j < verticals.len() {
            let first = verticals[j] * N / 100;
            if k >= first && k < first + 2 + j % 2 {
                tight = true;
            }
            j += 1;
        }
        let delay = k == delays[0] * N / 100 || k == delays[1] * N / 100;
        if i > 0 && !delay {
            side = -side;
        }
        let beat = (i + course as usize * 3 + if second { 4 } else { 0 }) % 9;
        let rhythm = [0.98, 1.07, 1.12, 1.05, 0.98, 0.93, 1.04, 1., 0.96][beat];
        let span = if tight {
            0.72
        } else if delay {
            1.19
        } else {
            rhythm
        };
        if i > 0 {
            total += span;
        }
        let pole = if i == 0 {
            0.34
        } else if tight {
            0.08 + 0.045 * (i % 3) as f32
        } else if delay {
            offset + 0.65
        } else {
            offset + [0.01, 0.12, 0.15, 0., -0.09, -0.17, 0.06, 0.03, -0.08][beat]
        };
        list[i] = gate(total, side * pole);
        i += 1;
    }
    let start = if second { 21.5 } else { 20. };
    let scale = (length - start - 12.) / total;
    i = 0;
    while i < N {
        list[i].s = start + list[i].s * scale;
        i += 1;
    }
    list
}

pub fn second(track: crate::course::Track) -> &'static [Gate] {
    use crate::course::Track;
    macro_rules! layout {
        ($module:ident,$course:literal) => {{
            const INFO: &crate::course::CourseInfo = &crate::$module::INFO;
            const N: usize = INFO.gates.len();
            static SET: [Gate; N] = set::<N>(INFO.length, $course, true);
            &SET
        }};
    }
    match track {
        Track::Schladming => layout!(schladming, 0),
        Track::Ganslern => layout!(ganslern, 1),
        Track::Campiglio => layout!(campiglio, 2),
        Track::Levi => layout!(levi, 3),
        Track::Adelboden => layout!(adelboden, 4),
        Track::WengenSlalom => layout!(wengen_slalom, 5),
        Track::Flachau => layout!(flachau, 6),
        _ => track.info().gates,
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct Stride {
    pub phase: f32,
    pub side: f32,
    pub weight: f32,
    pub poles: f32,
    pub travel: f32,
    pub contact: f32,
}

impl Stride {
    pub fn new(r: &Rider) -> Self {
        if r.shift <= 0. || r.time < LAUNCH_END || r.speed >= SKATE_LIMIT || r.air > 0. || r.done()
        {
            return Self::default();
        }
        let steps = r.time / STEP_TIME;
        let phase = steps.fract();
        let elapsed = (phase - PLANT).max(0.) * STEP_TIME;
        // Mittlere Geschwindigkeit während des kurzen Bodenkontakts
        // schätzen, damit die Spitzen beim Beschleunigen nicht nach hinten rutschen.
        let travel = elapsed * (r.speed - (1. + 4. * r.shift) * elapsed).max(0.);
        let poles = 1. - blend(22. / 3.6, 25. / 3.6, r.speed);
        let contact = blend(0., PLANT, phase)
            * (1. - blend(0.43, 0.55, phase))
            * (1. - blend(0.85, 1.15, travel));
        Self {
            phase,
            side: if steps as u32 % 2 == 0 { -1. } else { 1. },
            weight: r.shift
                * (1. - blend(30. / 3.6, SKATE_LIMIT, r.speed))
                * (1. - blend(0.12, 0.54, r.lean.abs())),
            poles,
            travel,
            contact,
        }
    }

    pub fn planted_since(self, previous: f32, time: f32) -> bool {
        self.weight > 0.
            && (previous / STEP_TIME - PLANT).floor() < (time / STEP_TIME - PLANT).floor()
    }

    pub fn acceleration(self) -> f32 {
        let pulse = |start: f32, end: f32| {
            let t = ((self.phase - start) / (end - start)).clamp(0., 1.);
            (std::f32::consts::PI * t).sin().max(0.)
        };
        let leg = 5.8 * pulse(0.10, 0.61);
        let arms = 5.6 * pulse(PLANT, 0.53) * self.poles * self.contact;
        self.weight * (leg + arms)
    }
}

// Position der inneren Stange. Das Vorzeichen bestimmt die Durchfahrtsseite.
// Zwei verzögerte Schwünge und mehrere kurze Vertikalen unterbrechen den Takt.
const fn gate(s: f32, pole: f32) -> Gate {
    let half = 2.45;
    Gate {
        s,
        x: pole + if pole > 0. { half } else { -half },
        half,
    }
}

pub const GATES: [Gate; 65] = [
    gate(20., 0.35),
    gate(31., -0.65),
    gate(42., 0.8),
    gate(52., -0.9),
    gate(62., 0.63),
    gate(72., -0.55),
    gate(81., 0.82),
    gate(90., -0.68),
    gate(98., 0.4),
    gate(105., -0.1),
    gate(111., 0.05),
    gate(118., -0.19),
    gate(128., 0.62),
    gate(139., -0.78),
    gate(149., 1.14),
    gate(159., -0.92),
    gate(168., 0.62),
    gate(177., -0.4),
    gate(185., 0.48),
    gate(194., -0.61),
    gate(204., 0.74),
    gate(213., 1.58),
    gate(225., -1.02),
    gate(235., 0.86),
    gate(245., -0.75),
    gate(254., 0.63),
    gate(262., -0.41),
    gate(269., 0.1),
    gate(275., -0.04),
    gate(281., 0.06),
    gate(288., -0.18),
    gate(297., 0.52),
    gate(307., -0.87),
    gate(316., 0.66),
    gate(326., -0.93),
    gate(335., 0.83),
    gate(345., -0.76),
    gate(355., 1.05),
    gate(364., -0.68),
    gate(372., 0.52),
    gate(380., -0.29),
    gate(387., 0.11),
    gate(394., -0.17),
    gate(403., 0.52),
    gate(415., 1.49),
    gate(425., -1.12),
    gate(436., 0.82),
    gate(445., -0.58),
    gate(454., 0.69),
    gate(463., -0.58),
    gate(471., 0.29),
    gate(478., -0.1),
    gate(484., 0.04),
    gate(491., -0.14),
    gate(499., 0.33),
    gate(507., -0.56),
    gate(516., 0.72),
    gate(526., -0.95),
    gate(535., 0.83),
    gate(544., -0.67),
    gate(553., 0.57),
    gate(561., -0.42),
    gate(569., 0.48),
    gate(577., -0.51),
    gate(585., 0.28),
];

#[derive(Clone, Copy, Default)]
pub(crate) struct Turn {
    pub lean: f32,
    pub block: f32,
    pub pole: f32,
}

// Die Schi fahren außen um die Drehstange, die Hüfte schneidet innen ab.
// Entfernung und Zeit bis zur Stange bestimmen, wann die Außenhand vorgeht.
pub(crate) fn turn(r: &Rider) -> Turn {
    let lean = r.lean.clamp(-1., 1.);
    let speed = r.speed.max(5.);
    let ready = blend(3., 10., r.speed) * (1. - 0.8 * r.brake) * (1. - blend(0., 0.24, r.air));
    let mut turn = Turn {
        lean: lean * (1. + 0.48 * (1. - lean.abs())) * ready,
        ..Turn::default()
    };
    let gates = crate::course::gates();
    let i = gates.partition_point(|g| g.s < r.s - 1.65);
    let Some(gate) = gates.get(i) else {
        return turn;
    };
    let ds = gate.s - r.s;
    let window = blend(-1.65, -0.02, ds) * (1. - blend(0.82, 0.95 + 0.14 * speed, ds));
    if window == 0. {
        return turn;
    }
    let side = lean.signum();
    let pole = gate.x + side * gate.half;
    let distance = side * (pole - r.x - ds * r.vx / speed);
    let reach = blend(0., 0.20, distance) * (1. - blend(0.84, 1.13, distance));
    turn.block = window * ready * reach * blend(0., 0.55, lean.abs());
    turn.lean += (side - turn.lean) * turn.block * 0.87;
    turn.pole = pole - r.x;
    turn
}

pub fn line(s: f32) -> f32 {
    let gates = crate::course::gates();
    let i = gates.partition_point(|g| g.s - 0.55 < s);
    let apex = |g: &Gate| (g.s - 0.55, g.x - g.x.signum() * (g.half - 0.89));
    let (a, x) = i.checked_sub(1).map_or((0., 0.), |j| apex(&gates[j]));
    let (b, y) = gates.get(i).map_or((crate::course::length(), 0.), apex);
    x + (y - x) * blend(a, b, s)
}

// Die KI fährt dieselben kurzen Schi und verwendet nur Lenk- und Bremsbefehle.
// Die Vorschau berücksichtigt sowohl den Kantenwechsel als auch die Quergeschwindigkeit.
pub fn drive(r: &Rider, pace: f32, bias: f32) -> Input {
    let v = r.speed;
    let lead = r.s + v * 0.046;
    let target = line(lead) + bias;
    let before = line(lead - v * 0.115) + bias;
    let after = line(lead + v * 0.115) + bias;
    let vx = (after - before) / 0.23;
    let ax = (after + before - 2. * target) / (0.115 * 0.115);
    let force =
        demand(lead, v) + ax + 5.2 * vx + 47. * (target - r.x - r.vx * 0.046) + 7. * (vx - r.vx);
    let gates = crate::course::gates();
    let limit = pace
        * if (r.next_gate..(r.next_gate + 3).min(gates.len()))
            .any(|j| j > 0 && gates[j].s - gates[j - 1].s < 8.)
        {
            11.6
        } else {
            13.55
        };
    Input {
        steer: (force / crate::race::steering(r.s, r.tuck, r.brake)).clamp(-1., 1.),
        brake: v > limit + 0.24,
        tuck: v < limit - 0.65 && r.s > 9.,
        press: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::Track,
        race::{autopilot, frame, half_width},
        sport::Sport,
        weather::{Setup, Weather},
    };

    fn run(x: f32, every: usize, mut f: impl FnMut(&Rider) -> Input) -> Rider {
        let mut r = Rider::new(x);
        let mut input = Input::default();
        for i in 0..18000 {
            if i % every == 0 {
                input = f(&r);
            }
            r.step(input);
            if r.done() {
                break;
            }
        }
        assert!(r.finished(), "{r:?}");
        assert_eq!(r.next_gate, crate::course::gates().len());
        r
    }

    #[test]
    fn all_hills_have_two_distinct_skiable_sets() {
        Sport::Schi.during(|| {
            for track in crate::course::SLALOMS {
                track.during(|| {
                    use crate::course::{gates, info, set_second_run};
                    let length = info().length;
                    assert!(frame(0.).p.y.abs() < 0.1);
                    assert!((frame(length).p.y+(info().start-info().finish) as f32).abs()<0.1);
                    assert_ne!(info().gates[0].s, second(track)[0].s);
                    for second in [false,true] {
                        set_second_run(second);
                        assert_eq!(gates().len(),info().gates.len());
                        assert!(gates().iter().all(|g| g.s>0. && g.s<length && g.x.abs()+g.half<half_width(g.s)));
                        assert!(gates().windows(2).all(|p| (5.5..=13.5).contains(&(p[1].s-p[0].s))));
                        assert_eq!(gates().windows(2).filter(|p| p[0].x.signum()==p[1].x.signum()).count(),2);
                        let r = run(0.,1,autopilot);
                        let keys=run(0.,5,|r| {let mut a=autopilot(r); a.steer=a.steer.round();a});
                        eprintln!("{track:?} second={second}: {:.2}s, {:.1} km/h, {} verpasst, Tastatur {}",r.time,r.top_speed*3.6,r.missed,keys.missed);
                        assert_eq!(r.missed,0,"{track:?} Lauf 2 {second}");
                        assert!(keys.missed <= 3,"{track:?} Lauf 2 {second}");
                    }
                    set_second_run(false);
                });
            }
        });
    }

    #[test]
    fn both_sets_are_skiable_in_every_weather() {
        Sport::Schi.during(|| {
            for track in crate::course::SLALOMS {
                track.during(|| {
                    for second in [false, true] {
                        crate::course::set_second_run(second);
                        for weather in crate::weather::OPTIONS {
                            let setup = Setup {
                                weather,
                                tune: weather.recommended(track),
                            };
                            let r = setup.during(|| run(0., 1, autopilot));
                            assert!(
                                r.missed <= 2,
                                "{track:?} {weather:?} Lauf 2 {second}, {} verpasst",
                                r.missed
                            );
                        }
                    }
                    crate::course::set_second_run(false);
                });
            }
        });
    }

    #[test]
    fn planai_profile_and_gate_rhythm() {
        Track::Schladming.during(|| {
            assert!((frame(596.).p.y + 214.).abs() < 0.1);
            assert!(GATES
                .iter()
                .all(|g| g.x.abs() + g.half < half_width(g.s) && g.s < 596.));
            assert!(GATES
                .windows(2)
                .all(|p| (6.0..=13.0).contains(&(p[1].s - p[0].s))));
            assert_eq!(
                GATES
                    .windows(2)
                    .filter(|p| p[0].x.signum() == p[1].x.signum())
                    .count(),
                2
            );
            assert!(Weather::Original.at(180.).night);
        });
    }

    #[test]
    fn planai_aim_and_speed() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                for weather in crate::weather::OPTIONS {
                    Setup {
                        weather,
                        tune: weather.recommended(Track::Schladming),
                    }
                    .during(|| {
                        let r = run(0., 1, autopilot);
                        let straight = run(0., 1, |_| Input {
                            tuck: true,
                            ..Input::default()
                        });
                        eprintln!(
                            "{weather:?}: {:.2}s at {:.1}km/h, {} misses, straight {} misses",
                            r.time,
                            r.top_speed * 3.6,
                            r.missed,
                            straight.missed
                        );
                        assert!(straight.missed > 35);
                        assert!(r.result() < straight.result());
                        assert!(r.missed <= 2);
                        if weather == Weather::Original {
                            assert_eq!(r.missed, 0);
                            assert!((46.0..55.0).contains(&r.time));
                        }
                    })
                }
            })
        });
    }

    #[test]
    fn planai_keyboard() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                for x in [-4.6, 0., 4.6] {
                    let r = run(x, 5, |r| {
                        let mut a = autopilot(r);
                        a.steer = a.steer.round();
                        a
                    });
                    eprintln!("keyboard x={x} {:.2}s {} misses", r.time, r.missed);
                    assert!(r.missed <= 3);
                }
            })
        });
    }

    #[test]
    fn planai_grid() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                let w = Weather::Original;
                for level in 0..3 {
                    let bots = crate::bots::Field { count: 7, level };
                    for id in 1..=7 {
                        let setup = Setup {
                            weather: w,
                            tune: bots.tune(Track::Schladming, w, id),
                        };
                        let r = setup.during(|| {
                            run(id as f32 * 1.24 - 4.34, bots.interval() as usize, |r| {
                                bots.control(id, r, 0)
                            })
                        });
                        eprintln!("bot #{id} level {level} {:.2}s {} misses", r.time, r.missed);
                        assert!(r.missed <= [6, 3, 1][level as usize]);
                    }
                }
            })
        });
    }

    #[test]
    fn planai_clean_run_with_only_left_and_right_keys() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                // Nur A, D oder loslassen. Die Taste höchstens 15 Mal je Sekunde wechseln.
                let r = run(0., 8, |r| {
                    let k = GATES.partition_point(|g| g.s < r.s + r.speed * 0.16);
                    let mut steer = 0.;
                    if let Some(g) = GATES.get(k) {
                        let side = g.x.signum();
                        if side * (r.x + 0.12 * r.vx) < g.x.abs() - g.half + 0.3 {
                            steer = side;
                        }
                    }
                    Input {
                        steer,
                        ..Input::default()
                    }
                });
                assert_eq!(r.missed, 0);
                assert!((47.0..60.0).contains(&r.time));
            })
        });
    }

    #[test]
    fn outside_hand_prepares_for_a_close_pole_and_releases_after_it() {
        Track::Schladming.during(|| {
            for side in [-1., 1.] {
                let gate = GATES[0];
                let mut r = Rider {
                    x: gate.x + side * (gate.half - 0.61),
                    speed: 13.,
                    time: 4.,
                    lean: side,
                    s: gate.s - 4.,
                    ..Rider::default()
                };
                assert_eq!(turn(&r).block, 0.);
                r.s = gate.s - 1.65;
                assert!((0.1..0.95).contains(&turn(&r).block));
                r.s = gate.s - HAND_LEAD;
                assert!(turn(&r).block > 0.99);
                assert_eq!(turn(&Rider { lean: -side, ..r }).block, 0.);
                assert_eq!(turn(&Rider { x: gate.x, ..r }).block, 0.);
                r.s = gate.s + 1.8;
                assert_eq!(turn(&r).block, 0.);
            }
        })
    }

    #[test]
    fn slalom_hocke_wirkt_bei_gehaltenem_w_und_klingt_ab() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                let mut start = Rider::new(0.);
                while start.s <= 45. {
                    start.step(Input::default());
                }

                let mut hocke = start;
                let mut aufrecht = start;
                for _ in 0..12 {
                    hocke.step(Input {
                        tuck: true,
                        ..Input::default()
                    });
                    aufrecht.step(Input::default());
                }
                assert!(hocke.tuck > 0.);
                assert!(hocke.speed > aufrecht.speed);

                let tips_mit_hocke = crate::rodel::schi::tips(&hocke);
                let mut ohne_hocke = hocke;
                ohne_hocke.tuck = 0.;
                let tips_ohne_hocke = crate::rodel::schi::tips(&ohne_hocke);
                for (mit, ohne) in tips_mit_hocke.iter().zip(tips_ohne_hocke.iter()) {
                    assert!((*mit - *ohne).length() < 1e-5);
                }

                let tuck = hocke.tuck;
                hocke.step(Input::default());
                assert!(hocke.tuck < tuck);

                let tuck = hocke.tuck;
                hocke.step(Input {
                    brake: true,
                    ..Input::default()
                });
                assert!(hocke.tuck < tuck);
            })
        });
    }
}
