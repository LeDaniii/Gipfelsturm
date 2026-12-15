//! Von der Loze durch den Wald von Courchevel zum Schanzenstadion in Le Praz.
//! Lambert-93, Ursprung E 982500, N 6486500.
use crate::{
    course::CourseInfo,
    geometry::{rgb, Mesh},
    streif::lidar,
    tour::Grid,
};
use glam::{vec3, Vec3};

pub const LINE: &str = include_str!("../art/eclipse/Eclipse.csv");
pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/eclipse/Courchevel.dgm"),
    1000,
    1600,
    -1248.75,
    -1998.75,
    2.5,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/eclipse/Tarentaise.dgm"),
    750,
    750,
    -11685.,
    -11735.,
    30.,
);

pub const INFO: CourseInfo = CourseInfo {
    name: "L’Éclipse",
    town: "Courchevel",
    region: "Savoie",
    country: "FRA",
    length: 3100.,
    start: 2235,
    finish: 1290,
    splits: [1050., 2140.],
    gates: &crate::tour::gates::<40>(3100., 4),
    sections: &[
        (0., "La Loze"),
        (189., "Saut du Zénith"),
        (337., "Traversée de la Loze"),
        (621., "Mur du Son"),
        (924., "S des Arolles"),
        (1139., "Bouc Blanc"),
        (1248., "Saut des Jockeys"),
        (1438., "Les Jockeys"),
        (1593., "Trou Noir"),
        (1788., "Les Murettes"),
        (1994., "Virage de la Forêt"),
        (2185., "Forêt du Praz"),
        (2390., "Mur de la Bux"),
        (2596., "L’Envol"),
        (2672., "Mur des Braves"),
        (2800., "Tremplins olympiques"),
        (2942., "Schuss final"),
        (3046., "Le Praz"),
    ],
    ramps: &[
        (231., 1.62, 16.),
        (1290., 2.12, 19.),
        (1643., 1.55, 17.),
        (2647., 1.62, 17.),
    ],
    lips: [225., 1282., 1636., 2640.],
    turns: &[
        183., 329., 496., 773., 876., 960., 1195., 1288., 1443., 1585., 1786., 1937., 2078., 2187.,
        2354., 2543., 2659., 2763., 2902., 2993.,
    ],
    huts: &[
        (224., 1.),
        (515., -1.),
        (1085., 1.),
        (1834., 1.),
        (2068., -1.),
        (2354., 1.),
        (2836., 1.),
    ],
    lifts: &[(642., 0.5)],
    highlights: "Mur du Son   /   Saut des Jockeys   /   Trou Noir",
    preview: 1255.,
    menu: 1211.,
};

const STEEL: u32 = 0x455664;
const GLASS: u32 = 0x234866;
const RED: u32 = 0xc53539;
const SNOW: u32 = 0xf6faff;

fn ground(x: f32, z: f32) -> Vec3 {
    vec3(x, lidar(x, z), z)
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    if here(1195.) {
        foret(m);
    }
    if here(2875.) {
        // Die beiden Anläufe links der Abfahrt folgen den Achsen der HS 132 und HS 96.
        tremplin(m, ground(-13., -1188.6), ground(63.9, -1251.6));
        tremplin(m, ground(45.2, -1186.7), ground(104.9, -1248.7));
        jury(m);
    }
}

// Bergstation Forêt oberhalb der letzten Welle vor dem Saut des Jockeys.
fn foret(m: &mut Mesh) {
    let base = ground(-192., 201.);
    let d = vec3(22., 0., -50.).normalize();
    let right = d.cross(Vec3::Y);
    let roof = base + Vec3::Y * 7.;
    for sign in [-1., 1.] {
        m.block(base + d * sign * 6., vec3(2.4, 12., 2.4), STEEL);
    }
    // Abgestufte Haube mit umlaufendem Fensterband.
    for (y, w, h, color) in [
        (-0.9, 12.1, 0.8, RED),
        (0.25, 12., 1.5, GLASS),
        (1.3, 12.25, 0.6, STEEL),
        (1.75, 12.4, 0.3, SNOW),
    ] {
        for i in -3i32..=3 {
            let width = w - (i.abs() - 1).max(0).pow(2) as f32 * 0.92;
            m.prism(
                roof + d * (i as f32 * 3.5) + Vec3::Y * y,
                right * width,
                Vec3::Y * h,
                -d * 3.5,
                rgb(color),
            );
        }
    }
    // Masten und die ersten beiden Spannfelder talwärts.
    let mut previous = roof - Vec3::Y * 1.53;
    for along in [53., 121.] {
        let p = base + d * along;
        let foot = ground(p.x, p.z);
        let top = foot + Vec3::Y * 13.5;
        m.beam(foot - Vec3::Y * 2., top, 0.8, STEEL);
        m.beam(top - right * 4.5, top + right * 4.5, 0.7, STEEL);
        for side in [-1., 1.] {
            let offset = right * side * 3.4;
            let a = previous + offset;
            let b = top + offset;
            m.beam(a, b, 0.1, STEEL);
            let hook = a.lerp(b, 0.53 + 0.13 * side);
            let chair = hook - Vec3::Y * 3.;
            m.beam(hook, chair, 0.15, STEEL);
            m.prism(chair, right * 4.3, Vec3::Y * 1.18, -d * 0.22, rgb(RED));
            m.prism(
                chair + d * side * 0.42 - Vec3::Y * 0.55,
                right * 4.3,
                Vec3::Y * 0.18,
                -d,
                rgb(GLASS),
            );
        }
        previous = top;
    }
}

fn tremplin(m: &mut Mesh, start: Vec3, end: Vec3) {
    let delta = vec3(start.x - end.x, 0., start.z - end.z);
    let span = delta.length();
    let up = delta / span;
    let right = Vec3::Y.cross(up);
    // Die Neigung geht in den letzten 32 Metern stetig in die des Schanzentischs über.
    let point = |s: f32| {
        let curve = if s < 32. { s * s / 64. } else { s - 16. };
        end + up * s + Vec3::Y * (3.4 + 0.19 * s + 0.53 * curve)
    };
    for i in 0..20 {
        let a = point(span * i as f32 / 20.);
        let b = point(span * (i + 1) as f32 / 20.);
        let c = (a + b) * 0.5;
        let slab = |m: &mut Mesh, x: f32, y: f32, w: f32, h: f32, color| {
            m.prism(
                c + right * x + Vec3::Y * y,
                right * w,
                Vec3::Y * h,
                b - a,
                rgb(color),
            );
        };
        slab(m, 0., -1.12, 6., 1.82, 0xb6bac2);
        slab(m, 0., -0.18, 5.85, 0.34, SNOW);
        for side in [-1., 1.] {
            slab(m, side * 0.18, 0., 0.11, 0.06, 0x8aacbf);
            slab(m, side * 2.88, 0.38, 0.24, 1.2, GLASS);
            slab(m, side * 2.88, 1.02, 0.27, 0.14, RED);
            if i % 4 == 0 {
                let cap = a + right * (side * 1.93) - Vec3::Y;
                let foot = ground(cap.x, cap.z) - Vec3::Y * 2.;
                m.beam(foot, cap, 1.04, STEEL);
                let next = point(span * (i + 4) as f32 / 20.) - Vec3::Y + right * (1.93 * side);
                m.beam(foot, next, 0.41, STEEL);
            }
        }
    }
    let gate = point(span);
    let tower = gate + up * 3.;
    let base = ground(tower.x, tower.z) - Vec3::Y * 4.;
    m.prism(
        (base + tower) * 0.5,
        right * 5.,
        tower - base,
        up * 5.,
        rgb(0xb7bdbe),
    );
    for (y, w, h, color) in [
        (-0.42, 9.5, 1.15, STEEL),
        (1.65, 8.6, 3., GLASS),
        (3.36, 11., 0.5, RED),
        (3.83, 11.1, 0.44, SNOW),
    ] {
        m.prism(
            tower + Vec3::Y * y,
            right * w,
            Vec3::Y * h,
            up * w,
            rgb(color),
        );
    }
}

fn jury(m: &mut Mesh) {
    let p = ground(156., -1262.);
    m.block(p + Vec3::Y * 8., vec3(5., 27., 5.), 0xbabbbc);
    for level in 0..4 {
        let window = p + vec3(0., 14. + level as f32 * 3.2, 0.);
        m.block(window, vec3(8.7, 2.7, 7.1), GLASS);
        m.block(window - Vec3::Y * 1.5, vec3(9.4, 0.6, 7.9), STEEL);
        for x in [-4., -2., 0., 2., 4.] {
            m.block(window + Vec3::X * x, vec3(0.13, 2.8, 7.33), 0xc1ccda);
        }
    }
    m.block(p + Vec3::Y * 25.23, vec3(10., 0.7, 8.7), RED);
    m.block(p + Vec3::Y * 25.78, vec3(10.1, 0.42, 8.8), SNOW);
    m.block(p + Vec3::Y * 29., vec3(0.2, 6.1, 0.2), STEEL);
}
