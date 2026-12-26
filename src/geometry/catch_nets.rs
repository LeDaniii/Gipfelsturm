//! Gestaffelte Fangnetze hinter der ersten Bande. Alle Felder werden beim
//! Streckenaufbau in denselben statischen Puffer wie die übrigen Netze gelegt.
use super::*;
use crate::course::{self, Track};

// Pro Fünf-Meter-Feld und Seite gilt die stärkste benötigte Absicherung.
// So stehen im Übergang von einer Landung in eine Kurve keine Doppelpfosten.
pub(super) fn extra_rows(s: f32, side: f32) -> usize {
    let info = course::info();
    if course::slalom() || s < 40. || s + 8. > info.length - 6. {
        return 0;
    }

    let mid = s + 2.5;
    let mut rows = 0;
    for &apex in info.turns {
        let d = mid - apex;
        if !(-26. ..45.).contains(&d) {
            continue;
        }
        let bend = frame(apex).curvature;
        if side == -bend.signum() {
            let tight = bend.abs() >= 0.008 && (-11. ..30.).contains(&d);
            rows = rows.max(if tight { 2 } else { 1 });
        }
    }
    // Nur die vier markierten Sprünge, auch an den Kamelbuckeln. Die
    // hohen Schanzen wie der Russisprung brauchen einen längeren Auslauf.
    for &(crest, height, span) in info.ramps {
        let d = mid - crest;
        let end = (span * 4.).max(76.) + 28. * (height - 1.5).max(0.);
        if (-8. ..end).contains(&d)
            && info
                .lips
                .iter()
                .any(|&lip| (lip..=lip + 15.).contains(&crest))
        {
            rows = rows.max(if (7. ..end - 12.).contains(&d) { 2 } else { 1 });
        }
    }
    // Die gepolsterten Stützen der Streckenportale belegen beide Randstreifen.
    if rows > 0 {
        let portals: &[f32] = match course::active() {
            Track::Saslong => &[1754.],
            Track::Stelvio => &[1989.],
            Track::Kandahar => &[2770.],
            Track::Corviglia => &[96., 1370., 2905.],
            Track::Nationale => &[115., 1042., 1622., 2977.],
            _ => crate::tour::active().map_or(&[] as &[f32], |v| &v.arches),
        };
        if portals.iter().any(|&at| (s - 2. ..s + 9.5).contains(&at)) {
            return 0;
        }
    }
    rows
}

// Vor festen Tribünen und an Hütten allmählich enger zusammenrücken.
// An der Stelvio stehen zudem Flutlichtmasten 2,6 m neben der Piste.
fn room(s: f32, side: f32) -> f32 {
    if stelvio() {
        return 0.;
    }
    let mut space: f32 = 1.;
    for g in crate::audience::groups(course::active()) {
        if g.stand {
            space = space.min(blend(31., 44., (s - g.s).abs()));
        }
    }
    for &(at, sign) in chalets() {
        if sign == side {
            space = space.min(blend(10., 21., (s - at).abs()));
        }
    }
    space
}

// Den ganzen Zuschauerblock mitsamt Fahnen sowie einzelne Bäume und Steine
// hinter der letzten Reihe halten, auch am Übergang zweier Geländeabschnitte.
pub(super) fn setback(s: f32, side: f32, radius: f32) -> f32 {
    let mut t = ((s - radius - 2.5) / 5.).floor() * 5.;
    let mut shift: f32 = 0.;
    while t <= s + radius {
        if extra_rows(t, side) > 0 {
            shift = shift.max(0.94 + 1.46 * room(t, side));
        }
        t += 5.;
    }
    shift
}

fn point(s: f32, side: f32, outer: bool, sag: f32) -> (Vec3, Vec3) {
    let space = room(s, side);
    let offset = if outer {
        1.85 + 1.55 * space
    } else {
        1.19 + 0.63 * space
    };
    let width = half_width(s);
    let foot = ground(s, side * (width + offset + 0.09 * sag));
    let edge = track(s, side * width);
    let front = if course::active() == Track::Streif && hahnenkamm::fenced(s) {
        hahnenkamm::net_height(s)
    } else {
        1.23
    };
    // Das Tragseil folgt dem Hang. Kleine Schneehaufen wirken sich nur
    // auf den unteren Saum aus. Auch talseitig bleibt die Staffelung sichtbar.
    let y = (edge.y + (front + 0.93).max(2.62)).max(foot.y + 1.96) + if outer { 1.19 } else { 0. }
        - 0.14 * sag;
    (foot.with_y(y), foot + Vec3::Y * 0.055)
}

// Das Richtungsschild ragt knapp 2,5 m über die Pistenkante hinaus.
// Bei schmalen Randstreifen kann auch die äußere Reihe darunter stehen.
pub(super) fn sign_lift(s: f32, side: f32, foot: Vec3) -> f32 {
    let rows = extra_rows((s / 5.).floor() * 5., side);
    if rows == 0 {
        return 0.;
    }
    let outer = rows == 2 && room(s, side) < 0.5;
    let (top, _) = point(s, side, outer, 0.);
    (top.y + 0.24 - (foot.y + 1.46)).max(0.)
}

fn panel(m: &mut Mesh, s: f32, side: f32, outer: bool, last: bool) {
    let y = Vec3::Y;
    let (pole, cloth, border, density) = if outer {
        (0x364856, 0xe52323, 0xc9221d, 6.6)
    } else {
        (0xc02e18, 0xff5016, 0xff691c, 7.6)
    };
    let post = |m: &mut Mesh, (top, foot): (Vec3, Vec3)| {
        m.beam(foot - y * 0.29, top + y * 0.19, 0.084, pole);
        m.block(top + y * 0.14, vec3(0.095, 0.115, 0.095), 0xffad27);
    };
    let mut a = point(s, side, outer, 0.);
    post(m, a);
    for k in 0..5 {
        let t = s + k as f32;
        let u = (k + 1) as f32 / 5.;
        let b = point(t + 1., side, outer, 4. * u * (1. - u));
        let n = -side * frame(t + 0.5).right();
        let (l, r) = (k as f32 * density, (k + 1) as f32 * density);
        m.quad(
            [a.0, b.0, b.1, a.1],
            n,
            rgb(cloth),
            0.,
            NET,
            [
                vec2(l, 0.),
                vec2(r, 0.),
                vec2(r, (b.0.y - b.1.y) * density),
                vec2(l, (a.0.y - a.1.y) * density),
            ],
        );
        // Flaches Gurtband statt eines Vollprofils pro Meter.
        for (p, q, width) in [(a.0, b.0, 0.067), (a.1, b.1, 0.034)] {
            let v = y * (0.5 * width);
            m.quad(
                [p + v, q + v, q - v, p - v],
                n,
                rgb(border),
                0.,
                0.,
                uvs(0., 0., 1., 1.),
            );
        }
        a = b;
    }
    if last {
        post(m, a);
    }
}

pub(super) fn build(m: &mut Mesh, s: f32, side: f32) -> bool {
    let rows = extra_rows(s, side);
    if rows == 0 {
        return false;
    }
    let next = extra_rows(s + 5., side);
    // Hinterste Reihe zuerst für die Transparenz. Die Pfosten um ein
    // halbes Feld versetzen, damit sie auch in Fahrtrichtung erkennbar sind.
    if rows == 2 {
        panel(m, s + 2.5, side, true, next < 2);
    }
    panel(m, s, side, false, next == 0);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_follow_the_three_landing_marks_on_all_downhills() {
        for track in course::ALL {
            track.during(|| {
                for mark in course::jump_marks() {
                    for d in [16., 32., 51.] {
                        let s = mark + d;
                        for side in [-1., 1.] {
                            let field = (s / 5.).floor() * 5.;
                            assert_eq!(extra_rows(field, side), 2, "{track:?} {s} m");
                            let edge = frame(s).at(side * half_width(s));
                            let (middle, _) = point(s, side, false, 0.);
                            let (back, foot) = point(s, side, true, 0.);
                            let across = side * frame(s).right();
                            assert!((middle - edge).dot(across) > 1.);
                            assert!((back - middle).dot(across) > 0.6);
                            assert!(back.y > middle.y && middle.y > edge.y + 2.5);
                            let x = (foot - frame(s).p).dot(frame(s).right());
                            assert!((foot.y - hill(s, x) - 0.055).abs() < 0.01);
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn outside_of_bends_only_and_clear_of_start_runout_and_slalom() {
        Track::Streif.during(|| {
            for apex in [594., 1783., 1987.] {
                let outside = -frame(apex).curvature.signum();
                let field = (apex / 5.).floor() * 5.;
                assert!(extra_rows(field, outside) > 0);
                assert_eq!(extra_rows(field, -outside), 0);
            }
            for side in [-1., 1.] {
                for s in [0., 1050., length() - 5., length(), length() + 50.] {
                    assert_eq!(extra_rows(s, side), 0);
                }
            }
        });
        for track in course::SLALOMS {
            track.during(|| {
                for s in (0..length() as usize).step_by(5) {
                    assert_eq!(extra_rows(s as f32, 1.), 0);
                }
            });
        }
    }

    #[test]
    fn both_rows_meet_at_section_boundaries_with_separate_translucent_cloth() {
        Track::Streif.during(|| {
            let mut mesh = Mesh::default();
            for s in [195., 200.] {
                assert!(build(&mut mesh, s, 1.));
            }
            assert!(mesh.v.iter().all(|v| v.p.is_finite() && v.n.is_finite()));
            assert!(mesh.i.iter().all(|&i| mesh.v[i as usize].kind != NET));
            let cloth: Vec<_> = mesh
                .translucent
                .iter()
                .map(|&i| mesh.v[i as usize])
                .collect();
            assert!(cloth.iter().all(|v| v.kind == NET));
            assert_eq!(cloth.len(), 4 * 5 * 6);
            for start in [0, 30] {
                assert_eq!(cloth[start + 25].p, cloth[start + 60].p);
                assert_eq!(cloth[start + 26].p, cloth[start + 65].p);
            }
        });
    }
}
