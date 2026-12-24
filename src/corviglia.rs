//! St. Moritz. Geländemodell und Lage der Häuser in LV95, Höhen relativ zum Start.
use crate::{
    geometry::*,
    race::*,
    saslong::{flag, panel, place, stand},
};
use glam::{vec3, Vec3};

pub const PANORAMA: &[u8; 650 * 550 * 2] = include_bytes!("../art/corviglia/Engadin.dgm");
const RED: u32 = 0xd71032;
const WHITE: u32 = 0xfafcff;
const BLUE: u32 = 0x092e4c;
const METAL: u32 = 0x546575;

pub fn valley(m: &mut Mesh) {
    let first = m.v.len();
    let lake: Vec<_> = include_str!("../art/corviglia/See.csv")
        .lines()
        .skip(1)
        .map(|row| {
            let (e, n) = row.split_once(',').unwrap();
            (
                (e.parse::<f64>().unwrap() - 2782000.) as f32,
                (1153000. - n.parse::<f64>().unwrap()) as f32,
            )
        })
        .collect();
    // Schmale Streifen folgen beiden Buchten des zugefrorenen Sees.
    for j in 0..180 {
        let z = 600. + 6. * j as f32;
        let mut cuts = Vec::new();
        for (&(a, b), &(c, d)) in lake.iter().zip(lake.iter().cycle().skip(1)) {
            if (b <= z) != (d <= z) {
                cuts.push(a + (c - a) * (z - b) / (d - b));
            }
        }
        cuts.sort_by(f32::total_cmp);
        for p in cuts.chunks_exact(2) {
            let h = 1769.6 - 2840.;
            m.face(
                [
                    vec3(p[0], h, z - 3.),
                    vec3(p[0], h, z + 3.),
                    vec3(p[1], h, z + 3.),
                    vec3(p[1], h, z - 3.),
                ],
                rgb(0xb5e2ed),
                0.,
            );
        }
    }
    for (i, row) in include_str!("../art/corviglia/Ort.csv")
        .lines()
        .skip(1)
        .enumerate()
    {
        let mut data = row.split(',').skip(1).map(|v| v.parse::<f64>().unwrap());
        let x = (data.next().unwrap() - 2782000.) as f32;
        let z = (1153000. - data.next().unwrap()) as f32;
        let y = data.next().unwrap() as f32 - 2840.;
        let w = (data.next().unwrap() as f32).sqrt().clamp(5., 34.);
        let h = (w * 0.68 + ((i * 71) % 8) as f32).clamp(5., 24.);
        let at = vec3(x, y + h, z);
        if crate::geometry::downhill::in_runout(at, w * 0.8) {
            continue;
        }
        let tint = [0xa08c7e, 0xc0ad99, 0xe3d5bc, 0xcdd4da, 0xb6b8bf][i % 5];
        m.block(
            at - Vec3::Y * (0.5 * h + 4.),
            vec3(w * 1.14, h + 8., w * 0.88),
            tint,
        );
        m.block(at, vec3(w * 1.22, 1.3, w * 0.95), WHITE);
        if w > 11. {
            for k in 0..(h / 3.5) as usize {
                let p = at - Vec3::Y * (2. + k as f32 * 3.5);
                m.block(p, vec3(w * 1.145, 1., w * 0.64), 0x445363);
                m.block(p, vec3(w * 0.94, 1., w * 0.885), 0x445363);
            }
        }
    }
    for v in &mut m.v[first..] {
        v.kind = 44.;
    }
}

// Das markante Schweizerkreuz besteht aus denselben bewegten Stoffbahnen wie die Fahne.
pub(super) fn swiss_flag(m: &mut Mesh, p: Vec3, side: f32, h: f32) {
    let top = p + Vec3::Y * h;
    m.block(
        p + Vec3::Y * (h * 0.5 - 1.6),
        vec3(0.073, h + 3.2, 0.073),
        METAL,
    );
    m.block(top, Vec3::splat(0.11), WHITE);
    let at = |x: f32, y: f32| top + vec3(side * 1.82 * x, -0.06 - 1.82 * y, 0.28 * x);
    for j in 0..18 {
        let a = j as f32 / 18.;
        let b = (j + 1) as f32 / 18.;
        for (row, [u, v]) in [
            [0., 0.17],
            [0.17, 0.39],
            [0.39, 0.61],
            [0.61, 0.83],
            [0.83, 1.],
        ]
        .into_iter()
        .enumerate()
        {
            let cross =
                row == 2 && (3..15).contains(&j) || (1..=3).contains(&row) && (7..11).contains(&j);
            m.quad(
                [at(a, u), at(b, u), at(b, v), at(a, v)],
                Vec3::Z,
                rgb(if cross { WHITE } else { RED }),
                0.,
                37.,
                uvs(a, u, b, v),
            );
        }
    }
}

fn portal(m: &mut Mesh, s: f32, row: u8) {
    let w = half_width(s) + 1.62;
    for side in [-1., 1.] {
        let p = Vec3::X * side * w;
        m.block(p + Vec3::Y * 2.85, vec3(1.75, 10.4, 1.5), RED);
        m.block(p + vec3(0., 3.55, 0.76), vec3(1.28, 0.35, 0.03), WHITE);
        m.block(p + vec3(0., 3.55, 0.76), vec3(0.35, 1.28, 0.03), WHITE);
        for k in 0..3 {
            m.block(
                p + Vec3::Y * (5. + 0.58 * k as f32),
                vec3(1.8, 0.19, 1.54),
                WHITE,
            );
        }
        flag(m, p + Vec3::Y * 7.92, side, 3.8);
    }
    m.block(vec3(0., 7.14, 0.), vec3(2. * w + 1.86, 2.13, 1.56), BLUE);
    panel(m, vec3(0., 7.15, 0.8), Vec3::X * 8.6, 2.1, row, RED);
    for side in [-1., 1.] {
        panel(
            m,
            vec3(side * (4.4 + w) * 0.5, 7.15, 0.8),
            Vec3::X * 7.3,
            1.85,
            41,
            BLUE,
        );
    }
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    for (s, row) in [(96., 43), (1370., 45), (2905., 46)] {
        if here(s) {
            place(m, s, |m| portal(m, s, row));
        }
    }
    for (s, row) in [
        (28., 44),
        (374., 40),
        (635., 47),
        (1052., 41),
        (1555., 47),
        (2091., 40),
        (2630., 46),
    ] {
        if !here(s) {
            continue;
        }
        place(m, s, |m| {
            for side in [-1., 1.] {
                let x = (half_width(s) + 3.9) * side;
                let p = vec3(x, 3.1 + x * frame(s).bank, 0.);
                m.block(p, vec3(5.36, 1.61, 0.28), BLUE);
                panel(
                    m,
                    p + Vec3::Z * 0.15,
                    Vec3::X * 5.15,
                    1.45,
                    row,
                    if side > 0. { RED } else { BLUE },
                );
                for dx in [-2., 2.] {
                    m.block(p + vec3(dx, -4., 0.), vec3(0.14, 6.6, 0.14), METAL);
                }
            }
        });
    }
    for i in 0..49 {
        let s = 19. + i as f32 * 63.;
        if here(s) {
            place(m, s, |m| {
                for side in [-1., 1.] {
                    let x = side * (half_width(s) + 1.);
                    flag(m, vec3(x, x * frame(s).bank, 0.), side, 4.35);
                }
            });
        }
    }
    for (i, s) in [
        412., 1250., 1290., 1345., 1431., 1444., 1457., 2010., 2023., 2571., 2932., 2945., 2958.,
        2971., 2984., 2997., 3010., 3023., 3036., 3049., 3062.,
    ]
    .into_iter()
    .enumerate()
    {
        if here(s) {
            place(m, s, |m| {
                for side in [-1., 1.] {
                    if i >= 10 || (side < 0.) == (i % 2 == 0) {
                        stand(m, s, side, 45 + i + if side < 0. { 71 } else { 1 });
                    }
                }
            });
        }
    }
}

// Die Hülle folgt einem Rotationsprofil. Die einzelnen Stoffbahnen wölben sich zwischen den Nähten.
fn balloon(m: &mut Mesh, p: Vec3, r: f32, style: usize) {
    let first = m.v.len();
    let profile = [
        (-1.31, 0.155),
        (-1.11, 0.265),
        (-0.74, 0.57),
        (-0.44, 0.81),
        (-0.16, 0.962),
        (0.06, 1.),
        (0.27, 0.982),
        (0.55, 0.88),
        (0.79, 0.69),
        (0.95, 0.42),
        (1.02, 0.12),
        (1.03, 0.),
    ];
    let point = |i: usize, j: usize| {
        let (h, w) = profile[j];
        let a = i as f32 * std::f32::consts::TAU / 64.;
        let d = w * if i.is_multiple_of(2) { 0.989 } else { 1. };
        p + vec3(a.cos() * d, h, a.sin() * d) * r
    };
    for i in 0..64 {
        let a = i % 16;
        for j in 0..profile.len() - 1 {
            let cross =
                (4..=6).contains(&j) && (7..=8).contains(&a) || j == 5 && (5..=10).contains(&a);
            let col = match style {
                0 => {
                    if cross || j == 1 || j == 9 {
                        WHITE
                    } else {
                        RED
                    }
                }
                1 => [0xe35b0a, 0xffbc22, 0xffce34, 0xd6440b][i / 4 % 4],
                _ => {
                    if (i / 4 + j / 2).is_multiple_of(3) {
                        WHITE
                    } else {
                        0x0b7aa1
                    }
                }
            };
            m.face(
                [
                    point(i, j),
                    point(i, j + 1),
                    point(i + 1, j + 1),
                    point(i + 1, j),
                ],
                rgb(col),
                0.,
            );
        }
    }
    let basket = p - 1.63 * r * Vec3::Y;
    for i in (0..64).step_by(8) {
        m.beam(point(i, 0), basket + 0.07 * r * Vec3::Y, 0.008 * r, BLUE);
    }
    m.block(basket, vec3(0.168, 0.13, 0.168) * r, 0x854220);
    m.block(
        basket + Vec3::Y * 0.069 * r,
        vec3(0.18, 0.028, 0.18) * r,
        BLUE,
    );
    m.block(
        basket + Vec3::Y * 0.25 * r,
        vec3(0.042, 0.114, 0.042) * r,
        0xffac20,
    );
    for v in &mut m.v[first..] {
        v.kind = 45.;
    }
}

pub fn balloons(m: &mut Mesh, s: f32, t: f32) {
    for (i, (at, side, h, r)) in [
        (275., -68., 51., 14.),
        (586., 142., 107., 17.),
        (1060., -82., 48., 15.),
        (1530., 61., 53., 13.5),
        (1675., -58., 74., 10.),
        (2122., -94., 53., 15.),
        (2485., 124., 76., 16.),
        (3110., -64., 71., 18.),
        (3290., 96., 102., 14.),
    ]
    .into_iter()
    .enumerate()
    {
        if at < s - 350. || at > s + 1950. {
            continue;
        }
        let phase = t * 0.16 + i as f32 * 2.1;
        let f = frame(at);
        let p = f.p
            + f.right() * (side + 5.4 * phase.sin())
            + Vec3::Y * (h + 1.95 * (1.71 * phase).cos());
        balloon(m, p, r, [1, 0, 2, 0, 1, 1, 2, 0, 1][i]);
    }
}
