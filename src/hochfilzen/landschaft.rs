use super::*;

const NX: usize = 251;
const NZ: usize = 221;
const ORIGIN: Vec2 = vec2(-160., 220.);

fn waves(x: f32, z: f32) -> f32 {
    (0.093 * x + 0.058 * z).cos() * 0.54
        + (z * 0.15 - x * 0.082).sin() * 0.32
        + (x * 0.23 + z * 0.21).cos() * 0.14
}

fn valley(x: f32, z: f32) -> f32 {
    let edge = (x - 85.).hypot(z);
    let hills = (edge - 121.).max(0.) * (0.14 + 0.11 * waves(x * 0.34, z * 0.34));
    let woods = 3.5 * waves(x, z) + 0.76 * waves(2.9 * x, 2.9 * z) + 0.29 * waves(6.7 * x, 6.7 * z);
    let ground = 0.075 * x + 1.4 - 0.037 * z + hills + woods;
    let flat = smooth(((x - 3.).abs() - 43.).max(z.abs() - 55.) / 28.);
    -0.18 + (ground + 0.18) * flat
}

struct Basin {
    height: Vec<f32>,
    clearance: Vec<f32>,
}

impl Basin {
    fn new() -> Self {
        let mut height = vec![0.; NX * NZ];
        let mut clearance = vec![f32::INFINITY; NX * NZ];
        for j in 0..NZ {
            for i in 0..NX {
                height[j * NX + i] = valley(ORIGIN.x + i as f32 * 2., ORIGIN.y - j as f32 * 2.);
            }
        }
        // Die nächste Pistenquerlinie bestimmt den Anschnitt in die natürliche Böschung.
        for k in 0..LAP as usize * 2 {
            let s = k as f32 * 0.5;
            let p = centre(s);
            let across = offset(s, 1.) - p;
            let x = ((p.x - ORIGIN.x) * 0.5).round() as usize;
            let z = ((ORIGIN.y - p.z) * 0.5).round() as usize;
            for j in z - 12..=z + 12 {
                for i in x - 12..=x + 12 {
                    let px = ORIGIN.x + i as f32 * 2.;
                    let pz = ORIGIN.y - j as f32 * 2.;
                    let dx = px - p.x;
                    let dz = pz - p.z;
                    let gap = dx.hypot(dz) - width(s);
                    let id = j * NX + i;
                    if gap >= clearance[id] || gap >= 16. {
                        continue;
                    }
                    clearance[id] = gap;
                    let y = p.y + across.y * (dx * across.x + dz * across.z);
                    let bank = smooth((stadium_distance(s) - 44.) / 17.);
                    let cut = y - 0.22 + bank * (0.51 * smooth((gap - 0.75) / 2.8) - 0.25);
                    height[id] = cut + (valley(px, pz) - cut) * smooth((gap - 3.) / 13.);
                }
            }
        }
        Self { height, clearance }
    }

    fn sample(&self, x: f32, z: f32) -> (Vec3, f32) {
        let f = ((vec2(x, z) - ORIGIN) * vec2(0.5, -0.5))
            .clamp(Vec2::ZERO, vec2(NX as f32 - 1.01, NZ as f32 - 1.01));
        let id = f.x as usize + (f.y as usize) * NX;
        let h = |i| self.height[id + i];
        let u = f.x.fract();
        let v = f.y.fract();
        let y = (h(0) * (1. - u) + h(1) * u) * (1. - v) + (h(NX) * (1. - u) + h(NX + 1) * u) * v;
        (vec3(x, y, z), self.clearance[id])
    }

    fn mesh(&self, m: &mut Mesh) {
        for j in 0..NZ {
            let z = ORIGIN.y - j as f32 * 2.;
            for i in 0..NX {
                let x = ORIGIN.x + i as f32 * 2.;
                let h = |i, j| self.height[i + j * NX];
                let n = vec3(
                    h(i.saturating_sub(1), j) - h((i + 1).min(NX - 1), j),
                    4.,
                    h(i, (j + 1).min(NZ - 1)) - h(i, j.saturating_sub(1)),
                )
                .normalize();
                let drop = smooth(((x - 85.).hypot(z) - 192.) / 26.) * 35.;
                let id = m.v.len() as u32;
                m.v.push(Vertex {
                    p: vec3(x, h(i, j) - drop, z),
                    n,
                    col: [1., 1., 1., 0.],
                    uv: vec2(x, z),
                    kind: 14.,
                });
                if i * j > 0 {
                    join_grid(m, id, NX as u32);
                }
            }
        }
    }
}

// Vorberge und gestaffelte Kalkstöcke. Eine gemeinsame Naht schließt das Panorama.
fn mountains(m: &mut Mesh) {
    const SECTORS: usize = 420;
    const ROWS: usize = 132;
    let start = m.v.len();
    for j in 0..ROWS {
        let t = j as f32 / (ROWS - 1) as f32;
        let d = 177. + 3550. * t.powf(1.61);
        for i in 0..=SECTORS {
            let a = (i % SECTORS) as f32 * TAU / SECTORS as f32;
            let x = 85. + d * a.sin();
            let z = -d * a.cos();
            let ridge = |freq: f32, shift: f32| (freq * a + shift).sin().abs();
            let woods = (d - 208.).max(0.) * (0.21 + 0.17 * ridge(4., 1.3));
            let foothills = woods - 0.46 * (d - 560. - 178. * (5. * a).sin()).max(0.);
            let spine =
                420. + 105. * (a * 7.).sin() + 350. * ridge(3., 1.2) + 250. * ridge(5., 2.7);
            let detail = 125. * ridge(15., 0.5) + 69. * ridge(27., 0.4) + 38. * ridge(51., 0.);
            let crags = spine + detail - 0.93 * (d - 2190. - 270. * (a * 6.).cos()).abs();
            let rough = 85. * waves(x * 0.042, z * 0.042)
                + 34. * waves(x * 0.23, z * 0.23)
                + 15. * waves(x * 0.51, z * 0.51);
            let upper = foothills.max(crags) + smooth((d - 215.) / 980.) * rough;
            let y = valley(x, z) * (1. - smooth((d - 231.) / 210.)) + upper
                - 31. * smooth((205. - d) / 28.);
            let id = m.v.len() as u32;
            m.v.push(Vertex {
                p: vec3(x, y, z),
                n: UP,
                col: [1., 1., 1., 0.],
                uv: vec2(x, z),
                kind: 36.,
            });
            if i * j > 0 {
                join_grid(m, id, SECTORS as u32 + 1);
            }
        }
    }
    let stride = SECTORS + 1;
    let mesh = &mut m.v[start..];
    for j in 0..ROWS {
        for i in 0..=SECTORS {
            let east = mesh[j * stride + (i + 1) % SECTORS].p
                - mesh[j * stride + (i + SECTORS - 1) % SECTORS].p;
            let north = mesh[(j + 1).min(ROWS - 1) * stride + i].p
                - mesh[j.saturating_sub(1) * stride + i].p;
            mesh[j * stride + i].n = east.cross(north).normalize();
        }
    }
}

fn forest(m: &mut Mesh, b: &Basin) {
    let mut random = Rand(0x398af42);
    let mut close = Vec::new();
    for j in 0..104 {
        for i in 0..111 {
            let x = -137. + (i as f32 + random.next()) * 4.;
            let z = -208. + (j as f32 + random.next()) * 4.;
            let dist = (x - 85.).hypot(z);
            if dist > 212. || (x.abs() < 51. && z.abs() < 67.) || village(x, z) {
                continue;
            }
            let (mut p, gap) = b.sample(x, z);
            let density = waves(x * 0.57, z * 0.57) + 0.53 * waves(x * 1.41, z * 1.41);
            // Am ersten Anstieg öffnet sich links ein Blick zu den Steinbergen.
            if z < -98. && (20. ..112.).contains(&x) && density < 0.57 {
                continue;
            }
            if gap < 6.7 || (dist < 150. && density < -0.22) || random.next() < 0.25 {
                continue;
            }
            let h = 5. + random.next() * 12.2;
            let variant = (random.next() * 4.) as usize;
            p.y -= 0.26 + smooth((dist - 192.) / 9.) * smooth((204. - dist) / 6.) * 7.;
            if gap < 10. && close.len() < 56 && close.iter().all(|q: &Vec3| q.distance(p) > 6.) {
                close.push(p);
                crate::baeume::tree(m, p, variant, h, TAU * random.next());
            } else {
                let u = variant as f32 * 0.25;
                m.quad(
                    [p; 4],
                    vec3(h * 0.5, h, 0.),
                    Vec3::splat(0.63 + 0.36 * random.next()),
                    0.,
                    TREE,
                    uvs(u + 0.0007, 0., u + 0.2493, 1.),
                );
            }
        }
    }
}

fn village(x: f32, z: f32) -> bool {
    (x > 14. && x < 158. && z > 119. && z < 170.)
        || (x > 148. && x < 189. && z > 34. && z < 95.)
        || (x < -21. && x > -89. && z.abs() < 90.)
        || ((x - 63.).abs() < 21. && z.abs() < 28.)
}

fn house(m: &mut Mesh, p: Vec3, w: f32, id: usize) {
    let h = w * 0.71;
    let d = w * 1.38;
    let y = p + UP * h;
    let paint = [0xffe9cb, 0xe6dccf, 0xe9eff5, 0xd3c6b7][id % 4];
    m.block(p + UP * (h - 5.) * 0.5, vec3(w, h + 5., d), paint);
    m.block(
        y - UP * h * 0.17,
        vec3(w + 0.08, h * 0.36, d + 0.08),
        0x6a4432,
    );
    for side in [-1., 1.] {
        let slope = vec3(w * 0.62, -w * 0.27 * side, 0.);
        let ridge = y + vec3(side * w * 0.31, w * 0.08, 0.);
        m.prism(ridge, slope, UP * 0.35, Vec3::Z * (d + 1.8), rgb(0x452a22));
        m.prism(
            ridge + UP * 0.31,
            slope,
            UP * 0.37,
            Vec3::Z * (d + 1.8),
            rgb(0xf6faff),
        );
        let gable = y + Vec3::Z * d * 0.5 * side;
        m.quad(
            [
                gable - Vec3::X * w * 0.5,
                gable + Vec3::X * w * 0.5,
                gable + UP * w * 0.22,
                gable + UP * w * 0.22,
            ],
            Vec3::Z * side,
            rgb(0x6a4432),
            0.,
            0.,
            uvs(0., 0., 1., 1.),
        );
        for floor in [0.26, 0.77] {
            for i in -2..=2 {
                let c = p + vec3(w * 0.51 * side, h * floor, d * 0.174 * i as f32);
                let a = Vec3::Z * w * 0.055;
                let b = UP * h * 0.096;
                m.quad(
                    [c - a - b, c + a - b, c + a + b, c - a + b],
                    Vec3::X * side,
                    rgb(0x30485e),
                    0.38,
                    15.,
                    uvs(0., 0., 1., 1.),
                );
            }
            for i in -1..=1 {
                let c = p + vec3(w * 0.28 * i as f32, h * floor, d * 0.51 * side);
                m.block(c, vec3(w * 0.117, h * 0.187, 0.09), 0x314453);
            }
        }
        m.block(
            y + vec3(w * 0.555 * side, -h * 0.339, 0.),
            vec3(w * 0.16, 0.18, d * 0.91),
            0x593426,
        );
        m.block(
            y + vec3(w * 0.62 * side, -h * 0.282, 0.),
            vec3(0.14, 0.84, d * 0.91),
            0x774832,
        );
    }
    m.block(
        y + vec3(w * 0.26, 0.79, -w * 0.32),
        vec3(0.83, 2.8, 0.76),
        0xbaa99a,
    );
}

fn chapel(m: &mut Mesh, p: Vec3) {
    house(m, p - Vec3::Z * 7., 8.6, 0);
    m.block(p + UP * 5., vec3(4.4, 18., 4.4), 0xfff4d5);
    for (h, w) in [(9., 4.62), (13., 4.85), (13.6, 4.96)] {
        m.block(p + UP * h, vec3(w, 0.33, w), 0x977662);
    }
    for i in 0..4 {
        let a = i as f32 * TAU / 4.;
        let normal = vec3(a.sin(), 0., a.cos());
        let right = UP.cross(normal);
        for x in [-0.46, 0.46] {
            let c = p + UP * 11.1 + normal * 2.23 + right * x;
            m.quad(
                [
                    c - right * 0.3 - UP,
                    c + right * 0.3 - UP,
                    c + right * 0.3 + UP,
                    c - right * 0.3 + UP,
                ],
                normal,
                rgb(0x2d2726),
                0.,
                0.,
                uvs(0., 0., 1., 1.),
            );
        }
    }
    for i in 0..12 {
        let at = |j: i32, h: f32, r: f32| {
            let a = j as f32 * TAU / 12.;
            p + vec3(r * a.sin(), h, r * a.cos())
        };
        let rings = [
            (13.71, 3.55),
            (14.6, 2.18),
            (15.75, 2.51),
            (16.65, 2.3),
            (18.7, 0.92),
            (23., 0.12),
        ];
        for pair in rings.windows(2) {
            let [(a, r), (b, t)] = [pair[0], pair[1]];
            m.face(
                [at(i, a, r), at(i + 1, a, r), at(i + 1, b, t), at(i, b, t)],
                rgb(0x3c6567),
                0.,
            );
        }
    }
    m.block(p + UP * 23.9, vec3(0.15, 2., 0.15), 0xa87a3a);
    m.block(p + UP * 24.3, vec3(1.2, 0.12, 0.12), 0xa87a3a);
}

pub(super) fn build(m: &mut Mesh) {
    let b = Basin::new();
    b.mesh(m);
    mountains(m);
    forest(m, &b);
    for i in 0..8 {
        for j in 0..2 {
            let x = 19. + i as f32 * 18. + j as f32 * 4.;
            let z = 126. + j as f32 * 21. + (i as f32 * 4.1).sin() * 4.;
            if j == 0 && i == 4 {
                continue;
            }
            house(m, b.sample(x, z).0, 8.5 + (i % 3) as f32, i + j);
        }
    }
    chapel(m, b.sample(91., 126.).0);
    for i in 0..8 {
        house(
            m,
            b.sample(-55. - (i % 2) as f32 * 10., -78. + i as f32 * 21.)
                .0,
            10.4,
            i,
        );
    }
    for (i, (x, z)) in [(164., 61.), (61., -9.)].into_iter().enumerate() {
        crate::huette::chalet(m, b.sample(x, z).0, 1., i);
    }
}
