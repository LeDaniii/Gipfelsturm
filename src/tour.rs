//! Gemeinsame Schnittstelle für die regionalen Höhenmodelle.
//! x verläuft nach Osten, z nach Süden. Die Georeferenz steht je Ort in DATEN.txt.
use crate::{
    course::{self, Track},
    geometry::*,
    race::*,
    saslong::{panel, place, stand},
};
use glam::{vec2, vec3, Vec3};

#[derive(Clone, Copy)]
pub struct Grid {
    pub data: &'static [u8],
    pub nx: usize,
    pub nz: usize,
    pub x: f32,
    pub z: f32,
    pub step: f32,
}
impl Grid {
    pub const fn new(data: &'static [u8], nx: usize, nz: usize, x: f32, z: f32, step: f32) -> Self {
        assert!(nx > 1 && nz > 1 && step > 0. && data.len() == nx * nz * 2);
        Self {
            data,
            nx,
            nz,
            x,
            z,
            step,
        }
    }
    pub fn end(self) -> (f32, f32) {
        (
            self.x + (self.nx - 1) as f32 * self.step,
            self.z + (self.nz - 1) as f32 * self.step,
        )
    }
    pub fn sample(self, x: f32, z: f32) -> f32 {
        let col = ((x - self.x) / self.step).clamp(0., self.nx as f32 - 1.001);
        let row = ((z - self.z) / self.step).clamp(0., self.nz as f32 - 1.001);
        let idx = 2 * (row as usize * self.nx + col as usize);
        let h = |i: usize| u16::from_le_bytes([self.data[i], self.data[i + 1]]) as f32 * 0.1;
        let sample = |i| h(i) + (h(i + 2) - h(i)) * col.fract();
        sample(idx) + (sample(idx + 2 * self.nx) - sample(idx)) * row.fract()
    }
}

pub struct Venue {
    pub near: Grid,
    pub far: Grid,
    pub line: &'static str,
    pub slug: &'static str,
    pub colors: [u32; 2],
    pub sign: u8,
    pub arches: [f32; 2],
    pub jump: usize,
    pub jump_name: &'static str,
    pub credit: &'static str,
    pub sun: Vec3,
    pub forest_start: f32,
    pub chutes: [(f32, f32, f32); 2],
    pub ice: [(f32, f32); 2],
    pub glide: f32,
    pub bends: [(f32, f32, f32); 2],
    detail: fn(&mut Mesh, f32),
}
pub fn active() -> Option<&'static Venue> {
    venue(course::active())
}
pub fn venue(t: Track) -> Option<&'static Venue> {
    macro_rules! mountain {
        ($name:ident, $row:expr, $($field:ident:$v:expr),+ $(,)?) => {{
            use crate::$name as location;
            static VALUE:Venue=Venue{
                near:location::NEAR,far:location::FAR,line:location::LINE,
                slug:stringify!($name), sign:$row,detail:location::landmarks,
                $($field:$v),+
            };
            Some(&VALUE)
        }}
    }
    macro_rules! slalom {
        ($module:ident, $row:expr, $colors:expr, $sun:expr, $trees:expr, $chutes:expr, $ice:expr, $credit:expr) => {
            mountain!($module,$row,colors:$colors,arches:[-2000.,-1000.],
                jump:0,jump_name:"",credit:$credit,sun:$sun,forest_start:$trees,
                chutes:$chutes,ice:$ice,glide:0.0004,bends:[(-1000.,1.,0.);2])
        }
    }
    match t {
        Track::Beaver => mountain!(beaver,56,colors:[0x072c55,0xd02242],arches:[550.,2100.],
            jump:2,jump_name:"GOLDEN EAGLE",credit:"Höhen USGS 3D Elevation Program (3DEP)",sun:vec3(-0.74,0.59,-0.43),
            forest_start:300.,chutes:[(604.,968.,3.3),(1830.,2180.,2.8)],ice:[(572.,796.),(1920.,2065.)],
            glide:0.00042,bends:[(845.,38.,7.3),(2120.,39.,-7.9)]),
        Track::Kvitfjell => mountain!(kvitfjell,61,colors:[0x06345b,0xcd1434],arches:[1050.,2310.],
            jump:0,jump_name:"RUSSISPRANGET",credit:"Höhen © Kartverket  ·  CC BY 4.0",sun:vec3(0.61,0.28,0.75),
            forest_start:372.,chutes:[(561.,800.,3.),(1660.,2120.,3.25)],ice:[(573.,717.),(2162.,2280.)],
            glide:0.00049,bends:[(705.,39.,-7.8),(1930.,37.,7.5)]),
        Track::Cortina => mountain!(cortina,66,colors:[0x008369,0xb8132b],arches:[419.,1760.],
            jump:0,jump_name:"TOFANA-SCHUSS",credit:"HR-DTM-5m  ·  Panza et al.  ·  CC BY 4.0",sun:vec3(0.51,0.46,0.74),
            forest_start:890.,chutes:[(481.,685.,2.9),(1560.,1870.,2.75)],ice:[(348.,523.),(1980.,2200.)],
            glide:0.00038,bends:[(940.,38.,7.7),(1760.,39.,-8.1)]),
        Track::Eclipse => mountain!(eclipse,71,colors:[0x102248,0x1260a7],arches:[865.,2420.],
            jump:1,jump_name:"SAUT DES JOCKEYS",credit:"IGN / LiDAR HD  ·  RGE ALTI",sun:vec3(-0.84,0.42,0.32),
            forest_start:1270.,chutes:[(1130.,1490.,3.3),(2150.,2580.,3.4)],ice:[(1240.,1400.),(2475.,2745.)],
            glide:0.00034,bends:[(1174.,38.,-7.8),(2560.,41.,8.7)]),
        Track::Zauchensee => {
            mountain!(zauchensee,76,colors:[0xcf112b,0x0b3246],arches:[292.,1360.],
            jump:0,jump_name:"HOT AIR",credit:"Höhen © Land Salzburg  ·  CC BY 4.0",sun:vec3(0.57,0.57,-0.63),
            forest_start:1350.,chutes:[(1030.,1275.,3.05),(1930.,2350.,3.4)],ice:[(945.,1070.),(2075.,2215.)],
            glide:0.00056,bends:[(645.,39.,-8.1),(1750.,38.,7.5)])
        }
        Track::Schladming => {
            mountain!(schladming,81,colors:[0x153961,0xd82046],arches:[-2000.,-1000.],
            jump:0,jump_name:"",credit:"Mapzen · © offene Daten Österreichs · DGM Österreich · CC BY 3.0 AT",sun:vec3(0.1,0.95,-0.2),
            forest_start:60.,chutes:[(90.,310.,0.8),(330.,450.,0.4)],ice:[(80.,290.),(310.,465.)],
            glide:0.0004,bends:[(-1000.,1.,0.),(-1000.,1.,0.)])
        }
        Track::Ganslern => slalom!(
            ganslern,
            84,
            [0x144565, 0xd52234],
            vec3(-0.67, 0.61, 0.39),
            28.,
            [(65., 192., 1.7), (379., 466., 1.)],
            [(55., 171.), (250., 470.)],
            "© Land Tirol · CC BY 4.0 · Mapzen · © OpenStreetMap-Mitwirkende"
        ),
        Track::Campiglio => slalom!(
            campiglio,
            87,
            [0x06294e, 0x008661],
            vec3(0.35, 0.91, 0.22),
            35.,
            [(57., 230., 1.6), (295., 373., 1.9)],
            [(94., 177.), (245., 350.)],
            "Mapzen Terrain Tiles · © OpenStreetMap-Mitwirkende · ODbL"
        ),
        Track::Levi => slalom!(
            levi,
            90,
            [0x061631, 0x038fa6],
            vec3(-0.31, 0.87, 0.36),
            118.,
            [(225., 335., 1.), (400., 558., 1.2)],
            [(162., 238.), (326., 472.)],
            "Mapzen Terrain Tiles · © OpenStreetMap-Mitwirkende · ODbL"
        ),
        Track::Adelboden => slalom!(
            adelboden,
            93,
            [0xb61535, 0x152941],
            vec3(0.48, 0.63, -0.68),
            24.,
            [(80., 198., 1.2), (334., 460., 1.6)],
            [(50., 140.), (398., 558.)],
            "© swisstopo · swissALTI3D · Mapzen · © OpenStreetMap-Mitwirkende"
        ),
        Track::WengenSlalom => slalom!(
            wengen_slalom,
            96,
            [0xa72928, 0x0b416c],
            vec3(-0.57, 0.54, 0.62),
            98.,
            [(123., 211., 1.3), (298., 434., 1.6)],
            [(190., 284.), (312., 468.)],
            "© swisstopo · swissALTI3D · © OpenStreetMap-Mitwirkende"
        ),
        Track::Flachau => slalom!(
            flachau,
            99,
            [0xc6204c, 0x144069],
            vec3(-0.12, 0.95, -0.26),
            36.,
            [(108., 242., 1.4), (356., 412., 0.8)],
            [(65., 208.), (260., 441.)],
            "Mapzen · DGM Österreich CC BY 3.0 AT · © OpenStreetMap-Mitwirkende"
        ),
        _ => None,
    }
}

// Leicht versetzte Torpaare. Die Breite am Start lässt Platz für die acht Boxen.
pub const fn gates<const N: usize>(length: f32, seed: usize) -> [Gate; N] {
    let mut list = [Gate {
        s: 0.,
        x: 0.,
        half: 4.65,
    }; N];
    let mut i = 0;
    let mut random = seed as u32 * 77171;
    let spacing = (length - 113.) / (N - 1) as f32;
    while i < N {
        random = random.wrapping_mul(1664525).wrapping_add(1013904223);
        let r = (random >> 16) as f32 / 65535.;
        let jitter = if i == 0 || i == N - 1 {
            0.
        } else {
            (r - 0.5) * spacing * 0.28
        };
        let side = if (i + seed).is_multiple_of(2) {
            1.
        } else {
            -1.
        };
        // In den breiten Passagen erzwingen versetzte Tore echte Seitenwechsel.
        // Auf dem Russisprung liegt der Flugkorridor dagegen in der Mitte.
        let offset = match (seed, i) {
            (1, 4 | 19) | (2, 15 | 23) | (3, 14 | 25) | (4, 6 | 25) | (5, 6 | 20) => 4.7,
            (1, 5 | 20) | (2, 16 | 24) | (3, 16 | 27) | (4, 7 | 26) | (5, 7 | 22) => -4.7,
            (2, 10..=12) => 0.,
            _ if i < 2 || i == N - 1 => 0.,
            _ => side * (0.65 + 2.35 * r),
        };
        list[i] = Gate {
            s: 65. + i as f32 * spacing + jitter,
            x: offset,
            half: if i == 0 {
                6.85
            } else if offset.abs() > 4. {
                4.1
            } else {
                4.38 + 0.7 * (1. - r)
            },
        };
        i += 1;
    }
    list
}

impl Venue {
    pub fn width(&self, s: f32) -> f32 {
        let mut width =
            12.4 + 1.4 * zone(s, -90., 100., 44.) + 2.6 * blend(length() - 132., length() - 13., s);
        for (from, to, narrower) in self.chutes {
            width -= narrower * zone(s, from, to, 54.);
        }
        width
    }
    pub fn on_ice(&self, s: f32) -> f32 {
        let [(a, b), (c, d)] = self.ice;
        zone(s, a, b, 28.).max(0.9 * zone(s, c, d, 33.))
    }
    pub fn clearing(&self, s: f32) -> bool {
        (course::active() == Track::Eclipse && s >= 2680.)
            || (course::active() == Track::Beaver && (1850. ..=1950.).contains(&s))
            || (course::active() == Track::Kvitfjell && ((900. ..1450.).contains(&s) || s >= 2740.))
            || s < self.forest_start
            || s > length() - 160.
            || self.arches.iter().any(|a| (s + 25. - a).abs() < 44.)
            || crate::audience::groups(course::active())
                .iter()
                .any(|g| g.stand && (g.s - s - 25.).abs() < 38.)
    }
}

const WHITE: u32 = 0xf5f9ff;
pub fn flag(m: &mut Mesh, foot: Vec3, side: f32, h: f32) {
    let top = foot + Vec3::Y * h;
    m.block(
        foot + Vec3::Y * ((h - 2.7) * 0.5),
        vec3(0.074, h + 2.7, 0.074),
        0x637687,
    );
    m.block(top, Vec3::splat(0.138), WHITE);
    let point = |u: f32| top + vec3(side * u * 2.15, -0.085 - 0.09 * u, 0.35 * u);
    let down = Vec3::Y * 1.35;
    for cell in 0..18 {
        let a = cell as f32 / 18.;
        let b = (cell + 1) as f32 / 18.;
        m.quad(
            [point(a), point(b), point(b) - down, point(a) - down],
            Vec3::Z,
            rgb(WHITE),
            0.,
            37.,
            [vec2(a, 0.), vec2(b, 0.), vec2(b, 1.), vec2(a, 1.)],
        );
    }
}

fn portal(m: &mut Mesh, s: f32, v: &Venue, number: usize) {
    let [base, contrast] = v.colors;
    let w = half_width(s) + 2.35;
    let crown = vec3(0., 8.55, 0.);
    m.block(crown, vec3(w * 2. + 1.45, 2.1, 1.18), base);
    m.block(
        crown + Vec3::Y * 1.08,
        vec3(w * 2. + 1.56, 0.095, 1.23),
        WHITE,
    );
    m.block(
        crown - Vec3::Y * 1.06,
        vec3(w * 2. + 1.45, 0.15, 1.19),
        contrast,
    );
    m.block(crown, vec3(10.75, 2.09, 1.25), contrast);
    panel(
        m,
        crown + Vec3::Z * 0.64,
        Vec3::X * 9.97,
        1.96,
        v.sign + 3 + number as u8,
        contrast,
    );
    for side in [-1., 1.] {
        let foot = Vec3::X * w * side;
        m.block(foot + Vec3::Y * 1.43, vec3(1.46, 12.35, 1.26), base);
        m.block(foot + Vec3::Y * 1.38, vec3(1.58, 4.35, 1.34), contrast);
        m.beam(
            foot + Vec3::Y * 5.25,
            foot + vec3(-side * 2.66, 7.88, 0.),
            0.36,
            base,
        );
        for i in 0..3 {
            let p = foot + vec3(0., 4.57 + i as f32 * 0.58, 0.64);
            for sign in [-1., 1.] {
                m.beam(p + Vec3::Y * 0.32, p + Vec3::X * sign * 0.49, 0.115, WHITE);
            }
        }
        let label = crown + vec3(side * (w + 5.68) * 0.5, 0., 0.61);
        panel(m, label, Vec3::X * (w - 5.73), 1.81, v.sign + 1, base);
        flag(m, foot + Vec3::Y * 9.52, side, 3.8);
    }
}

pub fn landmarks(m: &mut Mesh, start: f32, v: &Venue) {
    let here = |s: f32| (start..start + 50.).contains(&s);
    (v.detail)(m, start);
    for (i, s) in v.arches.into_iter().enumerate() {
        if here(s) {
            place(m, s, |m| portal(m, s, v, i));
        }
    }
    for k in 0..(length() / 64.) as i32 {
        let at = 27. + 64. * k as f32;
        if !here(at) || v.arches.iter().any(|a| (a - at).abs() < 9.) {
            continue;
        }
        place(m, at, |m| {
            for side in [-1., 1.] {
                let x = (half_width(at) + 1.4) * side;
                flag(m, vec3(x, x * frame(at).bank, 0.), side, 4.6);
            }
        });
    }
    for (i, g) in crate::audience::groups(course::active()).iter().enumerate() {
        if g.stand && here(g.s) && !(course::active() == Track::Schladming && g.s >= 450.) {
            place(m, g.s, |m| stand(m, g.s, g.side, 32 + i));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        sport::Sport,
        weather::{Setup, Weather},
    };

    #[test]
    fn tour_racing_lines() {
        for track in course::ALL.into_iter().filter(|&t| venue(t).is_some()) {
            track.during(||{
                let info=course::info();
                assert!(frame(0.).p.y.abs()<0.1);
                assert!((frame(length()).p.y+(info.start-info.finish) as f32).abs()<0.1);
                assert!(info.gates.iter().any(|g|g.x>g.half) && info.gates.iter().any(|g|g.x < -g.half));
                assert!(info.gates.windows(2).all(|p|p[0].s<p[1].s));
                assert!(info.gates.iter().all(|g|g.x.abs()+g.half<half_width(g.s) && g.s<length()));
                let weather=Weather::Original;
                for sport in [Sport::Schi,Sport::Rodel]{
                    sport.during(||Setup{weather,tune:weather.recommended(track)}.during(||{
                        let mut r=Rider::new(0.);
                        let mut takeoff=0.;
                        let mut jumps=Vec::new();
                        let mut brake=0.;
                        while !r.done() && r.time<240. {
                            let old=r;
                            let input=autopilot(&r);
                            r.step(input);
                            if input.brake {brake+=STEP;}
                            if old.air==0. && r.air>0.{takeoff=r.s;}
                            if old.air>0. && r.air==0. && r.s-takeoff>7.{jumps.push((takeoff,r.s-takeoff));}
                        }
                        assert!(r.finished() && !r.out() && r.missed==0,"{track:?} {sport:?} bei {} m",r.s);
                        assert!(brake>0.3 && (127. ..=165.).contains(&(r.top_speed*3.6)),"{track:?} {sport:?}");
                        for (crest,_,_) in info.ramps{
                            let jump=jumps.iter().find(|(at,_)|(at-crest).abs()<9.);
                            assert!(jump.is_some(),"{track:?} {sport:?} Kante {crest}, {jumps:?}");
                            if track==Track::Kvitfjell && *crest==info.ramps[0].0 {
                                assert!((65. ..=91.).contains(&jump.unwrap().1));
                            }
                        }
                        eprintln!("{track:?} {sport:?} {:.2}s, {:.1}km/h, {brake:.1}s Bremszeit, Sprünge {jumps:?}",r.time,r.top_speed*3.6);
                    }));
                }
            });
        }
    }
}
