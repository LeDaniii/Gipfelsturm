//! Schnee an beiden Schikanten. Ein fester Abstand auf der Spur hält die
//! Entstehungsorte beim Umkanten, bei Pause und bei wechselnden FPS stabil.
use super::*;

const LIFE: f32 = 0.46;

// Am Entstehungsort speichern. Nach einem Spurwechsel darf der alte
// Schneefächer nicht nachträglich auf den Belag des neuen Schis reagieren.
#[derive(Clone, Copy, Default)]
pub(super) struct Contact {
    pub bank: f32,
    pub polish: f32,
    pub burst: f32,
}

// Flug mit Schwerkraft und linearer Luftreibung. Feiner Staub verliert
// schneller Horizontalgeschwindigkeit und sinkt langsamer als Eissplitter.
fn flight(velocity: Vec3, age: f32, drag: f32) -> Vec3 {
    let travel = -(-age * drag).exp_m1() / drag;
    velocity * travel - Vec3::Y * (9.81 * (age - travel) / drag)
}

pub(super) fn edges(
    mesh: &mut Mesh,
    scene: &Scene,
    trail: &VecDeque<Trace>,
    now: f32,
    id: u8,
    detailed: bool,
) {
    // Höchstens 720 Quads pro nahem und 192 pro entferntem Fahrer.
    let (step, mut budget, flakes) = if detailed {
        (0.09, 144, 4)
    } else {
        (0.235, 64, 2)
    };
    let eye = scene.eye.truncate();
    let sun = scene.sun.truncate();
    let downhill = crate::race::streif::active_ski();
    let fresh = scene.weather.y;
    let night = scene.daylight.y;
    for (a, b) in trail.iter().rev().skip(1).zip(trail.iter().rev()) {
        if now - b.time > LIFE {
            break;
        }
        if b.s <= a.s || b.time <= a.time {
            continue;
        }
        let start = (a.s / step).ceil() as u32;
        let end = (b.s / step).ceil() as u32;
        for index in (start..end).rev() {
            if budget == 0
                || mesh.v.len() + 20 > MAX_DYNAMIC_VERTICES
                || mesh.i.len() + mesh.translucent.len() + 30 > MAX_DYNAMIC_INDICES
            {
                return;
            }
            budget -= 1;
            let s = index as f32 * step;
            let t = ((s - a.s) / (b.s - a.s)).clamp(0., 1.);
            let mix = |l: f32, r: f32| l + (r - l) * t;
            let age = now - mix(a.time, b.time);
            let ski = (index & 1) as usize;
            if !(0. ..LIFE).contains(&age) || !a.down[ski] || !b.down[ski] {
                continue;
            }
            let side = if ski == 0 { -1. } else { 1. };
            let lean = mix(a.lean, b.lean);
            let landing = mix(a.landing, b.landing);
            let brake = mix(a.brake, b.brake);
            let yaw = mix(a.yaw, b.yaw);
            let (sin, cos) = yaw.sin_cos();
            let drift = mix(a.drift, b.drift);
            let skid = (brake * sin.abs()).max(drift.abs());
            // Der äußere Schi trägt im Bogen mehr Last. Beim Aufsetzen
            // spritzt der Schnee kurz aus beiden Spuren nach außen.
            let turn = blend(0.08, 0.73, lean.abs()) * (1. - landing);
            let weight = 1. - 0.64 * side * lean * (1. - landing);
            let (prev, next) = (a.spray[ski], b.spray[ski]);
            let bank = mix(prev.bank, next.bank);
            let polish = mix(prev.polish, next.polish);
            let burst = mix(prev.burst, next.burst);
            let force = (mix(a.load, b.load) * weight + 0.57 * burst + 0.28 * bank).min(1.62);
            if force < 0.04 {
                continue;
            }
            let mut state = index.wrapping_mul(2654435761) ^ (id as u32).wrapping_mul(2246822519);
            let mut rand = || {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                (state >> 8) as f32 / 16777216.
            };
            // Kontakt entlang der belasteten Kante und an der Schaufel.
            let lateral = side * mix(a.spacing, b.spacing);
            let along = mix(a.advance[ski], b.advance[ski]) - 0.49
                + 0.45 * rand()
                + (rand() - 0.28) * (0.93 * skid + 0.65 * landing);
            let at = s + lateral * sin + along * cos;
            let x = mix(a.x, b.x) + lateral * cos - along * sin;
            let f = frame(at);
            let origin = if downhill {
                super::skitracks::floor(vec2(x, at))
            } else {
                f.at(x)
            };
            let down = (f.forward() + Vec3::Y * f.grade).normalize();
            let across = (f.right() + Vec3::Y * f.bank).normalize();
            let normal = across.cross(down).normalize();
            // Bei seitlich ausbrechenden Enden wirft auch der Innenschi
            // Schnee entgegen der Drehrichtung der Schaufel aus.
            let outward = side * (1. - turn) - lean.signum() * turn;
            let out = across * (outward * (1. - 0.8 * drift.abs()) - drift);
            let pace = ((b.s - a.s) / (b.time - a.time)).clamp(0., 48.);
            // Beim Querrutschen trifft die Kante fast frontal auf den Schnee.
            // Die Schaufel wirft ihn in einem breiten Fächer nach außen.
            let shovel = (pace * skid * 0.043).min(1.25);
            let carry = pace * (0.09 + 0.52 * skid + 0.12 * landing).min(0.69);
            let hard = ice(at).max(polish * (1. - fresh));
            let strength = force.sqrt();
            let life = LIFE * (0.72 + 0.28 * rand());
            // Ein Wall fächert breit aus. Greift die Kante nach einer
            // Querwelle wieder, schießen die Körner kurz steiler nach oben.
            let spread = strength * (1. + 0.43 * turn + 0.46 * brake.max(skid) + 0.38 * bank);
            let lift =
                strength * (1. + 1.05 * landing + 1.35 * shovel + 0.63 * burst + 0.23 * bank);
            let velocity = out * ((1.85 + 3.9 * rand() + 3.1 * shovel) * spread)
                + normal * ((1.17 + 1.51 * rand()) * lift)
                + down * carry;
            let delta = flight(velocity, age, 6.7 - 2.8 * skid);
            let center = origin + normal * 0.035 + delta;
            let radius =
                0.049 + 0.058 * skid + age * (1.1 + 0.68 * spread + 1.2 * shovel + 0.81 * landing);
            let fade = (1. - age / life).max(0.).powi(2);
            let dust = (0.47 + 0.17 * fresh - 0.13 * hard + 0.21 * skid + 0.25 * bank)
                * (1. - 0.54 * polish)
                * force
                * fade;
            // Im Schatten bleibt der Auswurf durchsichtig, mit einer
            // bodennahen, breiten Fahne am belasteten Außenschi.
            let (aspect, opacity) = if downhill {
                (1. + 0.39 * skid, 0.69 + 0.16 * skid)
            } else {
                (1., 1.)
            };
            let phase = 100. + 17. * rand();
            if dust > 0.008
                && delta.dot(normal) > -radius * 0.34
                && center.distance_squared(eye) > (radius + 0.42).powi(2)
            {
                mesh.mist(
                    center,
                    vec2(
                        radius * (1.18 + 0.33 * turn) * aspect,
                        radius * (0.86 + 0.21 * landing) / aspect,
                    ),
                    vec3(1.06, 1.09, 1.14),
                    dust.min(0.76) * opacity,
                    phase,
                );
            }

            // Jeder Splitter hat eine eigene Bahn und taumelt im Sonnenlicht.
            // Alle Zufallswerte vor dem Sichtbarkeitstest ziehen, damit ein
            // gelandetes Korn die Bahnen der übrigen nicht verändert.
            for _ in 0..flakes {
                let v = out * ((1.1 + 4.7 * rand() + 2.85 * shovel) * spread)
                    + normal * ((0.64 + 2.35 * rand()) * lift)
                    + down * (carry + (rand() - 0.5) * 2.65);
                let drag = 1.2 + 1.55 * rand();
                let d = flight(v, age, drag);
                let p = origin + normal * 0.021 + d;
                let spin = rand() * std::f32::consts::TAU + age * (12. + rand() * 21.);
                let size = 0.0024 + 0.0067 * rand();
                let tint = 0.79 + 0.27 * rand();
                let alpha = blend(0., 0.055, 0.021 + d.dot(normal))
                    * (1. - blend(0.19, LIFE, age))
                    * blend(0.32, 1., p.distance(eye));
                let radius = size * alpha * strength * if downhill { 0.64 } else { 1. };
                if radius < 0.00087 {
                    continue;
                }
                let view = (eye - p).normalize_or_zero();
                let facet = (normal + across * spin.cos() + down * spin.sin()).normalize();
                let flash = facet.dot((view + sun).normalize_or_zero()).max(0.).powi(24)
                    * (1. - night)
                    * (1. + 0.63 * hard);
                let color = if downhill {
                    vec3(0.85, 0.912, 0.995) * (tint + 0.42 * flash)
                } else {
                    vec3(0.91, 0.957, 1.) * (tint + 1.72 * flash)
                };
                let motion = v - d * drag - Vec3::Y * (9.81 * age);
                let dx = view.cross(motion).normalize_or_zero() * radius;
                let dy = dx.cross(view) * (1.25 + 0.16 * motion.length().min(7.));
                mesh.quad(
                    [p - dx + dy, p + dx + dy, p + dx - dy, p - dx - dy],
                    facet,
                    color,
                    0.,
                    FLAKE,
                    uvs(0., 0., 1., 1.),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course::Track, sport::Sport};

    #[test]
    fn bounded_spray_follows_ground_contact_and_fades() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let mut view = View::new();
                let rider = Rider {
                    s: 310.,
                    x: 0.4,
                    speed: 40.,
                    ..Rider::default()
                };
                view.camera(&rider, 1., 16. / 9., Camera::Race { near: false });
                let point = |s, time| Trace {
                    s,
                    time,
                    x: 0.4,
                    lean: 0.82,
                    load: 1.32,
                    brake: 0.45,
                    drift: 0.65,
                    spray: Default::default(),
                    advance: [0.; 2],
                    landing: 0.6,
                    down: [true; 2],
                    spacing: 0.18,
                    yaw: -0.38,
                };
                let mut trail = (0..=50)
                    .map(|i| {
                        let t = i as f32 * 0.01;
                        point(290. + 40. * t, t)
                    })
                    .collect::<VecDeque<_>>();
                let render = |trail: &VecDeque<Trace>, now, detailed| {
                    let mut m = Mesh::default();
                    edges(&mut m, &view.scene, trail, now, 0, detailed);
                    m
                };
                for detailed in [false, true] {
                    let m = render(&trail, 0.5, detailed);
                    let limit = if detailed { 720 } else { 192 };
                    assert!(!m.translucent.is_empty() && !m.i.is_empty());
                    assert!(m.v.len() <= 4 * limit);
                    assert!(m.i.len() + m.translucent.len() <= 6 * limit);
                    assert!(m
                        .i
                        .iter()
                        .chain(&m.translucent)
                        .all(|&i| (i as usize) < m.v.len()));
                    assert!(m.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
                    let paused = render(&trail, 0.5, detailed);
                    assert!(m
                        .v
                        .iter()
                        .zip(&paused.v)
                        .all(|(a, b)| a.p == b.p && a.col == b.col));
                    assert!(render(&trail, 1., detailed).v.is_empty());
                }
                let center = |m: &Mesh| {
                    let f = frame(rider.s);
                    let sum: f32 = m
                        .translucent
                        .iter()
                        .map(|&i| (m.v[i as usize].p - f.p).dot(f.right()))
                        .sum();
                    sum / m.translucent.len() as f32
                };
                let right_turn = center(&render(&trail, 0.5, true));
                for sample in &mut trail {
                    sample.drift = -sample.drift;
                }
                assert!(center(&render(&trail, 0.5, true)) > right_turn + 0.1);
                // Nur der rechte Schi liegt an. Der linke darf den Auswurf
                // auch bei einem harten Schlag in einer Schneewulst nicht ändern.
                for sample in &mut trail {
                    sample.down = [false, true];
                }
                let wall = Contact {
                    bank: 1.,
                    burst: 1.,
                    polish: 0.,
                };
                let plume = |trail: &VecDeque<Trace>| {
                    let m = render(trail, 0.5, true);
                    m.translucent
                        .iter()
                        .map(|&i| m.v[i as usize].col[3])
                        .sum::<f32>()
                };
                let flat = plume(&trail);
                for sample in &mut trail {
                    sample.spray[0] = wall;
                }
                assert_eq!(flat, plume(&trail));
                for sample in &mut trail {
                    sample.spray[1] = wall;
                }
                assert!(plume(&trail) > flat);
                for sample in &mut trail {
                    sample.spray[1] = Contact {
                        polish: 1.,
                        ..Contact::default()
                    };
                }
                assert!(plume(&trail) < flat);
                for sample in &mut trail {
                    sample.down = [false; 2];
                }
                assert!(render(&trail, 0.5, true).v.is_empty());
            })
        });
    }
}
