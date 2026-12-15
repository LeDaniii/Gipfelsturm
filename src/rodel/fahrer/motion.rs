//! Manuell verfolgte 2D-Punkte der Startsequenz. Die Bildausschnitte und die
//! Brennweite wechseln, deshalb zählen Abstände relativ zur sichtbaren Beinlänge.
//! Die Tiefe kommt aus der Stocklänge und der Gelenkkette, nicht aus den Pixeln.
use super::*;
use crate::race::blend;
use glam::Vec2;

#[derive(Clone, Copy, Default)]
pub(super) struct Motion {
    pub shift: f32,
    pub hands: f32,
    pub spread: f32,
    pub reach: f32,
    pub fold: f32,
}

fn solve(row: &str) -> (f32, Motion) {
    let mut values = row
        .split(',')
        .skip(1)
        .map(|p| p.parse::<f32>().expect("Schistart-Messwert"));
    let time = values.next().unwrap();
    let mut point = || Vec2::new(values.next().unwrap(), values.next().unwrap());
    let (head, hip, a, b, l, r) = (point(), point(), point(), point(), point(), point());
    let middle = (l + r) * 0.5;
    let scale = (0.5 * (hip.distance(l) + hip.distance(r))).max(1.);
    // Die zweite Aufnahme schwenkt von schräg vorne zur Seite.
    let camera = blend(0.7, 2.27, time);
    let sideways = if time < 0. { 0. } else { 0.12 + camera * 0.26 };
    let balance = ((middle.x - hip.x) / scale - sideways).clamp(-0.3, 0.3);
    let reach = ((a.distance(b) / scale - 0.44) * 1.25).clamp(0., 1.);
    let hands = ((a.y - b.y) / scale).clamp(-0.52, 0.52);
    let spread = (((r.x - l.x) / scale - 0.29) * 1.55).clamp(0., 1.);
    let fold = (1.04 - (hip.y - head.y) / scale).clamp(0., 1.);
    (
        time,
        Motion {
            shift: balance,
            hands,
            spread,
            reach,
            fold,
        },
    )
}

pub(super) fn sample(t: f32) -> Motion {
    static DATA: OnceLock<Vec<(f32, Motion)>> = OnceLock::new();
    let keys = DATA.get_or_init(|| {
        include_str!("../../../art/fahrer/schistart.csv")
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .map(solve)
            .collect()
    });
    // Die Nahaufnahme verdeckt am Start die Schuhe. In der Lücke steuern
    // der Doppelstockschub und die feste Auflage der Spitzen den Körper.
    let i = keys
        .partition_point(|(time, _)| *time < t)
        .clamp(1, keys.len() - 1);
    let (a, x) = keys[i - 1];
    let (b, y) = keys[i];
    let f = blend(a, b, t);
    let lerp = |u: f32, v: f32| u + (v - u) * f;
    Motion {
        shift: lerp(x.shift, y.shift),
        hands: lerp(x.hands, y.hands),
        spread: lerp(x.spread, y.spread),
        reach: lerp(x.reach, y.reach),
        fold: lerp(x.fold, y.fold),
    }
}
