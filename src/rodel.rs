//! Procedural sled and Blender rider. The seat centre is above the origin, the nose points along -Z.
use crate::kit::Kit;
use std::f32::consts::{PI, TAU};

type V = [f32; 3];
const X: V = [1., 0., 0.];
const Y: V = [0., 1., 0.];
const Z: V = [0., 0., 1.];
const INK: V = [0.064, 0.083, 0.12];
const SNOW: V = [0.94, 0.946, 0.93];
const METAL: V = [0.667, 0.694, 0.73];

#[derive(Clone, Copy)]
pub struct Vertex {
    pub pos: V,
    pub uv: [f32; 2],
    pub normal: V,
    pub color: V,
    pub shine: f32,
    pub material: u8,
    pub upper_body: bool,
}
#[derive(Default)]
pub struct Model {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
    // Augenpunkt des zuletzt eingepassten Fahrers, im Raum des Modells.
    pub(crate) eyes: [f32; 3],
}

fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn mul(a: V, s: f32) -> V {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V, b: V) -> V {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(v: V) -> V {
    mul(v, 1. / dot(v, v).sqrt().max(1e-8))
}
fn offset(p: V, v: V, s: f32) -> V {
    add(p, mul(v, s))
}
fn mix(a: V, b: V, s: f32) -> V {
    offset(a, sub(b, a), s)
}
fn shade(c: V, f: f32) -> V {
    mul(c, f).map(|v| v.min(1.))
}

#[derive(Clone, Copy)]
struct Frame {
    p: V,
    x: V,
    y: V,
    z: V,
}
impl Frame {
    fn new(p: V, y: V, across: V) -> Self {
        let y = unit(y);
        let z = unit(cross(across, y));
        let x = cross(y, z);
        Self { p, x, y, z }
    }
    fn at(self, x: f32, y: f32, z: f32) -> V {
        offset(offset(offset(self.p, self.x, x), self.y, y), self.z, z)
    }
}
struct Sculpt {
    m: Model,
    hi: bool,
}
impl Sculpt {
    fn n(&self, a: usize, b: usize) -> usize {
        if self.hi {
            a
        } else {
            b
        }
    }
    fn start(&self) -> u32 {
        self.m.vertices.len() as u32
    }
    fn v(&mut self, pos: V, normal: V, color: V, shine: f32) {
        self.m.vertices.push(Vertex {
            pos,
            uv: [pos[0] + pos[2] * 0.55, pos[1] + pos[2] * 0.67],
            normal,
            color,
            shine,
            material: 0,
            upper_body: false,
        })
    }
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.m.indices.extend_from_slice(&[a, b, c, a, c, d])
    }
    fn join(&mut self, n: usize, closed: bool) {
        let n = n as u32;
        let b = self.start() - n;
        let count = if closed { n } else { n - 1 };
        for i in 0..count {
            let j = if i + 1 == n { 0 } else { i + 1 };
            self.quad(b - n + i, b - n + j, b + j, b + i)
        }
    }
    // Successive rings follow the local Y axis. Sloped normals preserve rounded shoulders and folds.
    fn loft(&mut self, f: Frame, n: usize, rows: &[(f32, f32, f32, f32)], color: V, shine: f32) {
        for (i, &(h, w, d, bias)) in rows.iter().enumerate() {
            let (h0, w0, d0, b0) = rows[i.saturating_sub(1)];
            let (h1, w1, d1, b1) = rows[(i + 1).min(rows.len() - 1)];
            for j in 0..n {
                let (s, c) = (TAU * j as f32 / n as f32).sin_cos();
                let a = add(mul(f.x, -w * s), mul(f.z, -d * c));
                let b = add(
                    mul(f.y, h1 - h0),
                    add(mul(f.x, c * (w1 - w0)), mul(f.z, b1 - b0 - s * (d1 - d0))),
                );
                let normal = unit(cross(a, b));
                self.v(f.at(w * c, h, bias - d * s), normal, color, shine);
            }
            if i > 0 {
                self.join(n, true)
            }
        }
        let count = n as u32;
        let front = self.start() - count;
        let back = self.start() - count * rows.len() as u32;
        for i in 1..count - 1 {
            self.m.indices.extend_from_slice(&[
                front,
                front + i,
                front + i + 1,
                back,
                back + i + 1,
                back + i,
            ])
        }
    }
    fn pipe(&mut self, path: &[V], r: f32, c: V, shine: f32, n: usize) {
        let dir = unit(sub(path[1], path[0]));
        let mut x = if dir[0].abs() < 0.87 { X } else { Y };
        for (i, &p) in path.iter().enumerate() {
            let f = Frame::new(
                p,
                sub(path[(i + 1).min(path.len() - 1)], path[i.saturating_sub(1)]),
                x,
            );
            x = f.x;
            for k in 0..n {
                let (s, b) = (TAU * k as f32 / n as f32).sin_cos();
                let norm = sub(mul(x, b), mul(f.z, s));
                self.v(offset(p, norm, r), norm, c, shine)
            }
            if i > 0 {
                self.join(n, true)
            }
        }
    }
    #[allow(clippy::too_many_arguments)]
    fn beam(&mut self, a: V, b: V, across: V, w: f32, h: f32, c: V, shine: f32) {
        let d = sub(b, a);
        let f = Frame::new(a, d, across);
        let len = dot(d, d).sqrt();
        let k = if self.hi { 0.19 } else { 0. };
        let profile = [
            (-w, -h * (1. - k)),
            (-w * (1. - k), -h),
            (w * (1. - k), -h),
            (w, -h * (1. - k)),
            (w, h * (1. - k)),
            (w * (1. - k), h),
            (-w * (1. - k), h),
            (-w, h * (1. - k)),
        ];
        for i in 0..8 {
            if !self.hi && i % 2 == 0 {
                continue;
            }
            let (x, z) = profile[i];
            let (u, v) = profile[(i + 1) % 8];
            let normal = unit(add(mul(f.x, v - z), mul(f.z, x - u)));
            let t = self.start();
            for y in [0., len] {
                self.v(f.at(x, y, z), normal, c, shine);
                self.v(f.at(u, y, v), normal, c, shine)
            }
            self.quad(t, t + 2, t + 3, t + 1)
        }
        for y in [0., len] {
            let t = self.start();
            for &(x, z) in &profile {
                self.v(
                    f.at(x, y, z),
                    mul(f.y, if y == 0. { -1. } else { 1. }),
                    shade(c, 0.84),
                    shine,
                )
            }
            for i in 1..7 {
                let mut tri = [t, t + i, t + i + 1];
                if y > 0. {
                    tri.swap(1, 2)
                }
                self.m.indices.extend_from_slice(&tri);
            }
        }
    }
    fn screw(&mut self, p: V, axis: V) {
        let f = Frame::new(p, axis, Y);
        self.loft(
            f,
            10,
            &[
                (-0.001, 0.011, 0.011, 0.),
                (0.002, 0.011, 0.011, 0.),
                (0.003, 0.007, 0.007, 0.),
                (0.005, 0.006, 0.006, 0.),
            ],
            METAL,
            0.89,
        );
        self.beam(
            f.at(-0.004, 0.005, 0.),
            f.at(0.004, 0.005, 0.),
            axis,
            0.0004,
            0.0009,
            INK,
            0.3,
        );
    }
}

const ASH: V = [0.785, 0.52, 0.288];
const AMBER: V = [0.66, 0.383, 0.18];
const RED: V = [0.69, 0.062, 0.083];
const LINEN: V = [0.94, 0.842, 0.689];
fn width(kit: Kit) -> f32 {
    [0.209, 0.236, 0.191][kit.sled]
}

impl Sculpt {
    fn runner(&mut self, side: f32, kit: Kit) {
        let wood = [ASH, [0.88, 0.67, 0.41], [0.35, 0.146, 0.064]][kit.sled];
        let dark = [AMBER, [0.66, 0.40, 0.21], [0.125, 0.062, 0.047]][kit.sled];
        let x = side * width(kit);
        let rise = [0.202, 0.237, 0.135][kit.sled];
        let tail = [0.485, 0.62, 0.55][kit.sled];
        let n = self.n(46, 17);
        // Profile follows a steam-bent laminated rail. The return is tapered at the grip.
        let mut spine = vec![
            ([x, 0.036, tail], Y, 1.),
            ([x, 0.029, tail - 0.012], Y, 1.),
            ([x, 0.029, -0.51], Y, 1.),
        ];
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let (s, c) = (t * PI * 1.516).sin_cos();
            spine.push((
                [x, 0.029 + rise * (1. - c), -0.51 - 0.22 * s],
                unit([0., 0.22 * c, rise * s]),
                1. - 0.33 * t,
            ));
        }
        spine.push(([x, 0.202, -0.292], mul(Z, -1.), 0.61));
        spine.push(([x, 0.195, -0.292], mul(Z, -1.), 0.44));
        let profile = [
            (-0.015, -0.023),
            (-0.019, -0.019),
            (-0.019, 0.019),
            (-0.015, 0.023),
            (0.015, 0.023),
            (0.019, 0.019),
            (0.019, -0.019),
            (0.015, -0.023),
        ];
        let strip =
            |this: &mut Self, a: (f32, f32), b: (f32, f32), color: V, shine: f32, count: usize| {
                for (i, &(p, v, k)) in spine[..count].iter().enumerate() {
                    let normal = unit(add(mul(X, a.1 - b.1), mul(v, b.0 - a.0)));
                    let tint = shade(color, 1. - 0.045 * ((i as f32) * 0.37).sin());
                    for (u, w) in [a, b] {
                        this.v(offset(offset(p, v, w * k), X, u), normal, tint, shine)
                    }
                    if i > 0 {
                        this.join(2, false)
                    }
                }
            };
        for i in 0..8 {
            let a = profile[i];
            let b = profile[(i + 1) % 8];
            if self.hi && (i == 1 || i == 5) {
                let mut prev = a;
                for (end, tint) in [
                    (0.21, 0.89),
                    (0.26, 0.64),
                    (0.55, 1.),
                    (0.59, 0.68),
                    (1., 0.92),
                ] {
                    let next = (a.0, a.1 + (b.1 - a.1) * end);
                    strip(self, prev, next, shade(wood, tint), 0.39, spine.len());
                    prev = next;
                }
            } else {
                strip(
                    self,
                    a,
                    b,
                    if i % 2 == 0 { wood } else { dark },
                    0.4,
                    spine.len(),
                )
            }
        }
        for &(p, v, k) in &[spine[0], *spine.last().unwrap()] {
            let mut norm = cross(X, v);
            let first = p[2] > 0.4;
            if !first {
                norm = mul(norm, -1.)
            }
            let t = self.start();
            for (a, b) in profile {
                self.v(offset(offset(p, X, a), v, b * k), norm, dark, 0.27)
            }
            for i in 1..7 {
                let mut tri = [t, t + i, t + i + 1];
                if first {
                    tri.swap(1, 2)
                }
                self.m.indices.extend_from_slice(&tri)
            }
        }
        if self.hi {
            // Fine lines run along the grain, continuing around each bent tip.
            for face in [-1., 1.] {
                for j in 0..7 {
                    let mut k = 0;
                    let mut line = |this: &mut Self, p: V, v: V, scale: f32, dist: f32| {
                        let a = j as f32 * 1.93 + side;
                        let wobble =
                            (dist * 8. + a).sin() * 0.00075 + (dist * 13. - a).sin() * 0.00052;
                        let width = 0.00037 + 0.00026 * (a + dist * 5.).sin();
                        let y = (j as f32 - 3.) * 0.0054 + wobble;
                        let tint = shade(
                            wood,
                            if j % 3 == 0 { 0.74 } else { 0.87 } + 0.12 * (a + dist * 7.).sin(),
                        );
                        let base = offset(p, X, face * 0.01914);
                        for delta in [face * width, -face * width] {
                            this.v(
                                offset(base, v, scale * (y + delta)),
                                mul(X, face),
                                tint,
                                0.38,
                            )
                        }
                        if k > 0 {
                            this.join(2, false)
                        }
                        k += 1
                    };
                    for i in 0..14 {
                        let t = i as f32 / 14.;
                        line(self, mix(spine[1].0, spine[2].0, t), Y, 1., t)
                    }
                    for (i, &(p, v, k)) in spine[2..].iter().enumerate() {
                        line(self, p, v, k, 1. + i as f32 * 0.022)
                    }
                }
            }
        }
        let mut blade = [
            (-0.016, -0.022),
            (-0.016, -0.027),
            (-0.013, -0.029),
            (0.013, -0.029),
            (0.016, -0.027),
            (0.016, -0.022),
        ];
        for point in &mut blade {
            point.0 *= [1., 0.76, 1.56][kit.rail];
        }
        let steel = [METAL, [0.34, 0.57, 0.78], [0.302, 0.331, 0.382]][kit.rail];
        for i in 0..5 {
            strip(
                self,
                blade[i + 1],
                blade[i],
                if i % 2 == 0 { steel } else { SNOW },
                0.93,
                n / 3 + 3,
            )
        }
        if kit.sled == 2 {
            self.beam(
                [x, 0.056, 0.405],
                [side * 0.19, 0.268, -0.21],
                X,
                0.012,
                0.013,
                INK,
                0.57,
            );
            self.beam(
                [x, 0.056, -0.405],
                [side * 0.19, 0.268, 0.21],
                X,
                0.012,
                0.013,
                RED,
                0.66,
            );
        }
        if kit.sled == 1 {
            self.beam(
                [x, 0.048, 0.47],
                [side * 0.184, 0.285, 0.30],
                X,
                0.015,
                0.021,
                wood,
                0.42,
            );
        }
        if kit.rail != 0 {
            self.beam(
                [x + side * 0.0194, 0.023, tail - 0.03],
                [x + side * 0.0194, 0.023, -0.48],
                X,
                0.0016,
                0.006,
                if kit.rail == 1 {
                    [0.045, 0.52, 0.94]
                } else {
                    [0.99, 0.57, 0.079]
                },
                0.74,
            );
        }
        for s in [-1., 1.] {
            let foot = [x, 0.049, s * 0.246];
            let top = [side * 0.187, 0.281, s * 0.196];
            self.beam(foot, top, X, 0.018, 0.024, wood, 0.38);
            self.beam(
                [side * 0.191, 0.27, s * 0.2],
                [x, 0.038, s * 0.118],
                X,
                0.008,
                0.009,
                dark,
                0.4,
            );
            if self.hi {
                self.screw([x + 0.019 * side, 0.03, s * 0.246], mul(X, side));
                self.screw([0.21 * side, 0.284, s * 0.196], mul(X, side));
            }
        }
        self.beam(
            [side * 0.187, 0.292, 0.338],
            [side * 0.187, 0.292, -0.335],
            X,
            0.022,
            0.015,
            wood,
            0.42,
        );
        if self.hi {
            for z in [0.315, -0.309] {
                self.screw([0.21 * side, 0.292, z], mul(X, side))
            }
            for i in 0..5 {
                let y = 0.282 + i as f32 * 0.005;
                self.pipe(
                    &[
                        [0.209 * side, y, 0.334],
                        [0.209 * side, y + 0.001, 0.05],
                        [0.209 * side, y, -0.33],
                    ],
                    0.00055,
                    shade(dark, 0.95 + i as f32 * 0.042),
                    0.21,
                    4,
                );
            }
        }
    }
    fn sled(&mut self, kit: Kit) {
        let cloth = [RED, [0.048, 0.326, 0.48], [0.95, 0.155, 0.038]][kit.sled];
        let trim = if kit.sled == 2 { INK } else { LINEN };
        if kit.sled == 1 {
            for j in -2..=2 {
                let x = j as f32 * 0.069;
                self.beam(
                    [x, 0.30, 0.389],
                    [x, 0.30, -0.275],
                    X,
                    0.031,
                    0.012,
                    ASH,
                    0.34,
                );
            }
            self.beam(
                [-0.191, 0.276, 0.367],
                [0.191, 0.276, 0.367],
                Y,
                0.014,
                0.023,
                AMBER,
                0.4,
            );
            for s in [-1., 1.] {
                self.runner(s, kit);
                self.beam(
                    [-0.217, 0.263, 0.196 * s],
                    [0.217, 0.263, 0.196 * s],
                    Y,
                    0.016,
                    0.024,
                    AMBER,
                    0.4,
                );
                self.beam(
                    [s * 0.115, 0.315, -0.26],
                    [s * 0.115, 0.315, 0.39],
                    X,
                    0.022,
                    0.003,
                    cloth,
                    0.12,
                );
            }
            return;
        }
        for side in [-1., 1.] {
            self.runner(side, kit);
            self.beam(
                [-0.217, 0.263, 0.196 * side],
                [0.217, 0.263, 0.196 * side],
                Y,
                0.016,
                0.024,
                AMBER,
                0.4,
            );
        }
        // Alternating over-under strips, with coloured selvages and wrapped outer ends.
        self.beam(
            [0., 0.295, -0.263],
            [0., 0.295, 0.263],
            X,
            0.187,
            0.007,
            INK,
            0.1,
        );
        for axis in 0..2 {
            let (along, across, len, width, n, m) = if axis == 0 {
                (X, Z, 0.187, 0.264, 12, 9)
            } else {
                (Z, X, 0.264, 0.187, 9, 12)
            };
            if !self.hi && axis == 1 {
                continue;
            }
            for i in 0..n {
                let half = width / n as f32;
                let centre = -width + half * (2 * i + 1) as f32;
                let mut prev = -0.99;
                let colors: &[(f32, V)] = if self.hi {
                    &[
                        (-0.77, trim),
                        (-0.59, INK),
                        (0.59, cloth),
                        (0.77, INK),
                        (0.99, trim),
                    ]
                } else {
                    &[(0.54, cloth), (0.99, trim)]
                };
                for &(end, col) in colors {
                    let mut k = 0;
                    let mut row = |this: &mut Self, d: f32, h: f32, normal: V, tint: f32| {
                        for b in [prev, end] {
                            let p = add(
                                add(mul(along, d), mul(across, centre + b * half)),
                                mul(Y, h),
                            );
                            this.v(p, normal, shade(col, tint), 0.073)
                        }
                        if k > 0 {
                            let j = this.start() - 4;
                            if axis == 0 {
                                this.quad(j, j + 1, j + 3, j + 2)
                            } else {
                                this.quad(j, j + 2, j + 3, j + 1)
                            }
                        }
                        k += 1
                    };
                    if axis == 0 {
                        row(self, -0.211, 0.276, mul(X, -1.), 0.7);
                        row(self, -0.211, 0.301, mul(X, -1.), 0.9);
                        row(self, -0.204, 0.31, unit(sub(Y, X)), 1.);
                    }
                    row(self, -len, 0.311, Y, 1.);
                    if self.hi {
                        for j in 0..m {
                            let over = (i + j + axis) % 2 == 0;
                            row(
                                self,
                                -len + (j as f32 + 0.5) * 2. * len / m as f32,
                                if over { 0.316 } else { 0.306 },
                                Y,
                                if over { 1. } else { 0.75 },
                            );
                        }
                    }
                    row(self, len, 0.311, Y, 1.);
                    if axis == 0 {
                        row(self, 0.204, 0.31, unit(add(X, Y)), 1.);
                        row(self, 0.211, 0.301, X, 0.9);
                        row(self, 0.211, 0.276, X, 0.7)
                    }
                    prev = end;
                }
            }
        }
    }
}

impl Sculpt {
    fn rope(&mut self, side: f32, hand: V, ridden: bool, kit: Kit) {
        let anchor = [side * width(kit), [0.153, 0.178, 0.113][kit.sled], -0.713];
        let mut path = vec![];
        for i in 0..=self.n(18, 6) {
            let t = i as f32 / self.n(18, 6) as f32;
            let mut p = mix(anchor, hand, t);
            if ridden {
                p[1] -= 0.048 * t * (1. - t);
                p[0] -= side * 0.21 * t * (1. - t);
            } else {
                p[1] = 0.009 + (anchor[1] - 0.009) * (1. - t * 1.6).max(0.).powi(2);
                p[0] += 0.052 * side * (t * PI).sin();
            }
            path.push(p);
        }
        self.pipe(&path, 0.007, [0.156, 0.116, 0.084], 0.19, self.n(8, 4));
        if self.hi {
            for i in 0..4 {
                self.pipe(
                    &[
                        [
                            anchor[0] - 0.022,
                            anchor[1] - 0.009 + i as f32 * 0.006,
                            -0.717,
                        ],
                        [
                            anchor[0] - 0.022,
                            anchor[1] - 0.009 + i as f32 * 0.006,
                            -0.74,
                        ],
                        [
                            anchor[0] + 0.022,
                            anchor[1] - 0.009 + i as f32 * 0.006,
                            -0.74,
                        ],
                        [
                            anchor[0] + 0.022,
                            anchor[1] - 0.009 + i as f32 * 0.006,
                            -0.712,
                        ],
                    ],
                    0.0033,
                    if i == 1 { RED } else { INK },
                    0.14,
                    6,
                );
            }
            for i in 0..2 {
                let mut strand = Vec::new();
                for j in 0..path.len() - 1 {
                    for k in 0..3 {
                        let t = j as f32 + k as f32 / 3.;
                        let (s, c) = (t * 2.7 + PI * i as f32).sin_cos();
                        strand.push(add(
                            mix(path[j], path[j + 1], k as f32 / 3.),
                            [0.0065 * c, 0.0065 * s, -0.003 * s],
                        ))
                    }
                }
                self.pipe(&strand, 0.0013, if i == 0 { RED } else { LINEN }, 0.1, 4)
            }
        }
    }
}

#[path = "rodel/fahrer.rs"]
mod fahrer;
pub use fahrer::schi;

// Nach dem Abwurf werden Körper und Rodel in getrennten Bezugssystemen gezeichnet.
pub fn detached(
    mut reusable: Model,
    id: u8,
    look: crate::look::Look,
    rider: &crate::race::Rider,
    elapsed: f32,
    detail: bool,
) -> Model {
    reusable.vertices.clear();
    reusable.indices.clear();
    let mut m = Sculpt {
        m: reusable,
        hi: detail,
    };
    fahrer::rider(
        &mut m,
        id,
        look,
        rider.lean,
        rider.tuck,
        rider.brake,
        elapsed,
        rider.speed,
        rider.fall.signum() as f32,
    );
    m.m
}

/// Generate a local-space sled. Positive lean turns right. Braking takes priority over tucking.
#[allow(clippy::too_many_arguments)]
pub fn build(
    mut reusable: Model,
    kit: Kit,
    id: u8,
    look: crate::look::Look,
    lean: f32,
    tuck: f32,
    brake: f32,
    time: f32,
    speed: f32,
    detail: bool,
    rider: bool,
) -> Model {
    let cap = match (detail, rider) {
        (true, true) => 85000,
        (true, false) => 14000,
        (false, true) => 15000,
        (false, false) => 2000,
    };
    // Das Holzgestell ist starr. Nur Seil und Pose ändern sich pro Bild.
    use std::sync::OnceLock;
    static CACHE: [OnceLock<Model>; 18] = [const { OnceLock::new() }; 18];
    let sled = CACHE[kit.code() as usize * 2 + usize::from(detail)].get_or_init(|| {
        let mut base = Sculpt {
            m: Model::default(),
            hi: detail,
        };
        base.sled(kit);
        base.m
    });
    reusable.vertices.clear();
    reusable.indices.clear();
    reusable.vertices.reserve(cap);
    reusable.indices.reserve(cap * 6);
    reusable.vertices.extend_from_slice(&sled.vertices);
    reusable.indices.extend_from_slice(&sled.indices);
    let mut m = Sculpt {
        m: reusable,
        hi: detail,
    };
    if !rider {
        for s in [-1., 1.] {
            m.rope(s, [0., 0.009, -1.045], false, kit)
        }
        return m.m;
    }
    let lean = lean.clamp(-1., 1.);
    let brake = brake.clamp(0., 1.);
    let tuck = tuck.clamp(0., 1.) * (1. - brake);
    let hands = fahrer::rider(&mut m, id, look, lean, tuck, brake, time, speed, 0.);
    for (s, hand) in [-1., 1.].into_iter().zip(hands) {
        m.rope(s, hand, true, kit)
    }
    m.pipe(
        &[
            hands[0],
            offset(mix(hands[0], hands[1], 0.5), Y, -0.018),
            hands[1],
        ],
        0.009,
        INK,
        0.15,
        m.n(8, 4),
    );
    m.m
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_mesh_across_poses() {
        for detail in [false, true] {
            for id in 0..8 {
                let lean = if id & 1 == 0 { -1. } else { 1. };
                let tuck = if id & 2 == 0 { 0. } else { 1. };
                let brake = if id & 4 == 0 { 0. } else { 1. };
                let mesh = build(
                    Model::default(),
                    Kit::from_code(id).unwrap(),
                    id,
                    crate::look::Look {
                        racer: id % 4,
                        suit: id + 1,
                        helmet: id % 6,
                        lens: id % 5,
                    },
                    lean,
                    tuck,
                    brake,
                    id as f32,
                    38.,
                    detail,
                    true,
                );
                assert!(mesh.indices.len() <= 3 * if detail { 175000 } else { 24000 });
                assert!(mesh.vertices.len() <= if detail { 120000 } else { 20000 });
                assert_eq!(mesh.indices.len() % 3, 0);
                assert!(mesh
                    .indices
                    .iter()
                    .all(|&index| (index as usize) < mesh.vertices.len()));
                for v in &mesh.vertices {
                    assert!(v.pos.iter().all(|v| v.is_finite()));
                    assert!(v.pos[1] >= -0.001);
                    assert!((dot(v.normal, v.normal) - 1.).abs() < 0.001);
                    assert!(v
                        .color
                        .into_iter()
                        .chain([v.shine])
                        .all(|a| (0.0..=1.0).contains(&a)));
                }
            }
        }
    }
}
