//! Bodennahe Schneefahnen an einzelnen, je Strecke festen Stellen.
//! Die Strömung liegt quer über der Piste, auch wenn der Fahrer die Linie wechselt.
use super::*;
use crate::weather::Surface;

const DRIFT: f32 = 54.;
const STRIPS: u32 = 18;

fn amount(surface: Surface) -> f32 {
    (0.76 + 0.39 * surface.fresh + 0.18 * surface.snow) * (1. - 0.82 * surface.frost)
}

pub(super) fn draw(m: &mut Mesh, s: f32, t: f32, surface: Surface) {
    let slalom = crate::course::slalom();
    let spacing = if slalom { 132. } else { 262. };
    let section = (s / spacing).floor() as i32;
    let seed = 2.67 * crate::course::active() as u8 as f32;
    let wind = flags::wind(t);
    for j in section..=section + 1 {
        let phase = seed + j as f32 * 4.93;
        let center = spacing * (j as f32 + 0.52 + 0.17 * phase.sin());
        let delta = center - s;
        if !(-19. ..95.).contains(&delta) || center < 38. || center > length() - 70. {
            continue;
        }
        let f = frame(center);
        let cross = wind.dot(f.right());
        // Weht der Wind längs der Schneise, entsteht keine Querfahne.
        let exposure = blend(0.27, 0.75, cross.abs());
        let pulse = (1.43 * t - 0.065 * f.p.x - 0.023 * f.p.z).sin();
        let density = amount(surface)
            * exposure
            * (0.76 + 0.24 * pulse)
            * zone(delta, -5., 81., 14.)
            * if slalom { 0.67 } else { 1. };
        if density < 0.01 {
            continue;
        }
        let slope = wind.dot(f.forward()) / cross;
        let width = half_width(center);
        // Mehrere versetzte, leicht aufsteigende Wirbel vom windzugewandten Rand.
        // Die Geometrie folgt der Querneigung. Der Shader trägt die feinen
        // Pulverschlieren innerhalb der Fahne weiter.
        for (k, offset) in [-4.6, 0., 6.9].into_iter().enumerate() {
            let wave = phase + 1.91 * k as f32;
            let source = center + offset + 1.5 * (wave + t * 0.68).cos();
            let speed = 7.3 + 1.9 * wave.sin();
            let reach = 0.90 + 0.28 * wave.cos();
            let start = m.v.len() as u32;
            for step in 0..=STRIPS {
                let u = step as f32 / STRIPS as f32;
                let x = width * (2. * u - 1.) * cross.signum();
                let along = x * slope.clamp(-0.88, 0.88);
                let d = x * cross + along * wind.dot(f.forward());
                let travel = d - speed * t;
                let crest = (0.89 * travel + wave).sin();
                let at = source + along + 0.29 * crest + (u * 6.9 + wave).sin();
                let height = (0.56 + 0.32 * u + 0.19 * crest) * reach;
                for edge in [0., 1.] {
                    let p = track(at + (edge - 0.5) * 2.3 * reach, x)
                        + Vec3::Y * (0.035 + edge * height);
                    m.v.push(Vertex {
                        p,
                        n: Vec3::Y,
                        col: [travel, wave, crest, density],
                        uv: vec2(u, edge),
                        kind: DRIFT,
                    });
                }
                if step != 0 {
                    let i = start + 2 * step;
                    m.translucent.extend([i - 2, i - 1, i, i, i - 1, i + 1]);
                }
            }
        }
        // Vom Boden abgelöste kleine Kristalle. Ein- und Ausblenden am Rand
        // vermeidet Sprünge, wenn die nächste Böe beginnt.
        for k in 0..46 {
            let a = k as f32 * 2.39996 + phase;
            let u = (0.382 * k as f32 + t * (7.8 + 1.5 * a.sin()) / (2. * width)).rem_euclid(1.);
            let x = (2. * u - 1.) * width * cross.signum();
            let at = center + x * slope.clamp(-0.88, 0.88) + 6.2 * a.cos();
            let lift = 0.12 + 0.46 * (3.4 * t + a).sin().powi(2);
            let alpha = density * zone(u, 0.14, 0.86, 0.14);
            m.mist(
                track(at, x) + Vec3::Y * lift,
                vec2(0.061, 0.014),
                vec3(1.43, 1.51, 1.62),
                alpha,
                a.rem_euclid(16.),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course, weather::Weather};

    #[test]
    fn snow_respects_wind_surface_and_draw_budget() {
        for track in course::ALL.into_iter().chain(course::SLALOMS) {
            track.during(|| {
                let mut m = Mesh::default();
                let mut seen = false;
                for step in (0..length() as u32).step_by(25) {
                    let s = step as f32;
                    let wet = Weather::Powder.at(s);
                    assert!(amount(wet) > amount(Weather::Ice.at(s)));
                    draw(&mut m, s, 1., wet);
                    assert!(m.v.len() <= 300 && m.i.is_empty());
                    assert!(m.translucent.iter().all(|i| (*i as usize) < m.v.len()));
                    assert!(m.v.iter().all(|v| v.p.is_finite() && v.col[3] >= 0.));
                    if let Some(first) = m.v.first() {
                        assert_eq!(first.kind, DRIFT);
                        let span = m.v[2 * STRIPS as usize].p - first.p;
                        assert!(span.dot(flags::wind(1.)) > 0.);
                        seen = true;
                    }
                    m.v.clear();
                    m.translucent.clear();
                }
                assert!(seen, "{track:?}");
            });
        }
    }
}
