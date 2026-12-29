//! Die Piste wird etwas weiter gerendert. Der Film-Shader nimmt den
//! zusätzlichen Bildwinkel nur am Rand ins Bild, der Fluchtpunkt bleibt fest.
use super::{blend, Scene};
use glam::{vec2, Vec2, Vec4};

pub(super) fn lens(speed: f32, pace: f32, aspect: f32, slalom: bool, helmet: bool) -> Vec4 {
    // Sanfte Kennlinie nur aus dem Fahrtempo, ohne Lenk-, Sprung- oder Stoßimpulse.
    // Auf engen Slalomkursen die seitliche Torfolge weniger stauchen.
    let kmh = speed * 3.6;
    let drive = if slalom {
        0.42 * blend(28., 66., kmh)
    } else {
        blend(45., 148., kmh)
    };
    let amount = drive * pace * if helmet { 1. } else { 0.70 };
    if amount == 0. {
        return Vec4::ZERO;
    }
    // xy: Bildreserve, z: vertikaler Radiusanteil, w: Ausgleich der
    // verkürzten Bewegungsunschärfe im gestauchten seitlichen Bildfeld.
    Vec4::new(
        0.185 * amount,
        0.105 * amount,
        (1. / (aspect * aspect)).clamp(0.16, 0.55),
        0.52 * amount,
    )
}

// Spiegelbild von film.wgsl: Nur das projizierte Namensschild eines anderen
// Fahrers braucht die Umkehrung. Das normale HUD liegt über dem fertigen Film.
impl Scene {
    pub fn screen_ndc(&self, source: Vec2) -> Vec2 {
        let lens = self.fisheye;
        if lens.x == 0. || source.abs().max_element() >= 1. {
            return source;
        }
        let crop = vec2(lens.x, lens.y);
        let mut lo = 0.;
        let mut hi = 1.;
        for _ in 0..12 {
            let t = (lo + hi) * 0.5;
            let p = source / (Vec2::ONE - crop * t);
            let r2 = p.x * p.x + (1. - p.x * p.x) * lens.z * p.y * p.y;
            if 1. - blend(0.08, 1., r2) > t {
                lo = t;
            } else {
                hi = t;
            }
        }
        source / (Vec2::ONE - crop * ((lo + hi) * 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::Track,
        race::Rider,
        sport::Sport,
        view::{Camera, View},
    };

    #[test]
    fn lens_follows_race_speed_and_keeps_the_helmet_axis() {
        Sport::Schi.during(|| {
            for course in [Track::Streif, Track::Schladming] {
                course.during(|| {
                    let mut view = View::new();
                    let mut r = Rider {
                        s: 310.,
                        time: 12.,
                        ..Rider::new(0.)
                    };
                    let mut last: f32 = 0.;
                    let mut focal = 0.;
                    for kmh in 0..=160 {
                        r.speed = kmh as f32 / 3.6;
                        view.camera(&r, r.time, 16. / 9., Camera::Helmet(0));
                        let scene = view.scene;
                        let k = scene.fisheye.x;
                        assert!((last..=0.19).contains(&k) && k - last < 0.006);
                        let center = scene.vp.row(0).truncate().length() / (1. - k);
                        if kmh == 0 {
                            focal = center;
                            assert_eq!(scene.fisheye, Vec4::ZERO);
                        }
                        assert!((center - focal).abs() < 1e-5);
                        last = k;
                    }
                    assert!(if course.is_slalom() {
                        last > 0.05 && last < 0.08
                    } else {
                        last > 0.18
                    });
                    for cam in [Camera::Rider, Camera::Flyover(0.), Camera::Start(0.)] {
                        view.camera(&r, r.time, 16. / 9., cam);
                        assert_eq!(view.scene.fisheye, Vec4::ZERO);
                    }
                });
            }
        });
    }

    #[test]
    fn projected_labels_follow_the_film_even_on_ultrawide_displays() {
        for aspect in [4. / 3., 16. / 9., 32. / 9.] {
            let mut scene: Scene = bytemuck::Zeroable::zeroed();
            scene.fisheye = lens(44., 1., aspect, false, true);
            let k = scene.fisheye;
            for x in 0..=40 {
                for y in 0..=20 {
                    let p = vec2(x as f32 / 20. - 1., y as f32 / 10. - 1.);
                    let r2 = p.x * p.x + (1. - p.x * p.x) * k.z * p.y * p.y;
                    let src = p - p * vec2(k.x, k.y) * (1. - blend(0.08, 1., r2));
                    assert!(src.abs().max_element() <= 1.);
                    assert!(p.distance(scene.screen_ndc(src)) < 0.00005);
                }
            }
        }
    }
}
