//! Das Starthaus bleibt im Gelände. Die Startboxen verwenden die Uhr des Rennens.
use crate::{
    geometry::*,
    race::{blend, frame},
};
use glam::{vec3, Mat3, Vec3};

pub const LANE: f32 = 1.30;
const BLUE: u32 = 0x102944;
const RED: u32 = 0xe93813;
const STEEL: u32 = 0x788898;
const LED: f32 = 19.;
const LIGHT_Y: f32 = 1.797;
const LIGHT_Z: f32 = 2.065;
const CAMERA_EXIT: f32 = 10.;

// Die Rampe fällt je nach Strecke unterschiedlich steil, die Decke bleibt waagrecht.
// Position und Blickrichtung sind wie in View::camera noch entlang der Strecke ausgerichtet.
pub fn chase(
    s: f32,
    near: bool,
    base: Vec3,
    eye: Vec3,
    toward: Vec3,
    fov: f32,
) -> (Vec3, Vec3, f32) {
    if s >= CAMERA_EXIT {
        return (eye, toward, fov);
    }
    let start = frame(0.);
    let (height, back): (f32, f32) = match (crate::sport::ski(), near) {
        (true, false) => (2.78, 3.54),
        (true, true) => (2.42, 2.50),
        (false, false) => (2.64, 2.65),
        (false, true) => (2.33, 2.04),
    };
    // Auch beim Free Fall in St. Moritz über dem Schnee bleiben.
    let distance = back.min((height - 1.15) / (-start.grade).max(0.1));
    let exit = blend(0., CAMERA_EXIT, s);
    let mut pos = vec3(eye.x, base.y + height, base.z + distance).lerp(eye, exit);

    // Den Bildausschnitt zwischen Ampel und Füßen aufspannen.
    let light = (height - LIGHT_Y).atan2(distance + LIGHT_Z);
    let span = height.atan2(distance) - light;
    let tilt = light + 0.60 * span;
    let dir = vec3(toward.x, -tilt.sin(), -tilt.cos()).lerp(toward, exit);
    let fov = fov + (span.to_degrees() * 1.45 - fov).max(0.) * (1. - exit);

    // Unter der Ampel durchfahren und dabei den Blick auf dem Fahrer halten.
    let axis = Mat3::from_rotation_y(-frame(s).angle);
    let forward = (base - start.p + axis * (pos - base)).dot(start.forward());
    let limit = start.p.y + 2.86 - 1.55 * blend(-1.5, LIGHT_Z - 0.4, forward);
    // Nach der Schranke die Höhenbegrenzung ausblenden. Bei flachen
    // Rampen kommt die Kamera sonst erst am Ende der Startphase hoch.
    let lower = (pos.y - limit).max(0.) * (1. - blend(LIGHT_Z + 0.65, 5.55, forward));
    pos.y -= lower;
    (pos, dir + Vec3::Y * (lower / (eye - base).length()), fov)
}

// Abstand des Rodelmittelpunkts zur Streckenachse inklusive Platz für die Kufen.
pub fn clearance(s: f32) -> f32 {
    4.93 + 0.65 * (s - 2.7).max(0.)
}

fn place(m: &mut Mesh, first: usize) {
    let f = frame(0.);
    let rot = Mat3::from_rotation_y(-f.angle);
    for v in &mut m.v[first..] {
        v.p = f.p + rot * v.p;
        v.n = rot * v.n;
    }
}

fn panel(m: &mut Mesh, center: Vec3, right: Vec3, up: Vec3, col: u32, row: u8) {
    let a = right * 0.5;
    let b = up * 0.5;
    let row = if let Some(t) = crate::tour::active() {
        match row {
            4 => t.sign,
            5 => t.sign + 1,
            7 => t.sign + 2,
            _ => row,
        }
    } else if crate::course::nationale() {
        match row {
            4 => 48,
            5 => 49,
            7 => 50,
            _ => row,
        }
    } else if crate::course::corviglia() {
        match row {
            4 => 40,
            5 => 41,
            7 => 42,
            _ => row,
        }
    } else if crate::course::kandahar() {
        match row {
            4 => 32,
            5 => 33,
            7 => 34,
            _ => row,
        }
    } else if crate::course::stelvio() {
        match row {
            4 => 24,
            5 => 25,
            7 => 26,
            _ => row,
        }
    } else if crate::course::saslong() {
        match row {
            4 => 16,
            5 => 17,
            7 => 18,
            _ => row,
        }
    } else if crate::course::wengen() {
        match row {
            4 => 8,
            5 => 9,
            7 => 14,
            _ => row,
        }
    } else {
        row
    };
    let y = row as f32 * 0.25;
    m.quad(
        [
            center - a + b,
            center + a + b,
            center + a - b,
            center - a - b,
        ],
        right.cross(up).normalize(),
        rgb(col),
        0.,
        LOGO,
        uvs(0., y, 1., y + 0.25),
    );
}

pub fn house(m: &mut Mesh) {
    let first = m.v.len();
    crate::huette::model(
        m,
        Vec3::ZERO,
        Mat3::IDENTITY,
        Vec3::ONE,
        include_bytes!("../assets/starthaus.bin"),
    );
    // Die Talseite ist beim Kameraschwenk vor dem Start zu sehen.
    panel(
        m,
        vec3(0., 3.34, -2.28),
        -Vec3::X * 5.48,
        Vec3::Y * 1.25,
        RED,
        4,
    );
    panel(
        m,
        vec3(0., 4.52, -2.03),
        -Vec3::X * 3.48,
        Vec3::Y * 0.79,
        BLUE,
        5,
    );
    for sign in [-1., 1.] {
        panel(
            m,
            vec3(sign * 5.93, 3.34, -2.28),
            -Vec3::X * 4.74,
            Vec3::Y * 1.25,
            BLUE,
            0,
        );
        panel(
            m,
            vec3(sign * 6.86, -0.01, -2.049),
            -Vec3::X * 2.,
            Vec3::Y * 0.64,
            RED,
            2,
        );
        // Gepolsterter, trichterförmiger Auslauf.
        let mut last = vec3(5.61 * sign, -0.82, -1.98);
        for (i, (x, z)) in [(8.35, 4.95), (10.86, 8.35), (13.28, 12.65)]
            .into_iter()
            .enumerate()
        {
            let p = vec3(sign * x, frame(z).p.y - frame(0.).p.y - 0.09, -z);
            let across = (p - last) * sign;
            let up = Vec3::Y * 1.18;
            let outward = across.cross(up).normalize();
            let center = (p + last + up) * 0.5;
            let col = if i == 1 { RED } else { BLUE };
            m.prism(center, across, up, outward * 0.14, rgb(col));
            panel(
                m,
                center - outward * 0.075,
                -across * 0.97,
                up * 0.83,
                col,
                0,
            );
            m.beam(last + up, p + up, 0.06, 0xe6edf2);
            last = p;
        }
    }
    // Träger der Startampeln, hoch genug für die Verfolgerkamera.
    m.block(vec3(0., 2.52, -2.07), vec3(11.25, 0.30, 0.18), BLUE);
    m.block(vec3(0., 1.98, -2.07), vec3(11.25, 0.11, 0.13), STEEL);
    for sign in [-1., 1.] {
        m.block(
            vec3(5.35 * sign, 2.24, -2.07),
            vec3(0.13, 0.65, 0.18),
            STEEL,
        );
        panel(
            m,
            vec3(3.76 * sign, 2.24, -1.966),
            Vec3::X * 2.7,
            Vec3::Y * 0.52,
            BLUE,
            0,
        );
    }
    m.block(vec3(0., 2.24, -2.066), vec3(10.73, 0.49, 0.156), BLUE);
    panel(
        m,
        vec3(0., 2.24, -2.157),
        -Vec3::X * 2.52,
        Vec3::Y * 0.52,
        RED,
        2,
    );
    for sign in [-1., 1.] {
        panel(
            m,
            vec3(3.76 * sign, 2.24, -2.157),
            -Vec3::X * 2.7,
            Vec3::Y * 0.52,
            BLUE,
            0,
        );
    }
    panel(
        m,
        vec3(0., 2.24, -1.962),
        Vec3::X * 2.53,
        Vec3::Y * 0.52,
        RED,
        2,
    );
    place(m, first);
}

#[derive(Default)]
pub struct Grid {
    ids: Vec<(u8, u32)>,
    slots: Option<[Option<u8>; 8]>,
}

impl Grid {
    pub fn set(
        &mut self,
        ids: impl IntoIterator<Item = (u8, u32)>,
        slots: Option<[Option<u8>; 8]>,
    ) {
        self.ids.clear();
        self.ids.extend(ids);
        self.slots = slots;
    }

    pub fn delay(&self, id: u8) -> Option<f32> {
        self.slots
            .as_ref()
            .map_or(Some(0.), |s| s[id as usize].map(f32::from))
    }

    pub fn draw(&self, m: &mut Mesh, now: f32) {
        let first = m.v.len();
        let lanes = if self.ids.len().is_multiple_of(2) {
            8
        } else {
            7
        };
        let empty = (lanes - self.ids.len()) / 2;
        let f = frame(0.);
        let pitch = f.grade.atan();
        let slope = vec3(0., pitch.sin(), -pitch.cos());
        let normal = vec3(0., pitch.cos(), pitch.sin());
        for i in 0..=lanes {
            let x = (i as f32 - lanes as f32 * 0.5) * LANE;
            let base = Vec3::X * x - slope * 0.31;
            // Haltegriffe, Seitenpolster und Standfüße.
            m.prism(
                base - slope * 0.55 + normal * 0.19,
                Vec3::X * 0.106,
                normal * 0.46,
                slope * 1.45,
                rgb(BLUE),
            );
            let handle = base + normal * 0.62;
            m.beam(handle, handle - slope * 0.65, 0.053, STEEL);
            m.beam(handle, base, 0.063, STEEL);
            m.beam(handle - slope * 0.65, base - slope * 0.65, 0.063, STEEL);
            m.beam(
                handle - slope * 0.09,
                handle - slope * 0.57,
                0.066,
                0x263346,
            );
            if i == lanes {
                break;
            }
            let center = x + LANE * 0.5;
            let lane = i.checked_sub(empty).and_then(|k| self.ids.get(k)).copied();
            let id = lane.map(|l| l.0).filter(|&id| self.delay(id).is_some());
            let color = lane.filter(|_| id.is_some()).map_or(BLUE, |l| l.1);
            let lane_time = id
                .and_then(|id| self.delay(id))
                .map_or(if self.slots.is_some() { -4. } else { now }, |d| now - d);
            let axle = Vec3::X * center
                + slope * if crate::sport::ski() { 1.37 } else { 1.04 }
                + normal * 0.035;
            let block = vec3(center, LIGHT_Y, -LIGHT_Z);
            m.block(block, vec3(1.23, 0.325, 0.24), 0x07121e);
            let lights = 4 - ((-lane_time).ceil() as i32).clamp(1, 4);
            for j in 0..3 {
                let c = block + Vec3::X * ((j - 1) as f32 * 0.309);
                let col = if id.is_none() || j >= lights {
                    0x192331
                } else if lane_time < 0. {
                    0xff1702
                } else {
                    0x05fa68
                };
                for side in [-1., 1.] {
                    let p = c + Vec3::Z * side * 0.122;
                    let a = Vec3::X * 0.121;
                    let b = Vec3::Y * 0.121;
                    m.quad(
                        [p - a + b, p + a + b, p + a - b, p - a - b],
                        Vec3::Z * side,
                        rgb(col),
                        0.,
                        LED,
                        uvs(0., 0., 1., 1.),
                    );
                }
            }
            // Jede Klappe öffnet sich erst beim Startsignal ihrer eigenen Bahn.
            let t = (lane_time / 0.23).clamp(0., 1.);
            let angle = t * t * (3. - 2. * t) * std::f32::consts::FRAC_PI_2;
            let up = normal * angle.cos() + slope * angle.sin();
            let out = slope * angle.cos() - normal * angle.sin();
            let hinge = axle - normal * 0.13 * t.powi(6);
            let q = hinge + up * 0.281;
            m.prism(q, Vec3::X * 1.233, up * 0.548, out * 0.071, rgb(color));
            m.prism(
                hinge + up * 0.55,
                Vec3::X * 1.25,
                up * 0.042,
                out * 0.084,
                rgb(0xe5eaf0),
            );
            m.prism(
                hinge + up * 0.055,
                Vec3::X * 1.25,
                up * 0.11,
                out * 0.079,
                rgb(0x162438),
            );
            for side in [-1., 1.] {
                let pos = q + out * side * 0.041 + up * 0.033;
                let right = -Vec3::X * side;
                if let Some(id) = id {
                    let a = right * 0.124;
                    let b = up * 0.209;
                    let u = id as f32 / 8.;
                    m.quad(
                        [pos - a + b, pos + a + b, pos + a - b, pos - a - b],
                        out * side,
                        rgb(color),
                        0.,
                        LOGO,
                        uvs(u, 1.5, u + 0.125, 1.75),
                    );
                    for sign in [-1., 1.] {
                        m.prism(
                            pos + right * sign * 0.46,
                            right * 0.052,
                            up * 0.39,
                            out * 0.006,
                            rgb(0xeaf0f4),
                        );
                    }
                } else {
                    panel(m, pos, right * 1.09, up * 0.32, BLUE, 0);
                }
            }
        }
        place(m, first);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::race::{Input, Rider};

    #[test]
    fn start_camera_clears_snow_lights_and_roof() {
        use crate::{course::ALL, sport::Sport, view::View};
        let mut view = View::new();
        for track in ALL {
            for mode in [Sport::Schi, Sport::Rodel] {
                track.during(|| {
                    mode.during(|| {
                        for near in [false, true] {
                            for lane in [-3.5, 0., 3.5] {
                                check_exit(&mut view, lane * LANE, near);
                            }
                        }
                    })
                });
            }
        }
    }

    fn check_exit(view: &mut crate::view::View, x: f32, near: bool) {
        let start = frame(0.);
        let pitch = start.grade.atan();
        let normal = Vec3::Y * pitch.cos() - start.forward() * pitch.sin();
        let mut last = None;
        // Vom Countdown bis einen Meter nach dem Übergang zur Rennkamera.
        for step in 0..=220 {
            let s = step as f32 * 0.05;
            let r = Rider {
                s,
                x,
                ..Rider::default()
            };
            view.camera(&r, 0., 2550. / 1494., crate::view::Camera::Race { near });
            let eye = view.scene.eye.truncate();
            let offset = eye - start.p;
            let forward = offset.dot(start.forward());
            let info = || {
                format!(
                    "{:?} {:?} near={near} x={x} s={s:.2} y={:.2} z={forward:.2}",
                    crate::course::active(),
                    crate::sport::active(),
                    offset.y
                )
            };
            if forward < 2.4 {
                assert!(offset.dot(normal) > 0.42, "Schnee {}", info());
                assert!(offset.y < 3.0, "Dachleuchte {}", info());
                if forward > 1.75 {
                    assert!(offset.y < 1.53, "Startampel {}", info());
                }
            }
            if let Some(previous) = last {
                assert!(eye.distance(previous) < 0.12, "Kamerasprung {}", info());
            }
            last = Some(eye);
            if step == 0 {
                let lane = start.at(x);
                let top = lane + normal * if crate::sport::ski() { 1.8 } else { 1.05 };
                let light = start.p
                    + start.right() * x
                    + start.forward() * (LIGHT_Z - 0.122)
                    + Vec3::Y * (LIGHT_Y + 0.121);
                for (p, limit) in [(lane, 0.86), (top, 0.86), (light, 0.99)] {
                    let screen = view.scene.vp.project_point3(p - eye);
                    assert!(
                        screen.x.abs() < 0.94 && screen.y.abs() < limit,
                        "Startbild {screen:?} {}",
                        info()
                    );
                }
            }
        }
    }
    #[test]
    fn clearance() {
        for sign in [-1., 1.] {
            let mut r = Rider::new(sign * 3.5 * LANE);
            while r.s < 15. {
                r.step(Input {
                    steer: sign,
                    ..Default::default()
                });
                assert!(r.x.abs() <= 4.96 + 0.66 * (r.s - 2.7).max(0.));
                for near in [false, true] {
                    let mut view = crate::view::View::new();
                    view.camera(&r, r.time, 16. / 9., crate::view::Camera::Race { near });
                    let p = view.scene.eye.truncate() - frame(0.).p;
                    let z = p.dot(frame(0.).forward());
                    let x = p.dot(frame(0.).right()).abs();
                    assert!(x < 5.24 + 0.71 * (z - 2.).max(0.), "Kamera bei {z}: x={x}");
                }
            }
        }
    }
}
