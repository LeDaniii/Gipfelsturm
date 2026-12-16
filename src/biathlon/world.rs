use super::{
    session::Page, Biathlon, Runner, ENTRY, EXIT, EXTRA, FINISHED, LAP, OUT, PACK, SETTLE, STOP,
};
use crate::{
    geometry::{rgb, uvs, Mesh},
    gpu::Scene,
    hochfilzen::{disc, mat, pose, DISC_RADIUS},
    race::blend,
    rodel::schi,
    view::View,
};
use glam::{vec2, vec3, vec4, Mat3, Mat4, Vec3, Vec4};

fn curve(a: Vec3, b: Vec3, c: Vec3, d: Vec3, progress: f32) -> (Vec3, Vec3) {
    let t = progress.clamp(0., 1.);
    let bc = b.lerp(c, t);
    let p = a.lerp(b, t).lerp(bc, t);
    let q = bc.lerp(c.lerp(d, t), t);
    (p.lerp(q, t), (q - p).normalize())
}

impl Runner {
    fn stand_pose(&self) -> f32 {
        if self.state != STOP {
            return 0.;
        }
        let arrive = blend(0., SETTLE - 0.08, self.time - self.since);
        if self.complete_set() {
            arrive * (1. - blend(0.23, 1.05, self.time - self.cycle_start))
        } else {
            arrive
        }
    }

    fn depart(&self) -> f32 {
        if self.complete_set() {
            blend(0.90, PACK, self.time - self.cycle_start)
        } else {
            0.
        }
    }

    pub(crate) fn position(&self, id: u8) -> (Vec3, Vec3) {
        self.sample(id, self.s)
    }
    fn sample(&self, id: u8, s: f32) -> (Vec3, Vec3) {
        let p = mat(id);
        if self.state == STOP {
            let (sin, cos) = (self.depart() * std::f32::consts::PI).sin_cos();
            return (p, vec3(cos, 0., -sin));
        }
        if self.state == EXIT {
            return curve(
                p,
                p - Vec3::X * 9.,
                vec3(self.x, 0., 13.),
                vec3(self.x, 0., 0.),
                s / OUT,
            );
        }
        if self.approaching() && s >= ENTRY {
            let (a, t) = pose(ENTRY, false, self.x);
            return curve(
                a,
                a + t * ((a.z - p.z) * 0.56),
                p - Vec3::X * (15. - a.x) * 0.47,
                p,
                (s - ENTRY) / (LAP - ENTRY),
            );
        }
        pose(s, self.state == EXTRA, self.x)
    }
}

// Die farbigen Felder in der Welt folgen demselben Stand wie die Rennanzeige.
fn board(m: &mut Mesh, id: u8, r: &Runner, mine: bool) {
    let set = if r.state == STOP || r.state == EXIT {
        r.lap
    } else {
        r.lap.saturating_sub(1)
    }
    .min(1);
    let start = set * 5;
    for j in 0..5 {
        let idx = start + j;
        let lit = if r.approaching() {
            false
        } else {
            idx < r.attempts
        };
        let col = if lit {
            if r.hits & (1 << idx) != 0 {
                0x4af2be
            } else {
                0xff4821
            }
        } else if mine && idx == r.attempts && r.state == STOP && !r.changing() {
            0xffc42c
        } else {
            continue;
        };
        let p = disc(id, j) - Vec3::X * 0.015;
        let half = DISC_RADIUS / 0.94 + 0.002;
        let (a, b) = (Vec3::Z * half, Vec3::Y * half);
        m.quad(
            [p - a + b, p + a + b, p + a - b, p - a - b],
            -Vec3::X,
            rgb(col),
            0.,
            8.,
            uvs(0., 0., 1., 1.),
        );
    }
    if mine && (r.approaching() || r.state == STOP) {
        let p = mat(id);
        for side in [-1., 1.] {
            m.block(
                p + vec3(0., 0.008, 0.94 * side),
                vec3(2.91, 0.012, 0.09),
                0x38f8c9,
            );
            m.block(
                disc(id, 2) + vec3(-0.109, 1.29, 1.18 * side),
                vec3(0.045, 1.22, 0.108),
                0x23ffbf,
            );
        }
        if r.approaching() {
            for i in 0..10 {
                let at = ENTRY + 4. + i as f32 * 4.4;
                if at < r.s + 1. {
                    continue;
                }
                let (p, d) = r.sample(id, at);
                let p = p + Vec3::Y * 0.037;
                let side = d.cross(Vec3::Y).normalize();
                for sign in [-1., 1.] {
                    let q = p - d * 0.51 + side * sign * 0.62;
                    m.quad(
                        [p, q, q - d * 0.19, p - d * 0.19],
                        Vec3::Y,
                        rgb(0x008593),
                        0.,
                        0.,
                        uvs(0., 0., 1., 1.),
                    );
                }
            }
        }
    }
}
fn shadow(sun: Vec3, point: Vec3, radius: f32, span: f32, pixels: f32) -> Mat4 {
    let matrix = Mat4::orthographic_rh(-radius, radius, -radius, radius, 0.1, span * 2.)
        * Mat4::look_at_rh(point + sun * span, point, Vec3::Y);
    let at = matrix.transform_point3(Vec3::ZERO) * pixels * 0.5;
    Mat4::from_translation((at.round() - at) * 2. / pixels) * matrix
}

impl Biathlon {
    pub(super) fn render(&self, v: &mut View, aspect: f32, reduced: bool) {
        v.mesh.v.clear();
        v.mesh.i.clear();
        v.mesh.translucent.clear();
        let me = self.local();
        let r = me.runner;
        let intro = matches!(
            self.page,
            Page::Home | Page::Search | Page::Lobby | Page::Results
        );
        let target = r.state == STOP;
        let done = r.finished();
        let extra = r.state == EXTRA;
        let (base, forward) = r.position(me.id);
        let t = self.time;
        let lift = Vec3::Y;
        let (eye, look, fov, shift) = if intro || done {
            let turn = 0.25 * (t * 0.32).sin();
            let at = if intro { Vec3::ZERO } else { base };
            (
                at + vec3(1.30 + turn, 1.22, -3.1),
                at + lift * 0.96,
                41.,
                if done && !intro { 0. } else { 0.49 },
            )
        } else if target {
            let settle = r.stand_pose();
            let low = if r.lap == 0 { settle } else { 0. };
            let turn = r.depart();
            let dist = if self.near { 2.72 } else { 4.65 };
            let height = if self.near { 1.68 } else { 2.18 };
            let shoulder = if self.near {
                vec3(-0.49, 1.40 - 0.79 * low, 2.03)
            } else {
                vec3(-2.48, 1.56 - 0.71 * low, 0.98)
            };
            let orbit =
                -forward * dist + lift * (height + 1.6 * (std::f32::consts::PI * turn).sin());
            let focus = vec3(0.10, 1.14 - low * 0.70, 0.);
            let aim = lift * 0.925 + forward * turn;
            (
                base + orbit.lerp(shoulder, settle),
                base + aim.lerp(focus, settle),
                49. - 5. * settle,
                -0.31 * settle,
            )
        } else if self.countdown > 1.65 {
            let n = self.countdown - 1.65;
            (
                vec3(4. + n * 1.8, 2. + n * 1.4, -12. - n * 3.),
                vec3(0., 0.78, 0.),
                43.,
                0.,
            )
        } else {
            let speed = (r.speed / 17.).min(1.);
            let back = if self.near {
                2.72
            } else if extra {
                4.0
            } else {
                4.65
            };
            let height = if self.near { 1.68 } else { 2.18 };
            let branch = r.approaching() || r.state == EXIT;
            let mut eye = if branch {
                base - forward * back
            } else {
                pose(r.s - back, extra, r.x * 0.94).0
            };
            eye += lift * (height - speed * 0.24);
            let bob = (r.stride * std::f32::consts::TAU * 2.).sin() * (1. - r.tuck) * speed;
            eye += lift * bob * 0.024;
            let lead = if extra { 2.6 } else { 3.8 };
            let aim = if branch {
                let arrival = if r.approaching() {
                    blend(LAP - 12., LAP, r.s)
                } else {
                    1. - blend(0., 5., r.s)
                };
                let ahead = if r.approaching() { 0. } else { 1. };
                base + forward * (lead * (1. - arrival) + ahead * arrival)
                    + lift * (0.62 + 0.305 * arrival)
            } else {
                pose(r.s + lead, extra, r.x * 0.89).0 + lift * if self.near { 0.86 } else { 0.55 }
            };
            (eye, aim, 49. + speed * 7., 0.)
        };
        let vp = Mat4::from_translation(vec3(shift, 0., 0.))
            * Mat4::perspective_rh(f32::to_radians(fov), aspect, 0.12, 32000.)
            * Mat4::look_at_rh(Vec3::ZERO, look - eye, lift);
        let sun = vec3(-0.74, 0.55, -0.41).normalize();
        v.scene = Scene {
            vp,
            inv: vp.inverse(),
            light: shadow(sun, base + forward * 18., 58., 170., 3072.),
            close_light: shadow(sun, base, 6.5, 35., 1536.),
            eye: eye.extend(t),
            sun: sun.extend(19.),
            lens: vec4(r.speed, 0., aspect, 0.),
            weather: vec4(0.02, 0.15, 0., 0.),
            daylight: vec4(1., 0., 1., 0.),
            sleds: [Vec4::splat(1e4); 8],
            lamps: [Vec4::ZERO; 12],
            slalom_guide: Vec4::ZERO,
            shutter: if self.page == Page::Run && r.speed > 6. {
                (forward * r.speed * 0.017).extend((r.speed / 17.).min(1.))
            } else {
                Vec4::ZERO
            },
        };
        v.s = r.s;
        let mut budget = if reduced { 0 } else { 2 };
        let prizes = self.page == Page::Results;
        let winner = if prizes {
            self.ranking().first().map(|p| p.id)
        } else {
            None
        };
        for player in self
            .field()
            .iter()
            .filter(|p| !intro || p.id == winner.unwrap_or(me.id))
        {
            let run = player.runner;
            let id = player.id;
            let local = id == me.id;
            let (mut pos, dir) = run.position(id);
            if !intro && (base.z - 32.).abs() < 90. {
                board(&mut v.mesh, id, &run, local);
            }
            if intro {
                pos = Vec3::ZERO;
            }
            let delta = pos - base;
            if !intro
                && !local
                && (delta.length() > 125.
                    || (delta.dot(forward) < -1. && self.countdown <= 1.65)
                    || done
                    || run.finished())
            {
                continue;
            }
            let detailed = local || intro || (budget > 0 && delta.length() < 8.);
            if detailed && !local && !intro {
                budget -= 1;
            }
            let side = dir.cross(lift).normalize();
            let branch = run.state == EXTRA;
            let cross = if run.approaching() || matches!(run.state, STOP | EXIT) {
                side
            } else {
                (pose(run.s, branch, run.x + 0.20).0 - pose(run.s, branch, run.x - 0.20).0)
                    .normalize_or_zero()
            };
            let up = cross.cross(dir).normalize();
            let rot = Mat3::from_cols(dir.cross(up), up, -dir);
            let bend = (run.sample(id, run.s + 2.).1 - run.sample(id, run.s - 2.).1).dot(side);
            let lean = (bend * run.speed * 0.60).clamp(-1., 1.);
            let mode = if prizes || run.state == FINISHED {
                3
            } else if intro || run.time == 0. {
                1
            } else if run.state == STOP {
                2
            } else {
                0
            };
            let model = schi::nordic(
                std::mem::take(&mut v.scratch),
                id,
                player.look,
                detailed,
                t,
                run.stride,
                run.speed,
                dir.y,
                lean,
                run.pole,
                run.tuck,
                run.effort,
                mode,
                if run.approaching() {
                    blend(LAP - 16., LAP - 5., run.s)
                } else {
                    0.
                },
                run.stand_pose(),
                run.lap == 0,
                if run.state == STOP && run.attempts > run.lap * 5 {
                    1. - blend(0., 0.25, run.time - run.cycle_start)
                } else {
                    0.
                },
            );
            let ghost =
                !intro && !local && delta.dot(side).abs() < 0.95 && delta.dot(forward).abs() < 3.2;
            v.place_model(model, pos, rot, ghost);
            v.scene.sleds[id as usize] = pos.extend(0.);
            if mode == 0 && !reduced && run.speed > 3. && delta.length() < 30. {
                let drift = 0.052 * (run.speed / 13.).min(1.) * (1. - 0.66 * run.tuck);
                for i in 0..10 {
                    let a = (t * 2.7 + i as f32 * 0.373).fract();
                    let side_sign = if i % 2 == 0 { 1. } else { -1. };
                    let edge = pos - dir * (0.43 + run.speed * 0.23 * a)
                        + up * (0.028 + a * (1. - a) * 0.46)
                        + side
                            * side_sign
                            * (0.26
                                + a * 0.32
                                + 0.13 * (run.stride * std::f32::consts::TAU + i as f32).sin());
                    v.mesh.mist(
                        edge,
                        vec2(0.13 + a * 0.4, 0.09 + a * 0.19),
                        vec3(0.83, 0.94, 1.),
                        drift * (1. - a),
                        i as f32,
                    );
                }
            }
        }
    }
}
