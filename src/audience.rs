//! Die Positionen gelten für die sichtbaren Zuschauer und für den Ton.
use crate::course::Track;

#[derive(Clone, Copy)]
pub struct Group {
    pub s: f32,
    pub side: f32,
    // Die großen Tribünen stehen bereits in den jeweiligen Streckenmodellen.
    pub stand: bool,
}

const fn fans(s: f32, side: f32) -> Group {
    Group {
        s,
        side,
        stand: false,
    }
}
const fn stand(s: f32, side: f32) -> Group {
    Group {
        s,
        side,
        stand: true,
    }
}

// Abstand ab der Ziellinie in Metern und Seite der neuen Auslauftribünen.
// Die Geometrie baut diese Blöcke separat. Nur der Ton benötigt alle
// Zuschauer nacheinander, mit denselben Indizes für die bisherigen Gruppen.
pub(crate) const OUTRUN_STANDS: [(f32, f32); 6] = [
    (44., -1.),
    (46., 1.),
    (61., -1.),
    (63., 1.),
    (78., -1.),
    (80., 1.),
];

pub(crate) fn with_finish(course: Track, downhill_ski: bool) -> impl Iterator<Item = Group> {
    let extra: &[_] = if downhill_ski && !course.is_slalom() && course != Track::Streif {
        &OUTRUN_STANDS
    } else {
        &[]
    };
    let length = course.info().length;
    groups(course).iter().copied().chain(
        extra
            .iter()
            .map(move |&(offset, side)| stand(length + offset, side)),
    )
}

pub fn groups(course: Track) -> &'static [Group] {
    const STREIF: &[Group] = &[
        fans(36., -1.),
        fans(118., 1.),
        fans(144., -1.),
        fans(176., 1.),
        fans(214., -1.),
        fans(244., 1.),
        fans(365., -1.),
        fans(450., 1.),
        fans(523., -1.),
        fans(606., 1.),
        fans(736., 1.),
        fans(775., -1.),
        fans(1080., -1.),
        fans(1578., -1.),
        fans(1618., 1.),
        fans(1655., -1.),
        fans(1696., 1.),
        fans(2147., 1.),
        fans(2460., -1.),
        fans(2514., 1.),
        fans(2536., -1.),
        fans(2565., 1.),
        fans(2614., -1.),
        fans(2655., 1.),
        fans(2696., -1.),
        fans(2740., 1.),
        fans(2783., -1.),
        fans(2814., 1.),
        fans(2846., -1.),
        fans(2930., 1.),
        fans(2974., -1.),
        fans(3007., 1.),
        fans(3026., -1.),
        fans(3042., 1.),
        fans(3062., -1.),
        fans(3084., 1.),
        fans(3108., -1.),
        fans(3126., 1.),
        fans(3145., 1.),
        fans(3157., -1.),
        fans(3178., -1.),
        fans(3199., 1.),
        fans(3210., -1.),
        stand(3226., 1.),
        stand(3230., -1.),
        stand(3243., 1.),
        stand(3247., -1.),
        stand(3261., 1.),
        stand(3265., -1.),
        stand(3279., 1.),
        stand(3283., -1.),
    ];
    const WENGEN: &[Group] = &[
        fans(39., 1.),
        fans(238., -1.),
        fans(671., 1.),
        fans(1133., -1.),
        fans(1447., -1.),
        fans(1508., 1.),
        fans(1618., -1.),
        fans(2084., 1.),
        fans(2180., -1.),
        fans(2462., 1.),
        fans(3056., -1.),
        fans(3473., 1.),
        fans(3810., -1.),
        fans(4140., 1.),
        fans(4320., -1.),
        fans(4384., 1.),
        fans(4420., -1.),
        fans(4451., 1.),
        fans(4477., -1.),
    ];
    const SASLONG: &[Group] = &[
        fans(37., -1.),
        fans(322., 1.),
        fans(685., -1.),
        fans(1079., 1.),
        fans(1392., -1.),
        stand(1729., -1.),
        stand(1780., 1.),
        stand(1901., 1.),
        fans(2256., -1.),
        fans(2531., 1.),
        fans(2930., -1.),
        fans(3202., 1.),
        stand(3384., -1.),
        stand(3410., 1.),
        stand(3436., -1.),
        stand(3455., 1.),
    ];
    const STELVIO: &[Group] = &[
        fans(43., 1.),
        fans(279., -1.),
        fans(637., 1.),
        fans(1090., -1.),
        fans(1488., 1.),
        stand(1864., -1.),
        stand(1931., -1.),
        stand(2014., 1.),
        fans(2279., -1.),
        fans(2590., 1.),
        fans(2960., -1.),
        stand(3170., 1.),
        stand(3196., -1.),
        stand(3222., 1.),
        stand(3259., -1.),
    ];
    const KANDAHAR: &[Group] = &[
        fans(36., -1.),
        fans(364., 1.),
        fans(719., -1.),
        fans(1002., 1.),
        fans(1347., -1.),
        fans(1714., 1.),
        stand(2116., 1.),
        fans(2380., -1.),
        stand(2714., -1.),
        stand(2806., 1.),
        fans(3034., -1.),
        stand(3193., 1.),
        stand(3245., -1.),
        stand(3284., 1.),
        stand(3323., -1.),
    ];
    const CORVIGLIA: &[Group] = &[
        fans(39., -1.),
        fans(181., 1.),
        stand(412., -1.),
        fans(718., 1.),
        fans(1024., -1.),
        stand(1250., 1.),
        stand(1290., -1.),
        stand(1345., 1.),
        stand(1431., -1.),
        stand(1444., 1.),
        fans(1705., -1.),
        stand(2010., 1.),
        fans(2284., -1.),
        stand(2571., 1.),
        fans(2728., -1.),
        stand(2932., 1.),
        stand(2971., -1.),
        stand(3010., 1.),
        stand(3049., -1.),
    ];
    const NATIONALE: &[Group] = &[
        fans(42., -1.),
        fans(268., 1.),
        fans(588., -1.),
        fans(817., 1.),
        stand(984., -1.),
        stand(1055., 1.),
        stand(1129., 1.),
        fans(1220., 1.),
        fans(1390., -1.),
        fans(1587., 1.),
        stand(1793., -1.),
        fans(2116., -1.),
        stand(2266., 1.),
        stand(2314., -1.),
        fans(2492., -1.),
        fans(2836., -1.),
        stand(2983., 1.),
        stand(3065., -1.),
        fans(3305., 1.),
        stand(3502., -1.),
        stand(3541., 1.),
        stand(3580., -1.),
        stand(3606., 1.),
    ];
    const PLANAI: &[Group] = &[
        fans(17., -1.),
        fans(33., 1.),
        fans(84., -1.),
        fans(116., 1.),
        stand(158., -1.),
        fans(194., 1.),
        fans(238., -1.),
        stand(276., 1.),
        fans(315., -1.),
        fans(353., 1.),
        stand(396., -1.),
        fans(428., 1.),
        stand(461., 1.),
        stand(476., -1.),
        stand(492., 1.),
        stand(507., -1.),
        stand(523., 1.),
        stand(538., -1.),
        stand(554., 1.),
        stand(569., -1.),
        stand(585., 1.),
        stand(600., -1.),
        stand(616., 1.),
        stand(631., -1.),
        stand(638., 1.),
        stand(647., -1.),
        stand(649., 1.),
    ];
    match course {
        Track::Schladming => PLANAI,
        Track::Streif => STREIF,
        Track::Lauberhorn => WENGEN,
        Track::Saslong => SASLONG,
        Track::Stelvio => STELVIO,
        Track::Kandahar => KANDAHAR,
        Track::Corviglia => CORVIGLIA,
        Track::Nationale => NATIONALE,
        other => tour_groups(other),
    }
}

fn tour_groups(course: Track) -> &'static [Group] {
    use std::sync::OnceLock;
    static GROUPS: [OnceLock<Vec<Group>>; crate::course::TRACK_COUNT] =
        [const { OnceLock::new() }; crate::course::TRACK_COUNT];
    GROUPS[course as usize].get_or_init(|| {
        let profile = crate::tour::venue(course).unwrap();
        let info = course.info();
        let length = info.length;
        if course.is_slalom() {
            let mut rows = vec![fans(18., -1.), fans(34., 1.)];
            for i in 1..=11 {
                let at = 44. + (length - 180.) * i as f32 / 11.;
                let side = if (i + course as usize) % 2 == 0 {
                    1.
                } else {
                    -1.
                };
                rows.push(if i % 4 == 0 {
                    stand(at, side)
                } else {
                    fans(at, side)
                });
            }
            for i in 0..10 {
                rows.push(stand(
                    length - 109. + i as f32 * 15.,
                    if i % 2 == 0 { 1. } else { -1. },
                ));
            }
            return rows;
        }
        let mut points = vec![fans(40., -1.)];
        for (i, arch) in profile.arches.into_iter().enumerate() {
            let side = if i == 0 { 1. } else { -1. };
            points.push(stand(arch - 32., side));
            points.push(stand(arch + 26., -side));
        }
        for i in 1..16 {
            let at = length * (i as f32 / 16.);
            if points.iter().any(|g| (g.s - at).abs() < 40.) {
                continue;
            }
            points.push(fans(at, if i % 2 == 0 { 1. } else { -1. }));
        }
        for i in 0..8 {
            points.push(stand(
                length - 96. + i as f32 * 14.,
                if i % 2 == 0 { 1. } else { -1. },
            ));
        }
        points.sort_by(|a, b| a.s.total_cmp(&b.s));
        points
    })
}
