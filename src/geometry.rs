use crate::race::*;
use glam::{vec2, vec3, Vec2, Vec3};

mod backdrop;
pub(crate) mod broadcast;
mod catch_nets;
mod crew;
pub mod daylight;
pub(crate) mod downhill;
pub(crate) mod flags;
mod hahnenkamm;
pub(crate) mod planai;
pub(crate) mod slalom_finish;
pub(crate) mod supporters;
pub(crate) use hahnenkamm::{finish_clock, gate_half};

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Vertex {
    pub p: Vec3,
    pub n: Vec3,
    pub col: [f32; 4],
    pub uv: Vec2,
    pub kind: f32,
}

pub const MAX_DYNAMIC_VERTICES: usize = 620_000;
pub const MAX_DYNAMIC_INDICES: usize = 2_500_000;
pub const SNOW: f32 = 1.;
pub const TREE: f32 = 2.;
pub const NET: f32 = 3.;
pub const CLOTH: f32 = 4.;
pub const MARK: f32 = 5.;
pub const TRAIL: f32 = 6.;
pub const GHOST: f32 = 7.;
pub const FLAKE: f32 = 8.;
pub const LOGO: f32 = 9.;
const CHEVRON: f32 = 18.;

pub fn rgb(hex: u32) -> Vec3 {
    vec3(
        (hex >> 16) as f32,
        (hex >> 8 & 255) as f32,
        (hex & 255) as f32,
    ) / 255.
}
pub const COLORS: [u32; 8] = [
    0xf23317, 0x039cf4, 0xffb400, 0x00b789, 0x9a55e6, 0xf33082, 0x374963, 0xb7d72f,
];

#[derive(Default)]
pub struct Mesh {
    pub v: Vec<Vertex>,
    pub i: Vec<u32>,
    pub translucent: Vec<u32>,
    // Der eigene Oberkörper wirft im Helm nur einen Schatten.
    pub shadow_only: Vec<u32>,
}
impl Mesh {
    pub fn mist(&mut self, p: Vec3, extent: Vec2, color: Vec3, opacity: f32, phase: f32) {
        let start = self.v.len() as u32;
        // Weiche Partikel laufen in einem zweiten Durchgang ohne Tiefenschreibzugriff.
        for uv in uvs(0., 0., 1., 1.) {
            self.v.push(Vertex {
                p,
                n: vec3(extent.x, extent.y, phase),
                col: color.extend(opacity).to_array(),
                uv,
                kind: 35.,
            });
        }
        self.translucent
            .extend([start, start + 1, start + 2, start, start + 2, start + 3]);
    }
    pub fn quad(
        &mut self,
        p: [Vec3; 4],
        n: Vec3,
        color: Vec3,
        shine: f32,
        kind: f32,
        uv: [Vec2; 4],
    ) {
        let a = self.v.len() as u32;
        self.v.extend((0..4).map(|k| Vertex {
            p: p[k],
            n,
            col: color.extend(shine).to_array(),
            uv: uv[k],
            kind,
        }));
        let indices = if kind == NET {
            &mut self.translucent
        } else {
            &mut self.i
        };
        indices.extend([a, a + 1, a + 2, a, a + 2, a + 3]);
    }
    pub fn face(&mut self, p: [Vec3; 4], color: Vec3, kind: f32) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        self.quad(p, n, color, 0.07, kind, uvs(0., 0., 1., 1.));
    }
    pub fn block(&mut self, c: Vec3, size: Vec3, col: u32) {
        self.prism(
            c,
            Vec3::X * size.x,
            Vec3::Y * size.y,
            Vec3::Z * size.z,
            rgb(col),
        );
    }
    pub(crate) fn prism(&mut self, c: Vec3, x: Vec3, y: Vec3, z: Vec3, color: Vec3) {
        for (u, v, w) in [(y, z, x), (z, x, y), (x, y, z)] {
            for sign in [-1., 1.] {
                let t = c + w * 0.5 * sign;
                let (l, h) = (u * 0.5 * sign, v * 0.5);
                self.face([t - l - h, t + l - h, t + l + h, t - l + h], color, 0.);
            }
        }
    }
    pub(crate) fn beam(&mut self, a: Vec3, b: Vec3, r: f32, col: u32) {
        let d = b - a;
        let x = d.normalize().any_orthonormal_vector();
        self.prism(
            (a + b) * 0.5,
            d,
            x * r,
            d.normalize().cross(x) * r,
            rgb(col),
        );
    }
}
pub fn uvs(x: f32, y: f32, r: f32, b: f32) -> [Vec2; 4] {
    [vec2(x, y), vec2(r, y), vec2(r, b), vec2(x, b)]
}

pub fn track(s: f32, x: f32) -> Vec3 {
    frame(s).at(x)
}
fn rotate_since(m: &mut Mesh, first: usize, p: Vec3, s: f32) {
    let rot = glam::Quat::from_rotation_y(-frame(s).angle);
    for v in &mut m.v[first..] {
        v.p = p + rot * (v.p - p);
        v.n = rot * v.n;
    }
}

pub(crate) struct Rand(pub(crate) u32);
impl Rand {
    pub(crate) fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16777216.
    }
}

fn chalets() -> &'static [(f32, f32)] {
    crate::course::info().huts
}
fn smooth(v: f32) -> f32 {
    let t = v.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn terrain_height(x: f32, z: f32) -> f32 {
    let height = crate::streif::lidar(x, z);
    if crate::beaver::ski_start() {
        height - crate::beaver::terrain_cut(x, z)
    } else {
        height
    }
}
fn hill(s: f32, x: f32) -> f32 {
    let p = track(s, x);
    let margin = x.abs() - half_width(s);
    if margin <= 0. {
        return p.y;
    }
    let side = x.signum();
    let bank = (margin * 0.82).min(1.57).sin().powi(2)
        * (0.65 + 0.19 * (s * 0.37).sin() + 0.1 * (s * 0.71 + side).cos());
    let wind = 0.12 * (s * 0.82 + margin * 0.6).sin() * (margin * 0.8 - s * 0.53).cos()
        + 0.22 * (s * 0.28 + margin * 0.93).cos()
        + 0.06 * (s * 1.41 + margin * 1.19).sin();
    let h = p.y + bank + wind * margin.min(1.);
    let natural = terrain_height(p.x, p.z);
    // Das Sommergelände darf auf den letzten Metern nicht in die
    // Zuschauerränge hineinragen, besonders auf der Saslong.
    let apron = if slalom_finish::active_here() {
        smooth((s - length() + 130.) / 20.)
    } else if !crate::course::slalom() && crate::course::active() != crate::course::Track::Streif {
        smooth((s - length() + 8.) / 31.)
    } else {
        0.
    };
    let blend_in = smooth((margin - 1.6 - 8.4 * apron) / 13.);
    let h = h + (natural - h) * blend_in;
    for (a, sign) in chalets().iter().copied() {
        if (s - a).abs() > 17. || sign != side {
            continue;
        }
        let anchor = track(a, sign * (half_width(a) + 9.4));
        let offset = p - anchor;
        let f = frame(a);
        let dx = offset.dot(f.right()).abs();
        let dz = offset.dot(f.forward()).abs();
        let flat = anchor.y + 0.46;
        let weight = smooth((9. - dx) / 3.) * smooth((9. - dz) / 3.) * smooth((margin - 0.8) / 2.5);
        return h + (flat - h) * weight;
    }
    h
}
fn ground(s: f32, x: f32) -> Vec3 {
    let mut p = track(s, x);
    p.y = hill(s, x);
    p
}

// Das Höhenraster schließt an die präparierte Schneise an. Unter der Fahrbahn
// wird die Sommerschicht abgesenkt, damit sie an Kuppen nicht durchstößt.
fn mountains(m: &mut Mesh) {
    let (step_m, nx, nz, west, south) = if let Some(t) = crate::tour::active() {
        let a = t.near;
        let (east, south) = a.end();
        let stride = 7.;
        (
            stride,
            ((east - a.x) / stride) as usize + 1,
            ((south - a.z) / stride) as usize + 1,
            -a.x,
            south,
        )
    } else if corviglia() || nationale() {
        (7., 561, 561, 1960., 1960.)
    } else if kandahar() {
        (6., 495, 495, 1482., 1482.)
    } else if stelvio() || saslong() {
        (7., 561, 561, 1960., 1960.)
    } else if wengen() {
        (6., 563usize, 528usize, 1660., 1150.)
    } else {
        (5., 407, 540, 627., 345.)
    };
    let mut carve = vec![0f32; nx * nz];
    let downhill = !crate::course::slalom();
    let arena = slalom_finish::active_here();
    let extra = if saslong() {
        165.
    } else if downhill {
        hahnenkamm::OUTRUN + 20.
    } else {
        90.
    };
    for j in -40..=(length() + extra) as i32 / 2 {
        let s = (j * 2) as f32;
        let p = track(s, 0.);
        let cx = (p.x + west) / step_m;
        let cz = (south - p.z) / step_m;
        let width = half_width(s);
        for iz in (cz as usize).saturating_sub(8)..=(cz as usize + 8).min(nz - 1) {
            for ix in (cx as usize).saturating_sub(8)..=(cx as usize + 8).min(nx - 1) {
                let edge = (ix as f32 - cx).hypot(iz as f32 - cz) * step_m - width;
                // Im Tal kann der verlängerte Zielhang tiefer liegen als das Sommergelände.
                let apron = if saslong() && s > length() { 14. } else { 0. };
                let depth = if ((downhill && s > length()) || (arena && s >= length() - 130.))
                    && edge < 16. + apron
                {
                    let y = terrain_height(ix as f32 * step_m - west, south - iz as f32 * step_m);
                    (y - p.y + 3.).max(18.)
                } else {
                    18.
                };
                let cut = depth * smooth((16. + apron - edge) / 9.);
                let c = &mut carve[ix + iz * nx];
                *c = c.max(cut);
            }
        }
    }
    for j in 0..nz {
        let z = south - step_m * j as f32;
        for i in 0..nx {
            let x = step_m * i as f32 - west;
            let id = m.v.len() as u32;
            let dem = terrain_height;
            let y = dem(x, z) - carve[i + j * nx];
            let n = vec3(
                dem(x - 3., z) - dem(x + 3., z),
                6.,
                dem(x, z - 3.) - dem(x, z + 3.),
            )
            .normalize();
            m.v.push(Vertex {
                p: vec3(x, y, z),
                n,
                col: [1., 1., 1., 0.],
                uv: vec2(x, z),
                kind: 14.,
            });
            if i != 0 && j != 0 {
                let b = id - nx as u32;
                m.i.extend([b - 1, b, id, b - 1, id, id - 1]);
            }
        }
    }
}
// Das Fernmodell überlappt den feineren Korridor an dessen Rand.
// Georeferenz pro Region bezogen auf den Mittelpunkt des ersten Rasterfeldes.
fn panorama(m: &mut Mesh) {
    let grid: PanoramaGrid = if let Some(t) = crate::tour::active() {
        let g = t.far;
        let (east, south) = t.near.end();
        let margin = 2. * g.step + 32.;
        (
            g.data,
            g.nx,
            g.nz,
            g.x,
            g.z,
            g.step,
            g.step,
            [
                -t.near.x - margin,
                east - margin,
                -t.near.z - margin,
                south - margin,
            ],
        )
    } else if nationale() {
        panorama_grid(
            m,
            (
                crate::nationale::ALPS,
                401,
                401,
                -39912.5,
                -39912.5,
                200.,
                200.,
                [6470., 5470., 2970., 6970.],
            ),
        );
        (
            crate::nationale::PANORAMA,
            650,
            550,
            -6990.,
            -3490.,
            20.,
            20.,
            [1950.; 4],
        )
    } else if corviglia() {
        (
            crate::corviglia::PANORAMA,
            650,
            550,
            -6990.,
            -3990.,
            20.,
            20.,
            [1950.; 4],
        )
    } else if kandahar() {
        (
            crate::kandahar::PANORAMA,
            640,
            520,
            -7987.5,
            -9487.5,
            25.,
            25.,
            [1470.; 4],
        )
    } else if stelvio() {
        const RASTER: &[u8; 640 * 640 * 2] = include_bytes!("../art/stelvio/Valtellina.dgm");
        (RASTER, 640, 640, -7987.5, -7987.5, 25., 25., [1950.; 4])
    } else if saslong() {
        const RASTER: &[u8; 900 * 700 * 2] = include_bytes!("../art/saslong/Dolomiten.dgm");
        (
            RASTER, 900, 700, -8981.546, -10480.235, 19.997856, 20.018772, [1950.; 4],
        )
    } else {
        const RASTER: &[u8; 650 * 550 * 2] = include_bytes!("../art/wengen/Panorama.dgm");
        (
            RASTER,
            650,
            550,
            -4990.,
            -4990.,
            20.,
            20.,
            [1650., 1700., 1990., 1140.],
        )
    };
    panorama_grid(m, grid);
}

type PanoramaGrid = (&'static [u8], usize, usize, f32, f32, f32, f32, [f32; 4]);
fn panorama_grid(m: &mut Mesh, (data, nx, nz, x0, z0, dx, dz, bounds): PanoramaGrid) {
    let origin = crate::course::info().start as f32;
    let height = |x: usize, y: usize| {
        let i = 2 * (x.min(nx - 1) + y.min(nz - 1) * nx);
        0.1 * u16::from_le_bytes([data[i], data[i + 1]]) as f32 - origin
    };
    for j in 0..nz {
        let z = dz * j as f32 + z0;
        for i in 0..nx {
            let x = dx * i as f32 + x0;
            let border = (x + bounds[0])
                .min(bounds[1] - x)
                .min(z + bounds[2])
                .min(bounds[3] - z);
            // Das gröbere Raster unter dem feineren Gelände ausblenden.
            let y = if dx >= 200. {
                height(i, j) - ((border + 320.) / 300.).clamp(0., 1.) * 180.
            } else {
                height(i, j) - ((border + 8.) / 70.).clamp(0., 1.) * 33.
            };
            let n = vec3(
                height(i.saturating_sub(1), j) - height(i + 1, j),
                dx + dz,
                height(i, j.saturating_sub(1)) - height(i, j + 1),
            )
            .normalize();
            let id = m.v.len() as u32;
            m.v.push(Vertex {
                p: vec3(x, y, z),
                n,
                col: [1., 1., 1., 0.],
                uv: vec2(x, z),
                kind: 36.,
            });
            if i > 0 && j > 0 && border < 86. {
                let b = id - nx as u32;
                m.i.extend([b - 1, id, b, b - 1, id - 1, id]);
            }
        }
    }
}
// Auf der Innenseite des Karussells reicht die Baumbreite über den Kurvenradius.
fn clear_of_track(p: Vec3, s: f32, extra: f32) -> bool {
    for j in -38..=38 {
        if j == 0 {
            continue;
        }
        let t = s + j as f32 * 4.;
        let d = p - frame(t).p;
        if d.x * d.x + d.z * d.z < (half_width(t) + extra).powi(2) {
            return false;
        }
    }
    true
}
pub(crate) fn snow_lanes() -> i32 {
    if crate::course::slalom() {
        4
    } else {
        10
    }
}

// Die Richtungsänderung der Fahrlinie in der Horizontalen erfasst auch
// versetzte Tore auf einem geraden Hang. Reine Kuppen erzeugen keine Rillen.
fn edge_load(s: f32, line: impl Fn(f32) -> f32) -> f32 {
    let slalom = crate::course::slalom();
    let start = if slalom { 15. } else { 25. };
    if s <= start || s >= length() {
        return 0.;
    }
    let (step, low, high) = if slalom {
        (2.5, 0.06, 0.29)
    } else {
        (14., 0.032, 0.098)
    };
    let point = |t| {
        let p = track(t, line(t));
        vec2(p.x, p.z)
    };
    let mid = point(s);
    let incoming = (mid - point(s - step)).normalize_or_zero();
    let outgoing = (point(s + step) - mid).normalize_or_zero();
    let bend = incoming.perp_dot(outgoing);
    let mut load = bend.signum() * blend(low, high, bend.abs());
    if !slalom {
        // Vor dem Absprung die Schi flachstellen, erst nach der Landung aufkanten.
        for lip in lips() {
            load *= 1. - zone(s, lip - 2., lip + 23., 9.);
        }
    }
    load * blend(start, start + 5., s) * (1. - blend(length() - 8., length(), s))
}

// Strecke ab der Schanzenspitze, die für die Landung frei bleibt.
fn landing_runout(height: f32, span: f32) -> f32 {
    (span * 4.).max(76.) + 28. * (height - 1.5).max(0.)
}

// Auf der Abfahrt liegt der Schiebeschnee erst am Scheitel und beim Lösen
// der Kante. Die Krümmung der Piste zählt hier, kein bloßer Torversatz.
// Das Vorzeichen zeigt zur Außenseite der gefahrenen Kurve.
pub(crate) fn downhill_deposit(s: f32) -> f32 {
    if !crate::race::streif::active_ski() || s < 45. || s > length() - 70. {
        return 0.;
    }
    let curve = frame(s).curvature;
    if curve.abs() <= 0.0075 {
        return 0.;
    }
    let sign = curve.signum();
    let track = crate::course::active();
    // In den markierten Rennkurven der anderen Abfahrten reicht bei
    // höherem Tempo auch ein längerer Radius. Erst die anhaltende
    // Krümmung und das Nachlassen am Ausgang geben den Wall frei.
    let scale = if track == crate::course::Track::Streif {
        1.
    } else {
        let distance = track
            .info()
            .turns
            .iter()
            .fold(f32::INFINITY, |d, &apex| d.min((s - apex).abs()));
        1. + 0.40 * (1. - blend(18., 45., distance))
    };
    let before = frame(s - 9.).curvature * sign;
    let after = frame(s + 9.).curvature * sign;
    let mut load = blend(0.0105, 0.0158, curve.abs() * scale)
        * blend(0.0126, 0.0225, before * scale)
        * blend(-0.001, 0.0035, before - after);
    // Anfahrt, Kante und Landefächer bis hinter die letzte blaue Querlinie.
    if track == crate::course::Track::Streif {
        // Die Streif hat einzeln gesetzte Absprung- und Landemarken.
        for (lip, mark) in lips().into_iter().zip(crate::course::jump_marks()) {
            load *= 1. - zone(s, lip - 6., mark + 58., 6.);
        }
    } else {
        // Auch die zusätzlichen Kuppen der Saslong haben einen Auslauf.
        for &(crest, height, span) in crate::course::info().ramps {
            load *= 1. - zone(s, crest - span, crest + landing_runout(height, span), 6.);
        }
    }
    -sign * load
}

// Mitte des ausgefransten Außenwalls relativ zur Torlinie.
// Im engen Karussell trägt es die Fahrer beim Driften weiter nach außen.
pub(crate) fn deposit_offset(s: f32, side: f32) -> f32 {
    let extra = blend(0.022, 0.039, frame(s - 8.).curvature.abs());
    side * (1.55 + 0.98 * extra + 0.13 * (s * 0.43).sin() + 0.055 * (s * 1.31).sin())
}

// Das freie Byte des zweiten Laufs trägt in der Abfahrt Seite, Höhe und
// Abstand des Walls. Die Position wird vor der Rasterung interpoliert.
fn deposit_profile(s: f32) -> f32 {
    let load = downhill_deposit(s);
    if load == 0. {
        return 0.;
    }
    let distance = ((deposit_offset(s, 1.) - 1.32) * 5.).round().clamp(0., 7.);
    let height = (load.abs() * 15.).round();
    load.signum() * (16. * distance + height) / 127.
}

// Drei Bytes passen verlustfrei als ganze Zahl in den grünen f32-Kanal.
// Der Vertex-Shader trennt Eisanteil und beide Läufe vor der Interpolation.
fn snow_profile(s: f32, first: f32, second: f32) -> f32 {
    let encode = |load: f32| (127. + 127. * load).round() as u32;
    let ice = (255. * base_ice(s).clamp(0., 1.)).round() as u32;
    (ice | (encode(first) << 8) | (encode(second) << 16)) as f32
}

fn terrain(m: &mut Mesh, start: f32, distant: &mut Vec<u32>) {
    const CROSS: [f32; 18] = [
        0., 0.22, 0.42, 0.63, 0.89, 1.15, 1.48, 1.88, 2.4, 3.2, 4.4, 6., 8., 10., 13., 16., 19.,
        23.,
    ];
    let lanes = snow_lanes();
    let row = CROSS.len() * 2 + 2 * lanes as usize - 1;
    // Das Schneenetz bleibt beim Laufwechsel auf der Grafikkarte. Im Slalom
    // halten der rote und der blaue Kanal deshalb je eine der beiden Linien.
    let runs = crate::course::slalom().then(|| {
        let track = crate::course::active();
        (track.info().gates, crate::slalom::second(track))
    });
    // Eine eigene Querreihe unter dem Startstab verhindert, dass die
    // erste schräge Schneefläche unter die Bindungen interpoliert wird.
    let edge = (start == 0. && crate::sport::ski()).then_some(crate::start::SKI_EDGE);
    let rows = std::iter::once(start)
        .chain(edge)
        .chain((1..=100).map(|j| start + j as f32 * 0.5));
    let mut previous = m.v.len() as u32;
    for (j, s) in rows.enumerate() {
        let w = half_width(s);
        let snow = if let Some((first, second)) = runs {
            let a = |t| crate::slalom::line_for(first, t);
            let b = |t| crate::slalom::line_for(second, t);
            let profile = snow_profile(s, edge_load(s, a), edge_load(s, b));
            [a(s), profile, b(s), w]
        } else {
            let half = hahnenkamm::gate_half(s);
            let profile = snow_profile(s, edge_load(s, racing_line), deposit_profile(s));
            [racing_line(s), profile, half, w]
        };
        let id = m.v.len() as u32;
        for x in CROSS
            .iter()
            .rev()
            .map(|d| -w - d)
            .chain((1 - lanes..lanes).map(|k| w * k as f32 / lanes as f32))
            .chain(CROSS.iter().map(|d| w + d))
        {
            let mut p = ground(s, x);
            let d = x.abs() - w;
            let mut across = ground(s, x + 0.1) - ground(s, x - 0.1);
            let mut along = ground(s + 0.15, x) - ground(s - 0.15, x);
            if runs.is_none() && d < 0. {
                // Flaches Streiflicht zeichnet die gleichen Rippen nach,
                // die unter dem linken und dem rechten Schi liegen.
                use crate::race::streif::relief;
                let weight = 1. - blend(-1.5, 0., d);
                p.y += relief(s, x) * weight;
                across.y += (relief(s, x + 0.1) - relief(s, x - 0.1)) * weight;
                along.y += (relief(s + 0.15, x) - relief(s - 0.15, x)) * weight;
            }
            if d > 9. && !clear_of_track(p, s, 1.) {
                p.y -= 18. * smooth((d - 9.) / 5.);
            }
            p.y -= 4. * smooth((d - 18.) / 5.);
            let n = across.cross(along).normalize_or_zero();
            m.v.push(Vertex {
                p,
                n,
                col: snow,
                uv: vec2(x, s),
                kind: SNOW,
            });
        }
        if j > 0 {
            let join = |indices: &mut Vec<u32>, from: u32| {
                for col in 0..row as u32 - 1 {
                    let i = id + col;
                    let b = from + col;
                    indices.extend([b, b + 1, i + 1, b, i + 1, i]);
                }
            };
            join(&mut m.i, id - row as u32);
            // Dieselben Querschnitte, in der Ferne nur alle 2,5 m. Die
            // Randreihen bleiben an jeder Naht vollständig deckungsgleich,
            // auch im Startabschnitt mit der zusätzlichen Reihe am Stab.
            if j % 5 == 0 || s == start + 50. {
                join(distant, previous);
                previous = id;
            }
        }
    }
}

fn forest(
    m: &mut Mesh,
    start: f32,
    rng: &mut Rand,
    alps: &crate::alpen::Alpen,
    mut bake: Option<&mut daylight::Terrain>,
    low: bool,
) {
    let streif = crate::course::active() == crate::course::Track::Streif;
    // Die Lauberhornschulter liegt oberhalb der Waldgrenze.
    let open = (!crate::course::slalom()
        && (length()..length() + hahnenkamm::OUTRUN + 10.).contains(&start))
        || crate::tour::active().is_some_and(|v| v.clearing(start))
        || nationale()
            && (start < 1770.
                || (2200. ..2360.).contains(&start)
                || (2940. ..3100.).contains(&start)
                || start >= 3450.)
        || corviglia() && (start < 2130. || (2460. ..2680.).contains(&start) || start >= 2870.)
        || kandahar()
            && (start < 118.
                || (2040. ..2360.).contains(&start)
                || (2620. ..2900.).contains(&start)
                || start >= 3150.)
        || stelvio() && (start < 238. || (1800. ..2150.).contains(&start) || start >= 3040.)
        || wengen() && (start < 1420. || (2290. ..2420.).contains(&start))
        || saslong()
            && (start < 370.
                || (1010. ..1230.).contains(&start)
                || (1640. ..1960.).contains(&start)
                || start >= 3270.);
    for sign in [-1., 1.] {
        for k in 0..if open { 0 } else { 99 } {
            let s = start + 50. * rng.next();
            let gap = (0.5 + 0.5 * (s * 0.019 + 1.6 * sign).cos()).powi(3);
            let d = if k < 9 {
                4.1 + rng.next() * 10.1
            } else {
                14. + rng.next() * 42.
            };
            if (!crate::course::slalom() && s >= length() && d < 21.)
                || (d < 19. && (s < 8. || (s - length()).abs() < 32.))
                || d < 27. * gap
            {
                continue;
            }
            if stelvio() && d < 8.5 && crate::stelvio::near_light(s, sign) {
                continue;
            }
            if streif && d < 7. && hahnenkamm::crowd_near(s, sign) {
                continue;
            }
            if chalets()
                .iter()
                .any(|&(a, side)| side == sign && (s - a).abs() < 15.)
                && d < 21.
            {
                continue;
            }
            let d = if d < 8.5 {
                d + catch_nets::setback(s, sign, 4.)
            } else {
                d
            };
            let x = (half_width(s) + d) * sign;
            let p = ground(s, x) - Vec3::Y * (0.41 + d * 0.018);
            if !clear_of_track(p, s, 2.5) {
                continue;
            }
            let h = (4.8 + rng.next() * 12.8) * (1. - gap * 0.37);
            let w = h * (0.468 + 0.064 * rng.next());
            // Erst nach dem Ziehen der Zufallszahlen aussparen. So bleiben
            // alle nachfolgenden Baumpositionen entlang der Strecke stabil.
            let clearing = d < 12. && broadcast::near_crane(s, sign);
            if let Some(model) = bake.as_deref_mut().filter(|_| !clearing) {
                model.fir(p, h, w);
            }
            let shade = 0.68 + rng.next() * 0.37;
            let u = (rng.next() * 4.).floor() * 0.25;
            let near_tree = k < if stelvio() || kandahar() {
                6
            } else if crate::course::panorama() {
                7
            } else {
                9
            } && d < 14.;
            if near_tree {
                // Nahbereich: echte Zweige statt einer dem Betrachter zugewandten Krone.
                let orientation = rng.next() * std::f32::consts::TAU;
                if !low && !clearing {
                    crate::baeume::tree(m, p, (u * 4.) as usize, h, orientation);
                }
            }
            // Der nahe Wald bleibt erkennbar. Niedrig ersetzt die einzelnen
            // Astgruppen durch eine Krone und lichtet die hinteren Reihen.
            if clearing || (near_tree && !low) || (low && !near_tree && k % 4 != 0) {
                continue;
            }
            // Die Krone richtet sich im Vertexshader zur Kamera aus.
            let uv = uvs(u + 0.0007, 0., u + 0.2493, 1.);
            m.quad(
                [p, p, p, p],
                vec3(w, h, 0.),
                Vec3::splat(shade),
                0.,
                TREE,
                uv,
            );
        }
        // Kleine Baumgruppen bilden einen unregelmäßigen Waldsaum.
        // Eigener Zufallsstrom hält die großen Bäume und Felsen an ihrem Platz.
        let mut saplings = Rand(rng.0 ^ 0x3e19a102);
        let s = start + saplings.next() * 50.;
        if !low
            && !open
            && (12. ..length() - 32.).contains(&s)
            && !chalets()
                .iter()
                .any(|&(a, side)| side == sign && (s - a).abs() < 11.)
            && (s * 0.019 + 1.6 * sign).cos() <= 0.33
        {
            let d = 2.3 + saplings.next() * 4.6 + catch_nets::setback(s, sign, 5.);
            let h = 1.6 + saplings.next() * 3.05;
            for k in 0..2 {
                let t = s + 3.3 * k as f32;
                if (streif && hahnenkamm::crowd_near(t, sign)) || broadcast::near_crane(t, sign) {
                    continue;
                }
                let x = (half_width(t) + d + 1.45 * k as f32) * sign;
                let p = ground(t, x) - Vec3::Y * 0.29;
                if !clear_of_track(p, t, 1.4) {
                    continue;
                }
                crate::baeume::tree(
                    m,
                    p,
                    (4. * saplings.next()) as usize,
                    h / (1. + 0.7 * k as f32),
                    saplings.next() * std::f32::consts::TAU,
                );
            }
        }
        for _ in 0..4 {
            let s = start + 50. * rng.next();
            if (streif && hahnenkamm::crowd_near(s, sign))
                || (kandahar()
                    && ((2080. ..2150.).contains(&s) || (2680. ..2840.).contains(&s) || s > 3170.))
                || (stelvio() && (s > 3060. || crate::stelvio::near_light(s, sign)))
                || (saslong() && ((1680. ..1930.).contains(&s) || s > 3320.))
                || crate::tour::active().is_some_and(|v| {
                    s > length() - 155.
                        || v.arches.iter().any(|a| (s - a).abs() < 55.)
                        || (crate::course::active() == crate::course::Track::Cortina
                            && (465. ..690.).contains(&s))
                })
                || (nationale()
                    && (s > 3470. || (910. ..1175.).contains(&s) || (1570. ..1655.).contains(&s)))
                || (corviglia() && (s > 2910. || (1275. ..1450.).contains(&s)))
                || (wengen() && (2330. ..2370.).contains(&s))
                || !(10. ..=length() - 30.).contains(&s)
                || chalets().iter().any(|&(a, _)| (s - a).abs() < 12.)
            {
                continue;
            }
            let cliff = (s * 0.021 + sign * 2.).cos() + 0.44 * (s * 0.047).sin();
            let d = if cliff > 0.6 {
                6. + rng.next() * 9.
            } else {
                2.6 + rng.next() * 4.6
            };
            let idx = if cliff > 0.6 {
                (rng.next() * 2.) as usize
            } else {
                2
            };
            let size = if idx == 2 {
                0.25 + 0.57 * rng.next()
            } else {
                1.3 + rng.next() * 2.9
            };
            let shift = catch_nets::setback(s, sign, size);
            let p = ground(s, (half_width(s) + d + shift) * sign) - Vec3::Y * 0.36 * size;
            if !clear_of_track(p, s, size * 1.25) {
                continue;
            }
            let yaw = rng.next() * 0.48 * sign - frame(s).angle;
            if low && idx == 2 {
                continue;
            }
            alps.rock(m, idx, p, vec3(size.min(d * 0.30), size, size * 1.21), yaw);
        }
    }
}
fn barriers(m: &mut Mesh, start: f32) {
    let red = rgb(0xf53b15);
    let streif = crate::course::active() == crate::course::Track::Streif;
    for side in [-1., 1.] {
        for j in 0..10 {
            let s = start + 5. * j as f32;
            if crate::course::active() == crate::course::Track::Schladming && s >= 450. {
                if s < length() + planai::END {
                    planai::barrier(m, s, side);
                }
                continue;
            }
            if slalom_finish::active_here() && s >= length() - 120. {
                if s < length() + slalom_finish::END {
                    slalom_finish::barrier(m, s, side);
                }
                continue;
            }
            let reinforced = catch_nets::build(m, s, side);
            if streif && hahnenkamm::fenced(s) {
                hahnenkamm::fence(m, s, side);
                continue;
            }
            let edge = |s: f32| track(s, side * (half_width(s) + 0.34));
            let (a, b) = (edge(s), edge(s + 5.));
            let end = if streif || crate::course::slalom() {
                26.
            } else {
                downhill::FENCE_END
            };
            if !(-6. ..=length() + end).contains(&s) {
                continue;
            }
            let netted = reinforced
                || (s * 0.033 + side * 2.).sin() > -0.28
                || !(62. ..=length() - 50.).contains(&s);
            // Auch am Übergang auf einzelne Markierungsstangen braucht
            // das letzte verstärkte Feld einen vorderen Abschluss.
            if netted || catch_nets::extra_rows(s - 5., side) > 0 {
                m.block(a + Vec3::Y * 0.73, vec3(0.064, 1.56, 0.064), 0xd43727);
                m.block(a + Vec3::Y * 1.485, vec3(0.074, 0.045, 0.074), 0x212429);
                if !netted {
                    continue;
                }
                let top = Vec3::Y * 1.23;
                // Bei mehreren Lagen genügen vier Teilstücke für das Vorderseil.
                let slices = if reinforced { 4 } else { 8 };
                let stride = 50. / slices as f32;
                let net = |k: i32| {
                    let u = k as f32 / slices as f32;
                    let weight = 4. * u * (1. - u);
                    let sag = weight * (0.092 + 0.052 * (s * 0.171).cos());
                    let upper = a.lerp(b, u) + top + vec3(side * weight * 0.057, -sag, 0.);
                    let lower = a.lerp(b, u) + vec3(side * weight * 0.113, 0.154 - 0.42 * sag, 0.);
                    (upper, lower)
                };
                for k in 0..slices {
                    let (p0, q0) = net(k);
                    let (p1, q1) = net(k + 1);
                    m.beam(p0, p1, 0.025, 0xf05c2b);
                    m.beam(q0, q1, 0.018, 0xc1471e);
                    let u = k as f32 * stride;
                    m.quad(
                        [p0, p1, q1, q0],
                        -side * frame(s).right(),
                        red,
                        0.,
                        NET,
                        uvs(u, 0., u + stride, 10.),
                    );
                }
                if (s as i32).rem_euclid(45) < 10 || (s - length()).abs() < 20. {
                    let pad = frame(s).right() * (-0.12 * side);
                    let col = if let Some(v) = crate::tour::active() {
                        v.colors[(j % 3 == 0) as usize]
                    } else if nationale() {
                        if j % 3 == 0 {
                            0xd51131
                        } else {
                            0x004653
                        }
                    } else if corviglia() {
                        if j % 3 == 0 {
                            0xdc1533
                        } else {
                            0x0d334b
                        }
                    } else if kandahar() {
                        if j % 3 == 0 {
                            0x007dcc
                        } else {
                            0x082b54
                        }
                    } else if stelvio() {
                        if j % 3 == 0 {
                            0x0851a6
                        } else {
                            0x11244f
                        }
                    } else if saslong() {
                        if j % 3 == 0 {
                            0x007356
                        } else {
                            0xb5242f
                        }
                    } else if j % 3 == 0 {
                        0xe93b1a
                    } else {
                        0x142947
                    };
                    let row = if let Some(v) = crate::tour::active() {
                        (v.sign + u8::from(j % 3 != 0)) as f32 * 0.25
                    } else if nationale() {
                        if j % 3 == 0 {
                            12.
                        } else {
                            12.25
                        }
                    } else if corviglia() {
                        if j % 3 == 0 {
                            10.
                        } else {
                            10.25
                        }
                    } else if kandahar() {
                        if j % 3 == 0 {
                            8.
                        } else {
                            8.25
                        }
                    } else if stelvio() {
                        if j % 3 == 0 {
                            6.
                        } else {
                            6.25
                        }
                    } else if saslong() && j % 3 == 0 {
                        4.0
                    } else {
                        0.
                    };
                    m.quad(
                        [a + top + pad, b + top + pad, b + pad, a + pad],
                        -side * frame(s).right(),
                        rgb(col),
                        0.,
                        LOGO,
                        if side < 0. {
                            uvs(0., row, 1., row + 0.25)
                        } else {
                            uvs(1., row, 0., row + 0.25)
                        },
                    );
                }
            } else if j % 2 == 0 {
                m.block(a + Vec3::Y * 0.65, vec3(0.055, 1.35, 0.055), 0x2266a1);
                m.block(a + Vec3::Y * 1.26, vec3(0.059, 0.14, 0.059), 0xffb326);
            }
        }
    }
}
#[derive(Clone, Copy, Default)]
pub struct GateBend {
    pub angle: Vec2,
    pub velocity: Vec2,
}

fn gate_color(idx: usize) -> u32 {
    if crate::course::slalom() {
        return if idx.is_multiple_of(2) {
            0xff2415
        } else {
            0x0044e4
        };
    }
    if idx.is_multiple_of(2) {
        0xec2314
    } else {
        0x0466c5
    }
}

// Der Fuß bleibt im Schnee; oberhalb des Gelenks biegt sich die Stange mit.
fn bent_pole(
    foot: Vec3,
    bend: GateBend,
    height: f32,
    f: crate::streif::Frame,
    slalom: bool,
) -> Vec3 {
    let h = (height - 0.1).max(0.);
    let angle = bend.angle.length();
    if angle < 0.00001 || h == 0. {
        return foot + Vec3::Y * height;
    }
    let axis = bend.angle / angle;
    let direction = f.forward() * axis.x + f.right() * axis.y;
    let mut tilt = angle * (0.78 + 0.22 * (height / 2.18).clamp(0., 1.));
    if slalom {
        // Beim vollen Schlag schließt die Stange mit dem lokalen Hang ab.
        // Auf dem Steilhang liegt die Spitze deutlich tiefer als das Gelenk.
        let slope = f.grade * axis.x + f.bank * axis.y;
        let stop = std::f32::consts::FRAC_PI_2 - slope.atan() + 0.042;
        tilt += (stop - tilt) * blend(0.88, crate::slalom::pole::STOP, angle);
    }
    foot + Vec3::Y * (height.min(0.1) + h * tilt.cos()) + direction * (h * tilt.sin())
}

pub fn moving_gate(
    m: &mut Mesh,
    g: &Gate,
    idx: usize,
    bends: &[[GateBend; 2]; 2],
    time: f32,
    highlighted: bool,
) {
    let c = gate_color(idx);
    // Beim Laufwechsel bleiben die Berge unverändert, nur die Markierungen
    // wandern zusammen mit den beweglichen Slalomstangen.
    let slalom = crate::course::slalom();
    if slalom {
        gate(m, g, idx);
    }
    for (side_index, side) in [-1., 1.].into_iter().enumerate() {
        let post = crate::slalom::post(g, side);
        let f = frame(post.s);
        let p = f.at(post.x + side * post.half);
        let q = f.at(post.x + side * (post.half + 1.42));
        let pair = bends[side_index];
        let point = |pole: usize, height: f32| {
            bent_pole(if pole == 0 { p } else { q }, pair[pole], height, f, slalom)
        };
        if slalom {
            let segments = if pair[0].angle.length_squared() > 0.001 {
                7
            } else {
                1
            };
            for k in 0..segments {
                let at = |i| point(0, 0.13 + i as f32 * 1.67 / segments as f32);
                m.beam(at(k), at(k + 1), 0.055, c);
            }
            m.beam(point(0, 1.66), point(0, 1.705), 0.057, 0xeef4ff);
            m.beam(point(0, 0.), point(0, 0.145), 0.076, 0xffbb1d);
            if highlighted {
                // Die Leuchtmanschetten folgen auch einer weggedrückten Stange.
                let start = m.v.len();
                for (a, b) in [(0.01, 0.42), (1.36, 1.81)] {
                    m.beam(point(0, a), point(0, b), 0.103, 0xffbb16);
                    m.beam(point(0, a), point(0, a + 0.052), 0.109, 0x243b51);
                    m.beam(point(0, b - 0.052), point(0, b), 0.109, 0x243b51);
                }
                for v in &mut m.v[start..] {
                    v.kind = 41.;
                }
            }
            continue;
        }
        let active = pair
            .iter()
            .any(|b| b.angle.length_squared() + b.velocity.length_squared() > 0.000001);
        for (pole, foot) in [p, q].into_iter().enumerate() {
            if active {
                for segment in 0..9 {
                    let lo = segment as f32 * 2.18 / 9.;
                    let hi = (segment + 1) as f32 * 2.18 / 9.;
                    m.beam(point(pole, lo), point(pole, hi), 0.064, c);
                }
                m.beam(point(pole, 2.115), point(pole, 2.185), 0.068, 0xffffff);
            } else {
                m.block(foot + Vec3::Y * 1.09, vec3(0.064, 2.18, 0.064), c);
                m.block(foot + Vec3::Y * 2.15, vec3(0.068, 0.07, 0.068), 0xffffff);
            }
            m.block(foot + Vec3::Y * 0.11, vec3(0.11, 0.22, 0.11), 0x1f3144);
        }
        let energy = pair
            .iter()
            .map(|b| b.angle.length() * 0.018 + b.velocity.length() * 0.007)
            .sum::<f32>()
            .min(0.13);
        // Durchgehende Druckrichtung verhindert Risse zwischen den
        // Teilflächen, auch während sich eine Stange im Kontakt biegt.
        let normal = f.forward();
        let panel = |u: f32, v: f32| {
            let height = 2.04 - 0.9 * v;
            let sag = -0.066 * (u * std::f32::consts::PI).sin();
            let flutter = energy
                * (u * std::f32::consts::PI).sin()
                * (v * std::f32::consts::PI).sin()
                * (u * 11. - v * 5. + time * 23. + idx as f32).sin();
            point(0, height).lerp(point(1, height), u) + Vec3::Y * sag + normal * flutter
        };
        let rows = if active { 5 } else { 1 };
        for i in 0..12 {
            for row in 0..rows {
                let (u0, u1) = (i as f32 / 12., (i + 1) as f32 / 12.);
                let (v0, v1) = (row as f32 / rows as f32, (row + 1) as f32 / rows as f32);
                let points = [panel(u0, v0), panel(u1, v0), panel(u1, v1), panel(u0, v1)];
                m.quad(points, normal, rgb(c), 0., CLOTH, uvs(u0, v0, u1, v1));
            }
        }
    }
}

fn gate(m: &mut Mesh, g: &Gate, idx: usize) {
    let q = |s: f32, x: f32| track(s, x) + Vec3::Y * 0.025;
    if crate::course::slalom() {
        // Die Farbmarke am Gelenk weist jeweils zur anderen Stange.
        for side in [-1., 1.] {
            let post = crate::slalom::post(g, side);
            let x = post.x + side * post.half;
            let (s0, s1, x0, x1) = if crate::slalom::closed(g) {
                let center = post.s + if post.s < g.s { 0.36 } else { -0.36 };
                (center - 0.36, center + 0.36, x - 0.09, x + 0.09)
            } else {
                (post.s - 0.09, post.s + 0.09, x, x - side * 0.72)
            };
            m.face(
                [q(s0, x0), q(s0, x1), q(s1, x1), q(s1, x0)],
                rgb(gate_color(idx)),
                MARK,
            );
        }
        return;
    }
    m.face(
        [
            q(g.s - 0.12, g.x - g.half),
            q(g.s - 0.12, g.x + g.half),
            q(g.s + 0.12, g.x + g.half),
            q(g.s + 0.12, g.x - g.half),
        ],
        rgb(gate_color(idx)),
        MARK,
    );
}

fn finish_arch(m: &mut Mesh, s: f32) {
    let w = half_width(s) + 0.06;
    if crate::course::active() == crate::course::Track::Streif {
        hahnenkamm::finish_arch(m);
    } else if crate::course::active() == crate::course::Track::Schladming {
        planai::arch(m);
    } else if crate::course::slalom() {
        slalom_finish::arch(m);
    } else {
        downhill::arch(m);
    }
    for i in -28..28 {
        for j in 0..2 {
            let x = w / 28.;
            let s = s + j as f32 * x;
            let a = track(s, x * i as f32) + Vec3::Y * 0.02;
            let b = track(s + x, x * i as f32) + Vec3::Y * 0.02;
            let d = frame(s).right() * x;
            m.face(
                [a, a + d, b + d, b],
                rgb(if (i + j) % 2 == 0 { 0x111f34 } else { 0xffffff }),
                0.,
            );
        }
    }
}

pub fn terrace(s: f32, side: f32) -> Vec3 {
    ground(s, side * (half_width(s) + 9.4))
}

// Das Sommergelände ist unter der Piste abgesenkt. Die Schneedecke und
// die großen Silhouetten müssen deshalb unabhängig von der Kamera bestehen
// bleiben. Das Fernmodell benötigt nur Indizes, keine zweiten Vertexdaten.
fn distant_scenery(mesh: &Mesh, indices: &[u32], distant: &mut Vec<u32>) {
    for tri in indices.chunks_exact(3) {
        let v = &mesh.v[tri[0] as usize];
        // Die Baumkarten werden erst im Shader aufgespannt. Einzelne
        // Nadelzweige der detaillierten Bäume lohnen sich hier nicht.
        if v.kind == 12. {
            continue;
        }
        let a = mesh.v[tri[1] as usize].p - v.p;
        let b = mesh.v[tri[2] as usize].p - v.p;
        if v.kind == TREE || v.kind == CLOTH || a.cross(b).length_squared() >= 4. {
            distant.extend_from_slice(tri);
        }
    }
}

// Die Reihenfolge der Dreiecke und alle Bereichsgrenzen bleiben erhalten.
// Kompaktieren in-place vermeidet einen zweiten großen Vertexpuffer beim Aufbau.
fn compact_vertices(mesh: &mut Mesh) {
    debug_assert!(mesh.translucent.is_empty());
    let mut remap = vec![u32::MAX; mesh.v.len()];
    for &id in &mesh.i {
        remap[id as usize] = 0;
    }
    let mut next = 0;
    for (old, mapped) in remap.iter_mut().enumerate() {
        if *mapped != u32::MAX {
            *mapped = next;
            mesh.v[next as usize] = mesh.v[old];
            next += 1;
        }
    }
    mesh.v.truncate(next as usize);
    for id in &mut mesh.i {
        *id = remap[*id as usize];
    }
}

pub struct Scenery {
    offsets: Vec<u32>,
    distant: Vec<u32>,
    landscape: std::ops::Range<u32>,
    tiles: Option<backdrop::Tiles>,
}

pub struct Course {
    pub mesh: Mesh,
    scenery: Scenery,
    pub nets: Vec<u32>,
    pub lifts: Vec<(f32, std::ops::Range<u32>)>,
}
impl Course {
    #[cfg(test)]
    pub fn new() -> Self {
        Self::for_quality(false)
    }

    pub fn for_quality(low: bool) -> Self {
        let mut mesh = Mesh::default();
        let mut offsets = vec![];
        let mut distant = vec![];
        let mut far_indices = vec![];
        let mut nets = vec![];
        let mut rng = Rand(531937);
        let alps = crate::alpen::Alpen::load();
        mountains(&mut mesh);
        if crate::course::panorama() {
            panorama(&mut mesh);
        }
        if stelvio() {
            crate::stelvio::town(&mut mesh);
        }
        use crate::course::Track;
        match crate::course::active() {
            Track::Streif => crate::kitzbuehel::town(&mut mesh),
            Track::Eclipse => crate::eclipse::foret(&mut mesh),
            Track::Schladming => crate::schladming::town(&mut mesh),
            Track::Ganslern => crate::ganslern::town(&mut mesh),
            Track::Campiglio => crate::campiglio::town(&mut mesh),
            Track::Levi => crate::levi::town(&mut mesh),
            Track::Adelboden => crate::adelboden::town(&mut mesh),
            Track::WengenSlalom => crate::wengen_slalom::town(&mut mesh),
            Track::Flachau => crate::flachau::town(&mut mesh),
            _ => {}
        }
        if nationale() {
            crate::nationale::valley(&mut mesh);
        }
        if corviglia() {
            crate::corviglia::valley(&mut mesh);
        }
        if kandahar() {
            crate::kandahar::valley(&mut mesh);
        }
        if crate::course::active() == crate::course::Track::Kvitfjell {
            crate::kvitfjell::valley(&mut mesh);
        }
        // Eine Bahn reicht weit über den 50-m-Abschnitt ihrer Pistenquerung
        // hinaus. Das ganze Seil gehört zur Landschaft, auch beim Zurücksehen.
        let mut lifts = alps.lifts(&mut mesh);
        let mut landscape = mesh.i.len() as u32;
        let mut tiles = if low {
            let mut indices = backdrop::compact_indices(&mesh, landscape);
            let tiles = backdrop::Tiles::new(&mesh, &mut indices);
            landscape = indices.len() as u32;
            // Die Kachelsortierung trennt Teile eines Lifts voneinander.
            // Nur für den Schattenpass seine zusammenhängenden Indizes behalten.
            for (_, range) in &mut lifts {
                let start = indices.len() as u32;
                indices.extend_from_slice(&mesh.i[range.start as usize..range.end as usize]);
                *range = start..indices.len() as u32;
            }
            mesh.i = indices;
            Some(tiles)
        } else {
            None
        };
        // Vereinzelt hinter Fans statt spiegelgleicher Mastpaare alle 64 m.
        let mut next_flag = 0.;
        for k in -2..(length() as i32 / 50 + 4) {
            let s = k as f32 * 50.;
            offsets.push(mesh.i.len() as u32);
            nets.push(mesh.translucent.len() as u32);
            distant.push(far_indices.len() as u32);
            terrain(&mut mesh, s, &mut far_indices);
            let scenery = mesh.i.len();
            barriers(&mut mesh, s);
            broadcast::area(&mut mesh, s);
            crew::area(&mut mesh, s);
            if crate::course::active() == Track::Streif {
                hahnenkamm::finish_area(&mut mesh, s);
            } else if slalom_finish::active_here() {
                slalom_finish::area(&mut mesh, s);
            } else if !crate::course::slalom() {
                downhill::area(&mut mesh, s);
            }
            for &apex in crate::course::info().turns {
                let turn = frame(apex).curvature.signum();
                for at in [apex - 17., apex] {
                    if !(s..s + 50.).contains(&at) {
                        continue;
                    }
                    // Auf der Kurvenaußenseite über der Fangnetzkante.
                    let f = frame(at);
                    let foot = f.at(-turn * (half_width(at) + 1.55));
                    let right = f.right() * 0.95;
                    let lift = catch_nets::sign_lift(at, -turn, foot);
                    for p in [foot - right * 0.83, foot + right * 0.83] {
                        mesh.block(
                            p + Vec3::Y * (0.84 + lift * 0.5),
                            vec3(0.075, 2.44 + lift, 0.075),
                            0x293446,
                        );
                    }
                    let a = foot + Vec3::Y * (2.52 + lift);
                    let b = foot + Vec3::Y * (1.46 + lift);
                    let uv = if turn > 0. {
                        uvs(0., 0., 1., 1.)
                    } else {
                        uvs(1., 0., 0., 1.)
                    };
                    mesh.quad(
                        [a - right, a + right, b + right, b - right],
                        -f.forward(),
                        rgb(0xeb300e),
                        0.,
                        CHEVRON,
                        uv,
                    );
                }
            }
            for split in splits() {
                if (s..s + 50.).contains(&split) {
                    for side in [-1., 1.] {
                        let foot = track(split, side * (half_width(split) + 0.8));
                        mesh.block(foot + Vec3::Y * 2.7, vec3(0.095, 5.4, 0.095), 0x212730);
                        let a = foot + Vec3::Y * 5.31;
                        let b = a - Vec3::Y * 3.82;
                        let span = frame(split).right() * 0.99 * side;
                        mesh.quad(
                            [b, a, a + span, b + span],
                            -frame(split).forward(),
                            rgb(0x103152),
                            0.,
                            LOGO,
                            if side < 0. {
                                uvs(1., 0.75, 0., 1.)
                            } else {
                                uvs(0., 0.75, 1., 1.)
                            },
                        );
                    }
                    let d = half_width(split);
                    let a = |ds, dx| track(split + ds, dx) + Vec3::Y * 0.023;
                    mesh.face(
                        [a(-0.18, -d), a(-0.18, d), a(0.18, d), a(0.18, -d)],
                        rgb(0x0075ad),
                        MARK,
                    );
                }
            }
            if !crate::course::slalom() {
                for (idx, g) in gates().iter().enumerate() {
                    if (s..s + 50.).contains(&g.s) {
                        gate(&mut mesh, g, idx);
                    }
                }
            }
            if k == -1 {
                crate::start::house(&mut mesh);
            }
            if k == length() as i32 / 50 {
                finish_arch(&mut mesh, length());
            }
            for (variant, (a, side)) in chalets().iter().copied().enumerate() {
                if (s..s + 50.).contains(&a) {
                    let first = mesh.v.len();
                    let p = terrace(a, side);
                    crate::huette::chalet(&mut mesh, p, side, variant);
                    rotate_since(&mut mesh, first, p, a);
                }
            }
            forest(&mut mesh, s, &mut rng, &alps, None, low);
            for group in crate::audience::groups(crate::course::active()) {
                if group.stand || !(s..s + 50.).contains(&group.s) {
                    continue;
                }
                let side = group.side;
                let shift = catch_nets::setback(group.s, side, 10.);
                if group.s >= next_flag {
                    flags::roadside(&mut mesh, group, shift);
                    next_flag = group.s + if crate::course::slalom() { 86. } else { 110. };
                }
                let spectators = mesh.v.len();
                let count = if group.s > length() - 115. { 22 } else { 11 };
                let fan_block =
                    supporters::blocks(crate::course::active()).contains(&(group.s.round() as u16));
                for i in 0..count {
                    // Fanblöcke mit Fackeln vollständig erhalten.
                    if low && !fan_block && i % 2 == 1 {
                        continue;
                    }
                    let id = (group.s as usize * 113 + i) * 179;
                    let at = group.s + (i as f32 - 0.5 * (count - 1) as f32) * 0.84;
                    let x = (half_width(at) + 1.85 + shift + 0.12 * (id % 5) as f32) * side;
                    let p = ground(at, x) - Vec3::Y * 0.12;
                    let first = mesh.v.len();
                    crate::saslong::spectator(&mut mesh, p, side, id);
                    rotate_since(&mut mesh, first, p, at);
                }
                supporters::flags(&mut mesh, group, shift, spectators);
            }
            if wengen() {
                crate::wengen::landmarks(&mut mesh, s, &alps);
            }
            if let Some(t) = crate::tour::active() {
                crate::tour::landmarks(&mut mesh, s, t);
            }
            if nationale() {
                crate::nationale::landmarks(&mut mesh, s);
            }
            if corviglia() {
                crate::corviglia::landmarks(&mut mesh, s);
            }
            if kandahar() {
                crate::kandahar::landmarks(&mut mesh, s);
            }
            if stelvio() {
                crate::stelvio::landmarks(&mut mesh, s);
            }
            if saslong() {
                crate::saslong::landmarks(&mut mesh, s);
            }
            distant_scenery(&mesh, &mesh.i[scenery..], &mut far_indices);
        }
        offsets.push(mesh.i.len() as u32);
        distant.push(far_indices.len() as u32);
        for at in &mut distant {
            *at += mesh.i.len() as u32;
        }
        mesh.i.append(&mut far_indices);
        // Die Fangnetze als letzten Teil desselben statischen Puffers hochladen.
        // Der Höhenpuffer bleibt so an durchsichtigen Stellen unverändert.
        nets.push(mesh.translucent.len() as u32);
        for at in &mut nets {
            *at += mesh.i.len() as u32;
        }
        mesh.i.append(&mut mesh.translucent);
        if low {
            compact_vertices(&mut mesh);
            if let Some(t) = &mut tiles {
                t.prepare_sections(&mesh, &offsets, &nets);
            }
        }
        Self {
            mesh,
            scenery: Scenery {
                offsets,
                distant,
                landscape: 0..landscape,
                tiles,
            },
            nets,
            lifts,
        }
    }
    pub fn scenery(&self, compact: bool) -> &Scenery {
        debug_assert_eq!(compact, self.scenery.tiles.is_some());
        &self.scenery
    }
}
impl Scenery {
    pub fn landscape(&self, vp: glam::Mat4, eye: Vec3, mut draw: impl FnMut(std::ops::Range<u32>)) {
        if let Some(tiles) = &self.tiles {
            let base = self.landscape.start;
            tiles.visible(vp, eye, |r| draw(base + r.start..base + r.end));
        } else {
            draw(self.landscape.clone());
        }
    }

    // Ganze gleichartige Abschnitte in einem Zug zeichnen. Nur im
    // Übergang gibt es zwei komplementäre Pixelmasken (siehe alpine.wgsl).
    // Beim Zurückblicken bleibt auch die bereits befahrene Piste erhalten.
    pub fn visible(
        &self,
        s: f32,
        nets: Option<&[u32]>,
        vp: glam::Mat4,
        eye: Vec3,
        mut draw: impl FnMut(std::ops::Range<u32>, u32),
    ) {
        let visible = backdrop::section_filter(self.tiles.as_ref(), vp, eye);
        let near = nets.unwrap_or(&self.offsets);
        let coverage = |index: usize| {
            let ahead = (index as f32 - 2.) * 50. - s;
            let front = 1. - blend(200., 290., ahead);
            let back = 1. - blend(24., 70., -ahead - 50.);
            (256. * front * back).round() as u32
        };
        let mut first = 0;
        while first + 1 < near.len() {
            if !visible(first) {
                first += 1;
                continue;
            }
            let weight = coverage(first);
            let mut end = first + 1;
            while end + 1 < near.len() && coverage(end) == weight && visible(end) {
                end += 1;
            }
            if weight > 0 {
                draw(near[first]..near[end], weight % 256);
            }
            if nets.is_none() && weight < 256 {
                let mask = if weight == 0 { 0 } else { 256 + weight };
                draw(self.distant[first]..self.distant[end], mask);
            }
            first = end;
        }
    }
    pub fn shadow_range(&self, s: f32, back: f32, front: f32) -> std::ops::Range<u32> {
        let id = |s: f32| {
            self.offsets
                [((s / 50.).floor() as i32 + 2).clamp(0, self.offsets.len() as i32 - 1) as usize]
        };
        id(s - back)..id(s + front + 50.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_vertices_keeps_shared_and_out_of_order_indices() {
        let mut mesh = Mesh::default();
        for k in 0..7 {
            mesh.v.push(Vertex {
                p: Vec3::X * k as f32,
                n: Vec3::Y,
                uv: Vec2::ZERO,
                col: [1.; 4],
                kind: TREE,
            });
        }
        mesh.i = vec![5, 1, 4, 1, 2, 4];
        compact_vertices(&mut mesh);
        assert_eq!(mesh.i, [3, 0, 2, 0, 1, 2]);
        assert_eq!(
            mesh.v.iter().map(|v| v.p.x).collect::<Vec<_>>(),
            [1., 2., 4., 5.]
        );
    }

    #[test]
    #[ignore = "Erzeugt nacheinander die vollständigen Streckenmodelle"]
    fn graphics_profiles_preserve_racing_geometry_and_fit_gpu_buffers() {
        use crate::course::{ALL, SLALOMS};
        crate::sport::Sport::Schi.during(|| {
            for track in ALL.into_iter().chain(SLALOMS) {
                track.during(|| {
                    let full = Course::new();
                    let low = Course::for_quality(true);
                    for c in [&full, &low] {
                        let m = &c.mesh;
                        let limit = wgpu::Limits::default().max_buffer_size as usize;
                        eprintln!("{track:?}: {} Punkte, {} Indizes", m.v.len(), m.i.len());
                        assert!(std::mem::size_of_val(m.v.as_slice()) <= limit);
                        assert!(std::mem::size_of_val(m.i.as_slice()) <= limit);
                        assert!(m.i.iter().all(|&id| (id as usize) < m.v.len()));
                    }
                    assert!(low.mesh.v.len() < full.mesh.v.len());
                    assert!(low.mesh.i.len() < full.mesh.i.len());
                    fn vertices(
                        mesh: &Mesh,
                        range: std::ops::Range<u32>,
                    ) -> impl Iterator<Item = &Vertex> {
                        mesh.i[range.start as usize..range.end as usize]
                            .iter()
                            .map(move |&id| &mesh.v[id as usize])
                    }
                    assert_eq!(full.lifts.len(), low.lifts.len());
                    for ((s, a), (t, b)) in full.lifts.iter().zip(&low.lifts) {
                        assert_eq!(s, t);
                        assert!(vertices(&full.mesh, a.clone())
                            .map(bytemuck::bytes_of)
                            .eq(vertices(&low.mesh, b.clone()).map(bytemuck::bytes_of)));
                    }
                    let f = full.scenery(false);
                    let l = low.scenery(true);
                    assert!(l.landscape.len() <= f.landscape.len());
                    for (a, b, nets) in [
                        (&f.offsets, &l.offsets, false),
                        (&f.distant, &l.distant, false),
                        (&full.nets, &low.nets, true),
                    ] {
                        assert_eq!(a.len(), b.len());
                        for (a, b) in a.windows(2).zip(b.windows(2)) {
                            let racing =
                                |v: &&Vertex| nets || matches!(v.kind, SNOW | CLOTH | MARK);
                            assert!(vertices(&full.mesh, a[0]..a[1])
                                .filter(racing)
                                .map(bytemuck::bytes_of)
                                .eq(vertices(&low.mesh, b[0]..b[1])
                                    .filter(racing)
                                    .map(bytemuck::bytes_of)));
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn distant_snow_shares_full_seams_on_every_course() {
        use crate::course::{ALL, SLALOMS};
        crate::sport::Sport::Schi.during(|| {
            for track in ALL.into_iter().chain(SLALOMS) {
                track.during(|| {
                    let mut mesh = Mesh::default();
                    let mut far = Vec::new();
                    terrain(&mut mesh, 0., &mut far);
                    let count = mesh.v.len();
                    let width = mesh.v.iter().take_while(|v| v.uv.y == 0.).count();
                    let seam = far.len();
                    terrain(&mut mesh, 50., &mut far);
                    assert!(far.len() * 4 < mesh.i.len());
                    let strip = 6 * (width - 1);
                    for i in 0..width {
                        let last = (count - width + i) as u32;
                        let next = (count + i) as u32;
                        assert!(far[..strip].contains(&(i as u32)));
                        assert!(far[seam - strip..seam].contains(&last));
                        assert!(far[seam..seam + strip].contains(&next));
                        assert_eq!(mesh.v[last as usize].p, mesh.v[next as usize].p);
                    }
                });
            }
        });
    }

    #[test]
    fn every_section_has_one_complete_surface_through_the_lod_change() {
        // Pro Block ein Index in jedem der drei Bereiche.
        const N: u32 = 96;
        let net_indices: Vec<_> = (2 * N..=3 * N).collect();
        let course = Scenery {
            offsets: (0..=N).collect(),
            distant: (N..=2 * N).collect(),
            landscape: 0..0,
            tiles: None,
        };
        let mut previous = [0u32; N as usize];
        for s in 0..4600 {
            let mut near = [0u32; N as usize];
            let mut far = near;
            let mut nets = near;
            course.visible(
                s as f32,
                None,
                glam::Mat4::IDENTITY,
                Vec3::ZERO,
                |indices, mask| {
                    for i in indices {
                        if i < N {
                            near[i as usize] += if mask == 0 { 256 } else { mask };
                        } else {
                            far[(i - N) as usize] += if mask == 0 { 256 } else { 512 - mask };
                        }
                    }
                },
            );
            course.visible(
                s as f32,
                Some(&net_indices),
                glam::Mat4::IDENTITY,
                Vec3::ZERO,
                |indices, mask| {
                    for i in indices {
                        nets[(i - 2 * N) as usize] += if mask == 0 { 256 } else { mask };
                    }
                },
            );
            assert_eq!(nets, near);
            for i in 0..N as usize {
                assert_eq!(near[i] + far[i], 256);
                assert!(s == 0 || near[i].abs_diff(previous[i]) <= 9);
            }
            assert_eq!(near[(s / 50 + 2) as usize], 256);
            previous = near;
        }
    }

    #[test]
    fn snow_profile_keeps_all_ramps_and_landings_clear() {
        use crate::course::{Track, ALL};
        crate::sport::Sport::Schi.during(|| {
            for track in ALL {
                track.during(|| {
                    for &(crest, height, span) in track.info().ramps {
                        let end = if track == Track::Streif {
                            crest + 56.
                        } else {
                            crest + landing_runout(height, span)
                        };
                        let mut s = crest - if track == Track::Streif { 10. } else { span };
                        while s <= end {
                            assert_eq!(deposit_profile(s), 0., "{track:?} {s}");
                            s += 0.5;
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn ski_cuts_alternate_and_clear_the_jumps_on_every_course() {
        use crate::course::{ALL, SLALOMS};
        crate::sport::Sport::Schi.during(|| {
            for course in ALL.into_iter().chain(SLALOMS) {
                course.during(|| {
                    let check = |line: &dyn Fn(f32) -> f32| {
                        let mut directions = [false; 3];
                        for s in 25..length() as i32 - 8 {
                            let load = edge_load(s as f32, line);
                            assert!((-1. ..=1.).contains(&load));
                            directions[0] |= load < -0.5;
                            directions[1] |= load == 0.;
                            directions[2] |= load > 0.5;
                        }
                        assert_eq!(directions, [true; 3], "{course:?}");
                    };
                    if course.is_slalom() {
                        for gates in [course.info().gates, crate::slalom::second(course)] {
                            check(&|s| crate::slalom::line_for(gates, s));
                        }
                    } else {
                        check(&racing_line);
                        for lip in lips() {
                            assert_eq!(edge_load(lip + 8., racing_line), 0.);
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn planai_vertical_has_two_marked_hinges_on_one_line() {
        crate::sport::Sport::Schi.during(|| {
            crate::course::Track::Schladming.during(|| {
                let (idx, g) = gates()
                    .iter()
                    .enumerate()
                    .find(|(_, g)| crate::slalom::closed(g))
                    .unwrap();
                let mut mesh = Mesh::default();
                moving_gate(&mut mesh, g, idx, &[[GateBend::default(); 2]; 2], 0., true);
                let side = g.x.signum();
                let x = g.x - side * g.half;
                let upper = crate::slalom::post(g, side);
                assert!(upper.s < g.s);
                for s in [upper.s, g.s] {
                    let foot = track(s, x);
                    for kind in [MARK, 41.] {
                        assert!(mesh
                            .v
                            .iter()
                            .any(|v| v.kind == kind && v.p.distance(foot) < 0.15));
                    }
                }
                let open = track(g.s, g.x + side * g.half);
                assert!(mesh.v.iter().all(|v| v.p.distance(open) > 1.));
            });
        });
    }

    #[test]
    fn chalet_terraces_leave_the_course_intact() {
        for (s, side) in chalets().iter().copied() {
            let origin = terrace(s, side);
            for dz in [-2., 0., 2.] {
                let z = s + dz;
                let mid = side * (half_width(s) + 9.4);
                for dx in [-2., 0., 2.] {
                    assert!((hill(z, mid + dx) - origin.y).abs() < 0.001);
                }
                for x in [-half_width(z), 0., half_width(z)] {
                    assert_eq!(hill(z, x), track(z, x).y);
                }
            }
        }
    }
}
