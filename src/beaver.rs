//! Birds of Prey, Colorado. NAD83 / UTM 13N, E 370000, N 4381700.
use crate::course::CourseInfo;
use crate::geometry::{rgb, Mesh};
use crate::race::{frame, half_width};
use crate::saslong::place;
use crate::tour::{gates, Grid};
use glam::{vec3, Vec3};

pub const NEAR: Grid = Grid::new(
    include_bytes!("../art/beaver/GoldenEagle.dgm"),
    1500,
    1500,
    -1499.,
    -1499.,
    2.,
);
pub const FAR: Grid = Grid::new(
    include_bytes!("../art/beaver/Rockies.dgm"),
    721,
    721,
    -32400.,
    -32400.,
    90.,
);
pub const LINE: &str = include_str!("../art/beaver/BirdsOfPrey.csv");

pub const INFO: CourseInfo = CourseInfo {
    name: "Birds of Prey",
    town: "Beaver Creek",
    region: "Colorado",
    country: "USA",
    length: 2623.,
    start: 3483,
    finish: 2730,
    splits: [880., 1745.],
    gates: &gates::<35>(2623., 1),
    sections: &[
        (0., "The Flyway"),
        (566., "The Brink"),
        (716., "The Talon"),
        (833., "Peregrine Jump"),
        (981., "Rahlves’ Roll"),
        (1055., "Pete’s Arena"),
        (1210., "Goshawk Jump"),
        (1340., "Russi’s Ride"),
        (1580., "Screech Owl"),
        (1765., "Ligety’s Legacy"),
        (1900., "Golden Eagle"),
        (1995., "The Abyss"),
        (2110., "Miller’s Revenge"),
        (2200., "Harrier"),
        (2438., "Redtail Jump"),
        (2550., "Red Tail Stadium"),
    ],
    ramps: &[
        (855., 1.24, 16.),
        (1248., 1.41, 17.),
        (1952., 2.45, 18.5),
        (2477., 1.38, 17.),
    ],
    lips: [849., 1241., 1945., 2470.],
    turns: &[
        116., 188., 623., 767., 1031., 1186., 1343., 1545., 1648., 1791., 2115., 2221., 2436.,
    ],
    huts: &[
        (174., -1.),
        (543., 1.),
        (1026., -1.),
        (1465., 1.),
        (1795., -1.),
        (2320., -1.),
    ],
    lifts: &[(372., 0.21), (1150., -0.22)],
    highlights: "The Brink   /   Golden Eagle   /   Redtail Jump",
    preview: 1916.,
    menu: 1884.,
};

// Auf der Schiabfahrt fällt der Flyway direkt aus dem Starthaus ab.
// Die gewonnenen Höhenmeter laufen vor The Brink wieder aus. Start,
// Ziel, die vier Sprünge und die gesamte Rodelstrecke bleiben gleich.
const EXIT: f32 = 570.;
pub(crate) fn ski_start() -> bool {
    crate::course::active() == crate::course::Track::Beaver && crate::sport::ski()
}

pub(crate) fn flyway(s: f32) -> f32 {
    const RAMP: f32 = 80.;
    const DEPTH: f32 = 14.;
    let t = s / RAMP;
    if s < 0. {
        // Die Tangente am Start benutzt auch die drei Meter vor der Linie.
        2. * DEPTH * t
    } else if s < RAMP {
        DEPTH * t * (2. - t)
    } else {
        DEPTH * (1. - crate::race::blend(RAMP, EXIT, s))
    }
}

// Das umliegende Gelände folgt der Startmulde, damit neben dem Netz
// keine senkrechten Schneewände entstehen. Die Fluglinie bleibt frei.
pub(crate) fn terrain_cut(x: f32, z: f32) -> f32 {
    // Beim Geländeaufbau wird jedes Rasterfeld mehrfach abgetastet.
    use glam::{Vec2, Vec3Swizzles};
    use std::sync::OnceLock;
    static AXIS: OnceLock<(Vec2, Vec2)> = OnceLock::new();
    let &(start, axis) = AXIS.get_or_init(|| {
        let start = frame(0.).p.xz();
        (start, frame(EXIT).p.xz() - start)
    });
    let offset = glam::vec2(x, z) - start;
    let u = offset.dot(axis) / axis.length_squared();
    if !(0. ..1.).contains(&u) {
        return 0.;
    }
    let distance = (offset - axis * u).length();
    flyway(u * EXIT) * (1. - crate::race::blend(55., 145., distance))
}

const SNOW: u32 = 0xf6faff;
const CEDAR: u32 = 0x7d4227;
const TIMBER: u32 = 0x44291d;
const BRONZE: u32 = 0x8c4a17;
const GOLD: u32 = 0xf1a42b;

// Der Steinadler am Absprung ist aus gefalteten Metallplatten aufgebaut.
fn golden_eagle(m: &mut Mesh, at: Vec3) {
    let p = |x, y, z| at + vec3(x, y, z);
    m.block(p(0., -0.5, 0.), vec3(2.85, 6., 2.6), 0x65554b);
    m.block(p(0., 2.66, 0.), vec3(3.2, 0.35, 2.95), 0x343b47);
    m.block(p(0., 2.89, 0.), vec3(3.22, 0.15, 2.96), SNOW);
    m.block(p(0., 3.08, 0.), vec3(1.95, 0.28, 1.76), BRONZE);

    // Jede Feder hat einen vorspringenden Kiel und ein zugespitztes Ende.
    for side in [-1., 1.] {
        let q = |x, y, z| p(side * x, y, z);
        m.beam(q(0.47, 3.25, 0.2), q(0.26, 4.12, 0.), 0.28, BRONZE);
        for i in -1..=1 {
            m.beam(
                q(0.47, 3.33, 0.2),
                q(0.47 + i as f32 * 0.2, 3.26, 0.72),
                0.11,
                GOLD,
            );
        }
        for i in 0..10 {
            let t = i as f32 / 9.;
            let base = q(0.38 + t * 1.58, 4.2 + t * 1.62, -0.16 + 0.24 * t);
            let tip = q(
                2.12 + 2.54 * (t * 2.13).sin(),
                3.81 + 4.22 * t,
                -0.67 + 0.61 * t,
            );
            let edge = (tip - base).cross(Vec3::Z).normalize() * 0.31;
            let shoulder = base.lerp(tip, 0.59);
            let ridge = shoulder + Vec3::Z * 0.23;
            let blade = [base, shoulder + edge, tip, shoulder - edge];
            for k in 0..4 {
                let a = blade[k];
                let b = blade[(k + 1) % 4];
                let shade = [0x99531d, GOLD, 0xc27a24, 0x743c1c][k];
                m.face([a, b, ridge, ridge], rgb(shade), 0.);
                let back = shoulder - Vec3::Z * 0.12;
                m.face([b, a, back, back], rgb(BRONZE), 0.);
            }
        }
        m.beam(q(0.19, 4.78, 0.), q(1.8, 5.86, 0.), 0.53, BRONZE);
        m.beam(q(0.31, 5.06, 0.23), q(2.08, 6.09, 0.21), 0.17, GOLD);
        m.beam(q(0.33, 4.48, 0.34), q(0.6, 5.06, 0.25), 0.28, 0xb86a24);
    }

    // Der Kopf schaut seitlich zur Piste.
    m.beam(p(0., 3.84, -0.23), p(0., 5.12, 0.18), 1.05, 0x6a371c);
    m.beam(p(0., 4.11, 0.26), p(0., 5.08, 0.52), 0.62, 0xbd7026);
    m.beam(p(0., 4.95, 0.18), p(-0.2, 5.65, 0.32), 0.77, GOLD);
    m.block(p(-0.22, 5.68, 0.32), vec3(0.79, 0.55, 0.72), 0xffcb61);
    m.beam(p(-0.53, 5.66, 0.44), p(-1.03, 5.56, 0.44), 0.24, 0xea8620);
    m.beam(p(-1.03, 5.56, 0.44), p(-0.98, 5.34, 0.44), 0.12, 0x663016);
    m.block(p(-0.45, 5.73, 0.691), vec3(0.13, 0.11, 0.04), 0x281915);
}

// Holzhaus mit Aussichtsterrasse hinter der Tribüne am Red Tail Camp.
fn red_tail(m: &mut Mesh, at: Vec3) {
    let p = |x, y, z| at + vec3(x, y, z);
    m.block(p(0., -1.5, 0.), vec3(14.8, 13., 23.), 0x726561);
    m.block(p(0., 7.61, 0.), vec3(14.5, 5.4, 22.8), CEDAR);
    for i in -3..=3 {
        let z = i as f32 * 3.18;
        m.block(p(-7.3, 7.73, z), vec3(0.12, 3.85, 2.9), 0x294654);
        m.block(p(-7.37, 8.86, z), vec3(0.09, 1.27, 2.86), 0x58788b);
        m.block(p(-7.45, 7.7, z), vec3(0.14, 3.86, 0.1), TIMBER);
        m.block(p(-7.46, 8.13, z), vec3(0.15, 0.14, 2.91), TIMBER);
        m.block(p(-11.25, 5.81, z), vec3(0.12, 0.98, 2.82), 0xa1152e);
        m.block(p(-11.33, 5.91, z), vec3(0.08, 0.18, 2.82), SNOW);
    }
    m.block(p(-9.24, 5.06, 0.), vec3(4.5, 0.43, 23.), TIMBER);
    for i in 0..=7 {
        let z = i as f32 * 3.18 - 11.13;
        m.block(p(-11.19, 0., z), vec3(0.32, 12.98, 0.32), CEDAR);
        m.beam(p(-7.68, 1.9, z), p(-11.24, 4.94, z), 0.22, CEDAR);
    }
    m.block(p(-11.19, 6.45, 0.), vec3(0.29, 0.2, 22.75), TIMBER);
    m.block(p(-11.19, 6.61, 0.), vec3(0.31, 0.14, 22.76), SNOW);
    for side in [-1., 1.] {
        let slope = vec3(8.76, -4.25 * side, 0.);
        let normal = Vec3::Z.cross(slope).normalize();
        let mid = p(side * 4.38, 11.95, 0.);
        m.prism(mid, slope, normal * 0.44, Vec3::Z * 25.2, rgb(TIMBER));
        m.prism(
            mid + normal * 0.43,
            slope * 1.02,
            normal * 0.45,
            Vec3::Z * 25.3,
            rgb(SNOW),
        );
        for i in 0..=7 {
            let z = i as f32 * 3.18 - 11.13;
            m.block(p(7.43 * side, 7.64, z), vec3(0.4, 5.67, 0.4), TIMBER);
        }
        let z = 11.46 * side;
        let gable = [
            p(-7.25 * side, 10.1, z),
            p(7.25 * side, 10.1, z),
            p(0., 14.13, z),
        ];
        m.face([gable[0], gable[1], gable[2], gable[2]], rgb(CEDAR), 0.);
        for i in -2..=2 {
            let x = i as f32 * 2.7;
            m.block(p(x, 7.64, z), vec3(2.32, 3.44, 0.16), 0x314d60);
            m.block(p(x, 7.64, z), vec3(0.11, 3.52, 0.22), TIMBER);
        }
        let z = side * 11.84;
        m.block(p(0., 10.12, z), vec3(15.7, 0.4, 0.53), TIMBER);
        for x in [-4.6, 0., 4.6] {
            m.beam(p(0., 13.88, z), p(x, 10.12, z), 0.27, TIMBER);
        }
    }
    m.block(p(0., 14.41, 0.), vec3(0.61, 0.53, 25.32), SNOW);
    m.block(p(4.61, 13., 7.), vec3(2.1, 5., 2.53), 0x75645b);
    m.block(p(4.61, 15.62, 7.), vec3(2.41, 0.28, 2.84), TIMBER);
    m.block(p(4.61, 15.89, 7.), vec3(2.45, 0.27, 2.88), SNOW);
}

pub fn landmarks(m: &mut Mesh, start: f32) {
    if (start..start + 50.).contains(&1924.) {
        place(m, 1924., |m| {
            let x = half_width(1924.) + 6.2;
            golden_eagle(m, vec3(x, x * frame(1924.).bank, 0.));
        });
    }
    if (start..start + 50.).contains(&2575.) {
        place(m, 2575., |m| {
            red_tail(m, vec3(half_width(2575.) + 21., 1.8, 0.))
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        course::Track,
        race::{autopilot, Input, Rider},
        sport::Sport,
        weather::{Setup, OPTIONS},
    };

    #[test]
    fn flyway_accelerates_through_two_turns_on_skis() {
        Track::Beaver.during(|| {
            Sport::Schi.during(|| {
                for weather in OPTIONS {
                    Setup {
                        weather,
                        tune: weather.recommended(Track::Beaver),
                    }
                    .during(|| {
                        let mut r = Rider::new(0.);
                        let mut keys = Input::default();
                        for i in 0..1200 {
                            // Digitale A/D-Tasten mit 50 ms zwischen Korrekturen.
                            if i % 6 == 0 {
                                keys = autopilot(&r);
                                keys.steer = keys.steer.round();
                            }
                            r.step(keys);
                            if i == 599 {
                                assert!(r.speed * 3.6 > 57., "{weather:?} 5 s: {}", r.speed * 3.6);
                            }
                        }
                        assert!(
                            !r.out() && r.missed == 0 && r.next_gate >= 2,
                            "{weather:?} {r:?}"
                        );
                        assert!(
                            (64. ..90.).contains(&(r.speed * 3.6)),
                            "{weather:?} 10 s: {}",
                            r.speed * 3.6
                        );
                    });
                }
            });
        });
    }

    #[test]
    fn flyway_is_local_and_independent_of_sport_switches() {
        Track::Beaver.during(|| {
            let sled = Sport::Rodel.during(|| frame(65.));
            assert!((-6. ..-4.).contains(&sled.p.y));
            Sport::Schi.during(|| {
                assert!(frame(0.).p.y.abs() < 0.01);
                assert!(frame(65.).p.y < sled.p.y - 12.);
                for i in 0..=EXIT as usize {
                    let f = frame(i as f32);
                    if i == 0 {
                        assert_eq!(f.drop, 0.);
                    } else {
                        assert!(f.drop < 0. && f.drop > -0.5, "{i}: {}", f.drop);
                    }
                    let ground = crate::streif::lidar(f.p.x, f.p.z) - terrain_cut(f.p.x, f.p.z);
                    assert!((ground - f.p.y).abs() < 5., "{i}: {ground} {}", f.p.y);
                }
                for at in [EXIT + 4., INFO.lips[0], INFO.length] {
                    let ski = frame(at);
                    let rodel = Sport::Rodel.during(|| frame(at));
                    assert_eq!(ski.p, rodel.p);
                    assert_eq!(ski.drop, rodel.drop);
                }
            });
            assert_eq!(Sport::Rodel.during(|| frame(65.).p), sled.p);
        });
    }
}
