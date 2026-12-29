//! Vereinfachtes Panorama für Niedrig. Die Geländedetails bleiben über die Fahrt konstant.
use super::Mesh;
use glam::{Mat4, Vec2, Vec3, Vec3Swizzles};

pub(crate) fn compact_indices(mesh: &Mesh, landscape: u32) -> Vec<u32> {
    let mut indices = &mesh.i[..landscape as usize];
    let mut out = Vec::with_capacity(indices.len() / 2);
    let line: Vec<_> = (-100..=crate::course::length() as i32 + 200)
        .step_by(25)
        .map(|s| super::track(s as f32, 0.).xz())
        .collect();
    // mountains und panorama_grid beginnen jeweils mit einer vollständigen
    // Rasterzeile. Die unregelmäßigen Außenringe der Streif folgen separat.
    while let Some(&first) = indices.first() {
        let kind = mesh.v[first as usize].kind;
        let far = kind == 36.;
        if kind != 14. && !far {
            break;
        }
        let count = grid(mesh, indices, far, &line, &mut out);
        if count == 0 {
            break;
        }
        indices = &indices[count..];
    }
    // Beide Dreiecke einer Fernfichte teilen sich die Wurzel. Die Auswahl
    // ist ortsfest, auch beim Zurückschalten von einer anderen Stufe.
    for tri in indices.chunks_exact(3) {
        let v = mesh.v[tri[0] as usize];
        // Im Ortskern sind die Schatten der Talfichten fest im Boden.
        if v.kind == 49. && v.p.y >= -812. {
            let hash = v.p.x.to_bits().wrapping_mul(0x9e3779b9) ^ v.p.z.to_bits();
            if hash > u32::MAX / 3 {
                continue;
            }
        }
        out.extend_from_slice(tri);
    }
    out
}

// Nur vollständige 4x4-Blöcke zusammenfassen. Kein Überbrücken der
// Aussparung in panorama_grid oder der abgesenkten Strecke in mountains.
fn grid(mesh: &Mesh, indices: &[u32], far: bool, line: &[Vec2], out: &mut Vec<u32>) -> usize {
    let first = indices[0];
    let Some(width) = indices
        .get(if far { 1 } else { 2 })
        .and_then(|i| i.checked_sub(first + 1))
        .filter(|&w| w >= 5)
    else {
        return 0;
    };
    let cell = |a| {
        let b = a + width;
        if far {
            [a, b + 1, a + 1, a, b, b + 1]
        } else {
            [a, a + 1, b + 1, a, b + 1, b]
        }
    };
    let count = indices
        .chunks_exact(6)
        .take_while(|q| q[0] >= first && *q == cell(q[0]))
        .count();
    if count == 0 {
        return 0;
    }
    let indices = &indices[..6 * count];
    let cols = (width - 1).div_ceil(4);
    let rows = ((indices[indices.len() - 6] - first) / width) / 4 + 1;
    let stride = cols + 2;
    let tile = |a: u32| {
        let i = a - first;
        ((1 + i / width / 4) * stride + 1 + (i % width) / 4) as usize
    };
    let mut cells = vec![0u8; (stride * (rows + 2)) as usize];
    for q in indices.chunks_exact(6) {
        cells[tile(q[0])] += 1;
    }
    if !far {
        for z in 0..rows {
            for x in 0..cols {
                let a = first + 4 * (z * width + x);
                let idx = tile(a);
                if cells[idx] != 16 {
                    continue;
                }
                let center = mesh.v[(a + 2 * width + 2) as usize].p.xz();
                if line
                    .iter()
                    .any(|p| p.distance_squared(center) < 110. * 110.)
                {
                    cells[idx] = 0;
                }
            }
        }
    }
    for q in indices.chunks_exact(6) {
        let a = q[0];
        let index = tile(a);
        if cells[index] != 16 {
            out.extend_from_slice(q);
            continue;
        }
        if !((a - first) % width).is_multiple_of(4) || !((a - first) / width).is_multiple_of(4) {
            continue;
        }
        let b = a + 4 * width;
        let center = a + 2 * width + 2;
        let stride = stride as usize;
        // An feinen Nachbarn jeden ursprünglichen Randpunkt anbinden,
        // sonst die volle Blockkante mit dem nächsten groben Block teilen.
        for (start, delta, neighbor, reverse) in [
            (a, 1, index - stride, false),
            (a + 4, width, index + 1, false),
            (b, 1, index + stride, true),
            (a, width, index - 1, true),
        ] {
            let step = if cells[neighbor] == 16 { 4 } else { 1 };
            for i in (0..4).step_by(step as usize) {
                let u = start + i * delta;
                let v = u + step * delta;
                if far ^ reverse {
                    out.extend([v, u, center]);
                } else {
                    out.extend([u, v, center]);
                }
            }
        }
    }
    indices.len()
}

#[derive(Default)]
pub(crate) struct Tiles {
    landscape: Vec<Tile>,
    sections: Vec<Bounds>,
}

struct Tile {
    bounds: Bounds,
    end: u32,
}

struct Bounds {
    center: Vec3,
    extent: Vec3,
}

impl Bounds {
    fn new<'a>(mesh: &Mesh, indices: impl Iterator<Item = &'a u32>) -> Self {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = -min;
        // Alle drei Eckpunkte zählen. Auch das im Vertexshader aufgespannte
        // Laub und der gesamte Weg einer Kabine müssen darin Platz finden.
        for &id in indices {
            let v = &mesh.v[id as usize];
            let pad = match v.kind as u32 {
                2 | 49 => Vec3::new(v.n.x * 0.5, v.n.y, v.n.x * 0.5).abs(),
                32..=34 => Vec3::new(64., v.uv.x.abs() + 1.9, 64.),
                35 => Vec3::splat(v.n.x.abs() + v.n.y.abs()),
                37 => Vec3::splat(1.5 * v.col[0].abs()),
                _ => Vec3::ZERO,
            };
            min = min.min(v.p - pad);
            max = max.max(v.p + pad);
        }
        // Ein Meter Reserve deckt auch die Windbewegung von Tor und Fans ab.
        Self {
            center: (min + max) * 0.5,
            extent: (max - min) * 0.5 + Vec3::ONE,
        }
    }
}

fn frustum(vp: Mat4, eye: Vec3) -> impl Fn(&Bounds) -> bool {
    // Kamera-relativ wie im Shader. WebGPU clippt gegen ±w in x/y
    // und 0..w in z. Das gilt auch für die unendliche Reverse-Z-Projektion.
    let (x, y, z, w) = (vp.row(0), vp.row(1), vp.row(2), vp.row(3));
    let planes = [w + x, w - x, w + y, w - y, z, w - z];
    move |bounds| {
        let center = bounds.center - eye;
        !planes.iter().any(|plane| {
            let n = plane.truncate();
            n.dot(center) + plane.w + n.abs().dot(bounds.extent) < 0.
        })
    }
}

pub(super) fn section_filter(
    tiles: Option<&Tiles>,
    vp: Mat4,
    eye: Vec3,
) -> impl Fn(usize) -> bool + '_ {
    let visible = frustum(vp, eye);
    move |index| tiles.is_none_or(|t| visible(&t.sections[index]))
}

impl Tiles {
    pub fn new(mesh: &Mesh, indices: &mut [u32]) -> Self {
        // Einteilung einmal beim Streckenaufbau. Auch jenseits des Rasters
        // bleibt jeder Gipfel erhalten, dort teilen sich mehrere den Randblock.
        const SIDE: usize = 128;
        let bin = |x: f32| ((x / 384. + 64.) as usize).min(SIDE - 1);
        let mut blocks = vec![Vec::<u32>::new(); SIDE * SIDE];
        for tri in indices.chunks_exact(3) {
            let p = mesh.v[tri[0] as usize].p;
            blocks[bin(p.z) * SIDE + bin(p.x)].extend_from_slice(tri);
        }
        let mut tiles = Vec::new();
        let mut start = 0;
        for block in blocks.into_iter().filter(|b| !b.is_empty()) {
            let end = start + block.len();
            indices[start..end].copy_from_slice(&block);
            tiles.push(Tile {
                bounds: Bounds::new(mesh, block.iter()),
                end: end as u32,
            });
            start = end;
        }
        Self {
            landscape: tiles,
            sections: Vec::new(),
        }
    }

    pub fn prepare_sections(&mut self, mesh: &Mesh, offsets: &[u32], nets: &[u32]) {
        assert_eq!(offsets.len(), nets.len());
        // Das Fernnetz verwendet eine Teilmenge der Nahpunkte. Dieselbe
        // Box schützt beide Detailstufen und die äußeren Fangnetze davor,
        // beim Umblenden an den Bildrändern auseinanderzureißen.
        self.sections = offsets
            .windows(2)
            .zip(nets.windows(2))
            .map(|(near, net)| {
                let a = &mesh.i[near[0] as usize..near[1] as usize];
                let b = &mesh.i[net[0] as usize..net[1] as usize];
                Bounds::new(mesh, a.iter().chain(b))
            })
            .collect();
    }

    pub fn visible(&self, vp: Mat4, eye: Vec3, mut draw: impl FnMut(std::ops::Range<u32>)) {
        let visible = frustum(vp, eye);
        let (mut first, mut end) = (0, 0);
        for tile in &self.landscape {
            if !visible(&tile.bounds) {
                if first < end {
                    draw(first..end);
                }
                first = tile.end;
            }
            end = tile.end;
        }
        if first < end {
            draw(first..end);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geometry::Vertex;
    use glam::vec3;
    use std::collections::BTreeMap;

    fn triangle(mesh: &mut Mesh, p: Vec3, kind: f32) {
        for point in [p, p + Vec3::X, p + Vec3::Y] {
            mesh.i.push(mesh.v.len() as u32);
            mesh.v.push(Vertex {
                p: point,
                n: vec3(5., 20., 0.),
                col: [0.; 4],
                uv: Vec2::ZERO,
                kind,
            });
        }
    }

    #[test]
    fn panorama_culls_behind_camera_and_merges_adjacent_visible_cells() {
        let eye = vec3(3000., 0., 1000.);
        let mut mesh = Mesh::default();
        for p in [
            vec3(0., 0., 500.),
            vec3(0., 0., -1100.),
            vec3(0., 0., -2200.),
            vec3(3000., 0., -10.),
        ] {
            triangle(&mut mesh, eye + p, 14.);
        }
        let mut sorted = mesh.i.clone();
        let tiles = Tiles::new(&mesh, &mut sorted);
        let proj = Mat4::perspective_infinite_reverse_rh(1.0, 1.0, 0.06);
        let mut ranges = vec![];
        tiles.visible(proj, eye, |r| ranges.push(r));
        assert_eq!(ranges, vec![0..6]);
        assert_eq!(&sorted[..6], &[6, 7, 8, 3, 4, 5]);
        sorted.sort_unstable();
        assert_eq!(sorted, mesh.i);
    }

    #[test]
    fn sections_follow_camera_and_keep_nets_and_tree_crowns() {
        let eye = vec3(450., -123., -800.);
        let mut mesh = Mesh::default();
        for (p, kind) in [
            (vec3(0., 0., 50.), 1.),
            (vec3(0., 0., -50.), 1.),
            (vec3(40., 0., -10.), 1.),
            (vec3(40., 0., -10.), 1.),
            (vec3(0., -17., -10.), 2.),
            (vec3(0., 0., -10.), 3.),
        ] {
            triangle(&mut mesh, eye + p, kind);
        }
        let mut tiles = Tiles::default();
        tiles.prepare_sections(&mesh, &[0, 3, 6, 9, 12, 15], &[15, 15, 15, 18, 18, 18]);
        let vp = Mat4::perspective_infinite_reverse_rh(1., 1., 0.06);
        let forward = section_filter(Some(&tiles), vp, eye);
        assert_eq!(
            [0, 1, 2, 3, 4].map(forward),
            [false, true, true, false, true]
        );
        let back = section_filter(
            Some(&tiles),
            vp * Mat4::from_rotation_y(std::f32::consts::PI),
            eye,
        );
        assert!(back(0) && !back(1));
        assert!((0..5).all(section_filter(None, vp, eye)));
    }

    #[test]
    fn animated_shapes_can_enter_view_with_their_origin_outside() {
        let mut mesh = Mesh::default();
        triangle(&mut mesh, vec3(-60., 0., -12.), 32.);
        triangle(&mut mesh, vec3(0., -17., -10.), 49.);
        let mut sorted = mesh.i.clone();
        let tiles = Tiles::new(&mesh, &mut sorted);
        let proj = Mat4::perspective_infinite_reverse_rh(1., 1., 0.06);
        let mut ranges = vec![];
        tiles.visible(proj, Vec3::ZERO, |r| ranges.push(r));
        assert_eq!(ranges, vec![0..6]);
    }

    #[test]
    fn raster_preserves_winding_and_every_boundary_edge() {
        for far in [false, true] {
            let mut mesh = Mesh::default();
            for z in 0..15 {
                for x in 0..18 {
                    let i = mesh.v.len() as u32;
                    mesh.v.push(Vertex {
                        p: vec3(x as f32, 0., if far { z as f32 } else { -(z as f32) }),
                        n: Vec3::Y,
                        col: [0.; 4],
                        uv: Vec2::ZERO,
                        kind: if far { 36. } else { 14. },
                    });
                    if x == 0 || z == 0 || (x == 10 && z == 7) {
                        continue;
                    }
                    let b = i - 18;
                    if far {
                        mesh.i.extend([b - 1, i, b, b - 1, i - 1, i]);
                    } else {
                        mesh.i.extend([b - 1, b, i, b - 1, i, i - 1]);
                    }
                }
            }
            let mut reduced = vec![];
            assert_eq!(grid(&mesh, &mesh.i, far, &[], &mut reduced), mesh.i.len());
            assert!(reduced.len() < mesh.i.len());
            let boundary = |indices: &[u32]| {
                let mut edges = BTreeMap::new();
                for tri in indices.chunks_exact(3) {
                    let [a, b, c] = [tri[0], tri[1], tri[2]].map(|i| mesh.v[i as usize].p);
                    assert!((b - a).cross(c - a).y > 0.);
                    for j in 0..3 {
                        let edge = (tri[j], tri[(j + 1) % 3]);
                        if edges.remove(&(edge.1, edge.0)).is_none() {
                            assert!(edges.insert(edge, ()).is_none());
                        }
                    }
                }
                edges
            };
            assert_eq!(boundary(&mesh.i), boundary(&reduced));
        }
    }
}
