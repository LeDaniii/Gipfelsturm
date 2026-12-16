use super::*;

const X: Vec3 = Vec3::X;
const Z: Vec3 = Vec3::Z;
const AMBER: u32 = 0xf69610;

fn flag(m: &mut Mesh, base: Vec3, h: f32, w: f32, id: usize) {
    let a = vec3(0.82, 0., 0.58);
    let b = a.cross(UP);
    let top = base + UP * h;
    let pole = if w > 1.8 { 0.068 } else { 0.036 };
    m.beam(base, top + UP * 0.1, pole, STEEL);
    let colors = match id % 8 {
        1 => [0x181b24, 0xdc1127, 0xfcc116],
        3 => [0x17409e, ICE, RED],
        5 => [0x04864f, ICE, RED],
        7 => [0x103981, ICE, RED],
        _ => [RED, ICE, RED],
    };
    let vertical = matches!(id % 8, 3 | 5 | 7);
    let pos = |u: f32, v: f32| {
        top + w
            * (a * u - UP * (v * 0.59 + u * u * 0.056)
                + b * (0.058 * (u * 9. + v * 0.61).sin() * u))
    };
    let phase = id as f32 % 57.;
    for i in 0..9 {
        let u = i as f32 / 9.;
        let t = u + 1. / 9.;
        for j in 0..3 {
            let v = j as f32 / 3.;
            let e = v + 1. / 3.;
            let col = colors[if vertical { i / 3 } else { j }];
            m.quad(
                [pos(u, v), pos(t, v), pos(t, e), pos(u, e)],
                b,
                rgb(col),
                0.,
                38.,
                uvs(u, phase, t, phase),
            );
        }
    }
}

fn grandstand(m: &mut Mesh, origin: f32) {
    let mut random = Rand(0x57f8ce32 ^ origin.to_bits());
    let base = vec3(-11.8, 0., origin);
    m.block(base - X * 3.1 + UP * 0.17, vec3(6.7, 1.22, 41.), STEEL);
    for j in 0..8 {
        let x = 0.76 * j as f32;
        let y = 1.07 + 0.462 * j as f32;
        let deck = base - X * x + UP * y;
        m.block(deck - UP * 0.18, vec3(0.76, 0.36, 41.), 0x94a2af);
        m.block(
            deck - X * 0.27 - UP * (y * 0.5),
            vec3(0.08, y, 41.),
            0x465569,
        );
        for lane in [-1., 1.] {
            for i in 0..23 {
                let z = lane * (1.12 + i as f32 * 0.82) + 0.155 * (random.next() - 0.5);
                let p = deck + Z * z + X * 0.13 * (random.next() - 0.5);
                let id = (50000. * random.next()) as usize;
                if id.is_multiple_of(28) {
                    continue;
                }
                crate::saslong::spectator(m, p, -1., id);
                if (id.is_multiple_of(17) && j > 0) || (i == 6 && j == 0) {
                    flag(
                        m,
                        p + X * 0.32 + UP * 1.1,
                        1.24 + random.next() * 0.9,
                        1.03 + random.next() * 0.56,
                        id,
                    );
                }
            }
        }
        for side in [-1., 1.] {
            let q = deck + Z * 20.36 * side;
            m.beam(q - UP * y, q + UP * 1.1, 0.089, STEEL);
            if j < 7 {
                let end = q - X * 0.76 + UP * 0.462;
                m.beam(q + UP * 1.1, end + UP * 1.1, 0.055, STEEL);
                m.beam(q - UP * y, end, 0.088, STEEL);
            }
        }
    }
    for i in -4..=4 {
        let q = base + Z * i as f32 * 5.;
        m.beam(q + X * 0.57, q + X * 0.57 + UP * 2.35, 0.064, STEEL);
        m.beam(q - X * 5.8, q - X * 5.8 + UP * 5.7, 0.092, STEEL);
        if i % 2 == 0 {
            flag(m, q - X * 5.75 + UP * 4.12, 5.77, 3.8, (i + 8) as usize / 2);
        }
    }
    for y in [1.73, 2.29] {
        let q = base + UP * y + X * 0.57;
        m.beam(q - Z * 20.45, q + Z * 20.45, 0.064, STEEL);
    }
    for j in 0..8 {
        let p = base + X * 0.68 + UP * 1.01 + Z * (j as f32 - 3.5) * 5.12;
        logo(
            m,
            p,
            -Z * 5.125,
            1.62,
            if j % 2 == 0 { 102 } else { 103 },
            if j % 2 == 0 { NAVY } else { RED },
        );
    }
    // Kommentatorenkabinen auf dem Rücken der Tribüne.
    let house = base - X * 8.46;
    m.block(house + UP * 2.23, vec3(4.5, 5.44, 40.5), 0x6a4839);
    m.block(house + UP * 6.11, vec3(4.31, 2.62, 40.6), 0x182b42);
    m.block(house + UP * 7.61, vec3(5.58, 0.46, 41.27), STEEL);
    m.block(house + UP * 7.94, vec3(5.67, 0.28, 41.41), ICE);
    for j in 0..20 {
        let p = house + X * 2.19 + Z * (j as f32 - 9.5) * 2. + UP * 6.24;
        let u = Z * 0.93;
        let y = UP * 0.87;
        m.quad(
            [p - u + y, p + u + y, p + u - y, p - u - y],
            X,
            rgb(0x3e6686),
            0.36,
            15.,
            uvs(0., 0., 1., 1.),
        );
    }
}

fn floodlight(m: &mut Mesh, p: Vec3) {
    let top = p + UP * 16.8;
    let n = vec3(-p.x, 0., -p.z).normalize();
    let x = UP.cross(n);
    let y = (UP + n * 0.36).normalize();
    let front = x.cross(y);
    m.block(p + UP * 7.95, vec3(0.27, 17.41, 0.27), STEEL);
    m.block(p + UP * 2.4, vec3(0.51, 5.49, 0.51), 0x606d79);
    for side in [-1., 1.] {
        m.beam(top - UP * 2.84, top + x * 1.38 * side, 0.104, STEEL);
    }
    m.prism(top, x * 4.09, y * 2.62, front * 0.31, rgb(0x192631));
    for i in -2..=2 {
        for j in -1..=1 {
            let p = top + x * i as f32 * 0.788 + y * j as f32 * 0.805 + front * 0.184;
            let (a, b) = (x * 0.364, y * 0.364);
            m.quad(
                [p - a + b, p + a + b, p + a - b, p - a - b],
                front,
                rgb(0xfff5e1),
                0.,
                19.,
                uvs(0., 0., 1., 1.),
            );
        }
    }
}

fn arch(m: &mut Mesh, s: f32, label: u32) {
    let finish = s == 0.;
    let f = tangent(s);
    let r = f.cross(UP).normalize();
    let p = centre(s);
    let span = if finish { 8.34 } else { width(s) + 1.2 };
    let y = if finish { 6.18 } else { 5.54 };
    let h = if finish { 1.88 } else { 1.46 };
    for side in [-1., 1.] {
        let q = p + r * span * side;
        m.prism(
            q + UP * (y * 0.5 - 0.18),
            r * 0.695,
            UP * (y + 0.77),
            -f * 1.17,
            rgb(STEEL),
        );
        m.prism(q + UP * 1.37, r * 0.96, UP * 2.9, -f * 1.35, rgb(NAVY));
        for height in [0.35, 0.64, 2.62, 4.52] {
            m.prism(q + UP * height, r * 1.02, UP * 0.19, -f * 1.51, rgb(RED));
        }
        for sign in [-1., 1.] {
            m.beam(
                q + UP * 3.63 - f * 0.39 * sign,
                q + UP * (y - 0.47) - r * side * 1.39 - f * 0.39 * sign,
                0.143,
                STEEL,
            );
        }
    }
    let top = p + UP * y;
    m.prism(top, r * (span * 2. + 1.06), UP * h, -f * 1.27, rgb(NAVY));
    m.prism(
        top + UP * (h * 0.5 + 0.057),
        r * (span * 2. + 1.16),
        UP * 0.112,
        -f * 1.36,
        rgb(ICE),
    );
    m.prism(
        top - UP * h * 0.49,
        r * (span * 2. + 1.11),
        UP * 0.133,
        -f * 1.32,
        rgb(RED),
    );
    for side in [-1., 1.] {
        let front = top - f * 0.66 * side;
        let radius = if finish { 3.91 } else { 3.24 };
        logo(m, front, r * 2. * radius * side, h * 0.907, label, NAVY);
        for sign in [-1., 1.] {
            let w = span + 0.49 - radius;
            let row = if finish { 103 } else { 0 };
            logo(
                m,
                front + r * (radius + 0.5 * w) * sign,
                r * w * side,
                h * 0.937,
                row,
                RED,
            );
        }
    }
}

fn tower(m: &mut Mesh) {
    let base = vec3(38., 0., -0.8);
    m.block(base + UP * 3.37, vec3(10., 7.65, 46.), 0xd4d8da);
    for j in 0..3 {
        let y = 1.45 + j as f32 * 3.12;
        let q = base + UP * y;
        m.block(q, vec3(10.43, 2.54, 46.13), STEEL);
        m.block(q + UP * 1.46, vec3(11.71, 0.54, 47.), 0x664737);
        for i in 0..25 {
            let p = q - X * 5.24 + Z * (i as f32 - 12.) * 1.82;
            let z = Z * 0.85;
            let h = UP * 1.07;
            m.quad(
                [p - z + h, p + z + h, p + z - h, p - z - h],
                -X,
                rgb(0x2d5872),
                0.57,
                15.,
                uvs(0., 0., 1., 1.),
            );
            if i % 4 == 0 {
                m.block(p - X * 0.17, vec3(0.25, 2.6, 0.114), 0x916345);
            }
        }
    }
    m.block(base + UP * 9.63, vec3(12.1, 0.38, 47.23), ICE);
    for i in 0..17 {
        flag(
            m,
            base - X * 4.8 + Z * (i as f32 - 8.) * 2.61 + UP * 9.79,
            4.54,
            2.45,
            i,
        );
    }
    for j in -3..=3 {
        let q = base - X * 6.01 + Z * 6.55 * j as f32 + UP * 4.48;
        logo(
            m,
            q,
            Z * 6.57,
            1.58,
            if j % 2 == 0 { 102 } else { 104 },
            if j % 2 == 0 { BLUE } else { RED },
        );
    }
    // Analoge Stadionuhr mit genieteter, dunkler Blende.
    let q = vec3(30.8, 10.48, 0.);
    m.block(q - UP * 1.1, vec3(1.66, 6.23, 5.7), NAVY);
    let center = q - X * 0.881;
    for (d, col, dx) in [(2.63, STEEL, 0.), (2.42, ICE, 0.035)] {
        let p = center - X * dx;
        m.quad(
            [
                p - Z * d + UP * d,
                p + Z * d + UP * d,
                p + Z * d - UP * d,
                p - Z * d - UP * d,
            ],
            -X,
            rgb(col),
            0.,
            8.,
            uvs(0., 0., 1., 1.),
        );
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let hand = Z * a.sin() + UP * a.cos();
        let p = center - X * 0.082;
        m.beam(p + hand * 1.74, p + hand * 2.11, 0.078, NAVY);
    }
    m.beam(
        center - X * 0.17,
        center - X * 0.17 + UP * 1.47 + Z * 0.96,
        0.096,
        RED,
    );
    m.beam(
        center - X * 0.19,
        center - X * 0.19 + UP * 0.74 - Z * 1.03,
        0.133,
        NAVY,
    );
}

fn screen(m: &mut Mesh, p: Vec3, n: Vec3) {
    let normal = n.normalize();
    let r = UP.cross(normal);
    let c = p + UP * 6.36;
    for side in [-1., 1.] {
        let base = p + r * 3.43 * side;
        m.beam(base - UP, base + UP * 7., 0.47, STEEL);
        m.beam(base + UP * 0.7, p + UP * 4.3, 0.185, STEEL);
    }
    m.prism(c, r * 12.6, UP * 7.35, normal * 0.74, rgb(0x202939));
    let front = c + normal * 0.398;
    logo(m, front + UP * 2.24, r * 11.88, 2.19, 102, RED);
    logo(m, front - UP * 2.35, r * 11.88, 2., 104, BLUE);
    for j in 0..5 {
        let q = front + r * (j as f32 - 2.) * 2.16;
        let a = r * 0.91;
        let b = UP * 0.91;
        m.quad(
            [q - a + b, q + a + b, q + a - b, q - a - b],
            normal,
            rgb(if j < 3 { 0x3ee2cc } else { ICE }),
            0.,
            19.,
            uvs(0., 0., 1., 1.),
        );
    }
}

fn penalty(m: &mut Mesh) {
    let point = |s, x| pose(s, true, x).0;
    for side in [-1., 1.] {
        for i in 0..80 {
            let s = i as f32;
            let q = |z, x| point(z, side * 3.59 + x) + UP * 0.017;
            if (10..70).contains(&i) {
                m.face(
                    [
                        q(s, -0.09),
                        q(s, 0.09),
                        q(s + 0.72, 0.09),
                        q(s + 0.72, -0.09),
                    ],
                    rgb(AMBER),
                    MARK,
                );
            }
            if i % 2 == 0 && (18..=62).contains(&i) {
                let c = point(s, side * 3.94);
                if c.x < 16.8 && c.z > 8.7 {
                    continue;
                }
                m.block(c + UP * 0.156, vec3(0.39, 0.31, 0.29), AMBER);
                m.block(c + UP * 0.23, vec3(0.396, 0.07, 0.293), ICE);
            }
        }
    }
    for s in [11., 17., 23., 29., 35., 41., 47., 53., 59., 65.] {
        let (p, f) = pose(s, true, 0.);
        let r = f.cross(UP);
        for side in [-1., 1.] {
            let a = p + UP * 0.021 + f * 0.41;
            let b = p + UP * 0.021 - f * 0.25 + r * side * 1.18;
            m.quad(
                [a, b, b - f * 0.27, a - f * 0.27],
                UP,
                rgb(AMBER),
                0.,
                MARK,
                uvs(0., 0., 1., 1.),
            );
        }
    }
    let p = vec3(RADIUS + 1.6, 0., -5.67);
    for side in [-1., 1.] {
        m.block(
            p + UP * 0.57 + X * 1.73 * side,
            vec3(0.09, 1.53, 0.09),
            STEEL,
        );
    }
    m.block(p + UP * 1.34, vec3(5.4, 1.49, 0.24), AMBER);
    logo(m, p + UP * 1.34 + Z * 0.135, X * 5.34, 1.45, 105, 0xea7200);
    logo(m, p + UP * 1.34 - Z * 0.135, -X * 5.34, 1.45, 105, 0xea7200);
}

fn line(m: &mut Mesh) {
    for z in [-0.31, 0.31] {
        m.block(vec3(0., 0.012, z), vec3(15., 0.015, 0.113), RED);
    }
    for j in 0..60 {
        for i in 0..2 {
            let p = vec3(j as f32 * 0.25 - 7.5, 0.014, i as f32 * 0.25 - 0.25);
            let q = X * 0.25;
            m.face(
                [p, p + Z * 0.25, p + q + Z * 0.25, p + q],
                rgb(if (i + j) % 2 == 0 { NAVY } else { ICE }),
                0.,
            );
        }
    }
}

fn number(m: &mut Mesh, id: u8, c: Vec3, axis: Vec3, height: f32, color: u32) {
    let u = id as f32 * 0.125;
    let a = axis * height * 0.32;
    let b = UP * height * 0.5;
    m.quad(
        [c - a + b, c + a + b, c + a - b, c - a - b],
        axis.cross(UP),
        rgb(color),
        0.,
        LOGO,
        uvs(u, 1.501, u + 0.125, 1.749),
    );
}

fn timing(m: &mut Mesh) {
    let mid = (mat(0).z + mat(7).z) * 0.5;
    let back = vec3(26.56, 0., mid);
    // Durchgehendes Nummernband und schneebedecktes Vordach.
    m.block(back + UP * 1.82, vec3(0.55, 3.98, 21.5), STEEL);
    m.block(back + UP * 0.31 - X * 0.34, vec3(0.38, 0.74, 21.15), NAVY);
    m.block(back + UP * 2.88 - X * 0.39, vec3(0.36, 1.42, 21.16), NAVY);
    m.block(back + UP * 3.86, vec3(2.84, 0.27, 22.26), 0x554237);
    m.block(back + UP * 4.09, vec3(2.91, 0.24, 22.34), ICE);
    m.block(back + UP * 3.76 - X * 1.44, vec3(0.08, 0.14, 22.27), RED);
    m.block(
        back + UP * 0.68 - X * 0.40,
        vec3(0.42, 0.17, 21.35),
        0xa8b9c9,
    );
    for id in 0..8u8 {
        let p = mat(id);
        let color = if id % 2 == 0 { BLUE } else { RED };
        m.block(p - UP * 0.011, vec3(2.94, 0.022, 1.98), 0x096ab8);
        for side in [-1., 1.] {
            m.block(p + Z * (0.952 * side), vec3(2.94, 0.007, 0.067), 0x103778);
            m.block(p + X * (1.36 * side), vec3(0.063, 0.006, 1.81), 0x9bdbee);
            for i in 0..3 {
                let q = p + X * (0.94 + i as f32 * 0.12) * side;
                m.block(q, vec3(0.022, 0.005, 1.8), 0x2887c6);
            }
        }
        let sign = vec3(16.95, 0.35, p.z - 0.91);
        m.block(sign, vec3(0.48, 0.7, 0.62), NAVY);
        m.block(sign + UP * 0.3, vec3(0.49, 0.076, 0.64), color);
        number(m, id, sign - X * 0.25 - UP * 0.035, Z, 0.56, NAVY);
        number(m, id, sign + Z * 0.32 - UP * 0.035, X, 0.56, NAVY);
        let center = disc(id, 2);
        m.block(center + X * 0.18, vec3(0.31, 1.04, 2.52), 0x142232);
        m.block(center + X * 0.045, vec3(0.066, 0.82, 2.38), ICE);
        for j in 0..5 {
            let c = disc(id, j);
            // Material 8 schneidet die Scheibe bei 0,47 des UV-Quadrats ab.
            let half = DISC_RADIUS / 0.94;
            let (a, b) = (Z * half, UP * half);
            m.quad(
                [c - a + b, c + a + b, c + a - b, c - a - b],
                -X,
                rgb(0x101822),
                0.,
                8.,
                uvs(0., 0., 1., 1.),
            );
        }
        let band = center + UP * 1.28;
        m.block(band, vec3(0.13, 1.29, 2.55), color);
        number(m, id, band - X * 0.08, Z, 1.27, color);
        for side in [-1., 1.] {
            m.block(
                band - X * 0.079 + Z * (side * 1.055),
                vec3(0.051, 0.68, 0.072),
                ICE,
            );
        }
        let base = vec3(26.01, 0.36, p.z);
        logo(
            m,
            base,
            Z * 2.594,
            0.565,
            if id % 2 == 0 { 102 } else { 103 },
            NAVY,
        );
    }
    for side in [-1., 1.] {
        let wing = vec3(24.67, 1.42, mid + 13.55 * side);
        let axis = (Z - X * (side * 0.41)).normalize();
        let normal = axis.cross(UP);
        m.prism(wing, axis * 6.04, UP * 3.05, normal * 0.35, rgb(NAVY));
        logo(
            m,
            wing + normal * 0.19 + UP * 0.69,
            axis * 5.96,
            1.48,
            109,
            RED,
        );
        logo(
            m,
            wing + normal * 0.19 - UP * 0.72,
            axis * 5.96,
            1.31,
            102,
            NAVY,
        );
        m.prism(
            wing + UP * 1.57,
            axis * 6.2,
            UP * 0.17,
            normal * 0.54,
            rgb(ICE),
        );
        for i in -1..=1 {
            flag(
                m,
                wing + axis * i as f32 * 2.4 + UP * 1.57,
                4.2,
                2.33,
                (i + 2) as usize,
            );
        }
    }
    // Von der Zielgeraden aus sichtbarer Wegweiser am äußeren Ende der Matten.
    let marker = vec3(19.65, 1.65, 45.21);
    for side in [-1., 1.] {
        m.block(
            marker + X * (side * 2.09) - UP * 0.58,
            vec3(0.11, 2.51, 0.11),
            STEEL,
        );
    }
    m.block(marker, vec3(5.58, 1.48, 0.19), NAVY);
    logo(m, marker + Z * 0.11, X * 5.53, 1.35, 109, BLUE);
    logo(m, marker - Z * 0.11, -X * 5.53, 1.35, 109, BLUE);
}

pub(super) fn build(m: &mut Mesh) {
    for (s, side) in [(222., -1.), (524., 1.)] {
        for i in 0..28 {
            let at = s + (i as f32 - 13.) * 0.801;
            let p = snow(at, side * (width(at) + 1.85)) - UP * 0.08;
            let first = m.v.len();
            let id = (s as usize + i) * 173;
            crate::saslong::spectator(m, p, side, id);
            let f = tangent(at);
            let rotation = glam::Quat::from_rotation_y((-f.x).atan2(-f.z));
            for v in &mut m.v[first..] {
                v.p = p + rotation * (v.p - p);
                v.n = rotation * v.n;
            }
            if i % 7 == 3 {
                flag(m, p + UP * 1.16, 1.58, 1.46, id);
            }
        }
    }
    grandstand(m, -22.);
    grandstand(m, 22.);
    tower(m);
    screen(m, vec3(16., 0., -33.), vec3(-0.49, 0., 0.87));
    screen(m, vec3(22.8, 0., 54.), vec3(-0.7, 0., 0.71));
    for (x, z) in [
        (-13., -46.),
        (-13., 0.),
        (-13., 46.),
        (29., -27.),
        (29., 47.),
        (13., -55.),
        (12., 56.),
    ] {
        floodlight(m, vec3(x, 0., z));
    }
    for side in [-1., 1.] {
        for i in 0..6 {
            for d in [-1., 1.] {
                let p = vec3(9.68 * side, -0.38, d * (31. + 5.56 * i as f32));
                if p.x > 0. && (9. ..49.).contains(&p.z) {
                    continue;
                }
                flag(m, p, 7.19, 2.77, i);
            }
        }
    }
    penalty(m);
    timing(m);
    arch(m, 0., 102);
    arch(m, 54., 104);
    arch(m, 266., 108);
    arch(m, LAP - 52., 106);
    line(m);
}
