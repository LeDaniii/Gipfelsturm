//! Abgenutzte Rennpiste in Streckenkoordinaten. Die Fahrlinie der jeweiligen
//! Torsetzung liegt auch im Schneenetz. Profil und Maße entsprechen den
//! Funktionen in piste.wgsl. Die Fahrtzeit spielt hier keine Rolle.
use super::{blend, racing_line};
use crate::course;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub(crate) struct Surface {
    pub(crate) polish: f32,
    pub(crate) bank: f32,
    pub(crate) rut: f32,
    // Positiv an der nach rechts ansteigenden Rillenwand.
    pub(crate) slope: f32,
    // Kuppe, Senke und flachere Nachschwingung.
    pub(crate) wave: f32,
    pub(crate) runout: f32,
    pub(crate) ahead: f32,
    pub(crate) to_crest: f32,
}

// An den Rändern gehen Höhe und Steigung stetig auf null.
fn hump(t: f32) -> f32 {
    (1. - t * t).max(0.).powi(2)
}

pub(crate) fn sample(s: f32, x: f32) -> Surface {
    let course = course::active();
    let slalom = course.is_slalom();
    let length = course.info().length;
    let start = if slalom { 15. } else { 25. };
    if s <= start || s >= length || !crate::sport::ski() {
        return Surface::default();
    }
    let seed = course as u8 as f32 * 1.73;
    let worn = blend(start, start + 5., s) * (1. - blend(length - 8., length, s));
    let axis = x - racing_line(s);
    let scale = if slalom { 0.63 } else { 1. };
    // Die beiden Spurrillen ändern Abstand und Tiefe unabhängig von den
    // breiteren Schiebewülsten. Auch mittig tragen selten beide Schi gleich.
    let phase = s * if slalom { 0.34 } else { 0.145 } + seed;
    let turn = phase.sin();
    let pressure = (phase * 1.82 + seed).sin();
    let wear = (phase * 0.47 - seed).sin();
    let channel = axis - scale * (0.28 * turn + 0.14 * pressure);
    let wall = channel.abs() - 0.244 - 0.04 * wear;
    let u = wall / if slalom { 0.127 } else { 0.173 };
    let cut = worn * (0.71 + 0.18 * wear + 0.11 * pressure * channel.signum());
    let rut = cut * hump(u);
    let slope = cut * 2.598 * channel.signum() * u * (1. - u * u).max(0.);
    let lane = (axis / scale - 0.21 * turn).abs();
    let rim = 1.66 + 0.25 * pressure + 0.19 * wear;
    let bank = worn * hump((lane - rim) / 0.66) * (0.69 + 0.31 * turn * axis.signum());
    let polish =
        worn * (0.64 + 0.24 * pressure + 0.12 * wear) * (1. - blend(0.25, rim - 0.12, lane));

    // Eine feste Gruppe pro Abschnitt, mit versetzter Kante und seitlich
    // auslaufender Höhe. Die Vorwarnung liegt immer vor derselben Kuppe.
    let interval = if slalom { 46. } else { 96. };
    let cell = (s / interval).floor();
    // Bis zur ersten Gruppe bleibt Platz für Abstoß und Vorwarnung.
    let (shift, jitter) = if cell == 0. {
        (0.71, 0.102)
    } else {
        (0.59, 0.145)
    };
    let center = interval * (cell + shift + jitter * (2.26 * cell + seed).sin());
    let d = s - center + 0.19 * x + 0.23 * (0.71 * x + seed).sin();
    let strength = (1.77 * cell - seed + 0.8).sin();
    let height = worn * (0.76 + 0.24 * strength) * (1. - blend(0.85, 5.2, lane));
    let q = d / if slalom {
        2.32 + 0.29 * strength
    } else {
        4.7 + 0.78 * strength
    };
    let wave = height
        * (hump(4. * q) - 0.77 * hump(4. * (q - 0.38)) + 0.48 * hump(4. * (q - 0.78))
            - 0.32 * hump(4. * (q - 1.1)));
    let ahead = if slalom {
        blend(-11., -8., d) * (1. - blend(-1.4, 0., d))
    } else {
        blend(-24., -17., d) * (1. - blend(-3., 0., d))
    };
    Surface {
        polish,
        bank,
        rut,
        slope,
        wave,
        // Nach dem ersten Schlag zieht der Ski in der Senke vor. Erst
        // hinter dem Nachschlag ist der Schuh wieder unter der Hüfte.
        runout: height * blend(0.06, 0.40, q) * (1. - blend(0.55, 1.82, q)),
        ahead: height * ahead,
        to_crest: (-d).max(0.),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::{Track, ALL, SLALOMS},
        sport::Sport,
    };

    #[test]
    fn both_disciplines_have_repeatable_channels_and_announced_crests() {
        Sport::Schi.during(|| {
            for course in ALL.into_iter().chain(SLALOMS) {
                course.during(|| {
                    let end = course.info().length;
                    assert_eq!(sample(14., 0.), Surface::default());
                    assert_eq!(sample(end, 0.), Surface::default());
                    let mut counts = [0; 3];
                    let mut crest = None;
                    for i in 0..(end * 4.) as i32 {
                        let s = i as f32 * 0.25;
                        let x = racing_line(s);
                        let a = sample(s, x);
                        if a.wave > 0.8 {
                            let before = s - if course.is_slalom() { 5. } else { 12. };
                            assert!(sample(before, racing_line(before)).ahead > 0.65);
                            crest = Some(s);
                        }
                        if a.wave < -0.5 && crest.is_some_and(|p| s - p < 3.) {
                            counts[0] += 1;
                            crest = None;
                        }
                        if a.polish > 0.6 {
                            counts[1] += 1;
                        }
                        if a.rut > 0.5 {
                            counts[2] += 1;
                        }
                    }
                    assert!(counts.into_iter().all(|n| n >= 2), "{course:?} {counts:?}");
                });
            }
        });
    }

    #[test]
    fn a_rut_has_opposing_walls_and_piled_snow_outside_the_fast_line() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let x = racing_line(212.);
                let mut walls = [false; 2];
                let mut bank = 0f32;
                for i in -240..=240 {
                    let a = sample(212., x + i as f32 * 0.01);
                    assert_eq!(a, sample(212., x + i as f32 * 0.01));
                    bank = bank.max(a.bank);
                    walls[0] |= a.slope < -0.35;
                    walls[1] |= a.slope > 0.35;
                }
                assert!(walls[0] && walls[1] && bank > 0.6);
            });
            Sport::Rodel.during(|| assert_eq!(sample(212., 0.), Surface::default()));
        });
    }
}
