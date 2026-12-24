//! Schiabfahrt. Nur die Gleitpassagen werden umgesteckt. In der Hocke
//! tragen Querneigung und Kurven den Fahrer bereits von selbst seitwärts.
//! Darum ist die Richtung jedes Versatzes an die Stelle im Hang angepasst.
use super::{Gate, Track, ALL};
use std::sync::OnceLock;

// Tornummer wie im HUD (ab 1), Mitte und halbe Durchfahrtsbreite in Metern.
// Reihenfolge und Anzahl bleiben für Anzeige und Zwischenzeiten erhalten.
fn offsets(track: Track) -> &'static [(usize, f32, f32)] {
    match track {
        Track::Streif => &[
            (9, 4.45, 3.8),
            (10, -2.15, 3.4),
            (11, -2.55, 3.45),
            (12, -5.3, 4.),
            (13, -5.1, 4.1),
            (14, 5.05, 4.),
            (33, -4.9, 4.1),
            (34, 4.95, 4.1),
        ],
        Track::Lauberhorn => &[
            (2, -5.3, 4.1),
            (7, 5.05, 4.1),
            (8, -5.15, 4.1),
            (11, 5.2, 4.2),
            (28, -2.45, 3.4),
            (29, 3.5, 3.4),
            (30, -5.1, 4.1),
            (32, -5.1, 4.15),
            (34, 5.25, 4.15),
            (35, -5.05, 4.15),
            (42, -5., 4.2),
        ],
        Track::Saslong => &[
            (2, 4.8, 4.1),
            (10, 5.3, 4.15),
            (13, -5.25, 4.1),
            (14, 5.2, 4.1),
            (17, -4.9, 4.),
            (20, 4.95, 4.1),
            (24, 4.8, 4.),
            (33, -4.45, 3.7),
            (34, 4.45, 3.7),
        ],
        Track::Stelvio => &[
            (27, -4.95, 4.),
            (28, 4.9, 4.15),
            (30, -5.1, 4.1),
            (35, 5.3, 4.1),
            (36, -4.6, 3.8),
            (38, -3.98, 3.55),
            (39, 4., 3.5),
            (41, 4.85, 4.),
        ],
        Track::Kandahar => &[
            (16, -3.65, 3.35),
            (17, 3.65, 3.35),
            (19, 3.65, 3.35),
            (22, 5., 4.1),
            (23, -4.35, 3.8),
            (25, 4.4, 3.75),
            (27, -4.4, 3.75),
            (28, 4.45, 3.75),
            (29, -4.5, 3.85),
        ],
        Track::Corviglia => &[
            (11, 4.35, 3.8),
            (12, -4.35, 3.8),
            (14, 5.05, 4.1),
            (15, -4.25, 3.75),
            (34, 5., 4.1),
            (37, 5., 4.1),
        ],
        Track::Nationale => &[
            (2, -5.3, 4.1),
            (3, 5.2, 4.2),
            (5, 5.1, 4.1),
            (6, -5.1, 4.1),
            (9, 4.5, 3.95),
            (34, 4.55, 3.95),
            (35, -4.55, 3.95),
        ],
        Track::Beaver => &[
            (1, -5.25, 4.65),
            (2, 5.1, 4.1),
            (3, -5.05, 4.15),
            (31, -5.25, 4.1),
        ],
        Track::Kvitfjell => &[
            (2, -5.2, 4.),
            (3, 5.1, 4.15),
            (9, -5.3, 4.),
            (10, 5.3, 4.15),
            (13, -5.15, 4.1),
            (15, 5.15, 4.1),
            (23, -5.05, 4.2),
            (26, -4.95, 4.1),
            (27, 5.05, 4.1),
        ],
        Track::Cortina => &[(2, -5.3, 4.1), (3, 5.25, 4.2)],
        Track::Eclipse => &[
            (2, -4.9, 4.1),
            (5, 5.15, 4.1),
            (12, 5.2, 4.15),
            (14, -5.2, 4.1),
        ],
        Track::Zauchensee => &[
            (2, 5., 4.2),
            (3, -5.15, 4.15),
            (35, -5.05, 4.1),
            (36, 4.9, 4.1),
            (38, -4.95, 4.1),
        ],
        _ => &[],
    }
}

pub(super) fn set(track: Track) -> &'static [Gate] {
    static SKI: [OnceLock<Box<[Gate]>>; ALL.len()] = [const { OnceLock::new() }; ALL.len()];
    SKI[track as usize].get_or_init(|| {
        let mut gates: Box<[Gate]> = Box::from(track.info().gates);
        for &(number, x, half) in offsets(track) {
            let gate = &mut gates[number - 1];
            gate.x = x;
            gate.half = half;
        }
        // Direkt nach der Startrampe im Flyway umlegen.
        if track == Track::Beaver {
            gates[1].s = 112.;
            gates[2].s = 183.;
        }
        gates
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::{gates, length},
        race::{autopilot, gate_offsets, half_width, Input, Rider, STEP},
        sport::Sport,
        weather::{Setup, Weather},
    };

    #[test]
    fn ski_layout_preserves_flights_and_fits_between_the_nets() {
        for track in ALL {
            track.during(|| {
                let base = track.info().gates;
                Sport::Schi.during(|| {
                    let course = gates();
                    assert_eq!(base.len(), course.len());
                    assert!(course.windows(2).all(|p| p[1].s - p[0].s >= 40.));
                    let mut last = 0;
                    for &(n, _, _) in offsets(track) {
                        assert!(n > last);
                        last = n;
                        let g = course[n - 1];
                        let outer = g.x.abs() + g.half + gate_offsets().last().unwrap();
                        assert!(
                            outer + 0.25 < half_width(g.s),
                            "{track:?}, Tor {n}: {outer}"
                        );
                        assert!(g.half >= 3.3 && g.s < length());
                        assert!(
                            track
                                .info()
                                .lips
                                .iter()
                                .all(|&s| g.s < s - 32. || g.s > s + 70.),
                            "{track:?}, Tor {n} im Sprung"
                        );
                    }
                });
                Sport::Rodel.during(|| assert!(std::ptr::eq(gates(), base)));
            });
        }
    }

    #[test]
    fn no_long_unsteered_glide_from_the_racing_line() {
        Sport::Schi.during(|| {
            for track in ALL {
                track.during(|| {
                    let weather = Weather::Original;
                    Setup {
                        weather,
                        tune: weather.recommended(track),
                    }
                    .during(|| {
                        let glide = Input {
                            tuck: true,
                            ..Input::default()
                        };
                        let mut racer = Rider::new(0.);
                        let mut tick = 0usize;
                        let mut max = (0., 0., 0.);
                        while !racer.done() && racer.time < 320. {
                            // Alle halbe Sekunde vom aktuellen Fahrzustand
                            // aus nur W halten, auch bei der Landung.
                            if tick.is_multiple_of(60) {
                                let mut free = racer;
                                while !free.done()
                                    && free.missed == racer.missed
                                    && free.time - racer.time < 20.
                                {
                                    free.step(glide);
                                    if free.x.abs() >= half_width(free.s) - 0.47 {
                                        break;
                                    }
                                }
                                let duration = free.time - racer.time;
                                if duration > max.0 {
                                    max = (duration, racer.s, free.s);
                                }
                            }
                            racer.step(autopilot(&racer));
                            tick += 1;
                        }
                        eprintln!(
                            "{track:?}: {:.1} s ab {:.0} m bis {:.0} m",
                            max.0, max.1, max.2
                        );
                        assert!(racer.finished() && racer.missed == 0, "{track:?}");
                        assert!(max.0 < 13. + STEP, "{track:?}: {max:?}");
                    });
                });
            }
        });
    }
}
