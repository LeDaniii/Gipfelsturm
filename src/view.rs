mod fisheye;
mod runout;
pub use runout::Runout;
mod streif_camera;
use crate::{geometry::*, gpu::Scene, race::*, rodel};
use crate::{
    rodel::schi::{self, Part},
    sport::ski,
};
use glam::{vec2, vec3, Mat4, Quat, Vec3, Vec4};
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq)]
pub enum Camera {
    Rider,
    Flyover(f32),
    Outfit { angle: f32, zoom: bool },
    Sled,
    Workshop(f32),
    Wreck,
    Start(f32),
    Race { near: bool },
    Helmet(u8),
    Podium(u8),
    Awards([(u8, usize); 3]),
}
#[derive(Clone, Copy)]
struct Trace {
    s: f32,
    x: f32,
    time: f32,
    lean: f32,
    load: f32,
    brake: f32,
    drift: f32,
    spray: [spray::Contact; 2],
    landing: f32,
    down: [bool; 2],
    spacing: f32,
    advance: [f32; 2],
    yaw: f32,
}
impl Trace {
    fn point(self, side: f32) -> Vec3 {
        let lateral = side * self.spacing;
        let lead = self.advance[(side > 0.) as usize];
        let (sin, cos) = self.yaw.sin_cos();
        let s = self.s + lateral * sin + lead * cos;
        let x = self.x + lateral * cos - lead * sin;
        let lift = if !crate::course::slalom() {
            crate::race::streif::relief(s, x)
        } else {
            0.
        };
        track(s, x) + Vec3::Y * (0.013 + lift)
    }
}
mod skitracks;
mod snow_chunks;
mod spindrift;
mod spray;
pub(crate) fn sun_direction(
    weather: crate::weather::Weather,
    surface: crate::weather::Surface,
) -> Vec3 {
    if surface.night {
        vec3(0.55, 0.87, 0.25)
    } else if weather != crate::weather::Weather::Original {
        vec3(-0.68, 0.56 + 0.29 * surface.sun, 0.49)
    } else if let Some(t) = crate::tour::active() {
        t.sun
    } else if nationale() {
        vec3(-0.74, 0.44, 0.48)
    } else if corviglia() {
        vec3(0.62, 0.41, -0.67)
    } else if kandahar() {
        vec3(0.72, 0.61, 0.31)
    } else if stelvio() {
        vec3(0.55, 0.87, 0.25)
    } else if saslong() {
        vec3(-0.75, 0.46, 0.59)
    } else if wengen() {
        vec3(-0.52, 0.62, 0.59)
    } else {
        vec3(-0.725, 0.411, -0.55)
    }
    .normalize()
}

pub struct View {
    pub runout: Option<Runout>,
    motion: streif_camera::Motion,
    debris: snow_chunks::Debris,
    helmet_id: Option<u8>,
    scratch: rodel::Model,
    pub kits: [crate::kit::Kit; 8],
    pub looks: [crate::look::Look; 8],
    preview_angle: Option<f32>,
    pub mesh: Mesh,
    pub scene: Scene,
    pub s: f32,
    trails: [VecDeque<Trace>; 8],
    pub start_countdown: Option<f32>,
    gate_bends: Vec<[[GateBend; 2]; 2]>,
    gate_previous: [Option<Rider>; 8],
    gate_reactions: [(f32, f32); 8],
    gate_time: Option<f32>,
    gate_course: crate::course::Track,
    gate_ski: bool,
}
impl View {
    pub fn new() -> Self {
        Self {
            runout: None,
            motion: Default::default(),
            debris: Default::default(),
            helmet_id: None,
            mesh: Mesh::default(),
            scratch: rodel::Model::default(),
            kits: Default::default(),
            looks: Default::default(),
            preview_angle: None,
            scene: bytemuck::Zeroable::zeroed(),
            s: 0.,
            trails: Default::default(),
            start_countdown: None,
            gate_bends: vec![],
            gate_previous: [None; 8],
            gate_reactions: [(0., 0.); 8],
            gate_time: None,
            gate_course: crate::course::active(),
            gate_ski: ski(),
        }
    }
    pub fn reset_gates(&mut self) {
        self.debris = Default::default();
        self.gate_bends = vec![[[GateBend::default(); 2]; 2]; gates().len()];
        self.gate_previous.fill(None);
        self.gate_reactions.fill((0., 0.));
        self.gate_time = None;
        self.gate_course = crate::course::active();
        self.gate_ski = ski();
    }

    pub fn gate_reaction(&self, id: u8) -> (f32, f32) {
        self.gate_reactions
            .get(id as usize)
            .copied()
            .unwrap_or_default()
    }

    pub fn gates(&mut self, riders: &[(u8, Rider)], t: f32) {
        if self.gate_course != crate::course::active()
            || self.gate_ski != ski()
            || self.gate_bends.len() != gates().len()
        {
            self.reset_gates();
        }
        let slalom = crate::course::slalom();
        let dt = self.gate_time.map_or(0., |prev| (t - prev).clamp(0., 0.15));
        self.gate_time = Some(t);
        for reaction in &mut self.gate_reactions {
            reaction.1 *= (-9. * dt).exp();
            if reaction.1 < 0.002 {
                *reaction = (0., 0.);
            }
        }
        if ski() && self.scene.lens.y == 0. {
            for &(id, rider) in riders {
                let slot = id as usize;
                if slot >= self.gate_previous.len() {
                    continue;
                }
                let previous = self.gate_previous[slot]
                    .filter(|p| rider.s >= p.s && rider.s - p.s < 80. && rider.time >= p.time);
                self.gate_previous[slot] = Some(rider);
                let Some(previous) = previous else {
                    continue;
                };
                // Im Slalom erreicht der vorgestreckte Handschutz die Stange zuerst.
                let lead = if crate::course::slalom() {
                    crate::slalom::HAND_LEAD
                } else {
                    0.42
                };
                for (idx, gate) in gates().iter().enumerate() {
                    if previous.s > gate.s - lead {
                        continue;
                    }
                    for (side_index, side) in [-1., 1.].into_iter().enumerate() {
                        // Bei einer Vertikale trifft jede Stange zu einer eigenen Zeit.
                        let base = crate::slalom::post(gate, side);
                        let hit_s = base.s - lead;
                        if previous.s > hit_s || rider.s <= hit_s {
                            continue;
                        }
                        let u = (hit_s - previous.s) / (rider.s - previous.s);
                        let contact_rider = rider.at_fraction(&previous, u);
                        for (pole, &offset) in gate_offsets().iter().enumerate() {
                            let post = Gate {
                                half: base.half + offset,
                                ..base
                            };
                            let hit = ski_gate_contact(&contact_rider, &post, side);
                            if hit.strength <= 0. {
                                continue;
                            }
                            let bend = &mut self.gate_bends[idx][side_index][pole];
                            let across =
                                rider.vx / rider.speed.max(5.) - hit.lateral.signum() * 0.19;
                            let direction = vec2(1., across).normalize();
                            if slalom {
                                let (angle, velocity) = crate::slalom::pole::impulse(
                                    hit.height,
                                    hit.strength,
                                    contact_rider.speed,
                                );
                                bend.angle += direction * angle;
                                bend.velocity += direction * velocity;
                            } else {
                                let leverage = (0.79 + 0.29 * hit.height).clamp(0.8, 1.3);
                                let force = hit.strength
                                    * leverage
                                    * (7.5 + rider.speed.clamp(0., 48.) * 0.16);
                                bend.velocity += direction * force;
                                bend.angle += direction * (0.055 * hit.strength);
                                // Der Stoff zieht die zweite Stange leicht mit.
                                self.gate_bends[idx][side_index][1 - pole].velocity +=
                                    direction * force * 0.11;
                            }
                            if hit.strength > self.gate_reactions[slot].1 {
                                self.gate_reactions[slot] = (side, hit.strength);
                            }
                        }
                    }
                }
            }
        } else {
            self.gate_previous.fill(None);
        }
        let steps = (dt / crate::slalom::pole::STEP).ceil().max(1.) as usize;
        let step = dt / steps as f32;
        for _ in 0..steps {
            for gate in &mut self.gate_bends {
                for pair in gate {
                    let difference = pair[1].angle - pair[0].angle;
                    for (pole, bend) in pair.iter_mut().enumerate() {
                        if slalom {
                            // Im Slalom gibt es pro Seite nur eine freie Stange.
                            if pole != 0
                                || (bend.angle == glam::Vec2::ZERO
                                    && bend.velocity == glam::Vec2::ZERO)
                            {
                                continue;
                            }
                            crate::slalom::pole::advance(&mut bend.angle, &mut bend.velocity, step);
                        } else {
                            let tension = difference * if pole == 0 { 5. } else { -5. };
                            bend.velocity +=
                                (-bend.angle * 112. - bend.velocity * 5.7 + tension) * step;
                            bend.angle += bend.velocity * step;
                            if bend.angle.length() > 1.4 {
                                bend.angle = bend.angle.normalize() * 1.4;
                                bend.velocity *= 0.65;
                            }
                        }
                        if bend.angle.length_squared() + bend.velocity.length_squared() < 0.000001 {
                            *bend = GateBend::default();
                        }
                    }
                }
            }
        }
        // Auch Rodeln benutzt die unveränderte Ruhegeometrie aus diesem Zeichenpfad.
        for (idx, gate) in gates().iter().enumerate() {
            if (self.s - 100. ..self.s + 380.).contains(&gate.s) {
                let highlighted = self.scene.slalom_guide.y == gate.s;
                moving_gate(
                    &mut self.mesh,
                    gate,
                    idx,
                    &self.gate_bends[idx],
                    t,
                    highlighted,
                );
            }
        }
    }

    pub(crate) fn helmet_available(
        track: crate::course::Track,
        sport: crate::sport::Sport,
    ) -> bool {
        sport == crate::sport::Sport::Schi || track == crate::course::Track::Streif
    }

    pub fn camera(&mut self, r: &Rider, t: f32, aspect: f32, camera: Camera) {
        self.preview_angle = if let Camera::Outfit { angle, .. } | Camera::Workshop(angle) = camera
        {
            Some(angle)
        } else {
            None
        };
        let menu = matches!(
            camera,
            Camera::Rider | Camera::Sled | Camera::Workshop(_) | Camera::Outfit { .. }
        );
        let near = matches!(camera, Camera::Race { near: true });
        let racing = matches!(camera, Camera::Race { .. } | Camera::Helmet(_));
        let slalom = crate::course::slalom();
        let can_helmet = racing
            && !r.out()
            && Self::helmet_available(crate::course::active(), crate::sport::active());
        self.helmet_id = match camera {
            Camera::Helmet(id) if can_helmet => Some(id),
            _ => None,
        };
        let helmet = self.helmet_id.is_some();
        // Im Slalom bleibt die Außenkamera auf den kurzen Torabstand
        // abgestimmt. Den Helmfilter beim Umschalten weiterlaufen lassen.
        let follow = can_helmet && !slalom;
        if can_helmet {
            self.motion.update(r);
        } else {
            self.motion = Default::default();
        }
        // Die Planai erreicht schon bei rund 50 km/h das Renntempo der kurzen Schwünge.
        // Erst nach dem Starthaus vorziehen, damit die Startuhr im Bild bleibt.
        let pace = if racing {
            let speed_band = if slalom {
                blend(3., 15.5, r.speed)
            } else {
                blend(5., 40., r.speed)
            };
            speed_band
                * blend(4., 13., r.s)
                * if r.out() {
                    1. - blend(0., 0.17, r.fall_progress())
                } else {
                    1.
                }
        } else {
            0.
        };
        let podium = match camera {
            Camera::Podium(id) => Some(id),
            Camera::Awards(_) => Some(0),
            _ => None,
        };
        self.mesh.v.clear();
        self.mesh.i.clear();
        self.mesh.translucent.clear();
        let s = if let Camera::Flyover(seconds) = camera {
            crate::course::info().preview - 43. + 10. * (seconds * 0.36).sin()
        } else if (nationale() || crate::tour::active().is_some())
            && matches!(camera, Camera::Awards(_))
        {
            // Im steilen Zielhang steht sonst die Podestkamera unter der Piste.
            length() + 12.
        } else if podium.is_some() {
            length() + 1.6
        } else if menu {
            crate::course::info().menu
        } else {
            r.s
        };
        self.s = s;
        let base = track(
            s,
            if matches!(camera, Camera::Flyover(_))
                || menu
                || podium.is_some()
                || matches!(camera, Camera::Start(_))
            {
                0.
            } else {
                r.x
            },
        );
        let (eye, look, up, fov) = if helmet {
            self.motion.helmet(r, base)
        } else if let Camera::Flyover(seconds) = camera {
            let dir = Quat::from_rotation_y(frame(s).angle);
            let point = track(crate::course::info().preview, 0.);
            let center = base + dir * (point - base);
            let eye = base
                + vec3(
                    if kandahar() {
                        10.
                    } else if stelvio() {
                        13.
                    } else if saslong() {
                        17.
                    } else {
                        7.
                    } + 5. * (seconds * 0.36).cos(),
                    if kandahar() {
                        7.
                    } else if stelvio() {
                        12.
                    } else if saslong() {
                        12.1
                    } else if wengen()
                        || corviglia()
                        || nationale()
                        || crate::tour::active().is_some()
                    {
                        8.2
                    } else {
                        21.
                    },
                    4.,
                );
            let gaze = center
                + vec3(
                    -12.2,
                    if kandahar() {
                        6.65
                    } else if stelvio() {
                        8.6
                    } else if saslong() {
                        3.9
                    } else if wengen()
                        || corviglia()
                        || nationale()
                        || crate::tour::active().is_some()
                    {
                        3.45
                    } else {
                        0.
                    },
                    0.,
                );
            (eye, gaze, Vec3::Y, 47.)
        } else if let Camera::Start(progress) = camera {
            let width = (1.7778 / aspect).max(1.);
            // Leichte Fahrt von der Talseite an die einzelne Startlinie.
            let eye = base
                + vec3(
                    1.35 - progress * 0.53,
                    0.59 + progress * 0.07,
                    -(9.54 - progress * 0.58) * width,
                );
            (eye, base + Vec3::Y * (1.97 - 0.07 * progress), Vec3::Y, 37.)
        } else if matches!(camera, Camera::Awards(_)) {
            let x = -2.32 * (aspect / 1.7778).max(1.);
            // Platz für die Einblendung über dem Weltcupsieger lassen.
            let (distance, focus) = if nationale() || crate::tour::active().is_some() {
                (8.85, 1.58)
            } else {
                (8.24, 0.99)
            };
            let d = distance * (1.7778 / aspect).max(1.);
            (
                base + vec3(x, 2.1, d),
                base + vec3(x, focus, 0.),
                Vec3::Y,
                37.,
            )
        } else if podium.is_some() {
            let v = if ski() {
                vec3(0., 1.62, 3.55)
            } else {
                vec3(0., 1.23, 2.88)
            };
            (
                base + v,
                base + v + vec3(-0.334 * aspect / 1.7778, -0.21, -1.),
                Vec3::Y,
                43.,
            )
        } else if let Camera::Outfit { zoom, .. } = camera {
            let width = (1.7778 / aspect).max(1.);
            let (distance, focus, height) = if ski() && zoom {
                (1.43, 1.43, 0.14)
            } else if ski() {
                (3.43, 0.865, 0.49)
            } else if zoom {
                (1.38, 0.863, 0.20)
            } else {
                (2.62, 0.605, 0.40)
            };
            let eye = base + vec3(0., focus + height * width, distance * width);
            let dir = vec3(-0.291 * aspect / 1.7778, -height / distance, -1.);
            (eye, eye + dir, Vec3::Y, 40.)
        } else if let Camera::Workshop(angle) = camera {
            // Der Bug und die Zugleine ragen weiter vor als das Heck.
            let slope = frame(s);
            let pitch = slope.grade.atan();
            let plane = Quat::from_rotation_x(pitch)
                * Quat::from_rotation_z((slope.bank * pitch.cos()).atan());
            let center = base
                + plane
                    * Quat::from_rotation_y(angle)
                    * if ski() {
                        vec3(0., 0.07, -0.146)
                    } else {
                        vec3(0., 0.19, -0.18)
                    };
            let width = (1.7778 / aspect).max(1.);
            let eye = center
                + plane
                    * if ski() {
                        vec3(0., 2.66, 3.83)
                    } else {
                        vec3(0., 1.44, 3.54)
                    }
                    * width;
            (eye, center, plane * Vec3::Y, 36.)
        } else if camera == Camera::Rider {
            let narrow = (1.7778 / aspect).max(1.);
            let v = vec3(
                0.074 * (t * 0.18).sin(),
                (if ski() { 1.52 } else { 1.09 } + 0.021 * (t * 0.34).cos()) * narrow,
                if ski() { 3.84 } else { 2.86 } * narrow,
            );
            let dir = vec3(-0.334 * aspect / 1.7778, -0.177, -1.);
            (base + v, base + v + dir, Vec3::Y, 40.)
        } else if menu {
            let narrow = (1.7778 / aspect).max(1.);
            let v = vec3(
                0.035 * (t * 0.18).sin(),
                (1.24 + 0.024 * (t * 0.26).sin()) * narrow,
                2.77 * narrow,
            );
            let dir = vec3(-0.267 * aspect / 1.7778, -0.256, -1.);
            (base + v, base + v + dir, Vec3::Y, 46.)
        } else {
            let fall = if r.fall != 0 {
                blend(0., 0.17, r.fall_progress())
            } else {
                0.
            };
            let cam_back = if near {
                2.03 + fall * 1.95
            } else {
                3.19 + fall * 0.79
            };
            let cam_back = cam_back + if ski() { 0.79 * (1. - fall) } else { 0. };
            let height = if near {
                1.29 + fall * 1.06
            } else {
                1.74 + fall * 0.61
            };
            let height = height
                + if ski() {
                    (0.56 - 0.19 * r.tuck) * (1. - fall)
                } else {
                    0.
                };
            let height = height
                + if slalom && !near {
                    0.52 * (1. - fall)
                } else {
                    0.
                };
            let cam_back = cam_back
                + if slalom && !near {
                    0.6 * (1. - fall)
                } else {
                    0.
                };
            // Bei größerem Bildwinkel näher an die Ski rücken. Der Fahrer behält
            // seine Größe, während der Schnee schneller durchs Blickfeld läuft.
            let push = pace
                * if slalom {
                    1.
                } else if follow {
                    0.28
                } else {
                    0.66
                };
            let cam_back = cam_back * (1. - push * if near { 0.155 } else { 0.228 });
            let height = height * (1. - push * if near { 0.104 } else { 0.195 });
            let ahead = 8. + r.speed * 0.23;
            let f = frame(s);
            let dir = frame(s + ahead * 0.42);
            let grade = if saslong() || stelvio() || kandahar() {
                // Über den Wellen und in der Flugphase dämpft der weitere Blick die Nickbewegung.
                let a = frame(s - 9.).p;
                let b = frame(s + 15.).p;
                0.22 * f.grade + 0.78 * (b.y - a.y) / (b.x - a.x).hypot(b.z - a.z)
            } else {
                frame(s + ahead * 0.28).grade * 0.43 + f.grade * 0.57
            };
            let turn =
                (dir.angle - f.angle) * 0.77 + if slalom { -r.x * 0.024 } else { r.lean * 0.052 };
            let pitch = grade.atan();
            // An der Kante kurz die Blickachse halten. Der Fahrer bleibt im Bild.
            let weight = if follow { blend(10., 32., s) } else { 0. };
            let pitch = pitch + weight * 0.59 * (self.motion.pitch - pitch).clamp(-0.26, 0.26);
            let back = vec3(0., -pitch.sin(), pitch.cos());
            let vertical = vec3(0., pitch.cos(), pitch.sin());
            let bounce = if follow && ski() {
                0.
            } else {
                let vibration =
                    r.impact * 0.056 * (t * 54.).sin() + 0.0036 * r.speed.min(1.) * (s * 1.7).sin();
                vibration * (1. - weight) - self.motion.compression * weight * 0.95
            };
            let eye = base
                + back * cam_back
                + vertical * (height + bounce)
                + Vec3::Y * r.air * (0.89 + 0.09 * weight);
            // Bei vollem Lenkeinschlag im Starthaus darf der Blickpunkt
            // nicht hinter die Bande oder durch die Zeitnahmekabine wandern.
            let room = crate::start::clearance(s - cam_back);
            let bias = r.x.clamp(-room, room) - r.x;
            let eye = eye + Vec3::X * bias;
            // Am Start schwenkt die Außenkamera leicht zur Mitte der Piste.
            let start_blend = ((96. - s) / 53.).clamp(0., 1.);
            let pan = if near || slalom {
                0.
            } else {
                (-r.x * 0.085).clamp(-0.19, 0.19)
                    * start_blend
                    * start_blend
                    * (3. - 2. * start_blend)
            };
            let toward = -back
                - vertical
                    * (if ski() {
                        if near {
                            0.215
                        } else {
                            0.203
                        }
                    } else if near {
                        0.132
                    } else {
                        0.165
                    } + r.air * (0.021 - 0.017 * weight)
                        - push * if ski() { 0.045 } else { 0.022 })
                + Vec3::X * (turn + pan - bias / cam_back);
            // Beim Stillstand beide Körper im Bild behalten.
            let toward = toward.lerp(
                -back - vertical * 0.42 - Vec3::X * r.fall.signum() as f32 * 0.13,
                fall,
            );
            let fov = (if near { 61. } else { 54. }
                + r.speed * 0.21
                + push * if near { 9. } else { 12. })
            .min(77.);
            let (eye, toward, fov) = crate::start::chase(s, near, base, eye, toward, fov);
            let up = if follow {
                vec3(0.30 * self.motion.roll * weight, 1., 0.)
            } else {
                vec3(-r.lean * if slalom { 0.012 } else { 0.048 }, 1., 0.)
            };
            (eye, eye + toward, up, fov)
        };
        let original = (eye, look, up, fov);
        let (eye, look, up, fov) = if let Some(run) = self.runout.filter(|_| racing && !r.out()) {
            run.camera(base, helmet, near, original)
        } else {
            original
        };
        // Auch am Steilhang bleibt die Vorschaukamera über dem Schnee.
        let (eye, look) = if crate::tour::active().is_some()
            && (matches!(
                camera,
                Camera::Rider | Camera::Sled | Camera::Outfit { .. } | Camera::Podium(_)
            )) {
            let back = eye.z - base.z;
            let uphill = back * (1. + frame(s).grade.powi(2)).sqrt();
            let floor = frame(s - uphill).p.y;
            let lift = (floor + 0.58 - eye.y).max(0.);
            let raised = eye + Vec3::Y * lift;
            (
                raised,
                raised + (look - eye) - Vec3::Y * (lift / back.max(1.)),
            )
        } else {
            (eye, look)
        };
        let facing = Quat::from_rotation_y(-frame(s).angle);
        let (eye, look, up) = (
            base + facing * (eye - base),
            base + facing * (look - base),
            facing * up,
        );
        // Kamerarelative Projektion hält auch am Ziel millimetergroße Details stabil.
        // Reverse-Z: Die Nahgrenze liegt bei 1, der Himmel bei 0. So
        // behalten auch überlagerte Bergrücken im Float-Puffer ihre Tiefe.
        let fisheye = fisheye::lens(r.speed, pace, aspect, slalom, helmet);
        let mut proj = Mat4::perspective_infinite_reverse_rh(
            fov.to_radians(),
            aspect,
            // Beim Aufrichten aus der Hocke kommen die Griffe dicht ans Visier.
            if helmet && ski() && slalom {
                // Im Slalom bleibt der Blick mittiger, der Ärmel kommt näher.
                0.045
            } else if helmet && ski() {
                0.06
            } else if helmet {
                0.14
            } else {
                0.20
            },
        );
        // Die zusätzliche Sicht kommt aus der 3D-Szene. Die Bildmitte wird
        // in film.wgsl mit genau denselben Faktoren zurückgerechnet.
        proj.x_axis.x *= 1. - fisheye.x;
        proj.y_axis.y *= 1. - fisheye.y;
        // In der Werkstatt das Modell ohne Weitwinkelverzerrung neben dem Menü zeigen.
        let proj = if matches!(camera, Camera::Workshop(_)) {
            Mat4::from_translation(vec3(0.5, if ski() { 0.135 } else { 0.065 }, 0.)) * proj
        } else if camera == Camera::Wreck {
            Mat4::from_translation(vec3(0.51, 0.04, 0.)) * proj
        } else {
            proj
        };
        let sky_view = Mat4::look_at_rh(Vec3::ZERO, look - eye, up);
        // Zurückgelegter Weg während der virtuellen Belichtung, unabhängig von den FPS.
        let shutter = if pace > 0. && (!r.done() || self.runout.is_some()) && !r.out() {
            let f = frame(s);
            let down = (f.forward() + Vec3::Y * f.grade).normalize();
            let velocity = down * r.speed + f.right() * r.vx + Vec3::Y * r.vy;
            let exposure = if helmet {
                0.0068
            } else if slalom {
                0.028
            } else if follow {
                0.009
            } else {
                0.015
            };
            (velocity * exposure).extend(if helmet { pace * 0.66 } else { pace })
        } else {
            Vec4::ZERO
        };
        let weather = crate::weather::active().weather;
        let surface = match camera {
            Camera::Flyover(seconds) if weather == crate::weather::Weather::Alpine => {
                weather.at(crate::weather::Weather::preview_distance(seconds))
            }
            _ => weather.at(s),
        };
        let sun = sun_direction(weather, surface);
        let light = |point: Vec3, radius: f32, span: f32, pixels: f32| {
            let mat = Mat4::orthographic_rh(-radius, radius, -radius, radius, 0.1, span * 2.)
                * Mat4::look_at_rh(point + sun * span, point, Vec3::Y);
            let pos = mat.transform_point3(Vec3::ZERO) * pixels * 0.5;
            let offset = (pos.round() - pos) * 2. / pixels;
            Mat4::from_translation(vec3(offset.x, offset.y, 0.)) * mat
        };
        self.scene = Scene {
            vp: proj * sky_view,
            inv: (proj * sky_view).inverse(),
            light: light(track(s + 30., 0.), 61., 134., 3072.),
            close_light: light(base, 5.6, 28., 1536.),
            eye: eye.extend(t),
            shutter,
            sun: sun.extend(crate::course::active() as u8 as f32),
            lens: Vec4::new(
                if menu || podium.is_some() {
                    0.
                } else {
                    r.speed
                },
                if menu {
                    1.
                } else if podium.is_some() {
                    2.
                } else {
                    0.
                },
                aspect,
                0.,
            ),
            sleds: [Vec4::splat(1e4); 8],
            weather: Vec4::new(surface.frost, surface.fresh, surface.fog, surface.snow),
            fisheye,
            slalom_guide: Vec4::ZERO,
            piste: Vec4::new(
                r.x,
                s,
                half_width(s),
                if crate::course::slalom() {
                    crate::course::second_run() as u8 as f32
                } else {
                    -length()
                },
            ),
            wind: flags::wind(t).extend(0.),
            jumps: if slalom {
                Vec4::new(length(), 0., 0., 0.)
            } else {
                Vec4::from_array(crate::course::jump_marks())
            },
            daylight: Vec4::new(
                surface.sun,
                surface.night as u8 as f32,
                (weather != crate::weather::Weather::Original) as u8 as f32,
                if !ski() { -1. } else { slalom as u8 as f32 },
            ),
            lamps: if surface.night {
                let mut lamps = crate::stelvio::lighting(s, eye, &mut self.mesh);
                // Zu Beginn liegt der erste Mastplatz oberhalb der Piste.
                // -1 steht für die kurze Lichtleiste statt eines Flutlichtmasts.
                if s < 32. && lamps[0] == Vec4::ZERO {
                    let gate = frame(0.);
                    lamps[0] = (gate.p + Vec3::Y * 2.76 + gate.forward() * 0.16).extend(-1.);
                }
                lamps
            } else {
                [Vec4::ZERO; 12]
            },
        };
        if kandahar() {
            crate::kandahar::cableway(
                &mut self.mesh,
                s,
                if menu || matches!(camera, Camera::Flyover(_)) {
                    t
                } else {
                    r.time
                },
            );
        }
        if nationale() || crate::course::active() == crate::course::Track::Kvitfjell {
            let express = if nationale() {
                crate::nationale::express
            } else {
                crate::kvitfjell::express
            };
            express(
                &mut self.mesh,
                s,
                if menu || matches!(camera, Camera::Flyover(_)) {
                    t
                } else {
                    r.time
                },
            );
        }
        if corviglia() {
            crate::corviglia::balloons(&mut self.mesh, s, t);
        }
        if wengen() {
            crate::wengen::train(
                &mut self.mesh,
                s,
                if menu || matches!(camera, Camera::Flyover(_)) {
                    t
                } else {
                    r.time
                },
            );
        }
        let on_course = racing
            || matches!(
                camera,
                Camera::Flyover(_) | Camera::Start(_) | Camera::Wreck
            );
        broadcast::draw(&mut self.mesh, s, t, if racing { r.x } else { 0. });
        if ski() && on_course {
            supporters::draw(&mut self.mesh, s, t);
            spindrift::draw(&mut self.mesh, s, t, surface);
        }
        if racing && ski() && !slalom {
            self.debris.draw(&mut self.mesh, r);
        }
        // Auch die Rauchfahnen der Hütten folgen dem Wind der Strecke.
        let wind = self.scene.wind.truncate();
        for (variant, (a, side)) in crate::course::info().huts.iter().copied().enumerate() {
            if !(s - 6. ..s + 168.).contains(&a) {
                continue;
            }
            let origin = terrace(a, side)
                + Quat::from_rotation_y(-frame(a).angle) * crate::huette::chimney(side, variant);
            for j in 0..18 {
                let phase = j as f32 / 18.;
                let u = (phase + t * 0.117).fract();
                let spread = u * u;
                let drift = wind * (6.7 * spread + u * (8. * u - t).sin())
                    + Vec3::Y * (5.9 * u)
                    + wind.cross(Vec3::Y) * (0.68 * u * (u * 11. + t).cos());
                let size = 0.43 + 2.61 * u;
                self.mesh.mist(
                    origin + drift,
                    vec2(size, size * 1.13),
                    vec3(0.891, 0.918, 0.951),
                    0.155 * (1. - u).powi(2) * (u * 12.).min(1.),
                    phase * 84.,
                );
            }
        }
        // Im Gegenlicht treiben kleine Eiskristalle durch die Schneise.
        // Feste Weltpositionen vermeiden eine an der Kamera klebende Partikelebene.
        let snowfall = surface.snow;
        let heavy = weather != crate::weather::Weather::Original && snowfall > 0.;
        let particles = if heavy {
            188 + (2050. * snowfall) as i32
        } else if snowfall > 0. {
            1050
        } else {
            188
        };
        // Bei Startfreigabe geht der Countdown stetig in die Fahrzeit über.
        // So bleiben die Flocken auch beim Kamerawechsel in Bewegung.
        let snow_time = match self.start_countdown {
            Some(remaining) if heavy => -remaining,
            _ if heavy && racing => r.time,
            _ => t,
        };
        for j in 0..particles {
            let t = snow_time;
            let hash = |k: i32| {
                ((j * 31 + k * 6703) as f32 * 3.897)
                    .sin()
                    .mul_add(4132.5, 1197.5)
                    .rem_euclid(1.)
            };
            let ahead = (hash(0) * 36. - s - 1.6).rem_euclid(36.) - 1.6;
            let x = (hash(1) * 23.
                + t * (0.39 + snowfall * if heavy { 1.46 } else { 0.84 })
                + 0.31 * (t * 0.79 + hash(0) * 7.).sin())
            .rem_euclid(23.)
                - 11.5;
            let z = (hash(2) * 6.
                - t * (0.16 + 0.14 * hash(4) + snowfall * (0.64 + 0.62 * hash(1))))
            .rem_euclid(6.);
            let pos = track(s + ahead, x) + Vec3::Y * z;
            let size = 0.006 + 0.013 * hash(3) + snowfall * if heavy { 0.038 } else { 0.024 };
            let alpha = 0.24 + 0.56 * (t * 1.65 + hash(5) * std::f32::consts::TAU).sin().powi(8);
            let fade =
                ((pos - eye).length() - 1.6).clamp(0., 1.) * (z * 2.).min(1.) * (6. - z).min(1.);
            self.mesh.mist(
                pos,
                vec2(size, size * (1.06 + 0.52 * snowfall)),
                vec3(1.46, 1.39, 1.28),
                alpha
                    * fade
                    * if snowfall > 0. {
                        0.42 + 1.23 * snowfall
                    } else {
                        1.
                    },
                hash(3) * 10.,
            );
        }
        if let Camera::Awards(winners) = camera {
            self.celebrate(winners, base, facing, t);
        } else if let Some(id) = podium {
            self.model(
                &Rider {
                    s,
                    ..Default::default()
                },
                id,
                t,
                true,
                true,
                false,
            );
        } else if menu {
            self.model(
                &Rider {
                    s,
                    ..Default::default()
                },
                0,
                t,
                true,
                !matches!(camera, Camera::Sled | Camera::Workshop(_)),
                false,
            );
        }
    }
    fn place_model(
        &mut self,
        model: rodel::Model,
        pos: Vec3,
        rot: glam::Mat3,
        ghost: bool,
        helmet: bool,
    ) {
        let off = self.mesh.v.len() as u32;
        self.mesh.v.extend(model.vertices.iter().map(|v| Vertex {
            p: pos + rot * Vec3::from(v.pos),
            n: rot * Vec3::from(v.normal),
            col: [v.color[0], v.color[1], v.color[2], v.shine],
            uv: v.uv.into(),
            kind: if ghost {
                GHOST
            } else if helmet && v.upper_body {
                // In der Schattenkarte bleibt der Fahrer vollständig erhalten.
                46.
            } else {
                20. + v.material as f32
            },
        }));
        self.mesh.i.extend(model.indices.iter().map(|i| i + off));
        self.scratch = model;
    }
    fn celebrate(&mut self, winners: [(u8, usize); 3], base: Vec3, facing: Quat, t: f32) {
        let base = base + Vec3::Y * 0.245;
        let xs = if winners[2].0 == u8::MAX {
            [0.71, -0.71, 0.]
        } else {
            [0., -1.42, 1.42]
        };
        let heights = [0.89, 0.62, 0.42];
        let axis = |v: Vec3| facing * v;
        let world = |x, y, z| base + axis(vec3(x, y, z));
        let m = &mut self.mesh;
        for (i, &(id, rank)) in winners.iter().enumerate() {
            if id == u8::MAX {
                continue;
            }
            let x = xs[i];
            let h = heights[rank];
            let color = [0xffb932, 0xadc7d9, 0xc37840][rank];
            for (height, depth, col) in [
                ((h - 0.61) * 0.5, h + 0.31, 0x0b2540),
                (h - 0.107, 0.086, color),
                (h - 0.032, 0.064, 0xe2edff),
            ] {
                m.prism(
                    world(x, height, 0.),
                    axis(Vec3::X * 1.41),
                    Vec3::Y * depth,
                    axis(Vec3::Z * 1.65),
                    rgb(col),
                );
            }
            // Rangnummern an der Vorderseite des Podests.
            for (j, (u, v, wide)) in [
                (0., 1., true),
                (1., 0.5, false),
                (1., -0.5, false),
                (0., -1., true),
                (-1., -0.5, false),
                (-1., 0.5, false),
                (0., 0., true),
            ]
            .into_iter()
            .enumerate()
            {
                if [0b0000110, 0b1011011, 0b1001111][rank] & (1 << j) == 0 {
                    continue;
                }
                let scale = (h - 0.2_f32).min(0.35);
                m.prism(
                    world(
                        x + (u - if rank == 0 { 1. } else { 0. }) * scale * 0.25,
                        (h - 0.14) * 0.5 + scale * 0.5 * v,
                        0.83,
                    ),
                    axis(Vec3::X * scale * if wide { 0.6 } else { 0.125 }),
                    Vec3::Y * scale * if wide { 0.11 } else { 0.53 },
                    axis(Vec3::Z * 0.016),
                    rgb(color),
                );
            }
        }
        // Leicht taumelnde Papierstreifen im Zielraum.
        for j in 0..235 {
            let seed = j as f32;
            let h = (seed * 1.7681 - t * (0.63 + 0.16 * (seed * 5.22).sin())).rem_euclid(5.);
            let x = (seed * 2.236).rem_euclid(6.7) - 3.35 + 0.29 * (t * 2. + seed).cos();
            let z = (seed * 0.932).rem_euclid(3.1) - 2.15;
            let twist = Quat::from_euler(
                glam::EulerRot::XYZ,
                seed + t * 4.2,
                seed * 6.7 + t,
                seed * 2.8 + t * 1.7,
            );
            let u = axis(twist * Vec3::X * 0.015);
            let v = axis(twist * Vec3::Y * 0.032);
            let p = world(x, h, z);
            m.face(
                [p - u - v, p + u - v, p + u + v, p - u + v],
                rgb([0xffb52b, 0xf94815, 0x43c6ff, 0xffdd66][j % 4]),
                0.,
            );
        }
        for (i, &(id, rank)) in winners.iter().enumerate() {
            if id == u8::MAX {
                continue;
            }
            let pos = world(xs[i], heights[rank] + 0.008, 0.);
            let rot = glam::Mat3::from_quat(
                facing * Quat::from_rotation_y(std::f32::consts::PI + [0.24, 0.47, -0.23][i]),
            );
            let model = if ski() {
                schi::build(
                    std::mem::take(&mut self.scratch),
                    self.kits[id as usize],
                    id,
                    self.looks[id as usize],
                    &Rider::default(),
                    t,
                    true,
                    Part::Awards,
                    None,
                    (0., 0.),
                )
            } else {
                rodel::build(
                    std::mem::take(&mut self.scratch),
                    self.kits[id as usize],
                    id,
                    self.looks[id as usize],
                    0.,
                    0.,
                    0.,
                    t + i as f32 * 1.7,
                    0.,
                    true,
                    true,
                )
            };
            self.place_model(model, pos, rot, false, false);
            self.scene.sleds[id as usize] = pos.extend(0.);
        }
    }
    fn crash(&mut self, r: &Rider, id: u8, detailed: bool, ghost: bool) {
        let t = r.fall_progress();
        let side = r.fall.signum() as f32;
        let elapsed = t * (FALL_STEPS - 1) as f32 * STEP;
        let ease = |a, b| blend(a, b, elapsed);
        let release = 1. - (1. - (elapsed / 0.85).min(1.)).powi(2);
        let hop = |seconds: f32, launch: f32| (seconds * (launch - 4.905 * seconds)).max(0.);
        for piece in if ski() { -3..=1 } else { 0..=1 } {
            let body = piece == 1;
            let start = std::mem::take(&mut self.scratch);
            let look = self.looks[id as usize];
            let (model, rot, pivot, x, z, height) = if body {
                let m = if ski() {
                    schi::build(
                        start,
                        r.kit,
                        id,
                        look,
                        r,
                        elapsed,
                        detailed,
                        Part::Falling,
                        None,
                        (0., 0.),
                    )
                } else {
                    rodel::detached(start, id, look, r, elapsed, detailed)
                };
                // Zuerst über die äußere Schulter kippen, dann seitlich abrollen.
                let shoulder = ease(0., 0.39);
                let roll = 1.36 * shoulder + 3.46 * ease(0.39, 0.94) + 1.62 * ease(0.87, 1.42)
                    - 0.16 * ease(1.39, 1.91);
                let tilt =
                    1.22 * ease(0., 0.50) + 0.48 * ease(0.44, 0.83) - 0.15 * ease(0.83, 1.48);
                let yaw = side * (0.62 * release + 0.69 * ease(0.42, 1.83));
                let rot = Quat::from_rotation_y(yaw)
                    * Quat::from_rotation_x(tilt)
                    * Quat::from_rotation_y(-side * roll);
                let lift = hop(elapsed - 0.626, 1.21) + hop(elapsed - 0.873, 0.56);
                (
                    m,
                    rot,
                    if ski() {
                        vec3(0., 0.76, 0.12)
                    } else {
                        vec3(0., 0.47, 0.06)
                    },
                    -side * (1.22 * release + 0.35 * ease(0.61, 1.78)),
                    1.28 * release + 0.38 * ease(0.74, 2.32),
                    lift,
                )
            } else if ski() {
                let sign = if piece % 2 != 0 { -1. } else { 1. };
                let pole = piece <= -2;
                let part = if pole {
                    Part::Pole(sign)
                } else {
                    Part::Loose(sign)
                };
                let m = schi::build(
                    start,
                    r.kit,
                    id,
                    look,
                    r,
                    elapsed,
                    detailed,
                    part,
                    None,
                    (0., 0.),
                );
                let spin = 1.
                    - (1. - (elapsed / (if pole { 0.97 } else { 1.32 } + 0.22 * sign)).min(1.))
                        .powi(2);
                let rot = Quat::from_euler(
                    glam::EulerRot::YXZ,
                    sign * spin * (if pole { 7.3 } else { 3.74 } + side * sign * 1.28),
                    -0.76 * (std::f32::consts::TAU * spin).sin(),
                    sign * spin * (std::f32::consts::TAU + 0.18),
                );
                if pole {
                    (
                        m,
                        rot,
                        Vec3::ZERO,
                        sign * (0.39 + 1.79 * release),
                        release * (0.71 + 0.45 * sign),
                        0.87 * (1. - ease(0., 0.56)) + hop(elapsed, 2.38),
                    )
                } else {
                    (
                        m,
                        rot,
                        Vec3::ZERO,
                        0.18 * sign + (side * 0.68 + 0.95 * sign) * release,
                        -release * (1.71 + 0.67 * sign),
                        hop(elapsed, 2.8 + 0.47 * sign) + hop(elapsed - 0.62, 1.12),
                    )
                }
            } else {
                let m = rodel::build(
                    start, r.kit, id, look, 0., 0., 0., elapsed, 0., detailed, false,
                );
                let spin = 1. - (1. - (elapsed / 1.53).min(1.)).powi(2);
                let rot = Quat::from_euler(
                    glam::EulerRot::YXZ,
                    side * (3.92 * spin + 0.41 * ease(1., 2.15)),
                    -0.62 * (std::f32::consts::TAU * spin).sin(),
                    -side * (3.4 * spin - 0.26 * ease(1.17, 1.95)),
                );
                (
                    m,
                    rot,
                    vec3(0., 0.18, -0.1),
                    0.22 * side * release,
                    -0.48 * release,
                    hop(elapsed, 2.77) + hop(elapsed - 0.565, 1.3),
                )
            };
            // Auflage aus der gedrehten Geometrie, auch beim Überschlag.
            let up = rot.conjugate() * Vec3::Y;
            let low = model
                .vertices
                .iter()
                .map(|v| Vec3::from(v.pos).dot(up))
                .fold(f32::INFINITY, f32::min);
            let dist = r.s + z;
            let f = frame(dist);
            let incline = f.grade.atan();
            let slope = Quat::from_rotation_y(-f.angle)
                * Quat::from_rotation_x(incline)
                * Quat::from_rotation_z((f.bank * incline.cos()).atan());
            let mut offset = pivot - rot * pivot;
            let airborne = offset.y + hop(elapsed, 2.52) - 0.34 * ease(0.35, 0.64);
            offset.y = 0.006
                + if body {
                    airborne.max(-low) + height
                } else {
                    height - low
                };
            let edge = half_width(dist) - 0.58;
            let lane = (r.x + x).clamp(-edge, edge);
            let pos = track(dist, lane) + slope * offset;
            if body && elapsed > 0.46 && elapsed < 1.73 {
                // Beim Schulterkontakt eine kurze Wolke, danach eine flache Schneefahne.
                let surface = crate::weather::active().weather.at(dist);
                let snow = 0.53 + 0.42 * surface.fresh - 0.27 * surface.frost;
                let burst = ease(0.46, 0.62) * (1. - ease(0.66, 1.08));
                let opacity =
                    (0.24 * burst + 0.08 * ease(0.52, 0.7) * (1. - ease(0.82, 1.73))) * snow;
                for i in 0..if detailed { 20 } else { 7 } {
                    let seed = i as f32 * 2.39996;
                    let age = (seed * 0.17 + elapsed * 2.3).fract();
                    let at = dist - age * 0.17 * r.speed;
                    let dx = seed.cos() * (0.21 + age * 0.63);
                    let h = 0.045 + (0.26 + burst * 0.79) * age * (1. - age);
                    let center = track(at, lane + dx) + Vec3::Y * h;
                    let size = 0.08 + 0.24 * age + 0.12 * burst;
                    self.mesh.mist(
                        center,
                        vec2(size * 1.52, size),
                        vec3(0.85, 0.925, 1.),
                        opacity * 4. * age * (1. - age),
                        seed + elapsed,
                    );
                }
            }
            self.place_model(model, pos, glam::Mat3::from_quat(slope * rot), ghost, false);
        }
    }
    pub fn model(&mut self, r: &Rider, id: u8, t: f32, detailed: bool, person: bool, ghost: bool) {
        let s = r.s;
        let yaw = if self.scene.lens.y == 1. && (person || self.preview_angle.is_some()) {
            self.preview_angle
                .unwrap_or(2.158 + 0.171 * (t * 0.28).sin())
        } else if self.scene.lens.y == 2. {
            2.26 + 0.12 * (t * 0.39).sin()
        } else if let Some(run) = self.runout {
            run.yaw
        } else if person {
            r.racing_yaw()
        } else {
            -2.17 + 0.075 * (t * 0.23).sin()
        };
        let (pos, rot) = r.model_transform(yaw);
        let look = self.looks[id as usize];
        if r.fall != 0 && person {
            self.crash(r, id, detailed, ghost);
        } else if ski() {
            let menu = self.scene.lens.y != 0.;
            let kit = if menu {
                crate::weather::active().tune.kit
            } else {
                r.kit
            };
            let part = if !person {
                Part::Equipment
            } else if menu {
                Part::Display
            } else {
                Part::Racing
            };
            let helmet = self.helmet_id == Some(id);
            let model = schi::build(
                std::mem::take(&mut self.scratch),
                kit,
                id,
                look,
                r,
                t,
                detailed,
                part,
                if part == Part::Racing {
                    self.start_countdown
                } else {
                    None
                },
                if part == Part::Racing {
                    self.gate_reaction(id)
                } else {
                    (0., 0.)
                },
            );
            if helmet && !ghost && part == Part::Racing {
                // Die Projektion ist augenrelativ. Den eigenen Augenpunkt erst
                // nach der Gelenkberechnung im selben Bild nachführen.
                let eyes = pos + rot * Vec3::from_array(model.eyes);
                let eye = self.scene.eye.truncate();
                let t = self.start_countdown.map_or(r.time, |n| -n);
                self.scene.eye = self
                    .motion
                    .rider_eye(eye, eyes, r, t)
                    .extend(self.scene.eye.w);
            }
            self.place_model(model, pos, rot, ghost, helmet);
        } else {
            let model = rodel::build(
                std::mem::take(&mut self.scratch),
                if self.scene.lens.y != 0. {
                    crate::weather::active().tune.kit
                } else {
                    r.kit
                },
                id,
                look,
                r.lean,
                r.tuck.max(r.flex()),
                r.brake,
                t,
                r.speed,
                detailed,
                person,
            );
            self.place_model(model, pos, rot, ghost, self.helmet_id == Some(id));
        }
        if ghost {
            return;
        }
        self.scene.sleds[id as usize] = pos.extend(r.air);
        if !person || self.scene.lens.y != 0. {
            return;
        }
        let (spacing, down) = if ski() {
            schi::tracks(r)
        } else {
            (0.191, [r.air < 0.03; 2])
        };
        let ski_track = ski();
        // Die Rippen unter den Schi sind Teil der Piste, keine Flughöhe.
        let down = if ski_track && (r.air > 0. || r.out()) {
            [false; 2]
        } else {
            down
        };
        let advance = if ski() && crate::course::slalom() {
            r.rebound.ski_lead()
        } else {
            0.
        };
        let s = s + advance * yaw.cos();
        let x = r.x - advance * yaw.sin();
        let trail = &mut self.trails[id as usize];
        if let Some(prev) = trail.back() {
            if prev.s > s + 0.35 || s - prev.s > 4. || prev.time > r.time {
                trail.clear();
            }
        }
        if trail.back().is_none_or(|prev| {
            s - prev.s > 0.17
                || self.runout.is_some() && (r.x - prev.x).abs() > 0.17
                || ski_track && prev.down != down
        }) {
            let response = if ski() {
                [-1., 1.].map(|side| r.ski_response(side))
            } else {
                Default::default()
            };
            let feel = r.ski_feedback();
            let down = if ski_track {
                down
            } else {
                [
                    down[0] && r.air + feel.left < 0.03,
                    down[1] && r.air + feel.right < 0.03,
                ]
            };
            let landing = trail.back().map_or(0., |prev| {
                if prev.down == [false; 2] && down.iter().any(|&v| v) {
                    (0.32 + 1.04 * r.impact).min(1.)
                } else {
                    prev.landing * (-17. * (r.time - prev.time)).exp()
                }
            });
            // Lastwechsel am Außenschi werfen Schnee auf, beim
            // Durchziehen der Beine bricht die Fahne zwischen den Toren ab.
            let pressure = if ski() && crate::course::slalom() {
                let p = crate::slalom::pressure(r);
                (0.10 + 0.53 * p.load + 0.33 * p.compression).clamp(0., 1.62)
            } else {
                r.streif_load().sqrt().min(1.48)
            };
            trail.push_back(Trace {
                s,
                x,
                time: r.time,
                lean: r.lean,
                load: ((0.09
                    + 0.76 * r.lean.abs()
                    + 0.056 * r.vx.abs()
                    + r.brake
                    + 0.46 * feel.skid.abs()
                    + 0.14 * feel.effort)
                    * pressure
                    + 0.31 * feel.impact
                    + 0.92 * landing)
                    .min(1.5)
                    * blend(1.1, 10., r.speed.hypot(r.vx)),
                brake: r.brake,
                drift: feel.skid,
                spray: response.map(|ski| spray::Contact {
                    bank: ski.bank,
                    polish: ski.polish,
                    burst: (ski.catch + 9. * ski.lift * ski.load).min(1.),
                }),
                landing,
                down,
                spacing,
                advance: response.map(|ski| ski.advance),
                yaw: if ski() { yaw } else { 0. },
            });
            if trail.len() > 110 {
                trail.pop_front();
            }
        }
        if ski_track {
            skitracks::draw(&mut self.mesh, trail);
        } else {
            for (a, b) in trail.iter().zip(trail.iter().skip(1)) {
                // Gleiche Endbreiten benachbarter Segmente vermeiden offene Nähte.
                let width = |sample: &Trace| {
                    let f = frame(sample.s);
                    let half = if ski() {
                        0.038
                            + 0.038 * sample.brake
                            + 0.016 * sample.landing
                            + 0.058 * sample.drift.abs()
                    } else {
                        0.021
                    };
                    (f.right() + Vec3::Y * f.bank) * half
                };
                let (w, v) = (width(a), width(b));
                for (i, side) in [-1., 1.].into_iter().enumerate() {
                    if !a.down[i] || !b.down[i] {
                        continue;
                    }
                    let (p, q) = (a.point(side), b.point(side));
                    self.mesh
                        .face([p - w, p + w, q + v, q - v], Vec3::ONE, TRAIL);
                }
            }
        }
        if ski() && !r.out() {
            // Eigener Auswurf liegt hinter den Augen. Im Feld bleiben die
            // Schneefahnen vorausfahrender Fahrer auch im Helm sichtbar.
            if self.helmet_id != Some(id) {
                spray::edges(&mut self.mesh, &self.scene, trail, r.time, id, detailed);
            }
            return;
        }
        if r.speed < 3. || r.air > 0.04 {
            return;
        }
        let fresh = crate::weather::active().weather.at(s).fresh;
        let spray = (r.lean.abs() * 0.72
            + r.brake
            + r.impact
            + if r.fall != 0 { 1.24 } else { 0.12 }
            + 0.53 * fresh)
            .min(1.45);
        let density = (0.15 + spray * 0.71) * (r.speed / 14.).min(1.);
        let density = if ski() {
            density * (1. + 0.48 * r.brake + 0.22 * r.lean.abs())
        } else {
            density
        };
        for j in 0..if detailed { 38 } else { 22 } {
            let side = if j % 2 == 0 { 1. } else { -1. };
            let phase = (j as f32 * 0.618034 + id as f32 * 0.05).fract();
            let age = (phase + t * (2.71 + 0.56 * phase)).fract();
            let delay = age * (0.18 + 0.058 * (phase * 82.).cos());
            let back = delay * r.speed + 0.3;
            let carve = if ski() {
                r.lean * age * density * 0.65
            } else {
                0.
            };
            let x = r.x - carve - r.vx * delay
                + side * (spacing + age * (density * (0.54 + phase) + 0.15));
            let center = track(s - back, x)
                + Vec3::Y * (0.035 + age * (1. - age) * density * (0.73 + phase));
            let size = 0.047 + age * (density * 0.73 + 0.266);
            let density = density * 0.48 * (1. - age).powi(2);
            self.mesh.mist(
                center,
                vec2(size * 1.38, size),
                vec3(1., 1.02, 1.055),
                density,
                phase * 18.,
            );
        }
        let count = (spray * if detailed { 220. } else { 70. }) as usize;
        for i in 0..count {
            let hash = |k: usize| ((i * 671 + k * 3571) as f32 * 78.233).sin() * 0.5 + 0.5;
            let age = (hash(1) + t * (2.5 + hash(0))).fract();
            let side = if i % 2 == 0 { 1. } else { -1. };
            let a = age * (0.9 + 1.9 * hash(7));
            let x = side * (0.19 + a * (0.16 + 0.49 * hash(6)) * spray) - r.vx * 0.07 * a;
            let p = track(s - a, r.x + x)
                + Vec3::Y * (0.04 + spray * (age - age * age) * hash(4) * 1.5);
            let size = 0.0016 + hash(2) * 0.0095 * (1. - age);
            let (dx, dy) = (frame(s).right() * size, Vec3::Y * size);
            self.mesh.quad(
                [p - dx + dy, p + dx + dy, p + dx - dy, p - dx - dy],
                Vec3::Y,
                Vec3::splat(0.87 + hash(3) * 0.13),
                0.,
                FLAKE,
                uvs(0., 0., 1., 1.),
            );
        }
    }
}
