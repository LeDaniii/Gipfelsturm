//! Einzelne Fanblöcke an markanten Kurven und an den Slalom-Steilhängen.
//! Die Masten sind Teil der Strecke. Fackeln und Rauch folgen den Händen.
use super::{flags as cloth, frame, ground, half_width, Mesh, Vertex};
use crate::{
    audience::Group,
    course::{self, Track},
    race::blend,
    sport, weather,
};
use glam::{vec2, vec3, Vec2, Vec3};
use std::sync::OnceLock;

// Gerundete Rennmeter bestehender Zuschauergruppen, keine weiteren Reihen.
// An den Geraden und vor den großen Zieltribünen bleibt es bei Einzelfahnen.
pub(super) fn blocks(track: Track) -> &'static [u16] {
    match track {
        Track::Streif => &[606, 2614],      // Steilhang, Hausbergquerung
        Track::Lauberhorn => &[2084, 4140], // Kernen-S, Ziel-S
        Track::Saslong => &[322, 2930],
        Track::Stelvio => &[1488, 2960],
        Track::Kandahar => &[1347, 3034],
        Track::Corviglia => &[718, 2284],
        Track::Nationale => &[1390, 2116],
        Track::Beaver => &[656, 1639],
        Track::Kvitfjell => &[759, 1707],
        Track::Cortina => &[1330, 2161],
        Track::Eclipse => &[775, 1938],
        Track::Zauchensee => &[751, 2066],
        Track::Schladming => &[428],
        Track::Ganslern => &[305],
        Track::Campiglio => &[229],
        Track::Levi => &[344],
        Track::Adelboden => &[325],
        Track::WengenSlalom => &[297],
        Track::Flachau => &[335],
    }
}

struct Torch {
    s: f32,
    hand: Vec3,
    wave: Vec2,
    outward: Vec3,
}

// Bei erneutem Laden derselben Schistrecke sind Position und Geste identisch.
static TORCHES: [[OnceLock<Torch>; 2]; course::TRACK_COUNT] =
    [const { [const { OnceLock::new() }; 2] }; course::TRACK_COUNT];

pub(super) fn flags(m: &mut Mesh, group: &Group, shift: f32, spectators: usize) {
    if !sport::ski() {
        return;
    }
    let track = course::active();
    let Some(slot) = blocks(track)
        .iter()
        .position(|&s| group.s.round() == s as f32)
    else {
        return;
    };
    let center = ground(group.s, group.side * (half_width(group.s) + 2.1 + shift));
    if let Some((hand, wave)) = glove(&m.v[spectators..], center + Vec3::Y * 1.94) {
        TORCHES[track as usize][slot].get_or_init(|| Torch {
            s: group.s,
            hand,
            wave,
            outward: frame(group.s).right() * group.side,
        });
    }

    // Die Mitte bleibt für den regulären Mast frei. Versatz und unterschiedliche
    // Höhen halten die einzelnen Tücher auch aus der Anfahrt erkennbar.
    for (offset, setback, height, size) in [
        (-4.2, 3.04, 3.26, 1.28),
        (-1.9, 3.73, 4.52, 1.62),
        (1.7, 2.98, 3.37, 1.35),
        (4.1, 3.48, 4.16, 1.58),
    ] {
        let s = group.s + offset;
        let foot = ground(s, group.side * (half_width(s) + shift + setback));
        cloth::raise(m, foot - Vec3::Y * 0.45, height + 0.45 + 0.39 * shift, size);
    }
}

// Nur erhobene Arme tragen Material 38. Die äußeren Handschuhringe nach der
// letzten Ortsdrehung abgreifen, damit auch die zufälligen Körpergrößen stimmen.
fn glove(crowd: &[Vertex], center: Vec3) -> Option<(Vec3, Vec2)> {
    let fingers = crowd.iter().filter(|v| v.kind == 38. && v.uv.x > 0.81);
    let distance = |v: &Vertex| v.p.distance_squared(center);
    let near = fingers
        .clone()
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
    let mut sum = Vec3::ZERO;
    let mut n = 0;
    for v in fingers {
        if v.uv.y == near.uv.y && v.p.distance_squared(near.p) < 0.025 {
            sum += v.p;
            n += 1;
        }
    }
    Some((sum / n as f32, near.uv))
}

impl Torch {
    fn grip(&self, t: f32) -> Vec3 {
        // Gleiche Phase und Auslenkung wie der Handschuh in alpine.wgsl (38).
        let a = t * (3.46 + 0.009 * self.wave.y) + self.wave.y;
        self.hand
            + self.wave.x.powi(2) * vec3(0.085 * a.cos(), 0.05 * (2. * a).sin(), 0.138 * a.sin())
    }

    fn draw(&self, m: &mut Mesh, t: f32, delta: f32, surface: weather::Surface) {
        let wind = cloth::wind(t);
        let grip = self.grip(t);
        let stem = Vec3::Y * 0.34 + self.outward * 0.067;
        let tip = grip + stem;
        m.beam(grip - stem * 0.45, grip + stem * 0.25, 0.055, 0x323441);
        m.beam(grip + stem * 0.25, tip, 0.066, 0xe83919);
        let heat = 1. + 0.11 * (t * 15. + self.s).sin() + 0.06 * (t * 23.).cos();
        let fade = blend(-47., -21., delta)
            * (1. - blend(108., 186., delta))
            * (1. - surface.fog * blend(18., 101., delta.abs()))
            * (1. - 0.28 * surface.snow);
        // Bei Gegenwind zur Piste steigt der Rauch steiler auf. Die Richtung
        // bleibt dieselbe wie beim Tuch, auch auf der anderen Seite der Piste.
        let drift = 0.65 + 4.05 * blend(-0.57, 0.28, wind.dot(self.outward));
        let across = wind.cross(Vec3::Y);
        let lifetime = 3.88;
        for j in 0..28 {
            let phase = j as f32 / 28.;
            let age = (phase + t / lifetime + self.wave.y * 0.07).rem_euclid(1.);
            let swirl = (age * 13. - t * 2.4 + self.wave.y).sin();
            // Der ältere Rauch behält den Ort der Hand beim Ausstoß.
            let origin = self.grip(t - age * lifetime) + stem;
            let p = origin
                + Vec3::Y * (age * 5.32)
                + wind * (age * age * drift + 0.27 * age)
                + across * (0.32 * age * swirl);
            let radius = 0.21 + age * (1.55 + 0.19 * swirl);
            let red = vec3(1.34, 0.085, 0.044).lerp(vec3(0.87, 0.39, 0.35), age);
            let density = 0.49 * blend(0., 0.052, age) * (1. - age).powf(1.34);
            m.mist(
                p,
                vec2(radius, radius * 1.19),
                red,
                fade * density,
                phase * 64.,
            );
        }
        let glow = tip + Vec3::Y * 0.07;
        let halo = if surface.night { 2.54 } else { 1.64 };
        m.mist(
            glow,
            vec2(halo, halo),
            vec3(1.65, 0.105, 0.025),
            heat * fade,
            -21.,
        );
        m.mist(
            glow,
            vec2(0.32, 0.54) * heat,
            vec3(1.65, 1.16, 0.62),
            2.1 * fade,
            -21.,
        );
    }
}

pub(crate) fn draw(m: &mut Mesh, s: f32, t: f32) {
    if !sport::ski() {
        return;
    }
    for torch in TORCHES[course::active() as usize]
        .iter()
        .filter_map(OnceLock::get)
    {
        let delta = torch.s - s;
        if (-47. ..186.).contains(&delta) {
            torch.draw(m, t, delta, weather::active().weather.at(s));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        audience,
        course::{ALL, SLALOMS},
        sport::Sport,
    };

    #[test]
    fn only_selected_crowds_hold_a_torch_and_four_extra_flags() {
        Sport::Schi.during(|| {
            for track in ALL.into_iter().chain(SLALOMS) {
                track.during(|| {
                    let mut decorated = 0;
                    for g in audience::groups(track).iter().filter(|g| !g.stand) {
                        let mut m = Mesh::default();
                        let selected = blocks(track).contains(&(g.s.round() as u16));
                        let shift = super::super::catch_nets::setback(g.s, g.side, 10.);
                        if selected {
                            for i in 0..11 {
                                let id = (g.s as usize * 113 + i) * 179;
                                let at = g.s + (i as f32 - 5.) * 0.84;
                                let x = (half_width(at) + 1.85 + shift + 0.12 * (id % 5) as f32)
                                    * g.side;
                                let p = ground(at, x) - Vec3::Y * 0.12;
                                let first = m.v.len();
                                crate::saslong::spectator(&mut m, p, g.side, id);
                                super::super::rotate_since(&mut m, first, p, at);
                            }
                        }
                        let first = m.v.len();
                        flags(&mut m, g, shift, 0);
                        if !selected {
                            assert_eq!(m.v.len(), first);
                            continue;
                        }
                        decorated += 1;
                        let cloths = m.v[first..]
                            .iter()
                            .filter(|v| v.kind == 37. && v.uv == Vec2::ZERO);
                        assert_eq!(cloths.count(), 4);
                        let mut smoke = Mesh::default();
                        draw(&mut smoke, g.s, 1.25);
                        assert!(!smoke.translucent.is_empty(), "{track:?} bei {}", g.s);
                        assert!(smoke.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
                        let side = frame(g.s).right() * g.side;
                        let edge = frame(g.s).at(half_width(g.s) * g.side);
                        for v in smoke.v.iter().filter(|v| v.kind == 35. && v.n.z >= 0.) {
                            assert!((v.p - edge).dot(side) > 0., "{track:?} bei {}", g.s);
                        }
                    }
                    assert_eq!(
                        decorated,
                        if track.is_slalom() { 1 } else { 2 },
                        "{track:?}"
                    );
                    let mut empty = Mesh::default();
                    draw(&mut empty, 0., 0.);
                    assert!(empty.v.is_empty());
                    Sport::Rodel.during(|| {
                        let meter = blocks(track)[0] as f32;
                        draw(&mut empty, meter, 0.);
                        assert!(empty.v.is_empty());
                    });
                });
            }
        });
    }
}
