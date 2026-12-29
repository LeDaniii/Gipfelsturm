//! Blick von der Streif ins Tal. Das Ferngelände ist dieselbe Region wie am
//! Ganslern (art/ganslern/DATEN.txt). Die Bebauung ist eine Spielkulisse.
mod houses;

use crate::{
    geometry::{rgb, uvs, Mesh, Vertex},
    race::blend,
    streif::lidar,
};
use glam::{vec2, vec3, Vec2, Vec3};

// Differenz der beiden lokalen WGS84-Ursprünge in Metern, z nach Süden.
const GANSLERN: Vec2 = vec2(0.012 * 75450., -0.017 * 111180.);
const TOWER: Vec2 = vec2(GANSLERN.x + 481., GANSLERN.y - 524.);

fn altitude(p: Vec2) -> f32 {
    // Noch innerhalb des GeoTIFF weich auf das gröbere Fernraster übergehen.
    let margin = (p.x + 2640.)
        .min(2263. - p.x)
        .min(p.y + 3335.)
        .min(1667. - p.y);
    if margin >= 150. {
        return lidar(p.x, p.y);
    }
    let at = p - GANSLERN;
    let far = crate::ganslern::FAR.sample(at.x, at.y) - crate::course::info().start as f32;
    if margin <= 10. {
        return far;
    }
    far + (lidar(p.x, p.y) - far) * blend(10., 150., margin)
}

// Unregelmäßige Bruchlinien aus einem gedrehten Gitter. Der Betrag erzeugt
// scharfe Grate, die sich über mehrere Höhenlinien eines Hanges fortsetzen.
fn ridge(q: Vec2) -> f32 {
    let ij = q.floor();
    let t = q - ij;
    let seed = (ij.x as i32 as u32)
        .wrapping_mul(0x9e3779b9)
        .wrapping_add((ij.y as i32 as u32).wrapping_mul(0x85ebca77));
    let value = |offset| {
        let w = seed.wrapping_add(offset);
        let h = (w ^ (w >> 16)).wrapping_mul(0x7feb352d);
        (h ^ (h >> 15)) as f32 * (2. / u32::MAX as f32) - 1.
    };
    let a = value(0);
    let b = value(0x85ebca77);
    let u = a + t.x * (value(0x9e3779b9) - a);
    let v = b + t.x * (value(0x85ebca77u32.wrapping_add(0x9e3779b9)) - b);
    0.32 - (u + t.y * (v - u)).abs()
}

// Nur die bereits aufgebauten Streif-Hänge. Die Messdaten an der Strecke
// und der Ortsboden bleiben unverändert. Im Fernraster werden vorhandene
// Kämme angehoben und durch immer kleinere, versetzte Felsrippen gebrochen.
fn rock_relief(m: &mut Mesh) {
    let sun = crate::geometry::daylight::sun();
    let line: Vec<_> = (-40..=crate::course::length() as i32 + 140)
        .step_by(50)
        .map(|s| {
            let p = crate::geometry::track(s as f32, 0.);
            vec2(p.x, p.z)
        })
        .collect();
    let mut normals = vec![glam::Vec4::ZERO; m.v.len()];
    for (v, normal) in m.v.iter_mut().zip(&mut normals) {
        debug_assert!(matches!(v.kind, 14. | 36.));
        let p = vec2(v.p.x, v.p.z);
        let h = v.p.y;
        v.uv = Vec2::ZERO;
        if h <= -795. {
            continue;
        }
        let r = (-627. - p.x)
            .max(p.x - 1403.)
            .max(-2350. - p.y)
            .max(p.y - 345.);
        // Beide Kopien der gemeinsamen 5-m-Kante erhalten exakt dieselbe Höhe.
        let d = if r <= 385. {
            line.iter()
                .map(|q| p.distance_squared(*q))
                .fold(f32::MAX, f32::min)
                .sqrt()
        } else {
            // Der äußere Ring liegt bereits weit genug vom Kurs entfernt.
            500.
        };
        let strength = blend(265., 385., d) * blend(-795., -480., h);
        if strength <= 0. {
            continue;
        }

        let far = blend(100., 1600., r);
        let w = 65. + 95. * far;
        let x = Vec2::X * w;
        let z = Vec2::Y * w;
        let avg = (altitude(p + x) + altitude(p - x) + altitude(p + z) + altitude(p - z)) * 0.25;
        let crest = blend(0., w * 0.17, h - avg);
        let q = vec2(0.82 * p.x + 0.57 * p.y, 0.82 * p.y - 0.57 * p.x);
        let rock = ridge(q / vec2(82., 157.)) * (6. + 19. * far)
            + ridge(p / vec2(35., 54.)) * (5. + 4. * far)
            + ridge(q / vec2(10., 23.)) * 3. * (1. - far);
        let lift = (h - avg).clamp(-8., 14.) * (0.25 + 0.42 * far);
        v.p.y += strength * (lift + rock * (0.74 + 0.55 * crest));
        normal.w = strength;

        // Freie Terrain-UVs kodieren Kammlage und Verdeckung durch den
        // vorgelagerten Hang in Richtung der Streif-Wintersonne.
        let mut horizon = 0f32;
        for t in [72., 150., 295., 550., 970., 1660., 2800.] {
            let top = altitude(p + vec2(sun.x, sun.z) * t);
            horizon = horizon.max((top - v.p.y) / t);
        }
        v.uv = vec2(crest, blend(sun.y - 0.08, sun.y + 0.08, horizon)) * strength;
    }
    // Flächengewichtet mit den tatsächlichen Dreiecken schattieren, auch
    // dort, wo die Auflösung zwischen zwei Ringen wechselt.
    for tri in m.i.chunks_exact(3) {
        let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
        let n = (m.v[b].p - m.v[a].p).cross(m.v[c].p - m.v[a].p).extend(0.);
        normals[a] += n;
        normals[b] += n;
        normals[c] += n;
    }
    for (v, n) in m.v.iter_mut().zip(normals) {
        if n.w > 0. {
            v.n = v.n.lerp(n.truncate().normalize(), 0.87 * n.w).normalize();
        }
    }
}

// Das erste Rechteck teilt jede 5-m-Kante mit geometry::mountains. Weiter
// draußen sinkt die Auflösung, die Flächen treffen sich ohne Überlagerung.
fn slopes(m: &mut Mesh) {
    let mut inner = [(0u32, 0u32); 4];
    let mut radius = 0;
    loop {
        let step = match radius {
            0 => 5,
            1..=800 => 16,
            801..=1600 => 22,
            1601..=4300 => 32,
            _ => 63,
        };
        let r = radius as f32;
        let corners = [
            vec2(-627. - r, -2350. - r),
            vec2(1403. + r, -2350. - r),
            vec2(1403. + r, 345. + r),
            vec2(-627. - r, 345. + r),
        ];
        for side in 0..4 {
            let from = corners[side];
            let line = corners[(side + 1) % 4] - from;
            let n = (line.length() / step as f32).ceil() as u32;
            let start = m.v.len() as u32;
            let d = step as f32 * 0.6;
            for k in 0..=n {
                let p = from + (line * k as f32) / n as f32;
                let gradient = |axis: Vec2| altitude(p - axis * d) - altitude(p + axis * d);
                m.v.push(Vertex {
                    p: vec3(p.x, altitude(p), p.y),
                    n: vec3(gradient(Vec2::X), 2. * d, gradient(Vec2::Y)).normalize(),
                    col: [1., 1., 1., 0.],
                    uv: p,
                    kind: 36.,
                });
            }
            // Die jeweils nächste Kante in Laufrichtung verbindet auch
            // unterschiedlich fein unterteilte Seiten lückenlos.
            let (old, count) = inner[side];
            if count > 0 {
                let (mut i, mut j) = (0, 0);
                while i < count || j < n {
                    let a = old + i;
                    let b = start + j;
                    if (i + 1) * n <= (j + 1) * count {
                        m.i.extend([a, a + 1, b]);
                        i += 1;
                    } else {
                        m.i.extend([a, b + 1, b]);
                        j += 1;
                    }
                }
            }
            inner[side] = (start, n);
        }
        if radius >= 9500 {
            break;
        }
        radius += step;
    }
}

fn church(m: &mut Mesh, center: Vec2, scale: f32, copper: u32) {
    let first = m.v.len();
    let p = vec3(center.x, altitude(center), center.y);
    let at = |x, y, z| p + vec3(x, y, z) * scale;
    // Kirchenschiff mit dunklem Steildach und dem hellen Glockenturm.
    m.block(at(0., 4., -20.), vec3(19., 25., 34.) * scale, 0xf0d4ae);
    for side in [-1., 1.] {
        m.prism(
            at(side * 5., 21., -20.),
            vec3(10., -side * 10., 0.) * scale,
            Vec3::Y * 1.4 * scale,
            Vec3::Z * 36. * scale,
            rgb(0x465964),
        );
        m.face(
            [
                at(-9.5, 16., -20. + side * 17.),
                at(9.5, 16., -20. + side * 17.),
                at(0.02, 26., -20. + side * 17.),
                at(-0.02, 26., -20. + side * 17.),
            ],
            rgb(0xebd2b0),
            44.,
        );
    }
    m.block(at(0., 11., 0.), vec3(12., 42., 12.) * scale, 0xffe6bc);
    m.block(at(0., 32., 0.), vec3(14., 1., 14.) * scale, 0x57483c);
    for normal in [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z] {
        let span = Vec3::Y.cross(normal) * scale;
        let a = at(0., 32.5, 0.) + normal * (6.8 * scale);
        let b = at(0., 53., 0.) + normal * (0.18 * scale);
        m.face(
            [
                a - span * 6.8,
                a + span * 6.8,
                b + span * 0.18,
                b - span * 0.18,
            ],
            rgb(copper),
            44.,
        );
        let clock = at(0., 19., 0.) + normal * (6.09 * scale);
        let point =
            |angle: f32| clock + (span * angle.cos() + Vec3::Y * scale * angle.sin()) * 2.35;
        for j in 0..6 {
            let a = j as f32 * std::f32::consts::TAU / 6.;
            m.face(
                [clock, point(a), point(a + 0.524), point(a + 1.047)],
                rgb(0x283543),
                44.,
            );
        }
        let hand = clock + normal * (0.17 * scale);
        m.beam(
            hand,
            hand + span * 1.53 + Vec3::Y * scale,
            0.32 * scale,
            0xffdda7,
        );
        m.beam(
            hand,
            hand - span * 1.14 + Vec3::Y * scale * 0.5,
            0.34 * scale,
            0xffdda7,
        );
        let bell = at(0., 26., 0.) + normal * (6.12 * scale);
        m.prism(
            bell,
            span * 3.2,
            Vec3::Y * 5.2 * scale,
            normal * 0.24 * scale,
            rgb(0x292a37),
        );
    }
    // Schmale Kirchenfenster und Gesimse am Turm.
    for y in [12.5, 22.7, 30.5] {
        m.block(at(0., y, 0.), vec3(12.68, 0.56, 12.68) * scale, 0xa18b71);
    }
    for side in [-1., 1.] {
        for j in 0..5 {
            let foot = at(9.64 * side, 4., -8. - j as f32 * 6.);
            m.block(
                foot + Vec3::Y * (4. * scale),
                vec3(0.29, 8., 2.34) * scale,
                0x354251,
            );
            m.block(
                foot + Vec3::Y * (8.4 * scale),
                vec3(0.29, 0.8, 1.38) * scale,
                0x354251,
            );
        }
    }
    m.beam(at(0., 52., 0.), at(0., 57., 0.), 0.21, 0xe2bf74);
    m.beam(at(-1.6, 55., 0.), at(1.6, 55., 0.), 0.19, 0xe2bf74);
    for v in &mut m.v[first..] {
        v.kind = 44.;
    }
}

// Die Schlagschatten der entfernten Häuser und Baumgruppen gehören zur
// statischen Landschaft. In den vorhandenen Geländepunkten ist die vierte
// Farbkomponente frei. Dadurch entstehen keine zweiten Flächen im Schnee.
fn valley_shadows(m: &mut Mesh, objects: &[(Vec2, f32)]) {
    // 32-m-Zellen. Nur die neun Nachbarn eines Geländepunkts betrachten.
    let mut grid = vec![vec![]; 64 * 80];
    let cell = |p: Vec2| {
        let v = (p - vec2(480., -3440.)) / 32.;
        (v.x as usize).min(63) + (v.y as usize).min(79) * 64
    };
    for &(p, radius) in objects {
        let at = p + vec2(0.45, 0.34) * radius;
        grid[cell(at)].push((at, radius));
    }
    for v in &mut m.v {
        if v.kind != 14. && v.kind != 36. {
            continue;
        }
        let p = vec2(v.p.x, v.p.z);
        if !(515. ..2320.).contains(&p.x) || !(-3380. ..-960.).contains(&p.y) {
            continue;
        }
        let index = cell(p);
        for row in [index - 64, index, index + 64] {
            for objects in &grid[row - 1..=row + 1] {
                for &(center, radius) in objects {
                    let d = p.distance_squared(center) / (radius * radius);
                    v.col[3] = v.col[3].max(1. - blend(0.42, 2.4, d));
                }
            }
        }
    }
}

// Jenseits des Rennkorridors bilden die Fichten eine echte Silhouette
// gegen die nächste Geländestufe. Der Fuß liegt im Dreieck des Hangnetzes,
// auch an einer durch das Felsrelief angehobenen Kante.
fn hillside_firs(m: &mut Mesh) {
    let line: Vec<_> = (-40..=crate::course::length() as i32 + 140)
        .step_by(50)
        .map(|s| {
            let p = crate::geometry::track(s as f32, 0.);
            vec2(p.x, p.z)
        })
        .collect();
    let mut state = 0x6a870de3u32;
    let mut random = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.
    };
    let start = m.v.len();
    for i in (0..m.i.len()).step_by(3) {
        let v = m.v[m.i[i] as usize];
        if !(-824. ..56.).contains(&v.p.y) || v.n.y < 0.525 {
            continue;
        }
        let outside = v.kind == 36.;
        if !outside && random() > 0.165 {
            continue;
        }
        let p = vec2(v.p.x, v.p.z);
        if p.x.abs() > 2050. || p.y.abs() > 3190. || p.y > 1030. {
            continue;
        }
        let d = line
            .iter()
            .map(|q| p.distance_squared(*q))
            .fold(f32::MAX, f32::min)
            .sqrt();
        if !(83. ..1450.).contains(&d) {
            continue;
        }
        let clear = ridge(p / vec2(172., 278.)) * 0.54 + ridge(p / vec2(81., 63.)) * 0.31;
        let density = (0.63 + clear) * (1. - blend(-185., 80., v.p.y)) * blend(0.52, 0.87, v.n.y);
        if random() > density * (1. - 0.75 * blend(760., 1450., d)) {
            continue;
        }
        let b = m.v[m.i[i + 1] as usize].p;
        let c = m.v[m.i[i + 2] as usize].p;
        let count = if outside && d < 880. { 2 } else { 1 };
        for _ in 0..count {
            let u = random().sqrt();
            let root = v.p.lerp(b.lerp(c, random()), u) - Vec3::Y * 1.35;
            let h = 8.5 + random() * 11.8 + 2.7 * clear;
            let w = h * (0.39 + 0.12 * random());
            let col = vec3(0.66, 0.732, 0.778) * (0.71 + 0.49 * random()) * (1. - 0.21 * v.uv.y);
            let j = (random() * 4.).floor() * 0.25;
            m.quad(
                [root; 4],
                vec3(w, h, 0.),
                col,
                0.,
                49.,
                uvs(j + 0.001, 0., j + 0.249, 1.),
            );
        }
        // 78 000 Kronen belegen maximal 15,5 MiB im statischen Vertexpuffer.
        if m.v.len() - start >= 4 * 77998 {
            break;
        }
    }
}

// Die Hauptstraße beschreibt am Kirchenhügel einen Bogen nach Osten.
// Die gleichen Abstände verwendet town_ground im Material des Talbodens.
fn main_road(along: f32) -> f32 {
    53. * (along * 0.006).sin()
        + 0.075 * along
        + 58. * (1. - blend(45., 280., (along + 142.).abs()))
}

pub fn town(m: &mut Mesh) {
    slopes(m);
    rock_relief(m);
    hillside_firs(m);
    church(m, TOWER, 1., 0x356866);
    church(m, TOWER + vec2(-43., 19.), 0.73, 0x5b483e);

    // Unregelmäßige Grundstücke entlang der geschwungenen Talachse. Den
    // Zielauslauf, den Kirchplatz und zwei Gassen von Bebauung freihalten.
    let mut state = 0xb44cf72d_u32;
    let mut random = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.
    };
    let mut sites: Vec<(Vec2, f32)> = Vec::new();
    let finish = vec2(1110., -2010.);
    let mut shadows = vec![(TOWER, 20.), (TOWER + vec2(-43., 19.), 14.)];
    for _ in 0..4400 {
        let along = -950. + random() * 2160.;
        let across = (random() - 0.5) * 1140.;
        if across.abs() < 18. || (along - 94. - 39. * (across * 0.014).cos()).abs() < 17. {
            continue;
        }
        let bend = main_road(along);
        let p = vec2(1470., -2310.)
            + vec2(0.385, 0.923) * along
            + vec2(0.923, -0.385) * (across + bend);
        let edge = blend(165., 465., across.abs());
        if p.x > 2150.
            || !(-3140. ..=-980.).contains(&p.y)
            || p.distance(TOWER) < 70.
            || p.distance(finish) < 224.
            || random() < edge * 0.93
        {
            continue;
        }
        let y = altitude(p);
        if y > -843. || (y > -869. && random() < 0.66) {
            continue;
        }
        let width = 10. + random() * 11.;
        let radius = width * 0.67 + 2.8;
        if sites
            .iter()
            .any(|&(q, r)| p.distance_squared(q) < (r + radius).powi(2))
        {
            continue;
        }
        sites.push((p, radius));
        let height = 5. + (random() * 5.).floor() * (2.9 - edge * 1.5);
        let base = vec3(p.x, y, p.y);
        let seed = (random() * 65536.) as usize;
        let bend_angle = ((main_road(along + 2.) - main_road(along - 2.)) * 0.25).atan();
        let angle = 0.395
            + bend_angle
            + (random() - 0.5) * (0.4 + edge * 1.6)
            + if seed.is_multiple_of(3) {
                std::f32::consts::FRAC_PI_2
            } else {
                0.
            };
        houses::house(m, base, width, height, angle, seed);
        shadows.push((p, radius + 2.));
        if sites.len() >= 815 {
            break;
        }
    }

    // Fichtengruppen zwischen den Höfen, an den Rändern und vor dem
    // Ortskern. Die kleinen Silhouetten sind auch aus der Traverse sichtbar.
    for _ in 0..530 {
        let center = vec2(625. + random() * 1480., -3150. + random() * 1830.);
        for _ in 0..17 {
            let p = center + vec2(random() - 0.5, random() - 0.5) * 54.;
            let q = p - vec2(1470., -2310.);
            let along = q.dot(vec2(0.385, 0.923));
            let across = q.dot(vec2(0.923, -0.385)) - main_road(along);
            if p.distance(finish) < 267.
                || p.distance(TOWER) < 60.
                || across.abs() < 8.
                || (along - 94. - 39. * (across * 0.014).cos()).abs() < 7.
                || sites
                    .iter()
                    .any(|&(q, r)| p.distance_squared(q) < (r + 3.).powi(2))
            {
                continue;
            }
            let y = altitude(p);
            if y > -812. {
                continue;
            }
            let base = vec3(p.x, y - 2.6, p.y);
            let h = 12. + random() * 17.;
            let u = (random() * 4.).floor() * 0.25;
            let tint = vec3(0.61, 0.69, 0.72) * (0.7 + random() * 0.42);
            m.quad(
                [base; 4],
                vec3(h * 0.52, h, 0.),
                tint,
                0.,
                49.,
                uvs(u + 0.001, 0., u + 0.249, 1.),
            );
            shadows.push((p, h * 0.5));
        }
    }
    valley_shadows(m, &shadows);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valley_mesh_covers_only_the_ring_outside_the_track_grid() {
        crate::course::Track::Streif.during(|| {
            let mut m = Mesh::default();
            slopes(&mut m);
            rock_relief(&mut m);
            assert!(m.v.len() < 250_000);
            for v in &m.v {
                assert!(v.n.is_normalized() && v.n.y > 0.);
                assert!(v.uv.min_element() >= 0. && v.uv.max_element() <= 1.);
                if v.p.y <= -795. {
                    assert_eq!(v.p.y, altitude(vec2(v.p.x, v.p.z)));
                }
            }
            let mut area = 0_f64;
            for triangle in m.i.chunks_exact(3) {
                let p = |i: usize| m.v[triangle[i] as usize].p;
                let projected = (p(1) - p(0)).cross(p(2) - p(0)).y;
                assert!(projected > 0.);
                area += f64::from(projected) * 0.5;
            }
            let r = f64::from(m.v.last().unwrap().p.z.abs()) - 2350.;
            let expected = (2030. + 2. * r) * (2695. + 2. * r) - 2030. * 2695.;
            assert!((area - expected).abs() < 0.00001 * expected);
        });
    }
}
