//! Eine Startlinie für Zeitfahren und KI. Die Uhr und der Drehstab laufen
//! mit der lokalen Rennzeit und bleiben beim Pausieren stehen.
use crate::{
    geometry::*,
    race::{blend, frame},
};
use glam::{vec3, Mat3, Vec3};

mod broadcast;
mod official;

const BLUE: u32 = 0x102944;
const RED: u32 = 0xe93813;
const STEEL: u32 = 0x788898;
const SNOW: u32 = 0xf3f8ff;
const DARK: u32 = 0x08131e;
// Die Standfläche endet direkt unter dem geschlossenen Startstab.
pub(crate) const SKI_EDGE: f32 = 0.309;
pub(crate) const SKI_RELEASE: f32 = 0.045;
const CAMERA_EXIT: f32 = 10.;

// Im Haus bleibt das Objektiv zwischen den Polstern, beim Ausfahren
// folgt es stufenlos der gewählten Rennperspektive.
pub fn chase(
    s: f32,
    near: bool,
    base: Vec3,
    eye: Vec3,
    toward: Vec3,
    fov: f32,
) -> (Vec3, Vec3, f32) {
    if s >= CAMERA_EXIT {
        return (eye, toward, fov);
    }
    let start = frame(0.);
    let (height, back): (f32, f32) = match (crate::sport::ski(), near) {
        (true, false) => (2.10, 3.04),
        (true, true) => (1.88, 2.18),
        (false, false) => (1.73, 2.70),
        (false, true) => (1.55, 2.03),
    };
    // Beim Abstoß fährt der Läufer der Kamera zunächst davon. Nur der
    // Längsabstand wächst. Blickrichtung, Brennweite und Höhe bleiben ruhig.
    let lag = if crate::sport::ski() {
        let d = s.clamp(0., 1.65);
        0.88 * d * (1. - d / 3.30) * (1. - blend(1.65, 7., s))
    } else {
        0.
    };
    let distance = back;
    let exit = blend(0., CAMERA_EXIT, s);
    let mut pos = vec3(eye.x, base.y + height, base.z + distance + lag).lerp(eye, exit);
    let axis = Mat3::from_rotation_y(-frame(s).angle);
    let delta = base - start.p + axis * (pos - base);
    let forward = delta.dot(start.forward());
    let x = delta.dot(start.right());
    let room = 1.07 + 0.79 * (forward - 1.42).max(0.);
    let correction = (x.clamp(-room, room) - x) * (1. - exit);
    pos += axis.transpose() * start.right() * correction;
    let tilt = height.atan2(distance) - if near { 0.337 } else { 0.295 };
    let aim = vec3(toward.x, -tilt.sin(), -tilt.cos()).lerp(toward, exit)
        - Vec3::X * (correction / distance);
    let start_fov = if near { 66. } else { 58. };
    let fov = fov + (start_fov - fov) * (1. - exit);
    (pos, aim, fov)
}

// Der gepolsterte Trichter weitet sich unmittelbar hinter dem Portal.
pub fn clearance(s: f32) -> f32 {
    0.88 + 0.84 * (s - 1.38).max(0.)
}

fn place(m: &mut Mesh, first: usize) {
    let f = frame(0.);
    let rot = Mat3::from_rotation_y(-f.angle);
    for v in &mut m.v[first..] {
        v.p = f.p + rot * v.p;
        v.n = rot * v.n;
    }
}

fn panel(m: &mut Mesh, center: Vec3, right: Vec3, up: Vec3, col: u32, row: u8) {
    let a = right * 0.5;
    let b = up * 0.5;
    let row = if let Some(t) = crate::tour::active() {
        match row {
            4 => t.sign,
            5 => t.sign + 1,
            7 => t.sign + 2,
            _ => row,
        }
    } else if crate::course::nationale() {
        match row {
            4 => 48,
            5 => 49,
            7 => 50,
            _ => row,
        }
    } else if crate::course::corviglia() {
        match row {
            4 => 40,
            5 => 41,
            7 => 42,
            _ => row,
        }
    } else if crate::course::kandahar() {
        match row {
            4 => 32,
            5 => 33,
            7 => 34,
            _ => row,
        }
    } else if crate::course::stelvio() {
        match row {
            4 => 24,
            5 => 25,
            7 => 26,
            _ => row,
        }
    } else if crate::course::saslong() {
        match row {
            4 => 16,
            5 => 17,
            7 => 18,
            _ => row,
        }
    } else if crate::course::wengen() {
        match row {
            4 => 8,
            5 => 9,
            7 => 14,
            _ => row,
        }
    } else {
        row
    };
    let y = row as f32 * 0.25;
    m.quad(
        [
            center - a + b,
            center + a + b,
            center + a - b,
            center - a - b,
        ],
        right.cross(up).normalize(),
        rgb(col),
        0.,
        53.,
        uvs(0.002, y + 0.002, 0.998, y + 0.248),
    );
}

// Aufdrucke an der Startblende. Die Renn- und Ortsnamen kommen aus dem
// Banneratlas der aktuellen Strecke. In Kitzbühel trägt das Tor den Renntitel.
fn race_print(m: &mut Mesh) {
    use crate::course::{active, Track};
    let (town, event) = if matches!(active(), Track::Streif | Track::Ganslern) {
        (110, 111)
    } else {
        (5, 4)
    };
    let text = |m: &mut Mesh, x, y, z, w: f32, h: f32, col, row| {
        panel(m, vec3(x, y, z), -Vec3::X * w, Vec3::Y * h, col, row);
    };
    text(m, 0., 4.24, -0.133, 3.48, 0.794, SNOW, town);
    text(m, 0., 3.66, -0.133, 3.06, 0.59, SNOW, event);
    text(m, -4.41, 2.77, -0.34, 0.98, 0.274, 0xb40019, 105);
    text(m, 2.19, 1.52, 5.336, 1.45, 0.36, 0x353942, 104);
    text(m, -2.16, 1.52, 5.336, 1.52, 0.34, 0x353942, 105);

    // Zwei gepolsterte Stellwände am Rand. Die Vorderseite trägt den Ort,
    // innen blickt der Fahrer auf die dunkle Polsterung.
    for side in [-1., 1.] {
        let x = 1.65 * side;
        let y = 0.69;
        m.block(vec3(x, y, -0.33), vec3(0.888, 1.464, 0.24), 0x11161e);
        m.block(vec3(x, y, -0.456), vec3(0.90, 1.481, 0.068), 0xf4f5f8);
        for sign in [-1., 1.] {
            m.block(
                vec3(x + sign * 0.428, y, -0.218),
                vec3(0.028, 1.448, 0.027),
                0x232831,
            );
        }
        m.block(vec3(x, 1.405, -0.33), vec3(0.882, 0.035, 0.241), 0x252a32);
        m.block(vec3(x, 0.267, -0.497), vec3(0.903, 0.202, 0.014), 0x0b121e);
        text(m, x, 0.27, -0.512, 0.73, 0.173, SNOW, 107);
        text(m, x, 0.725, -0.506, 0.846, 0.216, DARK, town);
        text(m, x, 0.557, -0.506, 0.816, 0.18, DARK, event);
        text(m, x, 1.024, -0.506, 0.556, 0.115, 0xb50519, 105);
        // Zweifarbige Bergmarke.
        for (u, v, shade) in [
            (-0.233, -0.08, 0x343b42),
            (0.081, -0.08, 0x343b42),
            (0.201, 0.083, 0xc1111a),
        ] {
            let at = |a: f32, b: f32| vec3(x - a, 1.142 + b, -0.509);
            m.quad(
                [
                    at(u, 0.),
                    at(u + 0.058, 0.),
                    at(v + 0.058, 0.168),
                    at(v, 0.),
                ],
                -Vec3::Z,
                rgb(shade),
                0.,
                0.,
                uvs(0., 0., 1., 1.),
            );
        }
    }
}

// Kurze, offene Ausfahrt. Die Banden beginnen erst an der Geländekante
// und sind zur Seite versetzt, damit der Blick auf die Piste frei bleibt.
fn start_fences(m: &mut Mesh) {
    let start = frame(0.);
    for side in [-1., 1.] {
        let at = |s: f32, x: f32| {
            let delta = frame(s).at(side * x) - start.p;
            vec3(
                delta.dot(start.right()),
                delta.y - 0.08,
                -delta.dot(start.forward()),
            )
        };
        let mut last = at(1.75, 4.76);
        for (i, (s, x)) in [(4.25, 5.30), (7.2, 6.52), (11.8, 10.22)]
            .into_iter()
            .enumerate()
        {
            let p = at(s, x);
            let across = (p - last) * side;
            let up = Vec3::Y * 0.87;
            let outside = across.cross(up).normalize();
            let center = (p + last + up) * 0.5;
            let col = [0x142034, 0xb20e25, 0xf5f6fa][i];
            m.prism(center, across, up, outside * 0.052, rgb(col));
            panel(
                m,
                center - outside * 0.036,
                -across * 0.83,
                up * 0.65,
                if i == 2 { DARK } else { SNOW },
                [105, 106, 5][i],
            );
            m.beam(last + up, p + up, 0.032, SNOW);
            m.beam(last, p, 0.055, col);
            m.beam(last - Vec3::Y * 0.11, last + up * 1.09, 0.034, STEEL);
            last = p;
        }
        m.beam(last, last + Vec3::Y * 0.93, 0.034, STEEL);
    }
}

fn team(m: &mut Mesh) {
    // Der Starter und die Betreuer stehen auf demselben Schnee wie der
    // Fahrer. Die Kamera filmt von außerhalb der Ausfahrt zum Startstab.
    official::place(m, vec3(-2.28, 0., 0.64), vec3(1., 0., -0.54));
    for (x, z, angle, id) in [
        (2.99, 1.59, -1.28, 7),
        (2.28, 0.54, -1.13, 6),
        (-2.01, 2.14, -2.36, 15),
    ] {
        let first = m.v.len();
        crate::saslong::spectator(m, Vec3::ZERO, 1., id);
        let turn = Mat3::from_rotation_y(angle);
        for v in &mut m.v[first..] {
            v.p = turn * v.p + vec3(x, 0., z);
            v.n = turn * v.n;
        }
    }
    broadcast::camera(m, vec3(-4.86, 0., -1.01), vec3(0., 1.15, 0.));
}

pub fn house(m: &mut Mesh) {
    let first = m.v.len();
    crate::huette::model(
        m,
        Vec3::ZERO,
        Mat3::IDENTITY,
        Vec3::ONE,
        include_bytes!("../assets/starthaus.bin"),
    );
    for vertex in &mut m.v[first..] {
        // Die rote, aufgespannte Außenhaut hat ein feines Stoffmuster.
        if vertex.kind == 0. && vertex.col[0] > vertex.col[1] * 4. {
            vertex.kind = 52.;
        }
    }
    race_print(m);
    team(m);
    start_fences(m);
    timing_gear(m);
    place(m, first);
}

// Seitlich versetzte, zum Fahrer gedrehte Digitaluhr. Das Display folgt
// der Startrampe und bleibt vom Helm wie von der Außenkamera aus sichtbar.
fn clock_frame() -> (Vec3, Vec3, Vec3, Vec3) {
    let start = frame(0.);
    let p = frame(4.62).at(-2.03) - start.p;
    let base = vec3(p.dot(start.right()), p.y, -p.dot(start.forward()));
    let rot = Mat3::from_rotation_y(0.33) * Mat3::from_rotation_x(-0.22);
    (base + Vec3::Y * 0.87, rot.x_axis, rot.y_axis, rot.z_axis)
}

// Der Einstich liegt auf der ersten Schneequerreihe unterhalb des
// Startstabs. Fahrer und Gummimatte verwenden denselben Punkt in der Welt.
const PLANT_S: f32 = 0.50;
const MAT_X: f32 = 0.84;
const MAT_TOP: f32 = 0.012;

pub(crate) fn pole_plant(side: f32) -> Vec3 {
    frame(PLANT_S).at(side * MAT_X) + Vec3::Y * MAT_TOP
}

fn pole_mat(m: &mut Mesh, side: f32) {
    // Die Matte liegt vollständig talseitig. Beide Hälften folgen den
    // geraden Flächen zwischen den Querreihen des gerenderten Schneenetzes.
    let start = frame(0.);
    let local = Mat3::from_rotation_y(start.angle);
    let plant = pole_plant(side) - Vec3::Y * MAT_TOP;
    let x = side * MAT_X;
    let upper = (plant - frame(SKI_EDGE).at(x)) / (PLANT_S - SKI_EDGE);
    let lower = (frame(1.).at(x) - plant) / (1. - PLANT_S);
    let center = local * (plant - start.p);
    let across = local * (frame(PLANT_S).at(1.) - frame(PLANT_S).p);
    for (direction, count) in [(-upper, 9), (lower, 13)] {
        let step = local * direction * 0.020;
        let half = step * (0.5 * count as f32);
        let z = step * step.z.signum();
        m.prism(
            center + half + Vec3::Y * 0.003,
            across * 0.32,
            Vec3::Y * 0.010,
            z * count as f32,
            rgb(0x11151a),
        );
        for i in 1..count {
            m.prism(
                center + step * i as f32 + Vec3::Y * (MAT_TOP - 0.002),
                across * 0.312,
                Vec3::Y * 0.004,
                z * 0.60,
                rgb(0x2d3034),
            );
        }
    }
    // Durchgehende Rippe unter der Stockspitze.
    m.prism(
        center + Vec3::Y * (MAT_TOP - 0.002),
        across * 0.312,
        Vec3::Y * 0.004,
        local * (upper + lower) * -0.006,
        rgb(0x2d3034),
    );
}

fn timing_gear(m: &mut Mesh) {
    let (center, right, up, front) = clock_frame();
    let foot = center - Vec3::Y * 0.87;
    let support = frame(4.62).grade;
    let runner = vec3(0., support, -1.).normalize();
    let rise = vec3(0., 1., support).normalize();
    m.prism(
        foot + rise * 0.015,
        Vec3::X * 0.56,
        rise * 0.089,
        -runner * 0.47,
        rgb(BLUE),
    );
    m.beam(foot, center, 0.058, STEEL);
    m.prism(center, right * 0.85, up * 0.61, front * 0.14, rgb(DARK));
    // Zum Tal zeigt die analoge Sekundenskala, zum Fahrer der Countdown.
    let dial = center - front * 0.078;
    let radial = |i: i32| {
        let a = std::f32::consts::TAU * i as f32 / 60.;
        up * a.cos() - right * a.sin()
    };
    for i in 0..60 {
        let a = radial(i);
        let b = radial(i + 1);
        m.quad(
            [dial, dial + a * 0.26, dial + b * 0.26, dial],
            -front,
            rgb(SNOW),
            0.,
            0.,
            uvs(0., 0., 1., 1.),
        );
        m.beam(dial + a * 0.269, dial + b * 0.269, 0.017, STEEL);
        let p = dial - front * 0.005;
        let major = i % 5 == 0;
        m.beam(
            p + a * if major { 0.193 } else { 0.227 },
            p + a * 0.248,
            if major { 0.012 } else { 0.005 },
            DARK,
        );
    }
    m.prism(
        center + up * 0.316 + front * 0.023,
        right * 0.9,
        up * 0.032,
        front * 0.21,
        rgb(SNOW),
    );
    panel(
        m,
        center + front * 0.072 - up * 0.198,
        right * 0.79,
        up * 0.151,
        SNOW,
        2,
    );
    // Auf dem Rahmen über der Uhr sitzt die abgeschirmte Kontrollleuchte.
    m.beam(center + up * 0.3, center + up * 0.487, 0.023, STEEL);
    m.prism(
        center + up * 0.468,
        right * 0.22,
        up * 0.21,
        front * 0.14,
        rgb(BLUE),
    );
    m.prism(
        center + up * 0.579 + front * 0.035,
        right * 0.24,
        up * 0.023,
        front * 0.21,
        rgb(DARK),
    );
    let normal = Vec3::Y;
    let slope = -Vec3::Z;
    for side in [-1., 1.] {
        let base = vec3(0.50 * side, 0., -0.23);
        if crate::sport::ski() {
            // Der senkrechte Messpfosten reicht über den Startstab hinaus.
            m.block(base + normal * 0.420, vec3(0.108, 1.01, 0.108), 0x101c32);
            m.block(base + normal * 0.906, vec3(0.109, 0.070, 0.109), SNOW);
            m.block(base + normal * 0.068, vec3(0.109, 0.046, 0.109), SNOW);
            for direction in [-1., 1.] {
                panel(
                    m,
                    base + normal * 0.485 + Vec3::Z * direction * 0.059,
                    normal * 0.676,
                    -Vec3::X * direction * 0.102,
                    SNOW,
                    107,
                );
            }
            pole_mat(m, side);
            if side < 0. {
                let axis = base + normal * 0.41;
                // Das Gelenk sitzt auf der Talseite der Messbox. Der Stab
                // trifft das Schienbein erst beim Vorschieben des Knies.
                let pivot = wand(0.).0;
                m.beam(axis, pivot, 0.062, DARK);
                m.beam(pivot - normal * 0.044, pivot + normal * 0.044, 0.042, STEEL);
                m.block(axis - Vec3::X * 0.053, vec3(0.16, 0.11, 0.118), DARK);
                m.block(
                    axis - Vec3::X * 0.061 + Vec3::Z * 0.062,
                    vec3(0.115, 0.059, 0.012),
                    RED,
                );
                m.beam(base - Vec3::X * 0.076, axis - Vec3::X * 0.076, 0.013, DARK);
            }
        } else {
            // Rodeln mit beidseitigem Abzug an der Rampe.
            let p = base - slope * 0.30;
            let a = p - slope * 0.42;
            let b = p + slope * 0.36;
            for x in [a, b] {
                m.beam(x - normal * 0.13, x + normal * 0.52, 0.048, STEEL);
            }
            m.beam(a + normal * 0.52, b + normal * 0.52, 0.052, STEEL);
            m.beam(
                a + normal * 0.52 + slope * 0.06,
                b + normal * 0.52 - slope * 0.06,
                0.063,
                BLUE,
            );
        }
    }
}

fn display(m: &mut Mesh, now: f32) {
    let (center, right, up, front) = clock_frame();
    let face = |m: &mut Mesh, p: Vec3, w: f32, h: f32, col: u32, kind: f32| {
        let a = right * w * 0.5;
        let b = up * h * 0.5;
        m.quad(
            [p - a + b, p + a + b, p + a - b, p - a - b],
            front,
            rgb(col),
            0.,
            kind,
            uvs(0., 0., 1., 1.),
        );
    };
    let dial = center - front * 0.103;
    let angle = std::f32::consts::TAU * now / 60.;
    let axis = up * angle.cos() - right * angle.sin();
    m.beam(dial - axis * 0.042, dial + axis * 0.209, 0.015, RED);
    m.block(dial, Vec3::splat(0.032), DARK);
    let go = now >= 0.;
    let color = if go { 0x26ff90 } else { 0xffaf26 };
    face(
        m,
        center + up * 0.468 + front * 0.073,
        0.17,
        0.17,
        if go { 0x19ff75 } else { 0xff2504 },
        19.,
    );
    let seconds = (-now).ceil().clamp(0., 99.) as usize;
    let base = center + front * 0.073 + up * 0.081;
    // Sieben Segmente je Stelle, von oben im Uhrzeigersinn, Mitte zuletzt.
    const MASKS: [u8; 10] = [63, 6, 91, 79, 102, 109, 125, 7, 127, 111];
    for (x, d) in [(-0.272, 0), (0.019, seconds / 10), (0.251, seconds % 10)] {
        let mid = base + right * x;
        for (i, (dx, dy)) in [
            (0., 1.),
            (1., 0.5),
            (1., -0.5),
            (0., -1.),
            (-1., -0.5),
            (-1., 0.5),
            (0., 0.),
        ]
        .into_iter()
        .enumerate()
        {
            let (w, h) = if dx == 0. {
                (0.136, 0.026)
            } else {
                (0.026, 0.123)
            };
            let col = if MASKS[d] & (1 << i) != 0 {
                color
            } else {
                0x141d23
            };
            face(
                m,
                mid + right * (dx * 0.079) + up * (dy * 0.151),
                w,
                h,
                col,
                50.,
            );
        }
    }
    for y in [-0.059, 0.059] {
        face(m, base - right * 0.127 + up * y, 0.027, 0.027, color, 50.);
    }
}

fn wand(now: f32) -> (Vec3, Vec3) {
    let slope = -Vec3::Z;
    let normal = Vec3::Y;
    // Der Stab schwenkt beim Durchstoßen nach vorn, bis er parallel
    // zum linken Schi liegt. Die Schaufeln passen darunter hindurch.
    let angle = blend(SKI_RELEASE, SKI_RELEASE + 0.18, now) * std::f32::consts::FRAC_PI_2;
    (
        Vec3::X * (-0.50) + slope * SKI_EDGE + normal * 0.41,
        (Vec3::X * angle.cos() + slope * angle.sin()) * 0.934,
    )
}

#[derive(Default)]
pub struct Grid {
    slots: Option<[Option<u8>; 8]>,
}

impl Grid {
    pub fn set(&mut self, slots: Option<[Option<u8>; 8]>) {
        self.slots = slots;
    }
    pub fn delay(&self, id: u8) -> Option<f32> {
        self.slots
            .as_ref()
            .map_or(Some(0.), |s| s[id as usize].map(f32::from))
    }
    pub fn draw(&self, m: &mut Mesh, now: f32) {
        let first = m.v.len();
        display(m, now);
        if crate::sport::ski() {
            let (pin, rod) = wand(now);
            m.beam(pin, pin + rod, 0.025, SNOW);
            for (from, to) in [(0., 0.14), (0.34, 0.40), (0.65, 0.71), (0.90, 1.)] {
                m.beam(pin + rod * from, pin + rod * to, 0.028, RED);
            }
        }
        place(m, first);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::race::{Input, Rider};

    #[test]
    fn pole_mats_are_downhill_of_the_wand_on_every_course() {
        crate::sport::Sport::Schi.during(|| {
            for track in crate::course::ALL.into_iter().chain(crate::course::SLALOMS) {
                track.during(|| {
                    let pin = wand(0.).0;
                    let f = frame(0.);
                    for side in [-1., 1.] {
                        let mut m = Mesh::default();
                        pole_mat(&mut m, side);
                        assert!(
                            m.v.iter().all(|v| v.p.z < pin.z && v.p.x * side > 0.62),
                            "{track:?}"
                        );
                        let anchor = pole_plant(side);
                        assert!((anchor - f.p).dot(f.forward()) > SKI_EDGE + 0.16);
                        // Die Mitte der oberen Rippenfläche trifft den Einstich.
                        place(&mut m, 0);
                        assert!(m.v.chunks_exact(4).any(|face| {
                            face[0].n.y > 0.95
                                && ((face[0].p + face[2].p) * 0.5).distance(anchor) < 0.0001
                        }));
                    }
                });
            }
        });
    }

    #[test]
    fn start_team_and_equipment_leave_the_lane_clear() {
        for track in crate::course::ALL.into_iter().chain(crate::course::SLALOMS) {
            track.during(|| {
                let mut m = Mesh::default();
                team(&mut m);
                for v in &m.v {
                    assert!(v.p.is_finite() && v.n.is_normalized());
                    assert!(
                        v.p.y > 2.80 || v.p.x.abs() > 1.10,
                        "{track:?} Startspur blockiert bei {:?}",
                        v.p
                    );
                }
                let mut view = crate::view::View::new();
                let start = frame(0.);
                for phase in [0., 0.5, 1.] {
                    view.camera(
                        &Rider::new(0.),
                        0.,
                        16. / 9.,
                        crate::view::Camera::Start(phase),
                    );
                    for x in [-1.57, 1.57] {
                        for y in [0., 4.65] {
                            let p = start.at(x) + Vec3::Y * y + start.forward() * 0.345;
                            let ndc = view.scene.vp.project_point3(p - view.scene.eye.truncate());
                            assert!(
                                ndc.x.abs() < 1. && ndc.y.abs() < 1.,
                                "{track:?} Ausfahrt im Vorspann abgeschnitten {ndc:?}"
                            );
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn start_camera_clears_snow_lights_and_roof() {
        use crate::{course::ALL, sport::Sport, view::View};
        let mut view = View::new();
        for track in ALL.into_iter().chain(crate::course::SLALOMS) {
            for mode in [Sport::Schi, Sport::Rodel] {
                track.during(|| {
                    mode.during(|| {
                        for near in [false, true] {
                            check_exit(&mut view, 0., near);
                        }
                    })
                });
            }
        }
    }

    fn check_exit(view: &mut crate::view::View, x: f32, near: bool) {
        let start = frame(0.);
        let normal = Vec3::Y;
        let mut last = None;
        // Vom Countdown bis einen Meter nach dem Übergang zur Rennkamera.
        for step in 0..=220 {
            let s = step as f32 * 0.05;
            let r = Rider {
                s,
                x,
                ..Rider::default()
            };
            view.camera(&r, 0., 2550. / 1494., crate::view::Camera::Race { near });
            let eye = view.scene.eye.truncate();
            let offset = eye - start.p;
            let forward = offset.dot(start.forward());
            let info = || {
                format!(
                    "{:?} {:?} near={near} x={x} s={s:.2} y={:.2} z={forward:.2}",
                    crate::course::active(),
                    crate::sport::active(),
                    offset.y
                )
            };
            if forward < 0.65 {
                assert!(offset.dot(normal) > 0.38, "Schnee {}", info());
                assert!(offset.y < 2.90, "Decke {}", info());
                assert!(
                    offset.dot(start.right()).abs() < 1.40,
                    "Seitenwand {}",
                    info()
                );
            }
            if let Some(previous) = last {
                assert!(eye.distance(previous) < 0.12, "Kamerasprung {}", info());
            }
            last = Some(eye);
            if step == 0 {
                let lane = start.at(x);
                let top = lane + normal * if crate::sport::ski() { 1.8 } else { 1.05 };
                let clock = start.p + Mat3::from_rotation_y(-start.angle) * clock_frame().0;
                for (p, limit) in [(lane, 0.94), (top, 0.97), (clock, 0.99)] {
                    let screen = view.scene.vp.project_point3(p - eye);
                    assert!(
                        screen.x.abs() < 0.94 && screen.y.abs() < limit,
                        "Startbild {screen:?} {}",
                        info()
                    );
                }
            }
        }
    }
    #[test]
    fn clearance() {
        for sign in [-1., 1.] {
            let mut r = Rider::new(0.);
            while r.s < 15. {
                r.step(Input {
                    steer: sign,
                    ..Default::default()
                });
                assert!(r.x.abs() <= super::clearance(r.s) + 0.01);
                for near in [false, true] {
                    let mut view = crate::view::View::new();
                    view.camera(&r, r.time, 16. / 9., crate::view::Camera::Race { near });
                    let p = view.scene.eye.truncate() - frame(0.).p;
                    let z = p.dot(frame(0.).forward());
                    let x = p.dot(frame(0.).right()).abs();
                    assert!(
                        x < 1.44 + 0.99 * (z - 1.38).max(0.),
                        "Kamera bei {z}: x={x}"
                    );
                }
            }
        }
    }

    #[test]
    fn only_one_wand_rotates_clear_of_the_line() {
        for track in crate::course::ALL.into_iter().chain(crate::course::SLALOMS) {
            track.during(|| {
                let (pivot, closed) = wand(-3.);
                let (end, open) = wand(0.25);
                assert_eq!(pivot, end);
                assert!((pivot.x + closed.x) > 0.42);
                assert!(open.x.abs() < 0.001 && open.z < -0.55);
                assert_eq!(wand(-0.2), wand(0.));
                assert_eq!(wand(1.), wand(0.25));
                assert!((open.length() - closed.length()).abs() < 1e-5);
            })
        }
    }
}
