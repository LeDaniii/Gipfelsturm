//! Nahtloses Wolkenfeld. Einmal beim Laden erzeugt, danach teilen sich der
//! Himmel, Landschaft und Objektiv dieselbe Projektion der drei Höhen.
use glam::{vec2, vec4, Vec2, Vec4};

pub fn layer(t: f32, surface: crate::weather::Surface) -> Vec4 {
    // Die kurze Böe am Fahnenmast darf die Wolkendecke nicht zurückreißen.
    let wind = crate::geometry::flags::wind(0.);
    let drift = vec2(wind.x, wind.z) * (-5.8 * t);
    let base = crate::geometry::track(0., 0.).y + 570.;
    let overcast = (surface.fog + 0.78 * surface.snow).min(1.);
    vec4(drift.x, drift.y, base, overcast)
}

// Periodisches Werterauschen mit ganzzahliger Anzahl Zellen je Kachel.
fn noise(p: Vec2, cells: i32) -> f32 {
    let v = p * cells as f32;
    let id = v.floor().as_ivec2();
    let a = v - v.floor();
    let t = a * a * (3. - 2. * a);
    let sample = |x: i32, y: i32| {
        let i = (id.x + x).rem_euclid(cells) as u32;
        let j = (id.y + y).rem_euclid(cells) as u32;
        let mut h = i.wrapping_mul(0x9e3779b9) ^ j.wrapping_mul(0x85ebca77) ^ cells as u32;
        h = (h ^ (h >> 16)).wrapping_mul(0x7feb352d);
        h = (h ^ (h >> 15)).wrapping_mul(0x846ca68b);
        (h ^ (h >> 16)) as f32 / u32::MAX as f32 - 0.5
    };
    let row = |j| sample(0, j) * (1. - t.x) + sample(1, j) * t.x;
    row(0) * (1. - t.y) + row(1) * t.y
}

// 9 m pro Texel, 56 m Schichthöhe wie in clouds.wgsl.
const SIDE: u32 = 512;
pub fn field() -> image::RgbaImage {
    let sun = crate::geometry::daylight::sun();
    let shift = vec2(sun.x, sun.z) * (28. / (9. * sun.y));
    let offset = shift.round().as_ivec2();
    let mut tile = image::RgbaImage::new(SIDE, SIDE);
    for j in 0..SIDE {
        for i in 0..SIDE {
            let p = (vec2(i as f32, j as f32) + 0.5) / SIDE as f32;
            let warp = vec2(noise(p, 7), noise(p, 11)) * 0.054;
            let q = p + warp;
            let mass = 0.55 * noise(q, 9) + 0.35 * noise(q, 19) + 0.21 * noise(q, 39);
            let folds = 0.42 * noise(q, 71) + 0.26 * noise(p, 143) + 0.15 * noise(p, 243);
            let encode = |x: f32| ((x + 0.5) * 255.).round() as u8;
            // Die Schichten ziehen gemeinsam. Oben und unten treffen die
            // Sonnenstrahlen immer dieselben Nachbartexel. Beim Streckenwechsel
            // einmal versetzt eintragen, statt pro Pixel dreimal zu filtern.
            let x = i as i32;
            let y = j as i32;
            let wrap = |n: i32| n.rem_euclid(SIDE as i32) as u32;
            let pixel = tile.get_pixel_mut(i, j);
            pixel[0] = encode(mass + 0.23 * folds);
            pixel[1] = encode(folds);
            tile.get_pixel_mut(wrap(x + offset.x), wrap(y + offset.y))[2] = encode(mass);
            tile.get_pixel_mut(wrap(x - offset.x), wrap(y - offset.y))[3] = encode(mass);
        }
    }
    tile
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tile_wraps_in_both_directions() {
        for n in [7, 9, 11, 19, 39, 71, 143, 243] {
            let p = vec2(0.4375, -0.015625);
            assert_eq!(noise(p, n), noise(p + Vec2::X, n));
            assert_eq!(noise(p, n), noise(p - Vec2::Y, n));
        }
    }

    #[test]
    fn both_outer_layers_follow_the_light_across_the_seam() {
        crate::course::Track::Streif.during(|| {
            let map = field();
            let sun = crate::geometry::daylight::sun();
            let offset = (vec2(sun.x, sun.z) * (28. / (9. * sun.y)))
                .round()
                .as_ivec2();
            let wrap = |n: i32| n.rem_euclid(SIDE as i32) as u32;
            for x in [0, 7, 37, 504, 511] {
                for y in [0, 1, 257, 503, 511] {
                    let p = map.get_pixel(x, y);
                    let q =
                        map.get_pixel(wrap(x as i32 + 2 * offset.x), wrap(y as i32 + 2 * offset.y));
                    assert_eq!(p[3], q[2]);
                }
            }
        });
    }

    #[test]
    fn wind_is_steady_and_weather_does_not_move_the_layer() {
        crate::course::Track::Streif.during(|| {
            use crate::weather::Weather;
            let a = layer(0., Weather::Original.at(0.));
            let b = layer(20., Weather::Sunny.at(0.));
            let c = layer(40., Weather::Snow.at(0.));
            assert_eq!(b.truncate() * 2. - a.truncate(), c.truncate());
            assert!((b.truncate().distance(a.truncate()) - 116.).abs() < 0.001);
            assert!(c.w > b.w);
        });
    }
}
