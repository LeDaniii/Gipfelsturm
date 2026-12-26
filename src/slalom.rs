//! Die nächste Kurve beginnt schon vor dem Kontakt mit der Drehstange.
use crate::race::{blend, demand, Gate, Input, Rider};
mod planai;
pub(crate) mod pole;
mod rebound;
pub(crate) use rebound::Rebound;

// Der Handschutz kommt vor den Bindungen an der Stange an.
pub(crate) const HAND_LEAD: f32 = 0.72;

// Ein Schritt pro halber Sekunde. Die Rennuhr hält Physik, Geist und
// Animation im selben Takt, auch wenn Shift nur kurz losgelassen wird.
const STEP_TIME: f32 = 0.50;
const PLANT: f32 = 0.12;
pub(crate) const SKATE_LIMIT: f32 = 40. / 3.6;
pub(crate) const LAUNCH_END: f32 = 2.64;

// Torindizes ab null. Jede Kombination beginnt mit einem Längstor.
// Zwei Drehstangen bilden eine Haarnadel, drei eine Vertikale. Die
// verzögerten Schwünge wiederholen die Seite des vorherigen offenen Tors.
pub const fn set<const N: usize>(length: f32, course: u32, second: bool) -> [Gate; N] {
    let (pairs, triple, delays, offset) = match (course, second) {
        // Ganslern: vor der Doppelwelle bzw. aus der Stadl-Kurve.
        (1, false) => ([8, 41], 21, [15, 33], 0.71),
        (1, true) => ([12, 49], 37, [7, 25], 0.71),
        // Miramonti: kurze Diagonale, zweite Setzung unterhalb der Mauer.
        (2, false) => ([6, 40], 19, [11, 29], 0.69),
        (2, true) => ([9, 24], 35, [17, 44], 0.72),
        // Levi: Tempostück auf dem Rücken, Wechsel an der Steilkante.
        (3, false) => ([16, 57], 26, [10, 48], 0.57),
        (3, true) => ([21, 46], 54, [10, 33], 0.57),
        // Chuenisbärgli: Einfahrt Chäla und Zug in den Zielhang.
        (4, false) => ([11, 41], 30, [20, 50], 0.70),
        (4, true) => ([7, 32], 22, [15, 46], 0.70),
        // Innerwengen: Kombinationen vor oder nach dem Steilhang.
        (5, false) => ([6, 48], 22, [15, 35], 0.73),
        (5, true) => ([17, 54], 40, [9, 27], 0.73),
        // Flachau: Mittelhang und letzter Rhythmuswechsel zur Arena.
        (6, false) => ([9, 52], 34, [24, 45], 0.60),
        (6, true) => ([18, 38], 55, [10, 29], 0.60),
        _ => panic!("Unbekannter Slalom"),
    };
    let mut list = [gate(0., 1.); N];
    let mut side = if (course % 2 == 0) != second { 1. } else { -1. };
    let mut weights = [0.; N];
    let mut fixed = 0.;
    let mut rhythm = 0.;
    let mut i = 0;
    while i < N {
        let entry = i == pairs[0] || i == pairs[1] || i == triple;
        let inside = i == pairs[0] + 1 || i == pairs[1] + 1 || i == triple + 1 || i == triple + 2;
        let exit = i == pairs[0] + 2 || i == pairs[1] + 2 || i == triple + 3;
        let approach = i + 1 == pairs[0] || i + 1 == pairs[1] || i + 1 == triple;
        let delay = i == delays[0] || i == delays[1];
        if i > 0 && !delay {
            side = -side;
        }
        let beat = (i + course as usize * 3 + if second { 4 } else { 0 }) % 9;
        // Für den Seitenwechsel zwischen den Stangen den Einlauf öffnen.
        // Feste Abstände werden beim Verteilen der restlichen Tore nie gestreckt.
        let step = if i == 0 {
            0.
        } else if entry {
            10.7
        } else if inside {
            5.8
        } else if exit {
            10.3
        } else if delay {
            12.
        } else {
            let weight = [0.98, 1.07, 1.12, 1.05, 0.98, 0.93, 1.04, 1., 0.96][beat];
            rhythm += weight;
            weights[i] = weight;
            0.
        };
        fixed += step;
        let pole = if i == 0 {
            0.34
        } else if approach || exit {
            0.31
        } else if delay {
            offset + if course == 2 { 0.39 } else { 0.56 }
        } else if i == delays[0] + 1 || i == delays[1] + 1 {
            offset * 0.76
        } else {
            offset + [0.01, 0.12, 0.15, 0., -0.09, -0.17, 0.06, 0.03, -0.08][beat]
        };
        list[i] = gate(step, side * pole);
        if entry || inside {
            // Die Drehstange liegt auf der Achse, die Außenstange bergauf.
            list[i].x = side * list[i].half;
        }
        i += 1;
    }
    let mut s = if second { 21.5 } else { 20. };
    let scale = (length - s - 12. - fixed) / rhythm;
    i = 0;
    while i < N {
        s += list[i].s + weights[i] * scale;
        list[i].s = s;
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
        Track::Schladming => &planai::SECOND,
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
const fn gate(s: f32, pole: f32) -> Gate {
    let half = 2.45;
    Gate {
        s,
        x: pole + if pole > 0. { half } else { -half },
        half,
    }
}

pub const GATES: [Gate; 65] = planai::FIRST;

pub(crate) fn closed(g: &Gate) -> bool {
    crate::course::slalom() && g.x.abs() == g.half
}

// Kurz vor der Einfahrt die Kombination des aktuellen Laufs nennen.
pub(crate) fn combination(s: f32) -> Option<&'static str> {
    let gates = crate::course::gates();
    let i = gates.partition_point(|g| g.s < s - 1.);
    let gate = gates.get(i)?;
    if closed(gate) && gate.s - s <= 14. {
        let mut start = i;
        while start > 0 && closed(&gates[start - 1]) {
            start -= 1;
        }
        return Some(if gates.get(start + 2).is_some_and(closed) {
            "Vertikale"
        } else {
            "Haarnadel"
        });
    }
    if i > 0 && gates[i - 1].x.signum() == gate.x.signum() {
        return Some("Verzögerter Schwung");
    }
    None
}

// Bei einem geschlossenen Tor steht die Außenstange bergauf. Die
// Drehstange bleibt am Scheitel. Beide tragen dieselbe Torfarbe.
pub(crate) fn post(g: &Gate, side: f32) -> Gate {
    if closed(g) && side * g.x > 0. {
        Gate {
            s: g.s - 2. * g.half,
            x: -g.x,
            ..*g
        }
    } else {
        *g
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Pressure {
    /// Resultierende Schilast relativ zur ruhigen Geradeausfahrt.
    pub load: f32,
    /// Negativ beim Durchziehen der Beine, positiv beim Abfangen.
    pub compression: f32,
    pub setback: f32,
}

pub(crate) fn damping(s: f32, tuck: f32, brake: f32) -> f32 {
    5.9 - 0.7 * crate::race::ice(s) - 0.42 * tuck + 0.65 * brake
}

// Die geglätteten Geländedaten enthalten keine ausgefahrenen Spuren.
// Modellierte Schneemulde am Scheitel der tatsächlich gesetzten Tore,
// 18–40 mm tief. Krümmung der Senke h = -Tiefe · (1-u²)⁴, einschließlich
// entlastender Ränder. Wer weit an der Spur vorbeifährt, spürt sie nicht.
fn rut_curvature(r: &Rider) -> f32 {
    const RADIUS: f32 = 2.75;
    let gates = crate::course::gates();
    let i = gates.partition_point(|g| g.s < r.s - RADIUS);
    let Some(gate) = gates.get(i) else {
        return 0.;
    };
    let u2 = ((r.s - gate.s) / RADIUS).powi(2);
    if u2 >= 1. {
        return 0.;
    }
    let depth = 0.018 + 0.022 * blend(0.10, 1.20, gate.x.abs() - gate.half);
    let groove = 1. - blend(0.45, 1.55, (r.x - line(r.s)).abs());
    groove * (8. * depth / RADIUS.powi(2)) * (1. - u2).powi(2) * (1. - 7. * u2)
}

// Der Fahrer, die Physik und die Tonmischung nutzen denselben momentanen
// Kontakt. Auch bei einem interpolierten Geist ist kein Verlauf nötig.
pub(crate) fn pressure(r: &Rider) -> Pressure {
    use crate::race::{frame, steering, GRAVITY};
    let neutral = Pressure {
        load: 1.,
        compression: 0.,
        setback: 0.,
    };
    if !crate::course::slalom() || !crate::sport::ski() || r.out() {
        return neutral;
    }
    if r.air > 0. {
        return Pressure {
            load: 0.,
            ..neutral
        };
    }
    let active = blend(3., 10., r.speed)
        * (1. - blend(crate::course::length() - 3., crate::course::length(), r.s));
    if active == 0. {
        return neutral;
    }

    // Änderung der Hangneigung pro Meter und der lokale Bogen der Spur.
    let before = frame(r.s - 1.75).grade.atan();
    let after = frame(r.s + 1.75).grade.atan();
    let curvature = (after - before) / 3.5 + rut_curvature(r);
    let vertical = (r.speed.powi(2) * curvature / GRAVITY).clamp(-0.74, 1.05);
    // Die Gegenkante fängt den seitlichen Schwung ab. Auf flachgestellten
    // Schi gleiten die Füße kurz unter dem Schwerpunkt durch.
    let edge = blend(0.025, 0.47, r.lean.abs());
    let release = (1. - edge) * blend(0.60, 3.80, r.vx.abs()) * (1. - r.brake);
    let lateral = edge
        * (r.lean * steering(r.s, r.tuck, r.brake) - r.vx * damping(r.s, r.tuck, r.brake))
        / GRAVITY;
    // Lastspitzen der steifen Kante werden durch die Beine begrenzt.
    let lateral = lateral / (1. + (lateral / 2.7).powi(2)).sqrt();
    let normal = (1. + vertical - 0.52 * release).max(0.15);
    let load = 1. + active * (normal.hypot(lateral) - 1.);
    let compression = ((load - 1.) * if load > 1. { 0.62 } else { 1.38 }).clamp(-1., 1.);
    let setback = (0.74 * compression.max(0.) + 0.35 * active * vertical.max(0.)).min(1.)
        * (1. - 0.58 * r.brake);
    Pressure {
        load,
        compression,
        setback,
    }
}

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
    line_for(crate::course::gates(), s)
}

pub(crate) fn line_for(gates: &[Gate], s: f32) -> f32 {
    // Die Hüfte fährt am Doppelpaar erst unterhalb der Drehstange
    // vorbei. So kreuzen die vorauseilenden Schaufeln zwischen den Pfosten.
    let at = |g: &Gate| if closed(g) { g.s + 0.65 } else { g.s - 0.55 };
    let i = gates.partition_point(|g| at(g) < s);
    let apex = |g: &Gate| {
        let room = if closed(g) { 0.76 } else { 0.89 };
        (at(g), g.x - g.x.signum() * (g.half - room))
    };
    let (a, x) = i.checked_sub(1).map_or((0., 0.), |j| apex(&gates[j]));
    let (b, y) = gates.get(i).map_or((crate::course::length(), 0.), apex);
    // Bis zur oberen Stange auf der Einfahrtsseite bleiben.
    let a = if i > 0 && gates.get(i).is_some_and(closed) && !closed(&gates[i - 1]) {
        a + 2.55
    } else {
        a
    };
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
        ease: r.time_to_ease(),
        ..Default::default()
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
    fn both_runs_have_distinct_hairpins_and_a_vertical() {
        for track in crate::course::SLALOMS {
            track.during(|| {
                let mut first = Vec::new();
                for second in [false, true] {
                    crate::course::set_second_run(second);
                    let gates = crate::course::gates();
                    let mut groups = Vec::new();
                    for group in gates.chunk_by(|a, b| closed(a) == closed(b)) {
                        if !closed(&group[0]) {
                            continue;
                        }
                        let name = match group.len() {
                            2 => "Haarnadel",
                            3 => "Vertikale",
                            _ => panic!("Ungültige Kombination auf {track:?}"),
                        };
                        groups.push((name, group[0].s));
                        for gate in group {
                            let side = gate.x.signum();
                            let upper = post(gate, side);
                            assert_eq!(upper.x + side * upper.half, 0.);
                            assert!((gate.s - upper.s - 4.9).abs() < 0.001);
                            assert_eq!(crate::race::section(gate.s - 2.), name);
                        }
                        for pair in group.windows(2) {
                            assert!(pair[0].x * pair[1].x < 0.);
                            assert!((pair[1].s - pair[0].s - 5.8).abs() < 0.001);
                        }
                    }
                    assert!(groups.iter().filter(|g| g.0 == "Haarnadel").count() >= 2);
                    assert_eq!(groups.iter().filter(|g| g.0 == "Vertikale").count(), 1);
                    if !second {
                        first = groups;
                    } else {
                        assert_ne!(groups, first);
                    }
                }
                crate::course::set_second_run(false);
            });
        }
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
    fn planai_load_follows_speed_line_and_edge_change() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                let s = crate::course::gates()[14].s;
                let apex = Rider {
                    s,
                    x: line(s),
                    speed: 13.,
                    ..Rider::default()
                };
                let wide = Rider {
                    x: apex.x + 2.2,
                    ..apex
                };
                let dip = pressure(&apex);
                let smooth = pressure(&wide);
                assert!(dip.load > smooth.load + 0.2 && dip.setback > smooth.setback);
                assert!(dip.load > pressure(&Rider { speed: 7., ..apex }).load);
                let cross = Rider { vx: 4.5, ..wide };
                let catch = Rider {
                    lean: -0.7,
                    ..cross
                };
                let peak = pressure(&catch);
                assert!(pressure(&cross).compression < -0.2);
                assert!(peak.compression > 0.65 && peak.setback > 0.4 && peak.load <= 3.5);
                assert_eq!(pressure(&Rider { air: 0.1, ..catch }).load, 0.);
                assert_eq!(pressure(&Rider { speed: 0., ..catch }).load, 1.);
                Sport::Rodel.during(|| assert_eq!(pressure(&catch).load, 1.));
                Track::Streif.during(|| assert_eq!(pressure(&catch).load, 1.));
            });
        });
    }

    #[test]
    fn planai_run_repeatedly_loads_and_unloads_the_skis() {
        Sport::Schi.during(|| {
            Track::Schladming.during(|| {
                let mut high = 1_f32;
                let mut low = 1_f32;
                let mut loaded = false;
                let mut pulses = 0;
                run(0., 1, |r| {
                    let p = pressure(r);
                    assert!(p.load.is_finite() && (-1.0..=1.0).contains(&p.compression));
                    low = low.min(p.load);
                    high = high.max(p.load);
                    if !loaded && p.compression > 0.54 {
                        pulses += 1;
                        loaded = true;
                    } else if p.compression < 0.1 {
                        loaded = false;
                    }
                    autopilot(r)
                });
                eprintln!("Planai: {pulses} Lastspitzen, {low:.2}–{high:.2} g");
                assert!(pulses > 8 && high > 1.8 && low < 0.95);
            });
        });
    }

    #[test]
    fn planai_profile_and_gate_rhythm() {
        Track::Schladming.during(|| {
            assert!((frame(596.).p.y + 214.).abs() < 0.1);
            assert!(GATES
                .iter()
                .all(|g| g.x.abs() + g.half < half_width(g.s) && g.s < 596.));
            assert!(GATES.windows(2).all(|p| {
                let distance = p[1].s - p[0].s;
                if closed(&p[0]) && closed(&p[1]) {
                    (distance - 5.8).abs() < 0.001
                } else {
                    (6.0..=13.0).contains(&distance)
                }
            }));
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
                for second in [false,true] {
                    crate::course::set_second_run(second);
                    let gates=crate::course::gates();
                    let mut min_speed=100.0_f32;
                    let r=run(0.,8,|r| {
                        if (130.0..215.).contains(&r.s) {min_speed=min_speed.min(3.6*r.speed);}
                        let lead=r.s+r.speed*0.16;
                        // Im Längstor die Schi um die Drehstange führen.
                        // Beim Einfädeln bis zur oberen Stange außen bleiben.
                        let mut k=gates.partition_point(|g|g.s+if closed(g) {1.2} else {0.}<lead);
                        if k>0 && gates.get(k).is_some_and(closed) && !closed(&gates[k-1]) && lead < gates[k-1].s+4.4 {k-=1;}
                        let mut steer=0.;
                        if let Some(g)=gates.get(k) {
                            let side=g.x.signum();
                            if side*(r.x+0.12*r.vx)<g.x.abs()-g.half+0.30 {steer=side;}
                        }
                        Input{steer,..Default::default()}
                    });
                    eprintln!("Planai A/D Lauf {}: {:.2} s, {} Fehler, mindestens {min_speed:.1} km/h am Rücken",second as u8 + 1,r.time,r.missed);
                    assert_eq!(r.missed, 0);
                    assert!((47.0..60.0).contains(&r.time));
                    assert!(min_speed > 39.);
                }
                crate::course::set_second_run(false);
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
