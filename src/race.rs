//! Die Simulation läuft für jede Fahrt mit derselben Schrittweite.
//! s und x sind Längs- und Querkoordinate der Piste, alle Maße in SI.

pub(crate) mod piste;
pub(crate) mod streif;
pub(crate) mod surface;

pub const STEP: f32 = 1.0 / 120.0;
pub use crate::course::{
    corviglia, gates, kandahar, length, lips, nationale, saslong, splits, stelvio, wengen,
};
use crate::sport::ski;
pub use crate::streif::frame;
pub(crate) const GRAVITY: f32 = 9.81;
const PENALTY: f32 = 2.0;

#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub s: f32,
    pub x: f32,
    pub half: f32,
}

const fn gate(s: f32, x: f32, half: f32) -> Gate {
    Gate { s, x, half }
}

pub const NATIONALE_GATES: &[Gate] = &[
    gate(66., 0., 6.7),
    gate(145., 1.3, 5.1),
    gate(244., -2.4, 4.2),
    gate(333., 2.4, 4.2),
    gate(429., -2.8, 4.2),
    gate(526., 2.9, 4.2),
    gate(591., 1.2, 4.2),
    gate(674., -1.7, 4.2),
    gate(774., 3.2, 4.2),
    gate(875., -3.3, 4.2),
    gate(957., 1.7, 4.2),
    gate(1035., 1.4, 4.2),
    gate(1084., -1.1, 4.2),
    gate(1178., -0.4, 4.2),
    gate(1282., 3.4, 4.2),
    gate(1379., -3.2, 4.2),
    gate(1482., 2.7, 4.2),
    gate(1579., -3.1, 4.2),
    gate(1670., 1.6, 4.2),
    gate(1767., -2.7, 4.2),
    gate(1867., 3.4, 4.2),
    gate(1969., -2.2, 4.2),
    gate(2057., 1.5, 4.2),
    gate(2156., 3.1, 4.2),
    gate(2257., -2.6, 4.2),
    gate(2320., -0.8, 4.2),
    gate(2420., 1.1, 4.2),
    gate(2521., -2.5, 4.2),
    gate(2623., 3.1, 4.2),
    gate(2721., -3.1, 4.2),
    gate(2822., 2.4, 4.2),
    gate(2916., -2.6, 4.2),
    gate(3010., 0.7, 4.2),
    gate(3106., 1.3, 4.2),
    gate(3203., -2.5, 4.2),
    gate(3308., 3.3, 4.2),
    gate(3400., 1.1, 4.2),
    gate(3490., -2.4, 4.2),
    gate(3562., 0., 6.),
];
pub const CORVIGLIA_GATES: &[Gate] = &[
    gate(57., 0.0, 6.8),
    gate(124., 0.5, 5.4),
    gate(200., 1.9, 4.2),
    gate(273., -2.5, 4.2),
    gate(346., -2.8, 4.2),
    gate(419., 1.6, 4.2),
    gate(494., 1.8, 4.2),
    gate(562., -2.4, 4.2),
    gate(626., 2.1, 4.2),
    gate(690., -1.7, 4.2),
    gate(757., -1.6, 4.2),
    gate(822., 2.4, 4.2),
    gate(898., 2.6, 4.2),
    gate(982., -2.8, 4.2),
    gate(1058., 3.2, 4.2),
    gate(1144., -3.6, 4.2),
    gate(1231., 3.4, 4.2),
    gate(1314., -2.4, 4.2),
    gate(1380., -1.3, 4.2),
    gate(1477., -1.2, 4.2),
    gate(1556., 3.2, 4.2),
    gate(1642., -3.5, 4.2),
    gate(1712., 1.3, 4.2),
    gate(1788., 3.4, 4.2),
    gate(1874., -3.4, 4.2),
    gate(1945., -2.4, 4.2),
    gate(2021., 2.6, 4.2),
    gate(2099., -3.1, 4.2),
    gate(2181., 2.4, 4.2),
    gate(2252., 1.2, 4.2),
    gate(2321., -1.4, 4.2),
    gate(2400., 2.7, 4.2),
    gate(2478., -3.2, 4.2),
    gate(2560., 3.4, 4.2),
    gate(2656., -1.1, 4.2),
    gate(2746., -1.1, 4.2),
    gate(2827., 3.2, 4.2),
    gate(2916., -2.8, 4.2),
    gate(3013., 0.0, 6.0),
];
pub const STREIF_GATES: &[Gate] = &[
    gate(69., 0., 6.4),
    gate(131., -3., 4.7),
    gate(234., -3.1, 4.6),
    gate(319., -2., 4.3),
    gate(400., 3.2, 4.3),
    gate(444., 2.8, 3.8),
    gate(497., -3., 3.8),
    gate(579., 2.8, 4.1),
    gate(648., 2., 4.2),
    gate(735., 0., 4.7),
    gate(849., 0., 4.5),
    gate(973., -3.6, 4.2),
    gate(1105., -3., 4.2),
    gate(1195., 3.8, 4.1),
    gate(1280., 2.7, 4.2),
    gate(1409., -4.1, 4.1),
    gate(1508., 2.8, 4.),
    gate(1591., 1.4, 4.4),
    gate(1691., 3., 4.3),
    gate(1775., -4., 4.),
    gate(1853., -3.6, 4.2),
    gate(1934., 2.7, 4.),
    gate(2009., 3., 4.2),
    gate(2110., -2., 4.5),
    gate(2225., 4., 4.),
    gate(2303., -3.8, 3.8),
    gate(2360., -4., 3.9),
    gate(2418., -2., 4.),
    gate(2496., 3.1, 4.3),
    gate(2573., -3.3, 3.8),
    gate(2658., -3.1, 3.9),
    gate(2734., -2., 4.),
    gate(2814., 3.3, 4.2),
    gate(2919., 2.8, 4.5),
    gate(3011., -1., 5.),
    gate(3150., 0., 5.8),
];
pub const STREIF_SECTIONS: &[(f32, &str)] = &[
    (0., "Startschuss"),
    (145., "Mausefalle"),
    (224., "Kompression"),
    (332., "Karussell"),
    (458., "Steilhang"),
    (690., "Brückenschuss"),
    (892., "Gschöss"),
    (1250., "Alte Schneise"),
    (1560., "Seidlalmsprung"),
    (1680., "Seidlalmkurve"),
    (2040., "Lärchenschuss"),
    (2220., "Oberhausberg"),
    (2470., "Hausbergkante"),
    (2570., "Hausbergkompression"),
    (2640., "Traverse"),
    (2800., "Zielschuss"),
    (2930., "Zielkompression"),
    (3010., "Zielsprung"),
    (3100., "Zielhang"),
];
pub const WENGEN_GATES: &[Gate] = &[
    gate(69., 0.0, 6.40),
    gate(139., 2.4, 4.35),
    gate(204., -2.8, 4.35),
    gate(275., -3.3, 4.35),
    gate(331., 2.1, 4.00),
    gate(404., 2.6, 4.35),
    gate(493., -2.7, 4.35),
    gate(572., 3.8, 4.35),
    gate(680., 3.1, 4.35),
    gate(786., -3.7, 4.35),
    gate(911., 3.2, 4.35),
    gate(1011., -3.9, 4.35),
    gate(1105., -3.3, 4.35),
    gate(1202., 3.6, 4.35),
    gate(1290., -3.1, 4.35),
    gate(1381., 3.2, 4.35),
    gate(1473., 0.0, 4.40),
    gate(1544., 0.0, 4.00),
    gate(1644., 2.3, 4.35),
    gate(1717., -2.3, 4.35),
    gate(1799., 2.9, 4.35),
    gate(1877., -2.8, 4.35),
    gate(1962., 1.8, 3.90),
    gate(2038., -1.7, 3.80),
    gate(2107., 1.6, 3.70),
    gate(2162., -1.6, 3.70),
    gate(2220., 1.3, 3.90),
    gate(2305., 0.0, 4.30),
    gate(2432., 1.8, 4.35),
    gate(2539., -3.6, 4.35),
    gate(2640., 3.4, 4.35),
    gate(2752., -3.5, 4.35),
    gate(2860., 3.1, 4.35),
    gate(2969., -3.3, 4.35),
    gate(3103., 2.0, 4.35),
    gate(3244., -2.6, 4.35),
    gate(3374., 2.1, 4.35),
    gate(3480., -3.4, 4.35),
    gate(3601., 3.4, 4.35),
    gate(3718., -2.9, 4.35),
    gate(3851., 2.9, 4.35),
    gate(3937., -3.8, 4.35),
    gate(4010., 2.9, 4.35),
    gate(4105., -3.3, 3.90),
    gate(4194., 3.2, 3.90),
    gate(4267., -3.2, 4.10),
    gate(4351., 2.4, 4.35),
    gate(4446., 0.0, 5.70),
];
pub const SASLONG_GATES: &[Gate] = &[
    gate(70., 0.0, 6.40),
    gate(146., 2.7, 4.22),
    gate(210., -2.8, 4.22),
    gate(281., -3.3, 4.22),
    gate(353., 2.5, 4.22),
    gate(433., -3.2, 4.22),
    gate(499., 2.9, 4.22),
    gate(580., 3.8, 4.22),
    gate(676., -3.7, 4.22),
    gate(787., 2.9, 4.22),
    gate(865., 0.6, 4.22),
    gate(950., 0.3, 4.22),
    gate(1040., 3.6, 4.22),
    gate(1136., -3.7, 4.22),
    gate(1226., 3.3, 4.22),
    gate(1307., 3.7, 4.22),
    gate(1395., -3.8, 4.22),
    gate(1475., -0.8, 4.22),
    gate(1547., 1.3, 4.22),
    gate(1620., 2.3, 4.22),
    gate(1715., -3.8, 4.22),
    gate(1793., 0.1, 4.22),
    gate(1914., 0.0, 4.22),
    gate(1986., 2.6, 4.22),
    gate(2074., -2.8, 4.22),
    gate(2158., 3.6, 4.22),
    gate(2236., -3.6, 3.85),
    gate(2304., -2.8, 3.85),
    gate(2371., 3.6, 3.85),
    gate(2440., -3.8, 3.85),
    gate(2503., 2.7, 3.85),
    gate(2573., 3.3, 3.85),
    gate(2640., -3.7, 3.85),
    gate(2707., -2.4, 3.85),
    gate(2787., 2.1, 3.85),
    gate(2860., 2.8, 3.85),
    gate(2936., -2.1, 3.85),
    gate(3018., 2.7, 4.22),
    gate(3100., 0.0, 4.22),
    gate(3208., 0.2, 4.22),
    gate(3301., -3.2, 4.22),
    gate(3374., 2.7, 4.22),
    gate(3426., 0.0, 5.90),
];
pub const STELVIO_GATES: &[Gate] = &[
    gate(70., 0.0, 6.45),
    gate(136., 2.4, 4.15),
    gate(204., -1.7, 4.15),
    gate(278., -1.1, 4.15),
    gate(331., 1.9, 4.15),
    gate(402., 2.4, 4.15),
    gate(473., -3.3, 4.15),
    gate(552., 3.8, 4.15),
    gate(641., 2.5, 4.15),
    gate(712., -2.5, 4.15),
    gate(794., -3.6, 4.15),
    gate(877., 3.4, 4.15),
    gate(953., 2.4, 4.15),
    gate(1006., 2.3, 4.15),
    gate(1071., -3.8, 4.15),
    gate(1135., 0.3, 4.15),
    gate(1220., 1.8, 4.15),
    gate(1303., -3.2, 4.15),
    gate(1373., -2.7, 4.15),
    gate(1445., 3.2, 3.85),
    gate(1510., 2.7, 3.85),
    gate(1580., -3.4, 3.85),
    gate(1640., 2.6, 3.85),
    gate(1702., -3.3, 3.85),
    gate(1768., 2.7, 3.85),
    gate(1841., 3.7, 4.15),
    gate(1924., -3.6, 4.15),
    gate(2001., 0.5, 4.15),
    gate(2140., 0.6, 4.15),
    gate(2220., -2.4, 4.15),
    gate(2314., 3.8, 4.15),
    gate(2391., 1.6, 4.15),
    gate(2465., -3.4, 4.15),
    gate(2536., -2.3, 4.15),
    gate(2622., 3.5, 4.15),
    gate(2693., -3.6, 3.85),
    gate(2767., 2.8, 3.85),
    gate(2838., -2.9, 3.85),
    gate(2908., 3.3, 4.15),
    gate(2978., -2.9, 4.15),
    gate(3052., 3.5, 4.15),
    gate(3120., 0.3, 4.15),
    gate(3212., 0.0, 5.90),
];
pub const KANDAHAR_GATES: &[Gate] = &[
    gate(69., 0.0, 6.55),
    gate(142., -2.5, 4.15),
    gate(210., 1.9, 4.15),
    gate(272., 2.1, 4.15),
    gate(331., -2.7, 4.15),
    gate(399., -2.3, 4.15),
    gate(470., -1.7, 4.15),
    gate(537., 3.8, 4.15),
    gate(624., -3.6, 4.15),
    gate(710., 2.9, 4.15),
    gate(785., 1.6, 4.15),
    gate(856., -2.7, 4.15),
    gate(926., 2.6, 4.15),
    gate(974., 0.0, 4.15),
    gate(1064., 1.1, 4.15),
    gate(1142., -3.3, 3.90),
    gate(1206., 2.9, 3.90),
    gate(1269., -3.1, 3.90),
    gate(1337., 3.4, 3.90),
    gate(1412., -3.6, 3.90),
    gate(1490., 2.3, 3.90),
    gate(1572., 2.6, 3.90),
    gate(1644., -3.3, 3.90),
    gate(1710., -2.1, 3.90),
    gate(1780., 3.5, 3.90),
    gate(1846., 2.3, 3.90),
    gate(1916., -2.9, 3.90),
    gate(1984., 3.1, 3.90),
    gate(2050., -3.3, 4.15),
    gate(2120., 0.2, 4.15),
    gate(2224., 0.8, 4.15),
    gate(2299., 0.7, 4.15),
    gate(2380., 1.3, 4.15),
    gate(2458., 3.3, 4.15),
    gate(2537., -3.1, 4.15),
    gate(2614., 3.3, 4.15),
    gate(2688., -2.8, 4.15),
    gate(2751., -0.5, 4.15),
    gate(2858., 0.4, 4.15),
    gate(2936., 1.9, 4.15),
    gate(3014., -2.3, 4.15),
    gate(3084., 3.5, 4.15),
    gate(3153., -3.5, 4.15),
    gate(3211., 0.2, 4.15),
    gate(3299., 0.0, 6.00),
];
pub fn section(s: f32) -> &'static str {
    if crate::course::slalom() {
        if let Some(name) = crate::slalom::combination(s) {
            return name;
        }
    }
    let sections = crate::course::info().sections;
    sections[sections.partition_point(|p| p.0 <= s).saturating_sub(1)].1
}

pub(crate) fn blend(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub(crate) fn zone(s: f32, a: f32, b: f32, soft: f32) -> f32 {
    blend(a - soft, a, s) * (1. - blend(b, b + soft, s))
}
// Die festgefahrene Spur folgt der Linie durch die Tormitten. Der Schnee-Shader
// bekommt dieselbe Querposition je Rennmeter wie die Simulation.
pub fn racing_line(s: f32) -> f32 {
    if crate::course::slalom() {
        return crate::slalom::line(s);
    }
    let gates = gates();
    let idx = gates.partition_point(|g| g.s < s);
    let (a, x) = if idx == 0 {
        (0., 0.)
    } else {
        (gates[idx - 1].s, gates[idx - 1].x)
    };
    let (b, y) = gates.get(idx).map_or((length(), 0.), |g| (g.s, g.x));
    x + (y - x) * blend(a, b, s)
}
pub fn ice(s: f32) -> f32 {
    let w = crate::weather::active().weather.at(s);
    let patch = base_ice(s) * (1. - w.fresh) * (1. - 0.68 * w.sun);
    patch + (1. - patch) * w.frost
}
pub fn base_ice(s: f32) -> f32 {
    if let Some(t) = crate::tour::active() {
        return t.on_ice(s);
    }
    if nationale() {
        return (0.53 * zone(s, 380., 565., 54.))
            .max(0.82 * zone(s, 1195., 1410., 62.))
            .max(zone(s, 2488., 2680., 73.))
            .max(0.56 * zone(s, 3410., 3510., 30.));
    }
    if corviglia() {
        return (0.48 * zone(s, 55., 158., 34.))
            .max(zone(s, 1080., 1265., 45.))
            .max(0.71 * zone(s, 2030., 2175., 39.));
    }
    if kandahar() {
        return (0.53 * zone(s, 490., 699., 49.))
            .max(zone(s, 1908., 2158., 66.))
            .max(0.69 * zone(s, 2600., 2728., 35.));
    }
    if stelvio() {
        return (0.55 * zone(s, 678., 817., 35.))
            .max(zone(s, 1504., 1770., 65.))
            .max(0.64 * zone(s, 2710., 2930., 55.));
    }
    if saslong() {
        return (0.84 * zone(s, 1340., 1540., 42.))
            .max(0.52 * zone(s, 2310., 2550., 65.))
            .max(zone(s, 2840., 2950., 45.));
    }
    if wengen() {
        return (0.72 * zone(s, 1730., 1880., 28.)).max(zone(s, 4060., 4230., 44.));
    }
    // Neben den langen Eisplatten auf Steilhang und Traverse gibt es kurze
    // blank gefahrene Stellen. Belag, Seitenführung und Klang teilen die Werte.
    zone(s, 494., 614., 32.)
        .max(0.64 * zone(s, 744., 762., 9.))
        .max(0.47 * zone(s, 1341., 1362., 11.))
        .max(0.58 * zone(s, 2078., 2095., 10.))
        .max(0.82 * zone(s, 2635., 2765., 38.))
        .max(0.52 * zone(s, 2916., 2936., 12.))
}
pub fn half_width(s: f32) -> f32 {
    if let Some(t) = crate::tour::active() {
        return t.width(s);
    }
    if nationale() {
        return 12.75 + 1.2 * zone(s, -95., 135., 54.)
            - 2.45 * zone(s, 720., 1000., 69.)
            - 1.98 * zone(s, 1550., 1820., 54.)
            - 3.25 * zone(s, 2370., 2810., 75.)
            - 2.38 * zone(s, 2980., 3290., 68.)
            - 1.52 * zone(s, 3338., 3460., 44.)
            + 2.45 * blend(3480., 3590., s);
    }
    if corviglia() {
        return 12.45 + 1.15 * zone(s, -95., 98., 38.)
            - 2.42 * zone(s, 475., 825., 52.)
            - 2.7 * zone(s, 1050., 1320., 60.)
            - 2.95 * zone(s, 1692., 1970., 71.)
            - 2.36 * zone(s, 2180., 2470., 63.)
            + 2.35 * blend(2890., 3020., s);
    }
    if kandahar() {
        return 12.25 + 1.25 * zone(s, -90., 65., 48.)
            - 2.95 * zone(s, 220., 493., 55.)
            - 1.6 * zone(s, 756., 940., 61.)
            - 3.32 * zone(s, 1100., 1420., 78.)
            - 2.24 * zone(s, 1610., 2040., 55.)
            - 2.88 * zone(s, 2455., 2750., 55.)
            - 1.85 * zone(s, 2800., 3000., 48.)
            + 2.55 * blend(3190., 3300., s);
    }
    if stelvio() {
        return 11.85 + 1.65 * zone(s, -90., 75., 40.)
            - 2.85 * zone(s, 345., 675., 45.)
            - 2.45 * zone(s, 836., 1041., 56.)
            - 3.75 * zone(s, 1460., 1775., 68.)
            - 1.6 * zone(s, 2370., 2570., 40.)
            - 2.45 * zone(s, 2720., 3015., 72.)
            + 2.55 * blend(3090., 3210., s);
    }
    if saslong() {
        return 12.35 + 1.15 * zone(s, -90., 90., 40.)
            - 2.6 * zone(s, 223., 488., 54.)
            - 1.6 * zone(s, 1330., 1520., 65.)
            - 2.45 * zone(s, 2040., 2720., 70.)
            - 3.25 * zone(s, 2795., 3010., 64.)
            + 2.25 * blend(3190., 3380., s);
    }
    if wengen() {
        return 12.6 + 1.4 * zone(s, -80., 86., 52.)
            - 2.4 * zone(s, 298., 395., 42.)
            - 5.3 * zone(s, 1450., 1540., 55.)
            - 2.4 * zone(s, 1610., 1855., 48.)
            - 5.6 * zone(s, 1920., 2250., 58.)
            - 6.1 * zone(s, 2320., 2410., 54.)
            - 2.9 * zone(s, 4090., 4330., 47.)
            + 2.2 * blend(4350., 4450., s);
    }
    11.6 + 1.6 * zone(s, -50., 85., 60.)
        - 1.9 * zone(s, 135., 235., 44.)
        - 1.6 * zone(s, 336., 647., 53.)
        - 4.3 * zone(s, 725., 839., 48.)
        - 1.6 * zone(s, 1720., 2020., 60.)
        - 2.0 * zone(s, 2290., 2610., 52.)
        - 2.2 * zone(s, 2660., 2750., 44.)
        - 0.90 * zone(s, 2694., 2748., 48.)
        + 2.6 * blend(2830., 3070., s)
        - 3.85 * zone(s, 2990., 3055., 72.)
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Input {
    pub steer: f32,
    pub tuck: bool,
    pub brake: bool,
    pub press: bool,
    pub ease: bool,
    // Die Tastatur hat drei Radien. Die KI gibt den Kantendruck stufenlos vor.
    pub downhill_keys: bool,
    // Reine Kantensteuerung in der Abfahrtshocke, unabhängig vom Essig-Modus.
    pub glide_edge: bool,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rider {
    pub kit: crate::kit::Kit,
    // Vorzeichen = Drehrichtung, Betrag = verbleibende Schritte bis zur Weiterfahrt.
    pub fall: i16,
    pub s: f32,
    pub x: f32,
    pub speed: f32,
    pub top_speed: f32,
    pub vx: f32,
    pub lean: f32,
    pub tuck: f32,
    pub brake: f32,
    pub air: f32,
    pub vy: f32,
    pub time: f32,
    pub penalty: f32,
    pub impact: f32,
    pub(crate) landing: streif::Landing,
    pub(crate) rebound: crate::slalom::Rebound,
    pub(crate) contact: piste::Contact,
    // Abfahrt: Phase des Kantendrückens in Sekunden. Slalom: Stärke des Anschiebens.
    pub shift: f32,
    pub next_gate: usize,
    pub missed: u32,
    // Nur die laufende Simulation braucht die Durchtritte am aktuellen Tor.
    // Beim Geist stehen die Torfehler bereits fest.
    pub(crate) tips_inside: [Option<bool>; 2],
}

pub const FALL_STEPS: i16 = 288;

#[derive(Clone, Copy, Debug, Default)]
pub struct SkiGateContact {
    pub strength: f32,
    pub lower: f32,
    pub lateral: f32,
    pub height: f32,
}

// Einsatz, Dauer und Spitzenbeschleunigung der drei Schübe. Beim ersten
// liegt die Kraft schon vor dem höchsten Punkt an. Der Fahrer trägt den
// Schwung dann über die Kante bis zum Aufsetzen beider Ski.
pub const SKI_PUSHES: [(f32, f32, f32); 3] =
    [(0., 0.18, 36.), (0.80, 0.22, 3.8), (1.46, 0.16, 2.7)];
pub const SKI_TOUCHDOWN: f32 = 0.43;
fn launch_force(r: &Rider) -> f32 {
    if r.time >= 1.62 {
        return 0.;
    }
    if !ski() {
        // Auf der ebenen Startfläche gibt der Abzug an beiden Griffen
        // der Rodel den ersten Schwung.
        let t = (r.time / 0.46).clamp(0., 1.);
        return 15.0 * (std::f32::consts::PI * t).sin().max(0.) * (1. - r.brake);
    }
    SKI_PUSHES
        .iter()
        .map(|&(start, duration, force)| {
            let t = (r.time - start) / duration;
            if (0. ..1.).contains(&t) {
                force * (std::f32::consts::PI * t).sin()
            } else {
                0.
            }
        })
        .sum::<f32>()
        * (1. - r.brake)
}

// Am Boden können die Beine der Kuppe folgen. Nach dem Abheben gibt es
// keine Korrektur mehr, auch wenn die Piste darunter steiler wird.
fn crest_absorption(
    s: f32,
    speed: f32,
    f: crate::streif::Frame,
    fall: f32,
    flex: f32,
    press: f32,
) -> f32 {
    if !streif::active_ski() {
        return press;
    }
    let track = crate::course::active();
    let ramps = track.info().ramps;
    let mut bend = press;
    // Das Rampenprofil hat am Scheitel die Krümmung 6 * rise / extent².
    // Ohne Drücken geben die Knie um ein Drittel der Beschleunigung nach.
    for &(crest, rise, extent) in ramps {
        if (crest - extent..crest).contains(&s) {
            bend = bend.max(2. * rise * (speed / extent).powi(2));
            break;
        }
    }
    if fall <= GRAVITY + bend {
        return bend;
    }

    // Nur an einer möglichen Absprungkante die Bodenfreiheit nach einer
    // Sekunde freiem Flug schätzen. Das erfasst auch unmarkierte Kuppen.
    let clearance = f.p.y - frame(s + speed).p.y + f.drop * speed - 0.5 * GRAVITY;
    let mut follow = blend(2.5, 4.6, clearance + 0.4 * flex);
    if track == crate::course::Track::Streif {
        let on_ramp = |(crest, _, extent): (f32, f32, f32)| (s - crest).abs() <= extent;
        if on_ramp(ramps[0]) {
            // Die Mausefalle behält ihren langen, abgestimmten Flug.
            return bend;
        }
        if on_ramp(ramps[1]) {
            // Seidlalm: Gegenanstieg vor dem Abbruch, dann sofort die Kurve.
            follow = blend(0., 1. - 0.65 * flex, clearance);
        }
    }
    bend.max(fall * follow)
}

// Im Slalom steht pro Seite nur eine Kippstange, ohne Fahnentuch.
pub fn gate_offsets() -> &'static [f32] {
    if crate::course::slalom() {
        &[0.]
    } else {
        &[0., 1.42]
    }
}

// Fahrer, Schispitzen und Spuren verwenden dieselbe Schistellung.
pub(crate) struct SkiStance {
    pub jump: f32,
    pub brake: f32,
    pub tuck: f32,
    pub lean: f32,
    pub half_width: f32,
}

impl SkiStance {
    pub fn new(r: &Rider) -> Self {
        let jump = (r.air * 1.65).clamp(0., 1.).min(r.flight_weight());
        let brake = r.brake.clamp(0., 1.);
        let tuck = if crate::course::slalom() {
            0.
        } else {
            r.tuck.max(r.flex()).clamp(0., 1.) * (1. - brake)
        };
        let lean = r.lean.clamp(-1., 1.) * (1. - 0.65 * jump);
        let half_width = 0.168 + 0.047 * brake + 0.042 * lean.abs() - 0.043 * tuck;
        Self {
            jump,
            brake,
            tuck,
            lean,
            half_width,
        }
    }
}

// Halbe Schibreite und Stangenfuß, für Kontakt und Torwertung in Metern.
const SKI_POLE_CONTACT: f32 = 0.076;

/// Gemeinsamer Kontakt für Fahrphysik und bewegliche Torstangen.
/// side bezeichnet die linke (-1) oder rechte (+1) Stange.
/// Für die Außenstange wird gate.half um 1.42 m vergrößert.
pub fn ski_gate_contact(r: &Rider, gate: &Gate, side: f32) -> SkiGateContact {
    if !ski() || r.out() {
        return SkiGateContact::default();
    }
    let x = r.x + (gate.s - r.s) * r.vx / r.speed.max(5.);
    let pole = gate.x + side * gate.half;
    let SkiStance {
        lean,
        tuck,
        half_width,
        ..
    } = SkiStance::new(r);
    let slalom = crate::course::slalom();
    let turn = if slalom {
        crate::slalom::turn(r)
    } else {
        Default::default()
    };
    let shoulder = x + if slalom {
        0.84 * turn.lean
    } else {
        0.57 * lean
    };
    let height = if slalom {
        let p = crate::slalom::pressure(r);
        r.air + 1.27
            - 0.53 * turn.lean.powi(2)
            - 0.25 * r.tuck * (1. - turn.lean.abs())
            - 0.10 * p.compression.max(0.)
            - 0.025 * p.setback
    } else {
        r.air + 1.12 - 0.32 * tuck - 0.16 * lean.abs()
    };
    let reach = if slalom { 0.54 } else { 0.34 - 0.08 * tuck };
    let glove = if side * lean > 0. { turn.block } else { 0. };
    let upper = (1. - (pole - shoulder).abs() / reach)
        .clamp(0., 1.)
        .max(glove)
        * (1. - blend(2.12, 2.28, height));
    let distance = if r.tips_inside == [Some(true); 2] && !crate::slalom::closed(gate) {
        // Nach der gültigen Einfahrt drückt die Stange von außen gegen den Schi.
        // Auch beim Querstellen kann sie nicht mehr zwischen die Schi gelangen.
        (side * (pole - x) - half_width).max(0.)
    } else {
        ((pole - x).abs() - half_width).abs()
    };
    let lower =
        (1. - blend(0.055, SKI_POLE_CONTACT, distance)) * (1. - blend(2.08, 2.24, r.air + 0.22));
    SkiGateContact {
        strength: upper.max(lower),
        lower,
        lateral: shoulder - pole,
        height: if lower > upper { r.air + 0.22 } else { height },
    }
}

impl Rider {
    /// Last relativ zur ruhigen Geradeausfahrt auf demselben Gefälle.
    /// Die Änderung des Neigungswinkels pro Meter liefert die Krümmung
    /// des Längsprofils. Darauf wirkt v², auch abseits markierter Sprünge.
    pub fn streif_load(&self) -> f32 {
        if self.air > 0. {
            return 0.;
        }
        if crate::course::active() != crate::course::Track::Streif && !streif::active_ski() {
            return 1.;
        }
        // Im Haus nur die Auflagefläche messen. Erst beim Ausfahren
        // das längere Mittelungsfenster der Abfahrt einblenden.
        let radius = if self.s < 4. && ski() {
            let edge = crate::start::SKI_EDGE;
            edge + (2. - edge) * blend(0., 4., self.s)
        } else {
            1. + blend(1.5, 4., self.s)
        };
        let before = frame(self.s - radius).grade.atan();
        let after = frame(self.s + radius).grade.atan();
        let normal = 1. + self.speed.powi(2) * (after - before) / (2. * radius * GRAVITY);
        (normal.max(0.) + 1.7 * self.impact).min(3.5)
    }

    pub fn racing_yaw(&self) -> f32 {
        let yaw = -(self.vx / self.speed.max(5.)).atan().clamp(-0.88, 0.88);
        if streif::active_ski() {
            let slip = self.ski_feedback().skid;
            // Beim reinen Bremsschwung nach rechts querstellen. Beim gemeinsamen
            // Druck auf S und A/D übernimmt von Anfang an die gewählte Seite.
            let brake = self.brake * (1. - blend(0., 0.46, self.lean.abs() / self.brake.max(0.01)));
            yaw - 0.102 * self.lean - 0.695 * slip - 0.57 * brake
        } else if ski() {
            let drift =
                yaw - 0.12 * self.lean - self.brake * (0.62 + 1.55 * self.lean).clamp(-0.88, 0.88);
            if crate::course::slalom() {
                // In kurzen Radien lässt leichtes Anbremsen die Spitzen auf
                // der gewählten Seite. Erst beim Querstellen drehen sie aus.
                let carve = yaw - (0.10 + 0.40 * self.brake) * self.lean;
                carve + (drift - carve) * blend(0.38, 0.90, self.brake * self.lean.abs())
            } else {
                drift
            }
        } else {
            yaw
        }
    }

    // Die Schi vor dem Kontakt parallel zur Landefläche stellen.
    // Der Übergang beginnt bei hoher Sinkgeschwindigkeit früher.
    // Die ballistische Flugbahn und der Kontaktzeitpunkt bleiben gleich.
    fn flight_weight(&self) -> f32 {
        if self.vy < 0. && streif::active_ski() {
            blend(0., (-0.155 * self.vy).max(0.35), self.air)
        } else {
            1.
        }
    }

    pub fn model_transform(&self, yaw: f32) -> (glam::Vec3, glam::Mat3) {
        use glam::{Mat3, Quat, Vec3};
        let f = frame(self.s);
        let pos = f.at(self.x) + Vec3::Y * (0.003 + self.air);
        let pitch = (f.grade + self.flight_weight() * self.vy / self.speed.max(5.)).atan();
        let roll = (f.bank * pitch.cos()).atan();
        let rot = Mat3::from_quat(
            Quat::from_rotation_y(-f.angle)
                * Quat::from_rotation_x(pitch)
                * Quat::from_rotation_z(roll)
                * Quat::from_rotation_y(yaw),
        );
        (pos, rot)
    }

    fn ski_tips(&self) -> [glam::Vec3; 2] {
        let (pos, rot) = self.model_transform(self.racing_yaw());
        crate::rodel::schi::tips(self).map(|p| pos + rot * p)
    }

    // Jede Spitze schneidet die senkrechte Torebene zu einem eigenen Zeitpunkt.
    // Nur der erste Durchtritt zählt, auch wenn sie beim Drehen wieder zurückschwingt.
    fn check_tips(&mut self, previous: &Rider, gate: &Gate) {
        if self.tips_inside.iter().all(Option::is_some) {
            return;
        }
        let f = frame(gate.s);
        let center = f.at(gate.x);
        let (forward, right) = (f.forward(), f.right());
        let before = previous.ski_tips();
        let now = self.ski_tips();
        for (i, inside) in self.tips_inside.iter_mut().enumerate() {
            if inside.is_some() {
                continue;
            }
            let a = before[i] - center;
            let b = now[i] - center;
            let (start, end) = (a.dot(forward), b.dot(forward));
            let crossing = if start >= 0. {
                // Bei einem Einstieg direkt am Tor gilt die erste bekannte Lage.
                a
            } else if end >= 0. {
                a.lerp(b, -start / (end - start))
            } else {
                continue;
            };
            *inside = Some(crossing.dot(right).abs() <= gate.half);
        }
    }

    pub fn out(&self) -> bool {
        self.fall != 0
    }

    // Das Vorzeichen bleibt auch in der Endlage erhalten. Nur der Neustart setzt es zurück.
    pub fn done(&self) -> bool {
        self.finished() || self.fall.unsigned_abs() == 1
    }
    pub fn fall_progress(&self) -> f32 {
        (FALL_STEPS - self.fall.abs()) as f32 / (FALL_STEPS - 1) as f32
    }
    fn tumble(&mut self, side: f32) {
        self.fall = if side >= 0. { FALL_STEPS } else { -FALL_STEPS };
        self.vx = -side.signum() * (self.vx.abs() * 0.16).clamp(0.5, 2.4);
        self.vy = 0.;
        self.air = 0.;
        self.speed = (self.speed * 0.68).clamp(7., 23.);
        self.impact = 1.;
        self.landing = Default::default();
        self.shift = 0.;
    }
    fn slide_out(&mut self) {
        let (s, x) = (self.s, self.x);
        let v = self.speed;
        let surface = crate::weather::active().weather.at(s);
        let drag = 5.75 + 0.39 * v + 2.7 * surface.fresh - 1.6 * surface.frost;
        // Die Rutschbewegung läuft spätestens mit der letzten Pose aus.
        let remaining = (self.fall.abs() - 1) as f32 * STEP;
        self.speed = (v - STEP * drag.max(v / remaining)).max(0.);
        let ds = STEP * (self.speed + v) * 0.5;
        self.s = (s + ds).min(length());
        // Ab dem Einschlag bewegt sich nur noch das Modell. Die Wertung steht bereits fest.
        let ground = frame(s);
        let side_force =
            GRAVITY * ground.bank + ground.curvature * v * v / (1. + ground.grade.powi(2)).sqrt();
        self.vx -= (1.9 * self.vx + side_force) * STEP;
        let edge = half_width(self.s) - 0.58;
        self.x = (x + self.vx * STEP).clamp(-edge, edge);
        self.lean *= 1. - 4. * STEP;
        self.brake *= 1. - 6. * STEP;
        self.tuck *= 1. - 6. * STEP;
        self.fall -= self.fall.signum();
        if self.done() {
            self.vx = 0.;
            self.speed = 0.;
        }
    }
    pub fn new(x: f32) -> Self {
        Self {
            x,
            ..Self::default()
        }
    }

    pub fn finished(&self) -> bool {
        !self.out() && self.s >= length()
    }

    pub fn standing(&self, other: &Self) -> std::cmp::Ordering {
        match (self.out(), other.out()) {
            (true, true) => std::cmp::Ordering::Equal,
            (true, false) => std::cmp::Ordering::Greater,
            (false, true) => std::cmp::Ordering::Less,
            _ if self.finished() && other.finished() => self.result().total_cmp(&other.result()),
            _ => other.s.total_cmp(&self.s),
        }
    }

    pub fn result(&self) -> f32 {
        self.time + self.penalty
    }

    // Der Hinweis im HUD und die Physik benutzen denselben Vorlauf.
    pub(crate) fn press_window(&self, lip: f32) -> f32 {
        if ski()
            && crate::course::active() == crate::course::Track::Streif
            && lip == lips()[1]
            && self.s >= 1560.
        {
            1.20
        } else {
            0.53
        }
    }

    fn advance_press(&mut self, pressed: bool) {
        let mut next = (self.shift + STEP).min(1.05);
        if ski()
            && crate::course::active() == crate::course::Track::Streif
            && (1560. ..=1610.).contains(&self.s)
        {
            let lip = lips()[1];
            let remaining = lip - self.s;
            if remaining <= self.speed * self.press_window(lip) {
                // Ein früher Tipp bleibt im gebeugten Zustand vorgemerkt.
                // Ein bereits abgelaufener Tastendruck wird nie neu ausgelöst.
                if self.shift <= 0.12 && remaining > self.speed * 0.10 {
                    next = next.min(0.12);
                } else if self.shift < 0.12 {
                    // Kurz vor der Kante schneller in die Knie gehen.
                    next = (next + STEP).min(0.12);
                }
                // Nach einem zu frühen Tipp kann sofort neu gedrückt werden.
                if !pressed && next >= 0.61 {
                    next = 0.;
                }
            }
        }
        self.shift = if next >= 1.05 && !pressed { 0. } else { next };
    }

    // Eine kurze Bewegung pro Tastendruck mit Zeit zum erneuten Aufrichten.
    pub fn flex(&self) -> f32 {
        if crate::course::slalom() {
            0.
        } else {
            zone(self.shift, 0.12, 0.49, 0.12)
        }
    }

    // Nur die Seitenführung wechselt die Stufe. S nimmt sofort den
    // aufrechten Lenkeinschlag, beim Lösen klingt er mit dem Drift ab.
    fn steering_tuck(&self, input: Input) -> f32 {
        if !input.downhill_keys {
            self.tuck
        } else if input.brake {
            0.
        } else {
            1. - self.brake
        }
    }

    pub fn step(&mut self, input: Input) {
        if self.done() {
            return;
        }
        let previous = *self;
        let (s, x) = (self.s, self.x);
        self.impact = (self.impact - 2.8 * STEP).max(0.);
        self.kit = crate::weather::active().tune.kit;
        if self.fall != 0 {
            self.slide_out();
            return;
        }
        // Die schmalen Führungsschienen geben die Kufen beim Ausfahren frei.
        let slalom = crate::course::slalom();
        let edging = if slalom {
            19. - 2. * self.tuck
        } else if ski() {
            11.5 - 2.6 * self.steering_tuck(input)
        } else {
            9.
        };
        let steering_input = input.steer.clamp(-1., 1.) * blend(0.7, 2.85, s);
        self.lean += (steering_input - self.lean) * edging * STEP;
        // Beim Lösen der Bremse richtet sich ein quer rutschender Schi
        // auf griffigem Schnee früher aus als auf Eis.
        let recover = if streif::active_ski() && !input.brake && self.brake > 0.01 {
            10. - (2.1 + 2.3 * ice(s)) * blend(0.12, 0.65, self.lean.abs())
        } else {
            10.
        };
        self.brake += (input.brake as u8 as f32 - self.brake) * recover * STEP;
        let mut push = 0.;
        let mut tuck = (input.tuck && !input.brake) as u8 as f32;
        if slalom {
            let skating = ski()
                && input.press
                && !input.brake
                && self.brake < 0.2
                && input.steer.abs() < 0.2
                && self.lean.abs() < 0.32
                && self.time >= crate::slalom::LAUNCH_END
                && self.air <= 0.
                && self.speed < crate::slalom::SKATE_LIMIT;
            // Nur die Haltung klingt nach. Beim Einlenken endet der Schub sofort.
            let rate = if skating { 8. } else { -10. };
            self.shift = (self.shift + rate * STEP).clamp(0., 1.);
            if skating {
                let stride = crate::slalom::Stride::new(self);
                push = stride.acceleration();
                tuck *= 1. - stride.weight;
            }
        } else if self.shift > 0. || input.press {
            self.advance_press(input.press);
        }
        self.tuck += (tuck - self.tuck) * 5. * STEP;
        let f = frame(s);
        let v = self.speed;
        let setup = crate::weather::active();
        let surface = setup.weather.at(s);
        let tune = setup.tune;
        let grounded = self.air <= 0.;
        // Auf den schnellen Abschnitten belohnt die windgeschützte Linie eine saubere Hocke.
        let glide = if let Some(t) = crate::tour::active() {
            t.glide * (1. - blend(38., 42., v))
        } else if nationale() {
            (0.00039 * zone(s, 245., 927., 93.)
                + 0.00042 * zone(s, 1190., 1670., 72.)
                + 0.00036 * zone(s, 2060., 2980., 120.))
                * (1. - blend(39., 42., v))
        } else if corviglia() {
            0.00040 * zone(s, 0., 157., 30.)
                + 0.00031 * zone(s, 1600., 2190., 55.)
                + 0.00039 * zone(s, 2510., 3020., 96.)
        } else if stelvio() {
            -0.00065 * zone(s, 2110., 2245., 70.) * blend(38., 41., v)
        } else if saslong() {
            0.00052 * zone(s, 1200., 1930., 110.) * (1. - blend(38., 40., v))
        } else if wengen() {
            0.00094 * zone(s, 3060., 3490., 120.) * (1. - blend(43.2, 45., v))
        } else {
            0.
        };
        // Im Stehen größere Stirnfläche, in der Abfahrtshocke eng anliegende Arme.
        // Auf dem flachen Planai-Rücken laufen die Schi länger frei.
        // Der geringere Widerstand bleibt an die präparierte Spur gebunden.
        let glide_flat = if crate::course::active() == crate::course::Track::Schladming && ski() {
            zone(s, 136., 211., 26.) * (1. - blend(2.4, 5.6, x.abs())) * (1. - 0.65 * self.brake)
        } else {
            0.
        };
        let drag = if slalom {
            // Kurze Radien bauen auch in der Falllinie Tempo ab. In der
            // Angriffshaltung wird der Bogen länger und der Luftwiderstand kleiner.
            (0.0168 - 0.0065 * self.tuck) * (1. - 0.51 * glide_flat) * v * v
        } else if ski() {
            (0.00364 - (0.00244 + glide * 0.78) * self.tuck) * v * v
        } else {
            (0.00330 - (0.00190 + glide) * self.tuck) * v * v
        };
        let edge = half_width(s) - 0.46;
        let powder = blend(edge - 1.5, edge, x.abs());
        let loose = if surface.fresh > 0. {
            surface.fresh * blend(1.35, 5.25, (x - racing_line(s)).abs())
        } else {
            0.
        };
        // Das Wachs wirkt nur beim Bodenkontakt. Im losen Schnee kosten Abweichungen
        // von der verdichteten Spur zusätzlich Tempo.
        let rolling = (0.24 * surface.fresh + loose * (0.62 + 0.00155 * v * v))
            * (1.
                - 0.29 * tune.stability()
                - 0.45 * self.kit.stability()
                - if self.kit.rail == 2 { 0.20 } else { 0. })
            + v * v
                * (self.kit.resistance(ice(s), surface.fresh) + 0.00027 * surface.fresh
                    - 0.00015 * surface.frost
                    - 0.000056 * surface.sun
                    - 0.000285 * tune.glide() * (1. + 0.48 * surface.fresh));
        // Auf der Kante läuft der Schi im Bogen. Erst oberhalb der
        // Haftgrenze rutscht der Belag quer und baut rasch Tempo ab.
        let terrain = self.snow_forces(input.ease, previous.lean);
        let snow = self.ski_feedback();
        let drift_angle = snow.skid.abs();
        // Beim Andriften bleibt die volle Schrägstellung erhalten. Nur
        // der Bremsanteil längs der Fahrbahn sinkt. S allein bremst voll.
        // Nach dem Loslassen klingt die bisherige Stellung der Schi aus.
        let longitudinal_brake = if streif::active_ski() && self.brake > 0. {
            let turn = if input.brake {
                steering_input.abs()
            } else {
                self.lean.abs() / self.brake.max(0.01)
            };
            self.brake * (1. - 0.86 * blend(0.12, 0.65, turn))
        } else {
            self.brake
        };
        let skid = if slalom {
            (1. - 0.33 * glide_flat)
                * (0.0044 * v * v * self.lean.powi(2)
                    + 0.092 * self.vx.abs()
                    + 0.065 * (self.vx.abs() - 3.8).max(0.).powi(2))
        } else if ski() {
            let drift = slide(s, v, self.tuck, self.brake);
            // Der engere Bogen erzeugt mehr Querfahrt. Nur der rutschende
            // Anteil soll beim Andriften zusätzlich Geschwindigkeit kosten.
            let drift_vx = if input.downhill_keys {
                self.vx.abs() * (1. - 0.29 * self.brake)
            } else {
                self.vx.abs()
            };
            0.00055 * v * v * self.lean.powi(2)
                + 0.036 * drift_vx
                + 0.044 * (drift_vx - 3.).max(0.).powi(2)
                + drift_angle.powi(2) * (0.57 + 0.0013 * v * v)
                + drift * (0.62 + 0.0017 * v * v) * self.lean.abs()
        } else if self.next_gate == 0 {
            0.
        } else {
            0.69 * self.lean.powi(2)
                + 0.059 * self.vx.abs()
                + 0.083 * (self.vx.abs() - 3.).max(0.).powi(2)
        };
        // Am flachen Oberhausberg bremsen die weichere Spur und engere Linienwechsel.
        let accel = if grounded {
            -GRAVITY * f.drop + launch_force(self) + push
                - 0.115
                - drag
                - skid
                - rolling
                - terrain.drag
                - if crate::course::panorama() {
                    0.
                } else {
                    0.95 * zone(s, 2180., 2335., 30.)
                }
                - if ski() {
                    (11. + 0.10 * v) * longitudinal_brake * braking(s)
                } else {
                    12.8 * self.brake * braking(s)
                }
                - powder * (4.7 + 0.013 * v * v)
        } else {
            -GRAVITY * f.drop - drag
        };
        // Auch mit dauerhaft gedrückter Bremse bleibt eine langsame Weiterfahrt möglich.
        self.speed = (v + accel * STEP).max((v + 1.7 * STEP).min(5.));
        let ds = (v + self.speed) * 0.5 * STEP;
        self.s = (s + ds).min(length());
        let fraction = if self.finished() {
            (length() - s) / ds
        } else {
            1.
        };
        self.time = ((self.time / STEP).round() + fraction.min(1.)) * STEP;

        // Querkräfte im mitdrehenden Bezugssystem der Piste. Die niedrige Haltung
        // nimmt den Kufen Seitenführung. Auf dem Eis klingt ein Drift langsamer ab.
        if !grounded || !slalom || !ski() {
            self.rebound = Default::default();
        }
        let side = if grounded {
            // A/D übernimmt die bisherige Hockenlenkung. Bei S wird der
            // Griff bereits über den tatsächlichen Driftwinkel reduziert.
            let edge = self.steering_tuck(input);
            let brake = if input.downhill_keys { 0. } else { self.brake };
            let mut grip = steering(s, edge, brake) * (v / 7.).min(1.);
            if input.glide_edge {
                // Erst wenn die Kante steht, zieht der Schi enger in den Bogen.
                // Kurze Korrekturen und das Umkanten bleiben fein dosierbar.
                let settled = 1. - blend(0., 0.14, (input.steer - self.lean).abs());
                grip *= 1. + 0.13 * settled;
            }
            let slip = slide(s, v, edge, brake);
            let damping = (if slalom {
                crate::slalom::damping(s, self.tuck, self.brake)
            } else if ski() {
                3.18 - 1.08 * ice(s) - 0.58 * edge + 0.72 * self.brake
            } else {
                2.84 - 1.10 * ice(s) - 0.82 * self.tuck
            }) * (1. - slip * 0.68)
                * (1.
                    + 0.24 * tune.stability()
                    + self.kit.stability()
                    + 0.18 * loose
                    + 0.13 * tune.edge() * surface.frost)
                + powder;
            // Im Drift folgt der Schwerpunkt träger als die Schaufeln.
            // Der zuerst entlastete Außenschi kann nur wenig führen.
            let outside = if self.lean > 0. {
                snow.left
            } else {
                snow.right
            };
            let loss = 0.31 * drift_angle
                + 0.16 * snow.impact * blend(0.03, 0.05, outside)
                + 0.18 * snow.compression;
            let mut ski_force =
                self.lean * grip * (1. - 0.42 * slip) * (1. - loss) * (1. - terrain.loss)
                    - self.vx
                        * damping
                        * (1. - 0.50 * drift_angle + 0.32 * snow.compression)
                        * (1. - terrain.damping)
                    + terrain.side;
            if slalom && ski() {
                // In der Mulde biegt der belastete Außenschi stärker durch.
                // Beim Umkanten löst sich der Griff kurz. Die Lenkung bleibt direkt.
                let p = crate::slalom::pressure(self);
                self.release_skis(&previous, p.load);
                // Bei entlasteter Schaufel driften die Schi weiter über die
                // alte Linie. Der Fahrer kann jederzeit die Kante wechseln.
                let back = self.rebound.amount * (1. - 0.78 * self.rebound.reach);
                ski_force *= 1. + (0.10 * p.compression - 0.27 * back) * (1. - self.brake);
            }
            ski_force - GRAVITY * f.bank - 11. * powder * x.signum()
        } else {
            0.
        };
        let turn = f.curvature * v * v / (1. + f.grade * f.grade).sqrt();
        self.vx += (side - turn) * STEP;
        self.x += self.vx * STEP;
        let next = frame(self.s);
        // Die vertikale Geschwindigkeit ist relativ zur geneigten Oberfläche.
        // Beim Drücken kann der Fahrer dem abfallenden Boden kurz folgen.
        // Nach dem Abheben bleibt die Flugbahn ballistisch.
        // Die Kompression am Steilhang erhöht den Anpressdruck auf die Kufen.
        let absorb = if grounded {
            // Drücken vertieft dieselbe Kniebeuge.
            let flex = self.flex();
            let press = 30. * flex * (1. + 0.36 * tune.stability());
            let fall = (f.drop * v - next.drop * self.speed) / STEP;
            crest_absorption(s, v, f, fall, flex, press)
                + 6. * snow.compression
                + if crate::course::panorama() {
                    0.
                } else {
                    4. * zone(s, 460., 525., 14.)
                }
        } else {
            0.
        };
        self.vy -= (GRAVITY + absorb) * STEP + next.drop * self.speed - f.drop * v;
        self.air += self.vy * STEP;
        if self.air <= 0. {
            let landing =
                (-self.vy - 3.8).max(0.) * (1. - 0.45 * tune.stability() - self.kit.stability());
            let lateral = self.vx.abs() + self.lean.abs() * 2.8;
            let hard =
                !grounded && v > 17. && landing > 3.1 && lateral > 3.7 && landing * lateral > 24.;
            self.impact = self.impact.max((landing * 0.12).min(1.));
            if !grounded
                && (crate::course::active() == crate::course::Track::Streif || streif::active_ski())
            {
                self.impact = self.impact.max(0.44 * blend(1.3, 6.5, -self.vy));
            }
            self.air = 0.;
            self.vy = 0.;
            if streif::active_ski() {
                self.follow_landing(&previous);
                if !grounded {
                    self.absorb_touchdown(landing);
                }
            } else if hard {
                self.tumble(self.vx + self.lean);
            } else if landing > 0. {
                let loss = landing * (0.14 + 0.26 * self.lean.abs() + 0.11 * self.tuck)
                    + if saslong()
                        || stelvio()
                        || kandahar()
                        || corviglia()
                        || nationale()
                        || crate::tour::active().is_some()
                    {
                        0.052 * landing.powi(2)
                    } else {
                        0.
                    };
                self.speed = (self.speed - loss).max(self.speed.min(5.));
            }
        } else {
            self.landing = Default::default();
        }
        let edge = (half_width(self.s) - 0.45).min(crate::start::clearance(self.s));
        if self.x.abs() > edge {
            let side = self.x.signum();
            let hit = (self.vx * side).max(0.);
            self.x = side * edge;
            let threshold =
                (5.65 + 0.045 * (29. - v)) * (1. + self.kit.stability() + 0.20 * tune.stability());
            if self.fall == 0 && v > 15. && hit > threshold {
                self.tumble(side);
            } else if self.fall == 0 {
                self.vx = -side * (hit * 0.32 + if hit > 1.3 { 2.1 } else { 0. });
                let loss = if hit > 1.3 {
                    0.78 * hit + 0.44 * self.speed
                } else {
                    hit * 0.29
                };
                self.speed = (self.speed - loss - 4. * STEP).max(self.speed.min(5.));
                self.impact = self.impact.max((hit * 0.23).min(1.));
            }
        }
        self.top_speed = self.top_speed.max(self.speed);
        if !self.out() {
            self.check_gate(&previous);
        }
    }
    fn check_gate(&mut self, previous: &Rider) {
        if ski() {
            self.check_ski_gate(previous);
            return;
        }
        let (s, x) = (previous.s, previous.x);
        if let Some(gate) = gates().get(self.next_gate) {
            if self.s >= gate.s {
                let crossing = x + (self.x - x) * ((gate.s - s) / (self.s - s));
                if (crossing - gate.x).abs() > gate.half {
                    self.missed += 1;
                    self.penalty += PENALTY;
                }
                self.next_gate += 1;
            }
        }
    }

    pub fn at_fraction(&self, previous: &Rider, t: f32) -> Self {
        let lerp = |a: f32, b: f32| a + (b - a) * t;
        Rider {
            s: lerp(previous.s, self.s),
            x: lerp(previous.x, self.x),
            vx: lerp(previous.vx, self.vx),
            speed: lerp(previous.speed, self.speed),
            air: lerp(previous.air, self.air),
            lean: lerp(previous.lean, self.lean),
            tuck: lerp(previous.tuck, self.tuck),
            brake: lerp(previous.brake, self.brake),
            shift: lerp(previous.shift, self.shift),
            rebound: self.rebound.interpolate(previous.rebound, t),
            ..*self
        }
    }

    // In einer Haarnadel kreuzen beide Schaufeln die Verbindungslinie
    // der Stangen seitlich. Die erste Durchfahrt pro Schi zählt.
    fn check_closed_tips(&mut self, previous: &Rider, gate: &Gate) {
        let side = gate.x.signum();
        let top = crate::slalom::post(gate, side);
        let a = frame(top.s).at(top.x + side * top.half);
        let b = frame(gate.s).at(gate.x - side * gate.half);
        let along = (b - a).with_y(0.).normalize();
        let across = along.cross(glam::Vec3::Y) * side;
        let before = previous.ski_tips();
        let after = self.ski_tips();
        for (i, inside) in self.tips_inside.iter_mut().enumerate() {
            if inside.is_some() {
                continue;
            }
            let (start, end) = (before[i] - a, after[i] - a);
            let (x, y) = (start.dot(across), end.dot(across));
            if x <= 0. && y > 0. {
                let s = start.lerp(end, -x / (y - x)).dot(along);
                if s >= -SKI_POLE_CONTACT && s <= (b - a).dot(along) + SKI_POLE_CONTACT {
                    *inside = Some(true);
                }
            }
        }
    }

    fn check_ski_gate(&mut self, previous: &Rider) {
        let distance = self.s - previous.s;
        if distance <= 0. {
            return;
        }
        while let Some(gate) = gates().get(self.next_gate) {
            if crate::slalom::closed(gate) {
                let side = gate.x.signum();
                let top = crate::slalom::post(gate, side);
                if self.s < top.s - 2. {
                    break;
                }
                self.check_closed_tips(previous, gate);
                // Jedes Gelenk reagiert genau bei der eigenen Durchfahrt.
                for (pole, sign) in [(top, side), (*gate, -side)] {
                    if previous.s < pole.s && self.s >= pole.s {
                        let cross = self.at_fraction(previous, (pole.s - previous.s) / distance);
                        self.touch_pole(&cross, &pole, sign);
                    }
                }
                if self.s < gate.s {
                    break;
                }
                if self.tips_inside != [Some(true); 2] {
                    self.missed += 1;
                    self.penalty += PENALTY;
                }
                self.next_gate += 1;
                self.tips_inside = [None; 2];
                continue;
            }
            // Auch die längsten Abfahrtsschi erreichen das Tor erst im Nahbereich.
            if self.s < gate.s - 3. {
                break;
            }
            self.check_tips(previous, gate);
            if self.s < gate.s {
                break;
            }
            let mut passed = self.tips_inside == [Some(true); 2];
            if previous.s < gate.s {
                let t = (gate.s - previous.s) / distance;
                let crossing = self.at_fraction(previous, t);
                // Beim Andriften auf der Abfahrt schwenken die Spitzen weit aus.
                // Auch beide Bindungsspuren im Tor zählen. Ein Streifer am
                // Stangenfuß ist erlaubt, der Kontakt bleibt aber spürbar.
                if !passed && streif::active_ski() {
                    let outer = (crossing.x - gate.x).abs() + SkiStance::new(&crossing).half_width;
                    passed = outer <= gate.half + SKI_POLE_CONTACT;
                }
                self.touch_poles(&crossing, gate);
            }
            if !passed {
                if self.tips_inside.contains(&None) {
                    break;
                }
                self.missed += 1;
                self.penalty += PENALTY;
            }
            self.next_gate += 1;
            self.tips_inside = [None; 2];
        }
    }

    fn touch_poles(&mut self, crossing: &Rider, gate: &Gate) {
        for &offset in gate_offsets() {
            let pole_gate = Gate {
                half: gate.half + offset,
                ..*gate
            };
            for side in [-1., 1.] {
                self.touch_pole(crossing, &pole_gate, side);
            }
        }
    }
    fn touch_pole(&mut self, crossing: &Rider, pole_gate: &Gate, side: f32) {
        let contact = ski_gate_contact(crossing, pole_gate, side);
        // Der Oberkörper löst nur die Stangenanimation und den Ton aus.
        if contact.lower <= 0. {
            return;
        }
        let severity = contact.lower.powi(2);
        let pace = (crossing.speed / 30.).clamp(0.2, 1.5);
        let loss = pace * (0.06 * contact.lower + 1.65 * severity);
        self.speed = (self.speed - loss).max(self.speed.min(5.));
        let away = if crossing.tips_inside == [Some(true); 2] && !crate::slalom::closed(pole_gate) {
            -side
        } else {
            (crossing.x - (pole_gate.x + side * pole_gate.half)).signum()
        };
        self.vx += away * severity * pace * 0.78;
        self.lean *= 1. - 0.16 * severity;
        self.impact = self.impact.max(0.06 * contact.lower + 0.42 * severity);
    }
}

fn braking(s: f32) -> f32 {
    let setup = crate::weather::active();
    let surface = setup.weather.at(s);
    1. - 0.31 * surface.frost
        + 0.08 * surface.fresh
        + setup.tune.edge() * (0.12 + 0.16 * surface.frost)
        + 0.8 * (setup.tune.kit.grip(ice(s), surface.fresh) - 1.)
}
pub(crate) fn steering(s: f32, tuck: f32, brake: f32) -> f32 {
    let setup = crate::weather::active();
    let surface = setup.weather.at(s);
    if crate::course::slalom() {
        return (45. - 11.5 * tuck - 3.8 * brake)
            * setup.tune.kit.grip(ice(s), surface.fresh)
            * (1. - 0.12 * ice(s) + 0.18 * setup.tune.edge() - 0.06 * surface.fresh);
    }
    ((if crate::tour::active().is_some() {
        26.85
    } else if nationale() {
        26.45 + 2.85 * zone(s, 905., 1070., 53.)
    } else if corviglia() {
        26.1 + 2.6 * zone(s, 582., 783., 52.)
    } else if kandahar() {
        26.45 + 3.1 * zone(s, 205., 490., 45.)
    } else if stelvio() {
        26.1 + 3.1 * zone(s, 925., 1060., 45.)
    } else if saslong() {
        26.5 + 2.8 * zone(s, 2820., 2980., 50.)
    } else if wengen() {
        26.0 + 3.4 * zone(s, 2060., 2230., 40.)
    } else {
        26.0 + 4.4 * zone(s, 479., 708., 34.) - 3.8 * zone(s, 1730., 1880., 50.)
    }) * (if ski() {
        1.105 - 0.64 * tuck
    } else {
        1. - 0.72 * tuck
    })) * setup.tune.kit.grip(ice(s), surface.fresh)
        * (1. - 0.16 * ice(s))
        * (1. - 0.17 * brake)
        * (1. + setup.tune.edge() * (0.22 + 0.26 * surface.frost) - 0.07 * surface.frost
            + 0.04 * surface.sun
            - 0.07 * surface.fresh)
}
pub fn slide(s: f32, v: f32, tuck: f32, brake: f32) -> f32 {
    blend(0.93, 1.32, demand(s, v).abs() / steering(s, tuck, brake))
}
pub fn demand(s: f32, v: f32) -> f32 {
    let f = frame(s);
    f.curvature * v * v / (1. + f.grade * f.grade).sqrt() + GRAVITY * f.bank
}
/// Kurvengeschwindigkeit mit Reserve für den Wechsel der Fahrlinie.
pub fn limit(s: f32) -> f32 {
    let f = frame(s);
    let room = steering(s, 0., 0.) * 0.815 - GRAVITY * f.bank * f.curvature.signum();
    (room * (1. + f.grade * f.grade).sqrt() / f.curvature.abs().max(0.0001))
        .sqrt()
        .min(45.)
}
pub fn approach(s: f32) -> (f32, f32) {
    let mut best = (50., s);
    for j in 0..=24 {
        let at = s + 3. * j as f32;
        let allowable = (limit(at).powi(2) + 2. * 8.6 * braking(at) * (at - s - 4.).max(0.)).sqrt();
        if allowable < best.0 {
            best = (allowable, at);
        }
    }
    best
}
/// Dieselbe Fahrphysik wie beim Spieler, ohne direkte Positionskorrektur.
pub fn autopilot(r: &Rider) -> Input {
    if crate::course::slalom() {
        return crate::slalom::drive(r, 1., 0.);
    }
    let from = if r.next_gate == 0 {
        gate(0., 0., 0.)
    } else {
        gates()[r.next_gate - 1]
    };
    let to = gates()
        .get(r.next_gate)
        .copied()
        .unwrap_or(gate(length(), 0., 0.));
    let target = from.x + (to.x - from.x) * blend(from.s, to.s, r.s + 0.68 * r.speed);
    let v = r.speed;
    let force = demand(r.s + 0.14 * v, v) + 4.8 * (target - r.x) - 0.86 * r.vx;
    let steer = force / steering(r.s, r.tuck, r.brake);
    let (cap, _) = approach(r.s);
    // Vor dem Umkanten zuerst die Hocke auflösen und die Schi entlasten.
    let cap = if ski() {
        cap * (0.938 + 0.062 * blend(37., 45., cap))
    } else {
        cap
    };
    let corner = (0..=6).any(|i| demand(r.s + v * i as f32 * 0.17, v).abs() > 5.3);
    Input {
        // Zum Aufsetzen beide Schi parallel zur Flugbahn stellen.
        steer: if ski() && r.air > 0.08 {
            0.
        } else {
            steer.clamp(-1., 1.)
        },
        tuck: !corner && v < cap - 0.6,
        brake: v > cap,
        ease: r.time_to_ease(),
        press: lips().iter().any(|&at| at > r.s && at - r.s < 0.29 * v),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{course::Track, sport::Sport};

    #[test]
    fn mausefalle_ski_takeoff_in_tuck_with_and_without_press() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                for (press, height, distance) in
                    [(false, 2.6..3.15, 50. ..58.), (true, 0.3..0.8, 14. ..22.)]
                {
                    let mut r = Rider::new(0.);
                    let mut peak = 0_f32;
                    let mut takeoff = 0.;
                    for _ in 0..1800 {
                        let last = r;
                        r.step(Input {
                            tuck: true,
                            press: press && (145. ..154.).contains(&r.s),
                            ..Input::default()
                        });
                        if last.air == 0. && r.air > 0. {
                            takeoff = r.s;
                        }
                        peak = peak.max(r.air);
                        if last.air > 0. && r.air == 0. {
                            break;
                        }
                    }
                    assert!(!r.out() && r.air == 0. && r.vy == 0. && r.impact > 0.);
                    assert!(height.contains(&peak), "Shift {press}, Höhe {peak}");
                    assert!(
                        distance.contains(&(r.s - takeoff)),
                        "Shift {press}, {takeoff} bis {}",
                        r.s
                    );
                }
            });
        });
    }

    #[test]
    fn seidlalm_ski_jump_stays_low_at_speed_and_rewards_a_timed_press() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                for speed in [26., 30., 35.] {
                    let fly = |press| {
                        let mut r = Rider {
                            s: 1592.,
                            speed,
                            time: 60.,
                            tuck: 1.,
                            next_gate: gates().partition_point(|g| g.s < 1592.),
                            ..Rider::default()
                        };
                        let mut peak = 0_f32;
                        let mut start = 0.;
                        for i in 0..360 {
                            let old = r;
                            r.step(Input {
                                tuck: true,
                                press: press && i == 0,
                                ..Input::default()
                            });
                            assert!(!r.out(), "{speed} m/s, Shift {press}, bei {}", r.s);
                            if old.air == 0. && r.air > 0. {
                                start = r.s;
                            }
                            peak = peak.max(r.air);
                            if old.air > 0. && r.air == 0. {
                                return (peak, r.s - start);
                            }
                        }
                        panic!("Keine Landung bei {speed} m/s");
                    };
                    let (height, distance) = fly(false);
                    let (pressed, short) = fly(true);
                    assert!((0.55..1.35).contains(&height), "{speed} m/s, {height} m");
                    assert!(pressed > 0.1 && pressed < height * 0.65);
                    assert!(short > 10. && short + 6. < distance);
                }
            });
        });
    }

    #[test]
    fn steep_landings_keep_a_real_jump_without_excess_height() {
        for (track, jump) in [
            (Track::Kvitfjell, 0),
            (Track::Saslong, 2),
            (Track::Eclipse, 2),
        ] {
            track.during(|| {
                Sport::Schi.during(|| {
                    let lip = lips()[jump];
                    let mut r = Rider::new(0.);
                    let mut peak = 0_f32;
                    while !r.done() && r.s < lip + 110. && r.time < 180. {
                        let mut input = autopilot(&r);
                        if r.s >= lip - 15. {
                            input.press = false;
                            peak = peak.max(r.air);
                        }
                        r.step(input);
                    }
                    assert!(!r.out() && r.s >= lip + 110., "{track:?} bei {}", r.s);
                    assert!((3.0..4.7).contains(&peak), "{track:?} ohne Shift, {peak} m");
                });
            });
        }
    }

    #[test]
    fn seidlalm_early_tap_stays_loaded_through_the_lip_while_steering_or_drifting() {
        Track::Streif.during(|| {
            Sport::Schi.during(|| {
                let lip = lips()[1];
                for brake in [false, true] {
                    let mut r = Rider {
                        s: lip - 30.,
                        speed: 25.,
                        time: 60.,
                        next_gate: gates().partition_point(|g| g.s < lip - 30.),
                        ..Rider::default()
                    };
                    assert_eq!(r.press_window(lip), 1.20);
                    for i in 0..240 {
                        r.step(Input {
                            press: i == 0,
                            steer: if i < 24 { 0.5 } else { 0. },
                            brake: brake && i < 24,
                            ..Input::default()
                        });
                        if i == 23 {
                            assert!(r.lean > 0.3);
                            assert_eq!(r.brake > 0.6, brake);
                        }
                        if r.s >= lip {
                            break;
                        }
                    }
                    assert!(r.s >= lip && !r.out());
                    assert_eq!(r.flex(), 1.);
                    // Auch nach der Lippe liegt bis zur eigentlichen Wölbung
                    // noch Druck an, eine in der Luft begonnene Bewegung
                    // ändert die Flugbahn weiterhin nicht.
                    for _ in 0..24 {
                        r.step(Input::default());
                    }
                    assert_eq!(r.flex(), 1.);
                }
            });
        });
    }

    #[test]
    fn seidlalm_quick_press_and_recovery_only_apply_to_this_ski_jump() {
        for (course, sport, index, local) in [
            (Track::Streif, Sport::Schi, 0, false),
            (Track::Streif, Sport::Schi, 1, true),
            (Track::Streif, Sport::Schi, 2, false),
            (Track::Streif, Sport::Schi, 3, false),
            (Track::Streif, Sport::Rodel, 1, false),
            (Track::Corviglia, Sport::Schi, 1, false),
            (Track::Kandahar, Sport::Schi, 1, false),
        ] {
            course.during(|| {
                sport.during(|| {
                    let lip = lips()[index];
                    let mut r = Rider {
                        s: lip - 2.,
                        speed: 25.,
                        ..Rider::default()
                    };
                    assert_eq!(r.press_window(lip), if local { 1.20 } else { 0.53 });
                    // Dauerhaftes Halten von weiter oben wird nicht reaktiviert.
                    r.shift = 1.05;
                    r.advance_press(true);
                    assert_eq!(r.flex(), 0.);
                    r.shift = 0.7;
                    r.advance_press(false);
                    assert_eq!(r.shift == 0., local);
                    r.shift = 0.;
                    for i in 0..8 {
                        r.advance_press(i == 0);
                    }
                    assert_eq!(r.flex() == 1., local);
                })
            });
        }
    }

    #[test]
    fn streif_pressure_follows_the_profile_and_vanishes_in_flight() {
        crate::course::Track::Streif.during(|| {
            let mut r = Rider {
                s: 232.,
                speed: 33.,
                ..Rider::default()
            };
            let fast = r.streif_load();
            assert!(fast > 1.8);
            r.speed *= 0.5;
            assert!((r.streif_load() - 1. - (fast - 1.) * 0.25).abs() < 0.001);
            r.s = 160.;
            r.speed = 30.;
            assert!(r.streif_load() < 0.2);
            r.s = 1330.;
            assert!(r.streif_load() < 0.9);
            r.s = 1340.;
            assert!(r.streif_load() > 1.1);
            r.air = 0.12;
            assert_eq!(r.streif_load(), 0.);
            assert!(base_ice(1350.) > 0.4 && base_ice(1380.) == 0.);
            crate::course::Track::Lauberhorn.during(|| {
                r.air = 0.;
                assert_eq!(r.streif_load(), 1.);
                assert_eq!(base_ice(1350.), 0.);
            });
        });
    }

    fn run(x: f32, control: impl Fn(&Rider) -> Input) -> Rider {
        let mut r = Rider::new(x);
        let mut maxv: f32 = 0.;
        let mut max_air: f32 = 0.;
        let mut brake = 0.;
        let mut hits = 0;
        while !r.done() {
            let old = r;
            let input = control(&r);
            if input.brake {
                brake += STEP;
            }
            r.step(input);
            assert!((r.out() || r.s > old.s) && r.time < 660.);
            assert!(r.x.abs() <= half_width(r.s));
            maxv = maxv.max(r.speed);
            max_air = max_air.max(r.air);
            if r.x.abs() > half_width(r.s) - 0.46 && old.x.abs() < half_width(old.s) - 0.46 {
                hits += 1;
            }
        }
        eprintln!("Start {x}, Zeit {:.2} + {:.0}, Fehler {}, Spitze {:.1} km/h, Luft {max_air:.2} m, Bremse {brake:.1}, Bande {hits}",r.time,r.penalty,r.missed,maxv*3.6);
        assert!(max_air < 12.);
        if !r.out() {
            assert_eq!(r.next_gate, gates().len());
        }
        assert_eq!(r.penalty, r.missed as f32 * PENALTY);
        let finish = r;
        r.step(Input::default());
        assert_eq!(r, finish);
        r
    }
    #[test]
    fn corviglia_free_fall_and_four_jumps() {
        use crate::course::Track;
        use crate::weather::{Setup, Weather, OPTIONS};
        Track::Corviglia.during(|| {
            assert_eq!(gates().len(), 39);
            assert!((frame(0.).p.y - frame(length()).p.y - 800.).abs() < 0.5);
            assert!((-frame(16.).grade - 1.).abs() < 0.01);
            for w in OPTIONS {
                Setup {
                    weather: w,
                    tune: w.recommended(Track::Corviglia),
                }
                .during(|| {
                    let mut r = Rider::new(0.);
                    let mut jumps = 0;
                    let mut launch = 0.;
                    let mut braking = 0.;
                    let mut four = 0.;
                    while !r.done() {
                        let last = r;
                        let ctrl = autopilot(&r);
                        if ctrl.brake {
                            braking += STEP;
                        }
                        r.step(ctrl);
                        assert!(
                            r.time < 150. && r.x.abs() < half_width(r.s) - 0.46,
                            "{w:?} bei {} m",
                            r.s
                        );
                        if r.air > 0. && last.air <= 0. {
                            launch = r.s;
                        }
                        if last.air > 0. && r.air <= 0. && r.s - launch > 5. {
                            jumps += 1;
                        }
                        if r.time < 4. {
                            four = r.speed * 3.6;
                        }
                    }
                    assert!(r.finished() && !r.out());
                    assert_eq!(r.missed, 0);
                    assert_eq!(jumps, 4);
                    assert!((89. ..=102.).contains(&four));
                    assert!(braking > 0.1);
                    if w == Weather::Original {
                        assert!((127. ..=141.).contains(&(r.top_speed * 3.6)));
                        let tuck = run(0., |r| Input {
                            tuck: true,
                            brake: false,
                            ..autopilot(r)
                        });
                        assert!(tuck.out() || tuck.missed > 0);
                    }
                });
            }
        });
    }

    #[test]
    fn schi_profiles() {
        use crate::{
            course::ALL,
            sport::Sport,
            weather::{Setup, Weather, OPTIONS},
        };
        Sport::Schi.during(|| {
            for track in ALL {
                track.during(|| {
                    for w in OPTIONS {
                        Setup {
                            weather: w,
                            tune: w.recommended(track),
                        }
                        .during(|| {
                            let r = run(0., autopilot);
                            assert!(
                                r.finished() && !r.out() && r.missed == 0,
                                "{track:?} {w:?} s={} missed={}",
                                r.s,
                                r.missed
                            );
                            if w == Weather::Original {
                                assert!((127. ..=165.).contains(&(r.top_speed * 3.6)), "{track:?}");
                            }
                        });
                    }
                    let r = run(0., |r| Input {
                        tuck: true,
                        brake: false,
                        ..autopilot(r)
                    });
                    assert!(r.out() || r.missed > 0, "{track:?} durchgehend in Hocke");
                })
            }
        });
    }
    // Geschwindigkeiten der Rennlinie im Spiel, Toleranzen in km/h.
    #[test]
    fn speed_profile() {
        let mut r = Rider::new(0.);
        for (s, min, max) in [
            (180., 108., 122.),
            (401., 80., 98.),
            (441., 80., 100.),
            (800., 110., 124.),
            (1604., 80., 94.),
            (2100., 99., 115.),
            (2370., 70., 86.),
            (2530., 92., 106.),
            (2590., 96., 112.),
            (2800., 100., 115.),
            (2950., 136., 145.),
            (3030., 120., 140.),
            (length(), 128., 145.),
        ] {
            while r.s < s && !r.done() {
                r.step(autopilot(&r));
                assert!(r.x.abs() < half_width(r.s) - 0.46);
            }
            let kmh = r.speed * 3.6;
            eprintln!("{s} m: {kmh:.1} km/h");
            assert!((min..=max).contains(&kmh), "{s} m: {kmh:.1} km/h");
        }
        assert!((138. ..=145.).contains(&(r.top_speed * 3.6)));
        assert_eq!(r.missed, 0);
        assert!(r.time < 120.);
    }
    #[test]
    fn styles() {
        let line = run(0., autopilot);
        let straight = run(0., |_| Input {
            tuck: true,
            ..Default::default()
        });
        let tuck = run(0., |r| Input {
            tuck: true,
            brake: false,
            ..autopilot(r)
        });
        let coast = run(0., |r| Input {
            brake: false,
            ..autopilot(r)
        });
        let upright = run(0., |r| Input {
            tuck: false,
            ..autopilot(r)
        });
        assert_eq!(line.missed, 0);
        assert!(line.finished() && upright.finished());
        assert!(straight.out() || straight.missed >= 10);
        assert!(tuck.out() || tuck.missed >= 3);
        assert!(coast.out() || coast.missed > 0);
        assert!(tuck.out() || tuck.result() > line.result() + 20.);
        assert!(
            (coast.out() || coast.result() > line.result()) && upright.result() > line.result()
        );
    }
    #[test]
    fn jumps() {
        let mut lengths = Vec::new();
        for mode in 0..3 {
            let mut r = Rider::new(0.);
            let mut distance = 0.;
            let mut jumps = 0;
            let mut start = 0.;
            while !r.done() {
                let old = r;
                let mut input = autopilot(&r);
                let timed = lips()
                    .iter()
                    .any(|&at| (at - r.s) > 0. && (at - r.s) < 0.29 * r.speed);
                input.press = mode == 2 || mode == 1 && timed;
                r.step(input);
                if old.air == 0. && r.air > 0. {
                    start = r.s;
                }
                if old.air > 0. && r.air == 0. && r.s - start > 5. {
                    jumps += 1;
                    distance += r.s - start;
                    eprintln!("Sprung {mode}: {start:.1} bis {:.1}", r.s);
                }
            }
            eprintln!(
                "Kanten {mode}: {distance:.1} m Flug, Zeit {:.2}, Fehler {}",
                r.time, r.missed
            );
            if mode == 1 {
                assert!(r.finished() && r.missed == 0);
                assert_eq!(jumps, lips().len());
            } else {
                assert!(r.out());
                assert_eq!(jumps, 2);
            }
            lengths.push(distance);
        }
        assert!(lengths[1] < lengths[0]);
        assert_eq!(lengths[2], lengths[0]);
    }

    #[test]
    fn start_grid() {
        let base = run(0., autopilot);
        assert_eq!(base, run(0., autopilot));
        for x in [-4.55, 4.55] {
            let other = run(x, autopilot);
            assert_eq!(other.missed, 0);
            assert!((base.time - other.time).abs() < 0.5);
        }
    }

    #[test]
    fn keyboard() {
        for lane in [-4.55, 0., 4.55] {
            let mut r = Rider::new(lane);
            for _ in 0..1200 {
                if r.finished() {
                    break;
                }
                let mut input = autopilot(&r);
                input.steer = if input.steer.abs() > 0.33 {
                    input.steer.signum()
                } else {
                    0.
                };
                for _ in 0..24 {
                    let old = r;
                    r.step(input);
                    if old.missed < r.missed {
                        eprintln!("Tastatur {:.0} {:.2}", r.s, r.x);
                    }
                }
            }
            eprintln!(
                "Digital Start {lane}, Zeit {:.2}, Spitze {:.1} Fehler {}",
                r.time,
                r.top_speed * 3.6,
                r.missed
            );
            assert!(r.finished());
            assert_eq!(r.missed, 0);
            assert!(r.top_speed * 3.6 > 135. && r.time < 123.);
        }
    }
    #[test]
    fn gate_crossing() {
        let first = gates()[0];
        for (x, missed) in [(first.half - 0.01, 0), (first.half, 1)] {
            let mut r = Rider {
                s: first.s - 0.01,
                speed: 20.,
                vx: 4.,
                ..Rider::new(x)
            };
            r.step(Input::default());
            assert!(r.x > first.half);
            r.step(Input::default());
            assert_eq!(r.missed, missed);
            assert_eq!(r.next_gate, 1);
            assert_eq!(r.result(), r.time + missed as f32 * PENALTY);
        }
    }

    #[test]
    fn geometry() {
        for g in gates() {
            assert!(g.x.abs() + g.half < half_width(g.s) - 0.45);
            let outer = g.x.abs() + g.half + gate_offsets().last().unwrap();
            assert!(outer + 0.25 < half_width(g.s), "Außenstange bei {} m", g.s);
        }
        assert!(gates().windows(2).all(|a| a[0].s < a[1].s));
    }

    #[test]
    fn snowbank() {
        let mut r = Rider {
            speed: 20.,
            vx: 5.,
            s: 30.,
            ..Rider::new(half_width(30.) - 0.45)
        };
        r.step(Input::default());
        assert!(r.vx < 0. && r.speed < 19. && r.impact > 0.);
    }
}
#[cfg(test)]
mod wengen_checks {
    use super::*;
    use crate::course::Track;
    #[test]
    fn wengen_run() {
        Track::Lauberhorn.during(||{
        let mut r=Rider::new(0.);
        let mut jumps=[0f32;4];let mut max_at=0.;
        let mut contact=0;
        while !r.done(){
            let old=r;
            r.step(autopilot(&r));
            if r.top_speed>old.top_speed{max_at=r.s;}
            if r.impact>old.impact && r.x.abs()>half_width(r.s)-0.6{contact+=1;}
            for (slot,lip) in jumps.iter_mut().zip(lips()){
                if (lip..lip+48.).contains(&r.s){*slot=slot.max(r.air);}
            }
            assert!(r.time<320.);
        }
        eprintln!("Wengen {:.2} + {:.0} Spitze {:.1} bei {max_at:.1} m, Sprünge {jumps:?}, Bande {contact}",r.time,r.penalty,r.top_speed*3.6);
        assert_eq!((r.missed,r.next_gate,contact),(0,48,0));
        assert!((151. ..=163.).contains(&(r.top_speed*3.6)));
        assert!((3250. ..=3580.).contains(&max_at));
        assert!(jumps.iter().all(|&a|a>0.02 && a<4.));
        let mut straight=Rider::new(0.);
        while !straight.done(){straight.step(Input{tuck:true,..Default::default()});assert!(straight.time<640.);}
        assert!(straight.out() || (straight.missed>=8 && straight.result()>r.result()+15.));
    });
    }
    #[test]
    fn lauberhorn_data_and_turns() {
        Track::Lauberhorn.during(|| {
            assert!(frame(0.).p.y.abs() < 3.);
            assert!((frame(length()).p.y + 1028.).abs() < 3.);
            for i in 1..=length() as usize {
                let f = frame(i as f32);
                assert!(f.p.is_finite() && f.grade.is_finite() && f.curvature.abs() < 0.060);
                assert!((f.angle - frame(i as f32 - 1.).angle).abs() < 0.061);
                assert!(f.bank.abs() <= 0.156);
            }
            assert!(gates().windows(2).all(|p| p[0].s < p[1].s));
            for g in gates() {
                assert!(g.x.abs() + g.half < half_width(g.s));
            }
        });
    }
}

#[cfg(test)]
mod kandahar_checks {
    use super::*;
    use crate::course::Track;
    #[test]
    fn kandahar_terrain() {
        Track::Kandahar.during(|| {
            let steep = (2750..2950)
                .map(|s| -frame(s as f32).grade)
                .fold(0., f32::max);
            let curve = (0..3330)
                .map(|s| frame(s as f32).curvature.abs())
                .fold(0., f32::max);
            for i in 0..=3330 {
                let f = frame(i as f32);
                assert!(f.p.is_finite() && f.grade.is_finite() && f.bank.abs() <= 0.156);
            }
            assert!(frame(0.).p.y.abs() < 1.);
            assert!((frame(length()).p.y + 920.).abs() < 1.);
            assert!((0.91..0.93).contains(&steep));
            assert!(curve < 0.055);
            assert!(gates().windows(2).all(|p| p[0].s < p[1].s));
            for g in gates() {
                assert!(g.x.abs() + g.half < half_width(g.s) - 0.45);
            }
        });
    }
    #[test]
    fn kandahar_run() {
        Track::Kandahar.during(|| {
            let mut clean_time = 0.;
            // Ideallinie, ohne Drücken, geradeaus, Dauerhocke und drei Tastaturlinien.
            for mode in 0..7 {
                let mut r = Rider::new(match mode {
                    4 => -4.55,
                    6 => 4.55,
                    _ => 0.,
                });
                let mut brake = 0.;
                let mut hits = 0;
                let mut airborne = 0.;
                let mut k = 0usize;
                let mut jump = 0.;
                let mut input = Input::default();
                while !r.done() {
                    let old = r;
                    if mode < 4 || k.is_multiple_of(24) {
                        input = autopilot(&r);
                        match mode {
                            1 => input.press = false,
                            2 => {
                                input = Input {
                                    tuck: true,
                                    ..Default::default()
                                }
                            }
                            3 => {
                                input.brake = false;
                                input.tuck = true;
                            }
                            4.. => {
                                input.steer = if input.steer.abs() > 0.33 {
                                    input.steer.signum()
                                } else {
                                    0.
                                }
                            }
                            _ => {}
                        }
                    }
                    k += 1;
                    if input.brake {
                        brake += STEP;
                    }
                    r.step(input);
                    if r.air > 0. && old.air <= 0. {
                        airborne = r.s;
                    }
                    if old.air > 0. && r.air <= 0. && (2126. ..2152.).contains(&airborne) {
                        jump = r.s - airborne;
                    }
                    if r.impact > old.impact && r.x.abs() > half_width(r.s) - 0.6 {
                        hits += 1;
                    }
                    assert!(r.time < 660.);
                }
                let speed = r.top_speed * 3.6;
                eprintln!(
                    "Fahrt {mode} in {:.2} s, {} Torfehler, {speed:.1} km/h, {hits} Kontakte, \
                     {brake:.2} s gebremst, Seilbahnsprung {jump:.1} m",
                    r.time, r.missed
                );
                if r.out() {
                    assert!(mode >= 2);
                    continue;
                }
                assert_eq!(r.next_gate, 45);
                if mode == 2 {
                    assert!(r.missed > 20);
                } else if mode == 3 {
                    assert!(r.missed >= 3 && r.result() > clean_time + 8.);
                } else {
                    assert_eq!((r.missed, hits), (0, 0));
                    assert!(brake > 0.1 && (135. ..149.).contains(&speed));
                }
                if mode == 0 {
                    clean_time = r.result();
                    assert!((18. ..30.).contains(&jump));
                } else if mode == 1 {
                    assert!(r.result() > clean_time);
                    assert!((39. ..55.).contains(&jump));
                }
            }
        });
    }
}
#[cfg(test)]
mod saslong_checks {
    use super::*;
    use crate::course::Track;
    #[test]
    fn saslong_run() {
        Track::Saslong.during(|| {
            let mut times=[0.;4];
            let mut flights=[0f32;4];
            for mode in 0..4 {
                let mut r=Rider::new(0.);
                let mut brake=0.;let mut hits=0;
                let mut airborne=0.;
                while !r.done(){
                    let old=r;
                    let mut input=autopilot(&r);
                    match mode {
                        1=>input.press=false,
                        2=>input=Input{tuck:true,..Default::default()},
                        3=>{input.brake=false;input.tuck=true;},
                        _=>{}
                    }
                    if input.brake {brake+=STEP;}
                    r.step(input);
                    if r.air>0. && old.air<=0.{airborne=r.s;}
                    if r.air<=0. && old.air>0. && (1800. ..1831.).contains(&airborne){flights[mode]=r.s-airborne;}
                    if r.impact>old.impact && r.x.abs()>half_width(r.s)-0.6{hits+=1;}
                    assert!(r.time<660.);
                }
                if r.out(){assert!(mode>=1);times[mode]=f32::INFINITY;continue;}
                times[mode]=r.result();
                eprintln!("Fahrt {mode}, Zeit {:.2} Fehler {} Spitze {:.1} Bande {hits} Bremse {brake:.2} Sprung {:.1}",r.time,r.missed,r.top_speed*3.6,flights[mode]);
                if mode==0 {
                    assert_eq!((r.missed,r.next_gate,hits),(0,43,0));
                    assert!(brake>0.05 && (134. ..147.).contains(&(r.top_speed*3.6)));
                }
                if mode==2 {assert!(r.missed>20);}
            }
            assert!(times[0]<times[1] && times[0]+30.<times[2] && times[0]+3.<times[3]);
            assert!((35. ..56.).contains(&flights[0]) && (74. ..88.).contains(&flights[1]));
        })
    }
    #[test]
    fn saslong_terrain() {
        Track::Saslong.during(|| {
            assert!(frame(0.).p.y.abs() < 1.);
            assert!((frame(length()).p.y + 839.).abs() < 1.);
            for j in 0..=length() as usize {
                let f = frame(j as f32);
                assert!(
                    f.p.is_finite()
                        && f.grade.is_finite()
                        && f.curvature.abs() < 0.053
                        && f.bank.abs() <= 0.156
                );
            }
            assert!(gates().windows(2).all(|p| p[0].s < p[1].s));
            for g in gates() {
                assert!(g.x.abs() + g.half < half_width(g.s) - 0.45);
            }
        })
    }
    #[test]
    fn saslong_keyboard() {
        Track::Saslong.during(|| {
            for lane in [-4.55, 0., 4.55] {
                let mut r = Rider::new(lane);
                while !r.done() {
                    let mut input = autopilot(&r);
                    input.steer = if input.steer.abs() > 0.33 {
                        input.steer.signum()
                    } else {
                        0.
                    };
                    for _ in 0..24 {
                        let prev = r;
                        r.step(input);
                        if r.missed > prev.missed {
                            eprintln!("Verpasst bei {} x {}", r.s, r.x);
                        }
                    }
                    assert!(r.time < 240.);
                }
                eprintln!("Tastatur {lane} Zeit {:.2} + {:.0}", r.time, r.penalty);
                assert_eq!(r.missed, 0);
            }
        });
    }
}

#[cfg(test)]
mod stelvio_checks {
    use super::*;
    use crate::course::Track;
    #[test]
    fn stelvio_run() {
        Track::Stelvio.during(|| {
            let mut times = [0.; 4];
            let mut flights = [0f32; 4];
            // Ideallinie, ohne Kantendruck, geradeaus und permanent in der Hocke mit Lenkung.
            for mode in 0..4 {
                let mut r = Rider::new(0.);
                let mut brake = 0.;
                let mut hits = 0;
                let mut airborne = 0.;
                while !r.done() {
                    let old = r;
                    let mut input = autopilot(&r);
                    match mode {
                        1 => input.press = false,
                        2 => {
                            input = Input {
                                tuck: true,
                                ..Default::default()
                            }
                        }
                        3 => {
                            input.brake = false;
                            input.tuck = true;
                        }
                        _ => {}
                    }
                    if input.brake {
                        brake += STEP;
                    }
                    r.step(input);
                    if r.air > 0. && old.air <= 0. {
                        airborne = r.s;
                    }
                    if r.air <= 0. && old.air > 0. && (2030. ..2080.).contains(&airborne) {
                        flights[mode] = r.s - airborne;
                    }
                    if r.impact > old.impact && r.x.abs() > half_width(r.s) - 0.6 {
                        hits += 1;
                    }
                    assert!(r.time < 660.);
                }
                if r.out() {
                    assert!(mode >= 2);
                    times[mode] = f32::INFINITY;
                    continue;
                }
                times[mode] = r.result();
                let speed = r.top_speed * 3.6;
                eprintln!(
                    "Fahrt {mode} in {:.2} s, {} Torfehler, {speed:.1} km/h, {hits} Kontakte, \
                     {brake:.2} s gebremst, Sprung {:.1} m",
                    r.time, r.missed, flights[mode]
                );
                if mode == 0 {
                    assert_eq!((r.missed, r.next_gate, hits), (0, 43, 0));
                    assert!(brake > 0.05 && (137. ..151.).contains(&(r.top_speed * 3.6)));
                }
                if mode == 2 {
                    assert!(r.missed > 20);
                }
                if mode == 3 {
                    assert!(r.missed > 0);
                }
            }
            assert!(times[0] < times[1] && times[0] + 30. < times[2] && times[0] + 3. < times[3]);
            assert!((17. ..40.).contains(&flights[0]) && (45. ..74.).contains(&flights[1]));
        })
    }
    #[test]
    fn stelvio_terrain() {
        Track::Stelvio.during(|| {
            assert!(frame(0.).p.y.abs() < 1.);
            assert!((frame(length()).p.y + 1010.).abs() < 1.);
            for j in 0..=length() as usize {
                let f = frame(j as f32);
                assert!(
                    f.p.is_finite()
                        && f.grade.is_finite()
                        && f.curvature.abs() < 0.053
                        && f.bank.abs() <= 0.156
                );
            }
            assert!(gates().windows(2).all(|p| p[0].s < p[1].s));
            for g in gates() {
                assert!(g.x.abs() + g.half < half_width(g.s) - 0.45);
            }
        })
    }
    #[test]
    fn stelvio_keyboard() {
        Track::Stelvio.during(|| {
            for lane in [-4.55, 0., 4.55] {
                let mut r = Rider::new(lane);
                while !r.done() {
                    let mut input = autopilot(&r);
                    input.steer = if input.steer.abs() > 0.33 {
                        input.steer.signum()
                    } else {
                        0.
                    };
                    for _ in 0..24 {
                        let prev = r;
                        r.step(input);
                        if r.missed > prev.missed {
                            eprintln!("Verpasst bei {} x {}", r.s, r.x);
                        }
                    }
                    assert!(r.time < 240.);
                }
                eprintln!("Tastatur {lane} Zeit {:.2} + {:.0}", r.time, r.penalty);
                assert_eq!(r.missed, 0);
            }
        });
    }
}

#[test]
fn planai_both_tips_must_cross_each_closed_gate_between_its_posts() {
    crate::course::Track::Schladming.during(|| {
        crate::sport::Sport::Schi.during(|| {
            for (i, g) in gates()
                .iter()
                .enumerate()
                .filter(|(_, g)| crate::slalom::closed(g))
            {
                let side = g.x.signum();
                let start = Rider {
                    s: g.s - 4.1,
                    x: -side * 0.7,
                    next_gate: i,
                    speed: 13.,
                    time: 24.,
                    ..Rider::default()
                };
                for (end, errors) in [(0.7, 0), (-0.7, 1), (0., 1)] {
                    let mut skier = Rider {
                        s: g.s - 2.7,
                        x: end * side,
                        ..start
                    };
                    skier.check_ski_gate(&start);
                    let mut after = Rider {
                        s: g.s + 0.01,
                        ..skier
                    };
                    after.check_ski_gate(&skier);
                    assert_eq!(
                        (after.next_gate, after.missed),
                        (i + 1, errors),
                        "gate {} endpoint {end}",
                        i + 1
                    );
                }
            }
        })
    });
}
