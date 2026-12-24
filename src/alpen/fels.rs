//! Aus einem Kern und schmaleren, versetzten Schollen aufgebaute Felsköpfe.
//! Alle Schollen einer Gruppe teilen sich die Neigung der Gesteinsschichten.
use super::{vec2, vec3, Mesh, Quat, Vec2, Vec3, Vertex};
use std::f32::consts::TAU;

struct Outcrop {
    pos: Vec3,
    scale: Vec3,
    rot: Quat,
    dip: Vec2,
    seed: u32,
}

impl Outcrop {
    fn rand(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16777216.
    }

    fn point(&self, xz: Vec2, y: f32, occlusion: f32, tint: f32) -> Vertex {
        let local = vec3(xz.x, y + self.dip.dot(xz), xz.y);
        Vertex {
            p: self.pos + self.rot * (local * self.scale),
            n: Vec3::ZERO,
            col: (vec3(0.567, 0.561, 0.556) * tint).extend(0.14).to_array(),
            uv: vec2(y * self.scale.y, occlusion),
            kind: 16.,
        }
    }

    fn slab(
        &mut self,
        m: &mut Mesh,
        center: Vec2,
        radii: Vec2,
        top: f32,
        steps: usize,
        cuts: usize,
    ) {
        let start = m.v.len() as u32;
        let tint = 0.91 + 0.16 * self.rand();
        let base = -1.32 - 0.3 * self.rand();
        let lean = vec2(self.rand() - 0.5, self.rand() - 0.5) * radii * 0.44;
        let turn = self.rand() * 0.75 - 0.375;
        let rotate = glam::Mat2::from_angle(turn);
        // Kantiger Querschnitt mit durchgehenden, unterschiedlich tiefen Klüften.
        let mut ribs = Vec::with_capacity(steps);
        for i in 0..steps {
            let a = TAU * (i as f32 + 0.45 * self.rand()) / steps as f32;
            let v = Vec2::from_angle(a);
            let edge = v / v.abs().max_element().powf(0.63);
            let fault = if i % 4 == 1 {
                0.06 + 0.18 * self.rand()
            } else {
                0.
            };
            let axis = rotate * (edge * radii * (0.89 + 0.16 * self.rand() - fault));
            ribs.push((axis, fault, self.rand() - 0.5));
        }

        // Je Fuge eine vorspringende Lippe, der ausgewitterte Spalt und
        // eine versetzte Oberkante. Nicht jede Fuge reicht um den ganzen Block.
        let mut profile = vec![(base, 0.91, 0., 0.65), (top * 0.045, 1., 0., 0.28)];
        for j in 0..cuts {
            let interval = top * 0.68 / cuts as f32;
            let y = top * 0.13 + (j as f32 + self.rand() * 0.46) * interval;
            let r = 0.99 - 0.21 * y / top + self.rand() * 0.08;
            profile.extend([
                (y, r, 0.01, 0.11),
                (y + 0.12 * interval, r, 0.13 + 0.11 * self.rand(), 0.81),
                (y + 0.29 * interval, r - 0.04, 0.02, 0.24),
            ]);
        }
        profile.extend([
            (top * 0.845, 0.72, 0., 0.09),
            (top * 0.93, 0.55, 0., 0.04),
            (top * 0.98, 0.29, 0., 0.),
        ]);
        let n = steps as u32;
        let phase = self.rand() * TAU;
        for (row, &(level, radius, depth, shade)) in profile.iter().enumerate() {
            let t = (level / top).clamp(0., 1.);
            let mid = center + lean * t;
            for (i, &(axis, fault, offset)) in ribs.iter().enumerate() {
                let a = phase + i as f32 * TAU / steps as f32 + level * 3.;
                let crack = (0.54 + 0.56 * a.sin()).clamp(0.07, 1.);
                let edge = radius * (0.97 + self.rand() * 0.08) - depth * crack;
                let uv_ao = (shade * (0.43 + 0.57 * crack) + 1.75 * fault).min(1.);
                let rough = top * offset * (0.04 + 0.13 * t.powi(3));
                let height = level + rough + top * (self.rand() - 0.5) * 0.014;
                m.v.push(self.point(mid + axis * edge, height, uv_ao, tint));
                if row != 0 {
                    let a = start + (row as u32 - 1) * n + i as u32;
                    let b = start + (row as u32 - 1) * n + (i as u32 + 1) % n;
                    m.i.extend([a, a + n, b, b, a + n, b + n]);
                }
            }
        }
        let bottom = m.v.len() as u32;
        m.v.push(self.point(center, base - 0.1, 0.68, tint));
        m.v.push(self.point(center + lean, top, 0., tint));
        for i in 0..n {
            let j = (i + 1) % n;
            m.i.extend([
                bottom,
                start + i,
                start + j,
                bottom + 1,
                bottom - n + j,
                bottom - n + i,
            ]);
        }
    }
}

pub(super) fn outcrop(m: &mut Mesh, idx: usize, pos: Vec3, scale: Vec3, angle: f32) {
    // Eigener Zufallsstrom pro Standort, ohne den Verlauf der Waldbepflanzung zu ändern.
    let mut group = Outcrop {
        pos,
        scale,
        rot: Quat::from_rotation_y(angle),
        dip: Vec2::ZERO,
        seed: pos.x.to_bits().rotate_left(11) ^ pos.z.to_bits().rotate_left(23) ^ pos.y.to_bits(),
    };
    group.dip = vec2(0.24 * group.rand() - 0.12, 0.37 * group.rand() - 0.185);
    let first = m.v.len();
    let triangles = m.i.len();
    let small = idx == 2;
    let (radius, top) = match idx {
        0 => (vec2(1.46, 1.67), 1.52 + 0.32 * group.rand()),
        1 => (vec2(1.24, 1.92), 1.82 + 0.46 * group.rand()),
        _ => (vec2(1.04, 1.28), 0.86 + 0.27 * group.rand()),
    };
    let (ribs, cuts, count) = if small { (17, 2, 3) } else { (24, 5, 5) };
    group.slab(m, Vec2::ZERO, radius, top, ribs, cuts);
    let offset = TAU * group.rand();
    for j in 0..count {
        let a = offset + (j as f32 + 0.52 * group.rand()) * TAU / count as f32;
        let center = Vec2::from_angle(a) * radius * (0.72 + 0.21 * group.rand());
        let size = radius * vec2(0.26 + group.rand() * 0.22, 0.31 + group.rand() * 0.18);
        let h = top * (0.27 + group.rand() * 0.56);
        group.slab(
            m,
            center,
            size,
            h,
            if small { 10 } else { 13 },
            if small { 1 } else { 3 },
        );
    }

    // Gleiche Gewichtung je Fläche erhält die feinen Schatten an den Bruchkanten.
    for tri in m.i[triangles..].chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let normal = (m.v[b].p - m.v[a].p)
            .cross(m.v[c].p - m.v[a].p)
            .normalize_or_zero();
        m.v[a].n += normal;
        m.v[b].n += normal;
        m.v[c].n += normal;
    }
    for v in &mut m.v[first..] {
        v.n = v.n.try_normalize().unwrap_or(Vec3::Y);
    }
}
