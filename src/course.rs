//! Eine Auswahl pro Spielinstanz. Simulationsschritte und Geometrieaufbau
//! laufen im selben Thread und greifen auf dieselbe Strecke zu.
mod downhill;
use crate::race::Gate;
use std::cell::Cell;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Track {
    #[default]
    Streif = 0,
    Lauberhorn = 1,
    Saslong = 2,
    Stelvio = 3,
    Kandahar = 4,
    Corviglia = 5,
    Nationale = 6,
    Beaver = 7,
    Kvitfjell = 8,
    Cortina = 9,
    Eclipse = 10,
    Zauchensee = 11,
    Schladming = 12,
    Ganslern = 13,
    Campiglio = 14,
    Levi = 15,
    Adelboden = 16,
    WengenSlalom = 17,
    Flachau = 18,
}

// Der Weltcup und seine gespeicherten Saisons enthalten nur die Abfahrten.
pub const ALL: [Track; 12] = [
    Track::Streif,
    Track::Lauberhorn,
    Track::Saslong,
    Track::Stelvio,
    Track::Kandahar,
    Track::Corviglia,
    Track::Nationale,
    Track::Beaver,
    Track::Kvitfjell,
    Track::Cortina,
    Track::Eclipse,
    Track::Zauchensee,
];
pub const SLALOMS: [Track; 7] = [
    Track::Schladming,
    Track::Ganslern,
    Track::Campiglio,
    Track::Levi,
    Track::Adelboden,
    Track::WengenSlalom,
    Track::Flachau,
];
pub const TRACK_COUNT: usize = ALL.len() + SLALOMS.len();

pub struct CourseInfo {
    pub name: &'static str,
    pub town: &'static str,
    pub region: &'static str,
    pub country: &'static str,
    pub length: f32,
    pub start: i32,
    pub finish: i32,
    pub splits: [f32; 2],
    pub gates: &'static [Gate],
    pub sections: &'static [(f32, &'static str)],
    pub ramps: &'static [(f32, f32, f32)],
    pub lips: [f32; 4],
    pub turns: &'static [f32],
    pub huts: &'static [(f32, f32)],
    pub lifts: &'static [(f32, f32)],
    pub highlights: &'static str,
    pub preview: f32,
    pub menu: f32,
}
impl Track {
    pub fn from_id(id: u8) -> Option<Self> {
        ALL.into_iter().chain(SLALOMS).find(|t| *t as u8 == id)
    }
    pub fn is_slalom(self) -> bool {
        (self as usize) >= ALL.len()
    }
    pub fn floodlit(self) -> bool {
        matches!(
            self,
            Self::Schladming | Self::Campiglio | Self::Flachau | Self::Levi
        )
    }
    pub fn info(self) -> &'static CourseInfo {
        match self {
            Self::Streif => &STREIF,
            Self::Lauberhorn => &WENGEN,
            Self::Saslong => &SASLONG,
            Self::Stelvio => &STELVIO,
            Self::Kandahar => &KANDAHAR,
            Self::Corviglia => &CORVIGLIA,
            Self::Nationale => &NATIONALE,
            Self::Beaver => &crate::beaver::INFO,
            Self::Kvitfjell => &crate::kvitfjell::INFO,
            Self::Cortina => &crate::cortina::INFO,
            Self::Eclipse => &crate::eclipse::INFO,
            Self::Zauchensee => &crate::zauchensee::INFO,
            Self::Schladming => &crate::schladming::INFO,
            Self::Ganslern => &crate::ganslern::INFO,
            Self::Campiglio => &crate::campiglio::INFO,
            Self::Levi => &crate::levi::INFO,
            Self::Adelboden => &crate::adelboden::INFO,
            Self::WengenSlalom => &crate::wengen_slalom::INFO,
            Self::Flachau => &crate::flachau::INFO,
        }
    }
    pub fn activate(self) {
        ACTIVE.set(self);
    }
    pub fn during<T>(self, f: impl FnOnce() -> T) -> T {
        struct Restore(Track);
        impl Drop for Restore {
            fn drop(&mut self) {
                self.0.activate()
            }
        }
        let _reset = Restore(ACTIVE.replace(self));
        f()
    }
}
thread_local! {static ACTIVE:Cell<Track>=const{Cell::new(Track::Streif)};}
pub fn active() -> Track {
    ACTIVE.get()
}
pub fn slalom() -> bool {
    active().is_slalom()
}
thread_local! {static SECOND_RUN: Cell<bool> = const { Cell::new(false) };}
pub fn set_second_run(second: bool) {
    SECOND_RUN.set(second);
}
pub fn second_run() -> bool {
    slalom() && SECOND_RUN.get()
}
pub fn info() -> &'static CourseInfo {
    active().info()
}
pub fn wengen() -> bool {
    active() == Track::Lauberhorn
}
pub fn saslong() -> bool {
    active() == Track::Saslong
}
pub fn stelvio() -> bool {
    active() == Track::Stelvio
}
pub fn kandahar() -> bool {
    active() == Track::Kandahar
}
pub fn corviglia() -> bool {
    active() == Track::Corviglia
}
pub fn nationale() -> bool {
    active() == Track::Nationale
}
pub fn panorama() -> bool {
    active() != Track::Streif
}
pub fn length() -> f32 {
    info().length
}
pub fn splits() -> [f32; 2] {
    info().splits
}
pub fn gates() -> &'static [Gate] {
    if second_run() {
        crate::slalom::second(active())
    } else if crate::race::streif::active_ski() {
        downhill::set(active())
    } else {
        info().gates
    }
}
pub fn lips() -> [f32; 4] {
    info().lips
}
// Die blaue Markierung liegt kurz vor dem Scheitel. An den Kamelbuckeln
// gibt es mehr Wellen als Schlüsselsprünge, daher über den Absprung zuordnen.
pub(crate) fn jump_marks() -> [f32; 4] {
    if slalom() {
        return [0.; 4];
    }
    if active() == Track::Streif {
        return [158.5, 1608., 2519., 3027.];
    }
    let track = info();
    track.lips.map(|lip| {
        track
            .ramps
            .iter()
            .find(|r| (lip..=lip + 15.).contains(&r.0))
            .map_or(lip, |r| (r.0 - 2.).max(lip))
    })
}

pub fn metres(n: i32) -> String {
    if n < 1000 {
        format!("{n} m")
    } else {
        format!("{}.{:03} m", n / 1000, n % 1000)
    }
}

const STREIF: CourseInfo = CourseInfo {
    name: "Streif",
    town: "Kitzbühel",
    region: "Tirol",
    country: "AUT",
    length: 3200.,
    start: 1663,
    finish: 805,
    gates: crate::race::STREIF_GATES,
    sections: crate::race::STREIF_SECTIONS,
    splits: [1060., 2140.],
    ramps: &[
        (160., 1.6, 17.),
        (1610., 0.92, 16.),
        (2521., 1.35, 15.),
        (3029., 1.03, 20.),
    ],
    lips: [154., 1604., 2516., 3021.],
    turns: &[101., 398., 431., 494., 594., 1783., 1987., 2500., 2599.],
    huts: &[
        (304., 1.),
        (801., -1.),
        (1170., 1.),
        (1668., -1.),
        (3183., -1.),
        (3210., 1.),
    ],
    lifts: &[
        (113., 0.12),
        (786., -0.21),
        (1435., 0.19),
        (2153., 0.1),
        (3110., -0.18),
    ],
    highlights: "Mausefalle   /   Steilhang   /   Hausbergkante",
    preview: 348.,
    menu: 1056.,
};

const WENGEN: CourseInfo = CourseInfo {
    name: "Lauberhorn",
    town: "Wengen",
    region: "Berner Oberland",
    country: "SUI",
    length: 4480.,
    start: 2315,
    finish: 1287,
    gates: crate::race::WENGEN_GATES,
    splits: [1460., 3030.],
    sections: &[
        (0., "Lauberhornschulter"),
        (188., "Russisprung"),
        (408., "Traversenschuss"),
        (1290., "Anfahrt Hundschopf"),
        (1455., "Hundschopf"),
        (1550., "Minschkante"),
        (1705., "Canadian Corner"),
        (1890., "Alpweg"),
        (2050., "Kernen-S"),
        (2280., "Wasserstation"),
        (2445., "Langentrejen"),
        (3010., "Hanneggschuss"),
        (3490., "Seilersboden"),
        (3740., "Silberhornsprung"),
        (3930., "Österreicherloch"),
        (4110., "Ziel-S"),
        (4345., "Zielschuss"),
    ],
    ramps: &[
        (221., 1.48, 17.),
        (1492., 1.86, 17.),
        (1598., 1.38, 15.),
        (3790., 1.69, 21.),
    ],
    lips: [214., 1486., 1592., 3782.],
    turns: &[
        345., 514., 1084., 1370., 1520., 1785., 2107., 2170., 2718., 4130., 4214., 4410.,
    ],
    huts: &[
        (659., 1.),
        (1220., -1.),
        (2490., 1.),
        (2870., -1.),
        (3490., 1.),
        (4050., 1.),
        (4445., -1.),
        (4496., 1.),
    ],
    lifts: &[(674., 0.08), (1250., -0.17), (2800., 0.24), (4030., -0.12)],
    highlights: "Hundschopf   /   Kernen-S   /   Hanneggschuss",
    preview: 2345.,
    menu: 2358.,
};

const SASLONG: CourseInfo = CourseInfo {
    name: "Saslong",
    town: "Gröden",
    region: "Südtirol",
    country: "ITA",
    length: 3446.,
    start: 2249,
    finish: 1410,
    splits: [1060., 2140.],
    gates: crate::race::SASLONG_GATES,
    sections: &[
        (0., "Ciampinoi"),
        (360., "Spinel"),
        (786., "Saut dl Moro"),
        (1000., "Sochers"),
        (1260., "Erste Mauer"),
        (1460., "Zweite Mauer"),
        (1660., "Kamelbuckel"),
        (1960., "Ciaslat-Einfahrt"),
        (2150., "Ciaslat"),
        (2760., "Nucia-Kurve"),
        (3030., "Tunnelsprung"),
        (3220., "Zielschuss"),
        (3385., "Ruacia"),
    ],
    // Die erste und dritte Welle der Kamelbuckel gehören zur Anfahrt und Landung.
    ramps: &[
        (891., 1.43, 18.),
        (1498., 1.13, 18.),
        (1773., 0.76, 16.),
        (1820., 2.32, 19.),
        (1862., 0.78, 19.),
        (3128., 1.56, 20.),
    ],
    lips: [884., 1491., 1812., 3120.],
    turns: &[
        248., 316., 1214., 1578., 2068., 2314., 2427., 2482., 2584., 2760., 2904., 3054., 3331.,
    ],
    huts: &[
        (184., 1.),
        (574., -1.),
        (1078., 1.),
        (1130., -1.),
        (1625., 1.),
        (1970., -1.),
        (2305., 1.),
        (2660., -1.),
        (2928., 1.),
        (2990., -1.),
        (3224., 1.),
        (3482., -1.),
        (3490., 1.),
    ],
    lifts: &[
        (365., -0.42),
        (1115., 0.04),
        (1290., 0.38),
        (2030., -0.45),
        (2835., 0.33),
        (3210., 0.11),
    ],
    highlights: "Kamelbuckel   /   Ciaslat   /   Tunnelsprung",
    preview: 1754.,
    menu: 1712.,
};

const STELVIO: CourseInfo = CourseInfo {
    name: "Stelvio",
    town: "Bormio",
    region: "Lombardei",
    country: "ITA",
    length: 3250.,
    start: 2255,
    finish: 1245,
    splits: [1085., 2265.],
    gates: crate::race::STELVIO_GATES,
    sections: &[
        (0., "Praimont"),
        (176., "La Rocca"),
        (324., "Canalino Sertorelli"),
        (674., "Fontana Lunga"),
        (956., "Ermellini"),
        (1408., "Carcentina"),
        (1850., "Ciuk"),
        (1975., "San Pietro"),
        (2095., "Muro di San Pietro"),
        (2268., "Piana di San Pietro"),
        (2450., "Curvone"),
        (2620., "Muro Finale"),
        (2895., "Feleit"),
        (3100., "Zielsprung"),
        (3185., "Stadio Stelvio"),
    ],
    ramps: &[
        (235., 1.33, 17.),
        (1153., 1.67, 18.),
        (2058., 1.23, 21.),
        (3140., 1.34, 19.),
    ],
    lips: [228., 1146., 2050., 3132.],
    turns: &[
        76., 214., 315., 716., 982., 1310., 1528., 1640., 1756., 1987., 2482., 2657., 2781., 2900.,
        3010.,
    ],
    huts: &[
        (286., -1.),
        (625., 1.),
        (869., -1.),
        (1114., 1.),
        (1396., 1.),
        (1816., -1.),
        (1892., 1.),
        (1950., -1.),
        (2337., 1.),
        (2492., -1.),
        (2822., 1.),
        (3089., -1.),
        (3282., -1.),
        (3287., 1.),
    ],
    lifts: &[(405., 0.22), (1252., 0.23), (1830., 0.30), (2385., -0.18)],
    highlights: "La Rocca   /   Carcentina   /   San Pietro",
    preview: 3250.,
    menu: 3191.,
};

const KANDAHAR: CourseInfo = CourseInfo {
    name: "Kandahar",
    town: "Garmisch",
    region: "Bayern",
    country: "GER",
    length: 3330.,
    start: 1690,
    finish: 770,
    splits: [1090., 2200.],
    gates: crate::race::KANDAHAR_GATES,
    sections: &[
        (0., "Kreuzjoch"),
        (165., "Seele"),
        (485., "Tröglhang"),
        (735., "Olympia-Kurve"),
        (943., "Panoramasprung"),
        (1060., "Stegerwald"),
        (1390., "Alte Quelle"),
        (1640., "Bödele"),
        (1940., "Eishang"),
        (2110., "Seilbahnsprung"),
        (2275., "Kramersprung"),
        (2390., "Padöls"),
        (2640., "Auf der Mauer"),
        (2760., "Freier Fall"),
        (3000., "Tauber-Schuss"),
        (3190., "Zielsprung"),
        (3265., "Zielstadion"),
    ],
    ramps: &[
        (988., 1.16, 18.),
        (2144., 2.24, 18.5),
        (2320., 0.92, 16.),
        (3224., 1.07, 17.),
    ],
    lips: [981., 2136., 2314., 3217.],
    turns: &[
        195., 269., 395., 468., 825., 901., 1190., 1356., 1490., 1642., 1701., 1785., 2196., 2295.,
        2500., 2675., 2739., 2970., 3035.,
    ],
    huts: &[
        (163., -1.),
        (364., -1.),
        (728., 1.),
        (950., -1.),
        (1172., 1.),
        (1380., -1.),
        (1550., 1.),
        (1875., 1.),
        (2080., -1.),
        (2303., -1.),
        (2490., 1.),
        (2687., 1.),
        (3017., -1.),
        (3164., 1.),
        (3360., 1.),
        (3363., -1.),
    ],
    lifts: &[(188., 0.13), (705., -0.18), (1209., 0.27), (1838., -0.25)],
    highlights: "Seele   /   Seilbahnsprung   /   Freier Fall",
    preview: 2770.,
    menu: 2717.,
};

const CORVIGLIA: CourseInfo = CourseInfo {
    name: "Corviglia",
    town: "St. Moritz",
    region: "Oberengadin",
    country: "SUI",
    length: 3050.,
    start: 2840,
    finish: 2040,
    splits: [1015., 2045.],
    gates: crate::race::CORVIGLIA_GATES,
    sections: &[
        (0., "Free Fall"),
        (148., "Kompression"),
        (298., "Munt da San Murezzan"),
        (494., "Swing"),
        (655., "Haarnadel"),
        (810., "Lärchenkante"),
        (1018., "Engadiner Traverse"),
        (1340., "Seesprung"),
        (1570., "Corviglia Run"),
        (1900., "Panoramakurve"),
        (2055., "Steilhang"),
        (2210., "Doppel-S"),
        (2470., "Alp Giop"),
        (2640., "Zielschuss"),
        (2890., "Salastrains"),
    ],
    ramps: &[
        (464., 1.24, 15.),
        (865., 1.24, 17.),
        (1408., 2.05, 18.),
        (2701., 1.32, 16.),
    ],
    lips: [458., 859., 1401., 2695.],
    turns: &[
        104., 184., 310., 427., 588., 677., 714., 803., 898., 1175., 1703., 1967., 2181., 2262.,
        2357., 2454., 2561., 2871.,
    ],
    huts: &[
        (393., 1.),
        (733., -1.),
        (990., 1.),
        (1530., -1.),
        (1809., 1.),
        (2085., -1.),
        (2399., 1.),
        (2645., -1.),
        (2893., 1.),
        (3072., -1.),
    ],
    lifts: &[(372., -0.15), (1045., 0.28), (1746., -0.23), (2640., 0.07)],
    highlights: "Free Fall   /   Seesprung   /   Salastrains",
    preview: 1355.,
    menu: 1306.,
};

const NATIONALE: CourseInfo = CourseInfo {
    name: "Nationale",
    town: "Crans-Montana",
    region: "Wallis",
    country: "SUI",
    length: 3600.,
    start: 2514,
    finish: 1560,
    splits: [1160., 2230.],
    gates: crate::race::NATIONALE_GATES,
    sections: &[
        (0., "Bella Lui"),
        (295., "Dévers de Bellalui"),
        (742., "Traverse"),
        (965., "Cassure de Cry d’Er"),
        (1250., "Mur de Cry d’Er"),
        (1370., "Cabane du Chasseur"),
        (1560., "Tunnel des Marmottes"),
        (1790., "Grande Courbe"),
        (2085., "Plat des Houlès"),
        (2290., "Mur des Mélèzes"),
        (2520., "Bosses de la Forêt"),
        (2800., "L’Étoile"),
        (2960., "Saut des 4000"),
        (3180., "Chalet Roger Moore"),
        (3385., "Mur final"),
        (3540., "Les Barzettes"),
    ],
    ramps: &[
        (606., 1.76, 14.7),
        (1098., 2.15, 18.),
        (2339., 1.73, 17.),
        (3029., 1.49, 17.),
    ],
    lips: [600., 1091., 2332., 3022.],
    turns: &[
        165., 327., 473., 788., 940., 1032., 1340., 1530., 1655., 1711., 1832., 1989., 2115.,
        2316., 2409., 2745., 2878., 2950., 3126., 3219., 3380., 3432., 3523.,
    ],
    huts: &[
        (211., -1.),
        (664., 1.),
        (902., 1.),
        (1220., -1.),
        (1394., 1.),
        (1828., -1.),
        (1961., 1.),
        (2170., -1.),
        (2481., 1.),
        (2765., -1.),
        (2830., 1.),
        (3164., 1.),
        (3252., -1.),
        (3432., 1.),
        (3615., -1.),
    ],
    lifts: &[(553., 0.38)],
    highlights: "Bella Lui   /   Cry d’Er   /   Mur des Mélèzes",
    preview: 2305.,
    menu: 2260.,
};

#[test]
fn downhill_marks_match_the_four_major_jumps() {
    for track in ALL {
        track.during(|| {
            let marks = jump_marks();
            for (lip, mark) in lips().into_iter().zip(marks) {
                assert!((lip..lip + 12.).contains(&mark), "{track:?}: {mark} m");
                assert!(
                    info().ramps.iter().any(|r| (r.0 - mark).abs() <= 3.),
                    "{track:?}: {mark} m"
                );
            }
            assert!(marks.windows(2).all(|p| p[1] - p[0] > 80.), "{track:?}");
            assert!(marks[3] + 51. < length(), "{track:?}");
        });
    }
}
