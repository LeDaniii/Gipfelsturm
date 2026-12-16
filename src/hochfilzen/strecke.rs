use super::*;

fn grooves(m: &mut Mesh) {
    // Doppelspur am rechten Rand. Zwei schmale Kanten fangen das Seitenlicht ein.
    for side in [-1., 1.] {
        for k in 0..=1150 {
            let s = 54. + k as f32 * 0.5;
            let x = width(s) - 1.34 + side * 0.143;
            let fade = smooth((s - 54.).min(629. - s) / 8.);
            for (j, (dx, luma)) in [(-0.066, 1.), (-0.043, 0.12), (0.039, 0.35), (0.056, 1.52)]
                .into_iter()
                .enumerate()
            {
                let id = m.v.len() as u32;
                m.v.push(Vertex {
                    p: offset(s, x + dx) + UP * 0.012,
                    n: UP,
                    col: [1.; 4],
                    kind: 6.,
                    uv: vec2(1. + (luma - 1.) * fade, 0.),
                });
                if j * k > 0 {
                    join_grid(m, id, 4);
                }
            }
        }
    }
}

fn fence(m: &mut Mesh, start: f32, count: usize, side: f32, full: bool) {
    let point = |s: f32| snow(s, (width(s) + 0.91) * side) - UP * 0.12;
    let h = UP * 1.14;
    for i in 0..=count {
        let s = start + 4. * i as f32;
        let a = point(s);
        m.block(
            a + UP * 0.46,
            vec3(0.081, 1.48, 0.081),
            if full { NAVY } else { 0xdb4025 },
        );
        if i == count {
            break;
        }
        let b = point(s + 4.);
        let face = (b - a).cross(UP).normalize() * -side;
        if full || i % 6 == 1 {
            let (row, col) = match i % 7 {
                1 | 5 => (103, RED),
                2 => (0, NAVY),
                3 => (107, BLUE),
                6 => (104, NAVY),
                _ => (102, BLUE),
            };
            let front = (b - a) * -side;
            let p = (a + b) * 0.5;
            m.quad(
                [a + h, b + h, b, a],
                face,
                rgb(col),
                0.,
                0.,
                uvs(0., 0., 1., 1.),
            );
            // Beide Füße folgen dem Längsgefälle.
            let (l, r) = (
                p - 0.5 * front + face * 0.065,
                p + 0.5 * front + face * 0.065,
            );
            let v = row as f32 * 0.25;
            m.quad(
                [l + h, r + h, r, l],
                face,
                rgb(col),
                0.,
                LOGO,
                uvs(0.001, v + 0.001, 0.999, v + 0.249),
            );
        } else {
            m.quad(
                [a + h, b + h, b, a],
                face,
                rgb(0xf53f1d),
                0.,
                crate::geometry::NET,
                uvs(0., 0., 32., 9.),
            );
            m.beam(a + h, b + h, 0.031, 0xed3e23);
        }
    }
}

fn direction(m: &mut Mesh, s: f32, sign: f32) {
    let p = snow(s, -sign * (width(s) + 1.55));
    let forward = tangent(s);
    let r = forward.cross(UP).normalize();
    let x = r * 0.86;
    let y = UP * 0.53;
    let c = p + UP * 1.59;
    m.block(p + UP * 0.81, vec3(0.075, 2.1, 0.075), NAVY);
    let uv = if sign > 0. {
        uvs(0., 0., 1., 1.)
    } else {
        uvs(1., 0., 0., 1.)
    };
    let c = c - forward * 0.09;
    m.quad(
        [c - x + y, c + x + y, c + x - y, c - x - y],
        -forward,
        rgb(RED),
        0.,
        18.,
        uv,
    );
}

fn crane(m: &mut Mesh, s: f32) {
    let p = snow(s, -width(s) - 1.85);
    let f = tangent(s);
    let r = f.cross(UP).normalize();
    let axis = p + UP * 3.65;
    let head = axis + r * 7.9 + UP * 3.31 - f * 2.7;
    let tail = axis - (head - axis) * 0.33;
    for sign in [-1., 1.] {
        m.beam(p + f * sign, axis, 0.19, 0x353d49);
        m.beam(tail + f * 0.19 * sign, head, 0.119, 0x202730);
    }
    m.block(tail, vec3(1.37, 0.85, 1.25), 0x212633);
    m.beam(axis, axis + UP * 1.45, 0.11, 0x111526);
    m.beam(tail, axis + UP * 1.45, 0.036, 0x0f1721);
    m.beam(axis + UP * 1.45, head, 0.036, 0x0f1721);
    m.beam(head, head - UP * 0.53, 0.13, 0x18202d);
    m.prism(
        head - UP * 0.69,
        r * 0.52,
        UP * 0.41,
        -f * 0.87,
        rgb(0x161b22),
    );
    m.prism(
        head - UP * 0.75 - f * 0.54,
        r * 0.3,
        UP * 0.29,
        -f * 0.28,
        rgb(0x203951),
    );
    m.block(head - UP * 0.52 - f * 0.47, Vec3::splat(0.083), RED);
}

fn underpass(m: &mut Mesh) {
    let s = 572.;
    let right = tangent(s).cross(UP).normalize();
    let p = centre(s);
    let f = tangent(s);
    let arch = |i: usize, z: f32, r: f32| {
        let a = i as f32 * TAU / 64.;
        p + right * (r * a.cos()) + UP * (r * a.sin() * 0.79 + 1.23) + f * z
    };
    for i in 0..32 {
        for j in 0..56 {
            let z = j as f32 * 0.125 - 3.5;
            let z1 = z + 0.125;
            let (r, r1) = if j % 2 == 0 {
                (7.92, 7.85)
            } else {
                (7.85, 7.92)
            };
            let color = if j % 2 == 0 { 0x92a0a9 } else { 0x6a7886 };
            m.face(
                [
                    arch(i, z, r),
                    arch(i + 1, z, r),
                    arch(i + 1, z1, r1),
                    arch(i, z1, r1),
                ],
                rgb(color),
                0.,
            );
        }
        let edge = |i, z| arch(i, z, 8.24) + UP * 0.12;
        for side in [-1., 1.] {
            let z = side * 3.5;
            m.quad(
                [
                    arch(i, z, 7.92),
                    arch(i + 1, z, 7.92),
                    edge(i + 1, z),
                    edge(i, z),
                ],
                f * side,
                rgb(0x9ca9b0),
                0.,
                0.,
                uvs(0., 0., 1., 1.),
            );
            let top = |k| {
                let q = edge(k, z);
                q + UP * (p.y + 8.06 + f.y * z - q.y)
            };
            m.quad(
                [edge(i, z), edge(i + 1, z), top(i + 1), top(i)],
                f * side,
                rgb(0x697885),
                0.,
                0.,
                uvs(0., 0., 1., 1.),
            );
        }
    }
    for side in [-1., 1.] {
        let base = p + right * 8.15 * side;
        m.prism(
            base - UP * 0.37,
            right * 0.57,
            UP * 4.,
            -f * 7.,
            rgb(0x687686),
        );
        let fill = |t: f32, z: f32| {
            let x = side * (8.1 + 10. * t);
            let y = 7.6 * (1. - t).powf(1.1) - 2.5 * t;
            p + right * x + UP * y + f * (z * (3.46 + t * 3.2))
        };
        for j in 0..8 {
            let t = j as f32 / 8.;
            let u = t + 0.125;
            let a = fill(t, -1.);
            let b = fill(u, -1.);
            let c = fill(t, 1.);
            let d = fill(u, 1.);
            m.quad(
                [a, b, d, c],
                (UP + right * side).normalize(),
                Vec3::ONE,
                0.,
                14.,
                uvs(0., 0., 1., 1.),
            );
            for (l, r, n) in [(a, b, -f), (c, d, f)] {
                m.quad(
                    [l, r, r - UP * 9., l - UP * 9.],
                    n,
                    rgb(0x82919b),
                    0.,
                    0.,
                    uvs(0., 0., 1., 1.),
                );
            }
        }
        for j in 0..4 {
            let q = base + UP * (0.39 + j as f32 * 0.41) - f * 3.56;
            m.prism(
                q,
                right * 0.55,
                UP * 0.409,
                -f * 0.15,
                rgb(if j % 2 == 0 { RED } else { ICE }),
            );
        }
        let end = p + right * side * 7.43;
        for z in [-2.4, 0., 2.4] {
            m.prism(
                end + UP * 3.1 + f * z,
                right * 0.15,
                UP * 0.19,
                -f * 1.6,
                rgb(ICE),
            );
        }
    }
    m.prism(
        p + UP * 7.79,
        right * 16.36,
        UP * 0.68,
        -f * 6.92,
        rgb(0x7d8b98),
    );
    m.prism(p + UP * 8.24, right * 16.69, UP * 0.35, -f * 7.01, rgb(ICE));
    for z in [-3.15, 3.15] {
        let c = p + UP * 8.4 + f * z;
        for i in -4..=4 {
            let post = c + right * 2. * i as f32;
            m.beam(post, post + UP * 1.07, 0.076, STEEL);
        }
        for h in [0.53, 1.04] {
            m.beam(
                c - right * 8. + UP * h,
                c + right * 8. + UP * h,
                0.084,
                STEEL,
            );
        }
    }
    let beam = p + UP * 8.18 - f * 3.68;
    m.prism(beam, right * 18., UP * 1.71, -f * 0.35, rgb(NAVY));
    for (x, row, col) in [(-6., 103, RED), (0., 102, NAVY), (6., 103, RED)] {
        logo(m, beam + right * x - f * 0.21, right * 5.96, 1.65, row, col);
    }
}

pub(super) fn build(m: &mut Mesh) {
    grooves(m);
    for side in [-1., 1.] {
        fence(m, -60., if side > 0. { 2 } else { 30 }, side, true);
        if side > 0. {
            fence(m, 20., 10, side, true);
        }
        for k in 0..=69 {
            let s = 64. + 8.25 * k as f32;
            if (560.0..584.).contains(&s) {
                continue;
            }
            let p = snow(s, side * (width(s) + 0.33));
            m.block(p + UP * 0.23, vec3(0.079, 0.62, 0.079), BLUE);
            m.block(p + UP * 0.56, vec3(0.087, 0.155, 0.087), 0xfda72a);
        }
    }
    for (s, n, side, full) in [
        (61., 14, -1., false),
        (145., 11, 1., false),
        (213., 17, -1., true),
        (294., 13, -1., false),
        (359., 16, 1., false),
        (428., 16, -1., false),
        (513., 12, 1., true),
        (586., 13, -1., true),
    ] {
        fence(m, s, n, side, full);
    }
    for (s, sign) in [
        (75., 1.),
        (93., 1.),
        (153., -1.),
        (225., 1.),
        (258., 1.),
        (282., 1.),
        (365., -1.),
        (387., -1.),
        (437., 1.),
        (464., 1.),
        (553., -1.),
        (596., 1.),
        (615., 1.),
    ] {
        direction(m, s, sign);
    }
    for s in [
        81., 118., 162., 201., 245., 298., 351., 396., 441., 487., 526., 608.,
    ] {
        let p = snow(s, width(s) + 1.94);
        let x = tangent(s).cross(UP).normalize();
        m.block(p + UP * 3.8, vec3(0.145, 8.4, 0.145), 0x4a5561);
        m.beam(p + UP * 7.6, p + UP * 8.26 - x * 1.49, 0.112, 0x4a5561);
        m.block(p + UP * 8.21 - x * 1.47, vec3(0.83, 0.22, 0.68), 0x18283c);
        m.block(p + UP * 8.08 - x * 1.47, vec3(0.74, 0.063, 0.59), 0xfff6df);
    }
    crane(m, 345.);
    underpass(m);
}
