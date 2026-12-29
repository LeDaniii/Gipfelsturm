//! Direkte Sonnensicht für alle Pisten nach `gipfelsturm --lichtmodell`.
//! `cargo run --release --example sonnenatlas -- Input Vorlage.png Ziel.png`
//! Der Alphakanal des Unreal-Atlas enthält das diffuse Himmelslicht.
//! Nur die direkte Sicht zur Sonne ändert sich mit dem neuen Sonnenstand.

use glam::DVec3;
use std::{env, error::Error, fs, path::PathBuf};

const WIDTH: usize = 33;
const STRIP: f64 = 400.; // 4 m in Unreal-Zentimetern

// Alle Strahlen sind parallel. Im Sonnenraum genügt pro Dreieck eine
// Tiefenprüfung an den tatsächlich abgetasteten Punkten. Die schmalen,
// nach Y sortierten Streifen ersparen eine Textur in Geländeauflösung.
fn trace(verts: &[DVec3], faces: &[[u32; 3]], points: &[DVec3]) -> Vec<u8> {
    let x0 = points.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let strip = |p: DVec3| ((p.x - x0) / STRIP) as usize;
    let count = points.iter().copied().map(strip).max().unwrap() + 1;
    let mut strips = vec![Vec::<usize>::new(); count];
    for (i, &p) in points.iter().enumerate() {
        strips[strip(p)].push(i);
    }
    for ids in &mut strips {
        ids.sort_unstable_by(|&a, &b| points[a].y.total_cmp(&points[b].y));
    }
    let mut hits = vec![f64::INFINITY; points.len()];
    for &face in faces {
        let [a, b, c] = face.map(|i| verts[i as usize]);
        let lo = a.min(b).min(c);
        let hi = a.max(b).max(c);
        if hi.x < x0 || strip(lo) >= count {
            continue;
        }
        let u = b - a;
        let v = c - a;
        let det = u.truncate().perp_dot(v.truncate());
        if det.abs() < 1e-8 {
            continue;
        }
        for ids in &strips[strip(lo)..=strip(hi).min(count - 1)] {
            let start = ids.partition_point(|&i| points[i].y < lo.y);
            for &i in &ids[start..] {
                let p = points[i];
                if p.y > hi.y {
                    break;
                }
                if p.x < lo.x || p.x > hi.x || p.z >= hi.z {
                    continue;
                }
                let w = (p - a).truncate();
                let s = w.perp_dot(v.truncate()) / det;
                let t = u.truncate().perp_dot(w) / det;
                if s >= 0. && t >= 0. && s + t <= 1. {
                    let distance = (a.z - p.z) + s * u.z + t * v.z;
                    if distance > 0. {
                        hits[i] = hits[i].min(distance);
                    }
                }
            }
        }
    }
    // Nahschatten liefert die GPU. Wie in art/alpinlicht/licht.py
    // blendet die Fernabschattung zwischen 20 und 65 Metern ein.
    hits.into_iter()
        .map(|h| {
            if h.is_finite() {
                (255. * ((6500. - h) / 4500.).clamp(0., 1.)).round_ties_even() as u8
            } else {
                255
            }
        })
        .collect()
}

fn bake(data: &[u8]) -> Result<Vec<u8>, Box<dyn Error>> {
    // src/geometry/daylight.rs schreibt je drei 32-Bit-Werte pro Eintrag.
    let mut rows = data.chunks_exact(12).map(|row| {
        let mut chunks = row.chunks_exact(4);
        std::array::from_fn(|_| u32::from_le_bytes(chunks.next().unwrap().try_into().unwrap()))
    });
    let [nv, nt, ns] = rows.next().ok_or("Header fehlt")?.map(|n| n as usize);
    if data.len() != 24 + 12 * (nv + nt + ns) || ns == 0 || !ns.is_multiple_of(WIDTH) {
        return Err("Ungültiges Lichtmodell".into());
    }
    let xyz = |v: [u32; 3]| DVec3::from_array(v.map(|n| f32::from_bits(n) as f64));
    let sun = xyz(rows.next().unwrap())
        .try_normalize()
        .ok_or("Sonnenrichtung fehlt")?;
    let x = sun.any_orthonormal_vector();
    let y = sun.cross(x);
    let project = |row| {
        let v = xyz(row);
        DVec3::new(v.dot(x), v.dot(y), v.dot(sun))
    };
    let verts: Vec<_> = rows.by_ref().take(nv).map(project).collect();
    let faces: Vec<_> = rows.by_ref().take(nt).collect();
    let points: Vec<_> = rows.map(project).collect();
    if faces.iter().flatten().any(|&v| v as usize >= nv)
        || verts.iter().chain(&points).any(|p| !p.is_finite())
    {
        return Err("Ungültige Geländedaten".into());
    }
    Ok(trace(&verts, &faces, &points))
}

fn main() -> Result<(), Box<dyn Error>> {
    let [input, template, output]: [PathBuf; 3] = env::args_os()
        .skip(1)
        .map(PathBuf::from)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "Aufruf: sonnenatlas <Input> <Vorlage.png> <Ziel.png>")?;
    let mut image = image::open(template)?.into_rgba8();
    if !(image.width() as usize).is_multiple_of(WIDTH) {
        return Err("Ungültige Atlasbreite".into());
    }
    for course in 0..image.width() as usize / WIDTH {
        let data = fs::read(input.join(format!("{course:02}.bin")))?;
        let light = bake(&data)?;
        let rows = light.len() / WIDTH;
        if rows > image.height() as usize {
            return Err("Atlas zu kurz".into());
        }
        for y in 0..image.height() as usize {
            for x in 0..WIDTH {
                let sun = light[y.min(rows - 1) * WIDTH + x];
                let pixel = image.get_pixel_mut((course * WIDTH + x) as u32, y as u32);
                pixel.0[..3].fill(sun);
            }
        }
    }
    image.save(output)?;
    Ok(())
}

#[test]
fn shadow_distance_and_nearest_hit() {
    // Überlappende Dreiecke beider Wicklungen, über mehrere Suchstreifen.
    let mut verts = Vec::new();
    for z in [9000., 6500.] {
        verts.extend([
            DVec3::new(0., 0., z),
            DVec3::new(2000., 0., z),
            DVec3::new(0., 2000., z),
        ]);
    }
    let points = [
        DVec3::new(100., 100., 0.),     // volles Fernschattengebiet
        DVec3::new(1200., 100., 2250.), // 42,5 m
        DVec3::new(400., 100., 5000.),  // Nahschatten der GPU
        DVec3::new(1900., 200., 0.),    // außerhalb
        DVec3::new(400., 100., 9500.),  // beide Treffer im Rücken
    ];
    assert_eq!(
        trace(&verts, &[[0, 1, 2], [5, 4, 3]], &points),
        [0, 128, 255, 255, 255]
    );
}
