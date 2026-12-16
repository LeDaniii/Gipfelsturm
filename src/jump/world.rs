use super::{Jump, Page, Stage};
use crate::{
    gpu::Scene,
    race::blend,
    rodel::schi::{self, JumpPose},
    view::View,
};
use glam::{vec3, vec4, Mat3, Mat4, Vec3, Vec4};

fn shadow(sun: Vec3, point: Vec3, radius: f32, span: f32, pixels: f32) -> Mat4 {
    let matrix = Mat4::orthographic_rh(-radius, radius, -radius, radius, 0.1, span * 2.)
        * Mat4::look_at_rh(point + sun * span, point, Vec3::Y);
    let at = matrix.transform_point3(Vec3::ZERO) * pixels * 0.5;
    Mat4::from_translation((at.round() - at) * 2. / pixels) * matrix
}

impl Jump {
    pub(super) fn render(&self, v: &mut View, aspect: f32, reduced: bool) {
        v.mesh.v.clear();
        v.mesh.i.clear();
        v.mesh.translucent.clear();
        let r = self.run;
        let h = self.hill;
        let t = self.clock;
        let base = vec3(r.x, r.y + 0.013, -r.s);
        let intro = matches!(self.page, Page::Home | Page::Lobby | Page::Search);
        let board = self.page == Page::Board;
        let grounded = matches!(r.stage, Stage::Done | Stage::Out);
        let flight = blend(0.055, 0.63, r.air);
        let approach = 1. - blend(0., 0.63, r.eta);
        let open = flight * (1. - approach);
        let slope = h.slope(r.s).atan();
        let air_angle = -0.185 + 0.085 * flight - 0.17 * blend(0.6, 4.7, r.air);
        let angle = if r.stage == Stage::Air {
            air_angle + (slope - air_angle) * approach
        } else {
            slope
        };
        let lean = r.lean.clamp(-1., 1.);
        let rot = Mat3::from_rotation_x(angle) * Mat3::from_rotation_z(-lean * 0.26 * open);
        let seated = 1. - blend(-0.2, 0.48, r.time);
        let tele = if r.telemark() {
            blend(0., 0.18, r.tele.unwrap_or_default() - r.eta + r.out)
        } else {
            0.
        };
        let crash = if r.result.crash {
            blend(0., 0.48, r.out)
        } else {
            0.
        };
        let stretch = blend(-3.2, 1.8, r.s) * (1. - blend(0.10, 0.58, r.air));
        let pose = JumpPose {
            time: t,
            seated,
            tuck: (1. - seated) * (0.58 + 0.42 * r.tuck) * (1. - blend(-2.2, 1.5, r.s)),
            stretch,
            flight: if grounded { 0. } else { flight },
            lean,
            pitch: 0.43 - 0.54 * lean.abs(),
            landing: approach * (1. - blend(0.58, 1.45, r.out)),
            telemark: tele,
            brake: r.braking() * (1. - blend(3., 4.5, r.out)) * (1. - crash),
            crash,
            cheer: if r.result.telemark {
                blend(2.8, 4.1, r.out)
            } else {
                0.
            },
        };
        let model = schi::jumper(std::mem::take(&mut v.scratch), 0, self.look, !reduced, pose);
        v.place_model(model, base, rot, false);
        if r.s < h.start() + 6. {
            let mount = vec3(0., h.y(h.start()), -h.start())
                + Mat3::from_rotation_x(h.slope(h.start()).atan()) * vec3(0., 0.55, 0.30);
            v.mesh.block(mount, vec3(2.9, 0.11, 0.22), 0xf5c834);
            for side in [-1., 1.] {
                let p = mount + Vec3::X * side * 1.41;
                v.mesh
                    .block(p - Vec3::Y * 0.4, vec3(0.1, 0.94, 0.22), 0x54637b);
            }
        }
        let (eye, look, fov, shift) = if intro {
            (
                base + vec3(1.56 + 0.20 * (t * 0.27).sin(), 2.45, 2.50),
                base + vec3(0., 0.58, -0.36),
                46.,
                0.42,
            )
        } else if board {
            (
                base + vec3(1.4, 1.10, -3.3),
                base + vec3(0., 0.88, 0.),
                37.,
                0.47,
            )
        } else if self.side && (r.s > 2. || grounded) {
            (
                base + vec3(6.25, 1.21, -1.65),
                base + vec3(0., 0.56, -0.80),
                32.,
                0.,
            )
        } else {
            // Der Blick folgt am Tisch bereits dem Aufsprunghang, die Kamera bleibt über der Spur.
            let up = (-slope).tan();
            let behind = 3.45 + 0.68 * open;
            let climb = if r.stage == Stage::Air {
                0.19 + 0.22 * open + (up - 0.19) * approach
            } else {
                up
            };
            let height = 1.88 + behind * climb + 0.48 * open;
            let aim = 1.20 - 1.6 * climb - 0.41 * open;
            let focus = base + vec3(-0.32 * open, aim, -1.65 - open);
            let fov = 49. + (r.speed / 28.).min(1.) * 9. + open * 4.;
            (base + vec3(1.08 * open, height, behind), focus, fov, 0.)
        };
        let vp = Mat4::from_translation(vec3(shift, 0., 0.))
            * Mat4::perspective_rh(f32::to_radians(fov), aspect, 0.08, 32000.)
            * Mat4::look_at_rh(Vec3::ZERO, look - eye, Vec3::Y);
        let sun = vec3(-0.74, 0.67, 0.32).normalize();
        let forward = vec3(0., angle.sin(), -angle.cos());
        v.scene = Scene {
            vp,
            inv: vp.inverse(),
            light: shadow(sun, base + forward * 26., 72., 240., 3072.),
            close_light: shadow(sun, base, 7., 55., 1536.),
            eye: eye.extend(t),
            sun: sun.extend(20.),
            lens: vec4(r.speed, 0., aspect, 0.),
            weather: vec4(0.02, 0.12, 0., 0.),
            daylight: vec4(1., 0., 1., 0.),
            sleds: [Vec4::splat(1e4); 8],
            lamps: [Vec4::ZERO; 12],
            slalom_guide: Vec4::ZERO,
            shutter: if self.page == Page::Run && r.speed > 6. {
                (forward * r.speed * 0.014).extend((r.speed / 24.).min(1.))
            } else {
                Vec4::ZERO
            },
        };
        v.s = r.s;
    }
}
