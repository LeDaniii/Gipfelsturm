//! Aus den Messdaten und dem Saatwert des Spiels ein vereinfachtes
//! Schattenmodell für Unreal Geometry Script erstellen (art/alpinlicht).
use super::*;
use crate::course;
use std::io::{BufWriter, Write};

// Wintersonne. Der Winkel bleibt beim Wetterwechsel stabil, damit die
// Schatten der Berge, der Bäume und beider Echtzeitkarten zusammenpassen.
// Nach einer Änderung auch den Atlas mit examples/sonnenatlas.rs erneuern.
pub(crate) fn sun() -> Vec3 {
    use course::Track::*;
    match course::active() {
        Streif => vec3(-0.725, 0.29, -0.55),
        Lauberhorn => vec3(-0.52, 0.306, 0.59),
        Saslong => vec3(-0.75, 0.253, 0.59),
        Stelvio => vec3(0.68, 0.311, 0.58),
        Kandahar => vec3(0.89, 0.377, -0.46),
        Corviglia => vec3(0.62, 0.265, -0.67),
        Nationale => vec3(-0.74, 0.324, 0.48),
        _ => {
            crate::tour::active()
                .expect("Lichtrichtung der Strecke")
                .sun
        }
    }
    .normalize()
}

#[derive(Default)]
pub(super) struct Terrain {
    points: Vec<[f32; 3]>,
    triangles: Vec<[u32; 3]>,
}

// UE: X nach vorn, Y nach rechts, Z nach oben, Zentimeter.
fn unreal(p: Vec3) -> [f32; 3] {
    [-p.z * 100., p.x * 100., p.y * 100.]
}

impl Terrain {
    fn grid(&mut self, w: u32, h: u32, mut point: impl FnMut(u32, u32) -> Vec3) {
        for j in 0..h {
            for i in 0..w {
                let b = self.points.len() as u32;
                self.points.push(unreal(point(i, j)));
                if i > 0 && j > 0 {
                    self.triangles
                        .extend([[b - w - 1, b - w, b], [b - w - 1, b, b - 1]]);
                }
            }
        }
    }

    pub(super) fn fir(&mut self, p: Vec3, height: f32, width: f32) {
        // Die Kronen sind im Schattenmodell schmaler als ihre transparenten Karten.
        let b = self.points.len() as u32;
        self.points.push(unreal(p + height * Vec3::Y));
        for j in 0..5 {
            let (x, z) = (std::f32::consts::TAU * j as f32 / 5.).sin_cos();
            self.points.push(unreal(
                p + vec3(x * width * 0.39, height * 0.12, z * width * 0.39),
            ));
            self.triangles.push([b, b + 1 + j, b + 1 + (j + 1) % 5]);
        }
    }

    fn landscape(&mut self) {
        // Das grobe Raster unter der präparierten Piste ausschneiden.
        let path: Vec<_> = (0..=length() as usize)
            .step_by(4)
            .map(|s| track(s as f32, 0.))
            .collect();
        let min = path.iter().copied().reduce(Vec3::min).unwrap() - Vec3::splat(480.);
        let max = path.iter().copied().reduce(Vec3::max).unwrap() + Vec3::splat(480.);
        let (w, h) = (
            ((max.x - min.x) / 22.).ceil() as u32 + 1,
            ((max.z - min.z) / 22.).ceil() as u32 + 1,
        );
        let mut cap = vec![f32::INFINITY; (w * h) as usize];
        for p in path {
            let x = ((p.x - min.x) / 22.).round() as u32;
            let z = ((p.z - min.z) / 22.).round() as u32;
            for j in z - 2..=z + 2 {
                for i in x - 2..=x + 2 {
                    let c = &mut cap[(i + j * w) as usize];
                    *c = c.min(p.y - 23.);
                }
            }
        }
        self.grid(w, h, |i, j| {
            let x = min.x + 22. * i as f32;
            let z = min.z + 22. * j as f32;
            vec3(
                x,
                crate::streif::lidar(x, z).min(cap[(j * w + i) as usize]),
                z,
            )
        });
        // Schneise samt Böschungen, außerhalb der Hauptfahrbahn weicher Übergang.
        self.grid(13, length() as u32 / 3 + 5, |i, j| {
            let s = j as f32 * 3. - 6.;
            let w = half_width(s);
            let d = i as f32 - 6.;
            let x = if d.abs() <= 2. {
                d * w * 0.5
            } else {
                d.signum() * (w + [1.8, 5., 12., 26.][d.abs() as usize - 3])
            };
            ground(s, x)
        });
    }
}
pub fn export() -> std::io::Result<()> {
    let dir = std::path::Path::new("art/alpinlicht/Intermediate/Input");
    std::fs::create_dir_all(dir)?;
    let alps = crate::alpen::Alpen::load();
    for course in course::ALL.into_iter().chain(course::SLALOMS) {
        course.activate();
        let mut model = Terrain::default();
        model.landscape();
        let mut mesh = Mesh::default();
        let mut rng = Rand(531937);
        for k in -2..(length() as i32 / 50 + 4) {
            forest(
                &mut mesh,
                k as f32 * 50.,
                &mut rng,
                &alps,
                Some(&mut model),
                false,
            );
            mesh.v.clear();
            mesh.i.clear();
        }
        let mut samples = Vec::new();
        for j in 0..=(length() / 2.).ceil() as u32 {
            let s = j as f32 * 2.;
            for x in -16..=16 {
                let p = ground(s, half_width(s) * x as f32 / 14.);
                samples.push(unreal(p + Vec3::Y * 0.55));
            }
        }
        let v = sun();
        let path = dir.join(format!("{:02}.bin", course as u8));
        let mut file = BufWriter::new(std::fs::File::create(path)?);
        file.write_all(bytemuck::cast_slice(&[
            model.points.len() as u32,
            model.triangles.len() as u32,
            samples.len() as u32,
        ]))?;
        file.write_all(bytemuck::cast_slice(&[-v.z, v.x, v.y]))?;
        file.write_all(bytemuck::cast_slice(&model.points))?;
        file.write_all(bytemuck::cast_slice(&model.triangles))?;
        file.write_all(bytemuck::cast_slice(&samples))?;
        file.flush()?;
        eprintln!(
            "{course:?}   {} Punkte, {} Messpositionen",
            model.points.len(),
            samples.len()
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winter_sun_is_low_and_normalized() {
        for track in course::ALL.into_iter().chain(course::SLALOMS) {
            if track.floodlit() {
                continue;
            }
            track.during(|| {
                let v = sun();
                let angle = v.y.asin().to_degrees();
                assert!(
                    v.is_normalized() && (12.0..=23.0).contains(&angle),
                    "{track:?} {angle}"
                );
            });
        }
    }

    #[test]
    fn light_atlas_covers_every_piste_and_copies_the_finish() {
        let map = image::load_from_memory(include_bytes!("../../assets/alpinlicht.png"))
            .unwrap()
            .into_rgba8();
        let stride = 33;
        assert_eq!(
            map.dimensions(),
            (stride * course::TRACK_COUNT as u32, 2304)
        );
        for course in course::ALL.into_iter().chain(course::SLALOMS) {
            course.during(|| {
                let x = stride * course as u32;
                let finish = (length() / 2.).ceil() as u32;
                assert!(finish < map.height());
                let mut covered = false;
                for u in x..x + stride {
                    assert_eq!(map.get_pixel(u, finish), map.get_pixel(u, map.height() - 1));
                    covered |= (0..=finish).any(|s| map.get_pixel(u, s)[3] < 255);
                }
                assert!(covered, "Leere Lichtdaten für {course:?}");
            });
        }
    }

    #[test]
    fn snow_map_has_four_independent_linear_channels() {
        let map = image::load_from_memory(include_bytes!("../../assets/piste.png"))
            .unwrap()
            .into_rgba8();
        assert_eq!(map.dimensions(), (2048, 2048));
        let mut min = [255; 4];
        let mut max = [0; 4];
        for p in map.pixels().step_by(101) {
            for k in 0..4 {
                min[k] = min[k].min(p[k]);
                max[k] = max[k].max(p[k]);
            }
        }
        assert!((0..4).all(|k| max[k] - min[k] > 40));
        assert!(min[2] > 100 && max[2] >= 250 && max[3] < 255);
    }
}
