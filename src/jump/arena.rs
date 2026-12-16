use super::Hill;
use crate::geometry::{rgb, uvs, Mesh, LOGO, SNOW};
use glam::{vec3, Vec3};

fn surface(h: Hill, x: f32, s: f32) -> f32 {
    let bed = h.landing(s.max(0.));
    let base = if s < 0. { h.y(s) - 7. } else { bed };
    let edge = (x.abs() - (10. + s.max(0.) * 0.065)).max(0.);
    let bank = (edge * 0.19).min(48.) + (s - h.end() - 22.).max(0.) * 0.16;
    let relief = 0.7 * (x * 0.031 + s * 0.021).sin()
        + 0.38 * (x * 0.079 - s * 0.046).cos()
        + 0.17 * (x * 0.27 + s * 0.061).sin();
    base + bank * (0.91 + 0.52 * relief)
}
fn sign(m: &mut Mesh, p: Vec3, width: f32, row: u32) {
    m.block(p - Vec3::Z * 0.04, vec3(width + 0.3, 1.35, 0.12), 0x152536);
    m.quad(
        [
            p + vec3(-width / 2., 0.6, 0.04),
            p + vec3(width / 2., 0.6, 0.04),
            p + vec3(width / 2., -0.6, 0.04),
            p + vec3(-width / 2., -0.6, 0.04),
        ],
        Vec3::Z,
        rgb(0x152536),
        0.,
        LOGO,
        uvs(
            0.002,
            row as f32 * 0.25 + 0.001,
            0.998,
            row as f32 * 0.25 + 0.249,
        ),
    );
}
fn tree(m: &mut Mesh, p: Vec3, size: f32) {
    let variant = (p.x.abs() as usize + p.z.abs() as usize) % 4;
    if p.x.abs() < 65. {
        crate::baeume::tree(m, p, variant, size, p.x * 0.17);
    } else {
        let u = variant as f32 * 0.25;
        m.quad(
            [p; 4],
            vec3(size * 0.5, size, 0.),
            Vec3::splat(0.83),
            0.,
            crate::geometry::TREE,
            uvs(u + 0.0007, 0., u + 0.2493, 1.),
        );
    }
}

pub(super) fn build(m: &mut Mesh, h: Hill) {
    let first_vertex = m.v.len();
    let kulm = h == Hill::Kulm;
    let start = h.start();
    let end = h.end();
    // Der Hang folgt dem Aufsprungprofil; die Anlaufkonstruktion bleibt freigestellt.
    for zi in 0..200 {
        let s = start - 125. + zi as f32 * (end - start + 435.) / 200.;
        let t = start - 125. + (zi + 1) as f32 * (end - start + 435.) / 200.;
        for xi in -52..52 {
            let x = xi as f32 * 8.;
            let b = x + 8.;
            m.face(
                [
                    vec3(x, surface(h, x, s), -s),
                    vec3(b, surface(h, b, s), -s),
                    vec3(b, surface(h, b, t), -t),
                    vec3(x, surface(h, x, t), -t),
                ],
                rgb(0xdce9ef),
                SNOW,
            );
        }
    }
    for i in 0..(end * 3.) as usize {
        let s = i as f32 / 3.;
        let t = ((i + 1) as f32 / 3.).min(end);
        let width = 7. + s * 0.065;
        let next = 7. + t * 0.065;
        m.face(
            [
                vec3(-width, h.landing(s) + 0.005, -s),
                vec3(width, h.landing(s) + 0.005, -s),
                vec3(next, h.landing(t) + 0.005, -t),
                vec3(-next, h.landing(t) + 0.005, -t),
            ],
            rgb(0xffffff),
            SNOW,
        );
    }
    let deck = vec3(0., h.y(start) - 0.115, -start + 1.98);
    m.block(deck, vec3(5.1, 0.22, 4.), 0x536a7b);
    for i in -12..=12 {
        m.block(
            deck + vec3(i as f32 * 0.2, 0.118, 0.),
            vec3(0.191, 0.02, 4.),
            0x8699af,
        );
    }
    for side in [-1., 1.] {
        for i in 0..=4 {
            let p = deck + vec3(side * 2.49, 0., i as f32 - 2.);
            m.block(p + Vec3::Y * 0.61, vec3(0.055, 1.22, 0.055), 0x52667b);
        }
        m.block(
            deck + vec3(side * 2.49, 1.21, 0.),
            vec3(0.08, 0.08, 4.2),
            0x849ab2,
        );
    }
    let count = ((0. - start) * 3.) as usize;
    for i in 0..count {
        let s = start + (0. - start) * i as f32 / count as f32;
        let t = start + (0. - start) * (i + 1) as f32 / count as f32;
        let ya = h.y(s);
        let yb = if i + 1 == count { 0. } else { h.y(t) };
        m.face(
            [
                vec3(-1.35, ya, -s),
                vec3(1.35, ya, -s),
                vec3(1.35, yb, -t),
                vec3(-1.35, yb, -t),
            ],
            rgb(0xe4eff5),
            SNOW,
        );
        for x in [-0.16, 0.16] {
            m.face(
                [
                    vec3(x - 0.048, ya + 0.006, -s),
                    vec3(x + 0.048, ya + 0.006, -s),
                    vec3(x + 0.048, yb + 0.006, -t),
                    vec3(x - 0.048, yb + 0.006, -t),
                ],
                rgb(0x7797ad),
                0.,
            );
        }
        {
            for side in [-1., 1.] {
                let a = vec3(side * 1.5, ya, -s);
                let b = vec3(side * 1.5, yb, -t);
                m.beam(a, a + Vec3::Y * 1.1, 0.055, 0x899aa7);
                m.beam(a + Vec3::Y * 1.1, b + Vec3::Y * 1.1, 0.06, 0x899aa7);
                m.block(
                    vec3(side * 2.15, ya - 0.2, -s),
                    vec3(0.8, 0.16, 0.65),
                    0x566879,
                );
            }
        }
        if i % 30 == 0 {
            for side in [-1., 1.] {
                let p = vec3(side, ya - 0.22, -s);
                m.beam(p, vec3(side, surface(h, side, s), -s), 0.24, 0x566573);
            }
        }
    }
    for d in (50..=250).step_by(5) {
        let s = h.at(d as f32);
        if s > end || d as f32 > h.hs() + 20. {
            continue;
        }
        let w = 5. + s * 0.055;
        let color = if (d as f32 - h.k()).abs() < 2. {
            0xf04443
        } else if (d as f32 - h.hs()).abs() < 3. {
            0x277ed4
        } else {
            0x94bbd2
        };
        m.beam(
            vec3(-w, h.landing(s) + 0.018, -s),
            vec3(w, h.landing(s) + 0.018, -s),
            if d % 10 == 0 { 0.12 } else { 0.05 },
            color,
        );
        if d >= 100 && d % 10 == 0 {
            let p = vec3(w + 2., h.landing(s), -s);
            m.block(p + Vec3::Y * 0.52, vec3(0.13, 1.12, 0.12), 0x52667b);
            sign(m, p + Vec3::Y * 1.2, 2.3, 118 + ((d - 100) / 10) as u32);
        }
    }
    for side in [-1., 1.] {
        for i in 0..50 {
            let s = i as f32 * end / 50.;
            let t = (i + 1) as f32 * end / 50.;
            let x = side * (8. + s * 0.065);
            let xt = side * (8. + t * 0.065);
            let p = vec3(x, h.landing(s), -s);
            let q = vec3(xt, h.landing(t), -t);
            m.beam(p, p + Vec3::Y * 1.2, 0.07, 0x747f8c);
            m.beam(p + Vec3::Y * 1.1, q + Vec3::Y * 1.1, 0.07, 0xc84844);
        }
        for stand in 0..5 {
            let s = end * 0.46 + stand as f32 * 17.;
            let x = side * (15. + s * 0.065);
            let y = surface(h, x, s - 8.).max(surface(h, x, s + 8.)) + 0.4;
            for row in 0..5 {
                let xx = x + side * row as f32 * 0.85;
                let yy = y + row as f32 * 0.52;
                m.block(vec3(xx, yy - 0.18, -s), vec3(0.86, 0.36, 15.), 0x73818d);
                for z in [-7., 0., 7.] {
                    let ground = surface(h, xx, s - z);
                    m.beam(
                        vec3(xx, ground, -s + z),
                        vec3(xx, yy - 0.18, -s + z),
                        0.14,
                        0x596d7d,
                    );
                }
                for seat in 0..16 {
                    crate::saslong::spectator(
                        m,
                        vec3(xx, yy, -s - 7. + seat as f32 * 0.88),
                        -side,
                        (stand * 170 + row * 19 + seat) as usize,
                    );
                }
            }
        }
    }
    // Waldsaum und die gestaffelten Gipfel geben jeder Anlage ihren eigenen Maßstab.
    let mut seed = if kulm { 23849_u32 } else { 6319 };
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for _ in 0..440 {
        let slope = start - 56. + random() * (end - start + 260.);
        let cx = (if random() < 0.5 { -1. } else { 1. }) * (34. + random() * 191.);
        for _ in 0..16 {
            let x = cx + random() * 42. - 21.;
            let s = slope + random() * 66. - 33.;
            if x.abs()
                < if s > end + 30. {
                    0.
                } else if s < 0. {
                    17.
                } else {
                    32. + s * 0.055
                }
            {
                continue;
            }
            if !kulm && s > end * 0.76 && x.abs() < 155. {
                continue;
            }
            if x.abs() < 65. && random() < 0.71 {
                continue;
            }
            tree(m, vec3(x, surface(h, x, s) - 0.25, -s), 5. + random() * 9.);
        }
    }
    for ring in 0..60 {
        let radius = 325. + ring as f32 * 45.;
        let next = radius + 45.;
        let point = |r: f32, a: f32| {
            let x = r * a.cos();
            let s = end * 0.5 + r * a.sin();
            let edge = surface(h, x.clamp(-390., 390.), s.clamp(start - 100., end + 285.)) - 18.;
            let t = ((r - 325.) / 345.).clamp(0., 1.);
            let ridge = 160.
                + 180. * (a * 3. + 1.2).sin().abs()
                + 140. * (a * 7. - 0.5).sin().abs()
                + 55. * (a * 23.).sin().abs();
            let mountain = ridge - 0.45 * (r - 1360. - 180. * (a * 5.).sin()).abs()
                + 28. * (a * 48. + r * 0.009).cos()
                + 19. * (a * 81. - r * 0.021).sin();
            vec3(x, edge * (1. - t) + (-70. + mountain.max(0.)) * t, -s)
        };
        for sector in 0..240 {
            let a = sector as f32 * std::f32::consts::TAU / 240.;
            let b = (sector + 1) as f32 * std::f32::consts::TAU / 240.;
            let pts = [
                point(radius, a),
                point(radius, b),
                point(next, b),
                point(next, a),
            ];
            let normal = |r, a| {
                let tangent = point(r, a + 0.026) - point(r, a - 0.026);
                let radial = point(r + 45., a) - point(r - 45., a);
                radial.cross(tangent).normalize_or_zero()
            };
            let normals = [
                normal(radius, a),
                normal(radius, b),
                normal(next, b),
                normal(next, a),
            ];
            let first = m.v.len();
            m.quad(
                pts,
                normals[0],
                Vec3::ONE,
                0.,
                36.,
                [
                    glam::vec2(pts[0].x, pts[0].z),
                    glam::vec2(pts[1].x, pts[1].z),
                    glam::vec2(pts[2].x, pts[2].z),
                    glam::vec2(pts[3].x, pts[3].z),
                ],
            );
            for (v, n) in m.v[first..].iter_mut().zip(normals) {
                v.n = n;
            }
        }
    }
    let tower = vec3(-12., h.y(start) - 12., -start + 3.);
    m.block(tower, vec3(5., 30., 6.), 0xa6afb4);
    m.block(
        tower + vec3(0., 17., -2.),
        vec3(if kulm { 8. } else { 13. }, 4., 10.),
        0x425969,
    );
    m.block(tower + vec3(0., 19.3, -2.), vec3(13.5, 0.6, 10.5), 0xd6dce0);
    sign(
        m,
        tower + vec3(0., 17., 3.1),
        8.,
        if kulm { 112 } else { 110 },
    );
    let s = h.at(h.k() * 0.8);
    let p = vec3(-23., surface(h, -23., s), -s);
    m.block(p + Vec3::Y * 6., vec3(6., 12., 13.), 0xa5abb0);
    m.block(p + vec3(0., 10., 0.), vec3(6.3, 3., 13.3), 0x334f65);
    for i in -3..=3 {
        m.block(
            p + vec3(3.21, 10., i as f32 * 1.93),
            vec3(0.22, 2.4, 1.74),
            0x799ab4,
        );
    }
    m.block(p + vec3(0., 12.12, 0.), vec3(6.9, 0.28, 13.8), 0xe6edf2);
    sign(m, p + vec3(0., 7., 6.57), 5.4, if kulm { 112 } else { 110 });
    for i in 0..10 {
        let s = end * i as f32 / 10.;
        let x = if i % 2 == 0 { -28. } else { 28. };
        let p = vec3(x, surface(h, x, s), -s);
        m.beam(p, p + Vec3::Y * 19., 0.2, 0x677988);
        m.block(p + Vec3::Y * 19., vec3(3., 1., 0.5), 0xf5edce);
        let f = p + vec3(3., 9., 0.);
        m.beam(f - Vec3::Y * 11., f + Vec3::Y * 7., 0.07, 0xaab5be);
        for stripe in 0..3 {
            m.block(
                f + vec3(1.1, 6. - stripe as f32 * 0.43, 0.),
                vec3(2.2, 0.43, 0.04),
                if stripe == 1 { 0xf6f5ee } else { 0xd83642 },
            );
        }
    }
    sign(
        m,
        vec3(0., h.landing(end) + 3., -end - 5.),
        14.,
        if kulm { 113 } else { 111 },
    );
    for side in [-1., 1.] {
        m.block(
            vec3(6.6 * side, h.landing(end) + 1.4, -end - 5.),
            vec3(0.32, 3.8, 0.32),
            0x495d74,
        );
    }
    // Zuschauer am Ende des Auslaufs und die Banden vor der Zieltribüne.
    for block in -3_i32..=3 {
        let x = block as f32 * 7.4;
        let s = end + 8. - 0.013 * x * x;
        let ground = h.landing(end);
        for row in 0..6 {
            let p = vec3(x, ground + 0.54 * row as f32, -s - row as f32 * 0.94);
            m.block(p - Vec3::Y * 0.32, vec3(7.41, 0.65, 0.99), 0x637b91);
            for i in 0..10 {
                crate::saslong::spectator(
                    m,
                    p + vec3(-3.3 + i as f32 * 0.74, 0., 0.),
                    if i % 2 == 0 { 1. } else { -1. },
                    ((block + 3) * 60 + row * 10 + i) as usize,
                );
            }
        }
        sign(
            m,
            vec3(x, ground + 0.69, -s + 1.1),
            7.2,
            if block % 2 == 0 {
                0
            } else if kulm {
                114
            } else {
                115
            },
        );
    }
    if !kulm {
        for i in 0..130 {
            let x = -130. + ((i * 37) % 320) as f32;
            let s = end + 45. + ((i * 43) % 150) as f32;
            let p = vec3(x, surface(h, x, s), -s);
            let hgt = 3. + (i % 5) as f32 * 1.6;
            m.block(
                p + Vec3::Y * (hgt * 0.5 - 2.),
                vec3(5., hgt + 4., 7.),
                if i % 3 == 0 { 0xc6b4a1 } else { 0xcbd1d2 },
            );
            m.block(p + Vec3::Y * (hgt + 0.15), vec3(5.5, 0.3, 7.5), 0xe2ebed);
            for floor in 0..(hgt / 2.5) as usize {
                m.block(
                    p + vec3(0., hgt - 1.6 - floor as f32 * 2.45, 3.51),
                    vec3(4., 1.24, 0.04),
                    0x4b6579,
                );
            }
            if i % 2 == 0 {
                tree(m, p + vec3(3.3, -1.2, 3.1), 7. + random() * 6.);
            }
        }
    }
    for distance in [h.k(), h.hs()] {
        let s = h.at(distance);
        let width = 5. + s * 0.055;
        for offset in [-1.5, 0., 1.5] {
            let t = s + offset;
            m.beam(
                vec3(-width, h.landing(t) + 0.025, -t),
                vec3(width, h.landing(t) + 0.025, -t),
                0.18,
                if distance == h.k() {
                    0xe33138
                } else {
                    0x227bd4
                },
            );
        }
    }
    for side in [-1., 1.] {
        for i in 0..70 {
            let s = i as f32 * end / 70.;
            let t = (i + 1) as f32 * end / 70.;
            let x = side * (8. + s * 0.065);
            let xt = side * (8. + t * 0.065);
            let a = vec3(x, h.landing(s) + 0.2, -s);
            let b = vec3(xt, h.landing(t) + 0.2, -t);
            m.face(
                [a, b, b + Vec3::Y * 0.7, a + Vec3::Y * 0.7],
                rgb(if i % 6 < 3 { 0xc92d40 } else { 0x245d91 }),
                0.,
            );
            if i % 7 == 0 {
                sign(
                    m,
                    (a + b) * 0.5 + Vec3::Y * 0.4,
                    3.,
                    if kulm { 112 } else { 110 },
                );
            }
        }
        // Durchgehende seitliche Windschutznetze am Anlauf.
        for i in 0..32 {
            let s = start + (0. - start) * i as f32 / 32.;
            let t = start + (0. - start) * (i + 1) as f32 / 32.;
            let a = vec3(side * 3.1, h.y(s), -s);
            let b = vec3(side * 3.1, if i == 31 { 0. } else { h.y(t) }, -t);
            m.beam(a, a + Vec3::Y * 3.2, 0.07, 0x718493);
            m.beam(a + Vec3::Y * 3.2, b + Vec3::Y * 3.2, 0.038, 0x8097af);
            m.quad(
                [a, b, b + Vec3::Y * 3.2, a + Vec3::Y * 3.2],
                -side * Vec3::X,
                rgb(0x3179af),
                0.,
                crate::geometry::NET,
                uvs(s * 9., 0., t * 9., 28.),
            );
        }
    }
    let house = vec3(-7., h.y(start) + 1.2, -start + 7.);
    m.block(house, vec3(7., 3., 5.), 0x536a7b);
    m.block(house + Vec3::Y * 1.7, vec3(8., 0.35, 6.), 0xe4edf0);
    m.block(house + vec3(0., -1.6, -4.), vec3(8., 0.3, 4.), 0x8c9ca5);
    for v in &mut m.v[first_vertex..] {
        if v.kind == SNOW {
            v.uv = glam::vec2(v.p.x, -v.p.z);
            v.col = [
                0.,
                0.07,
                1.,
                if v.p.z <= 0. {
                    6. + (-v.p.z) * 0.055
                } else {
                    1.35
                },
            ];
        }
    }
}
