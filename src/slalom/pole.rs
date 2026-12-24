//! Bewegung des Kippgelenks für Darstellung und Aufschlaggeräusch.
use glam::Vec2;

pub(crate) const STOP: f32 = 1.4;
pub(crate) const STEP: f32 = 1. / 120.;

pub(crate) fn impulse(height: f32, strength: f32, speed: f32) -> (f32, f32) {
    // Ein voller Treffer mit dem Schienbeinschutz drückt die Stange
    // weiter, auch wenn der erste Kontakt weit unten am Schaft liegt.
    let lever = (0.95 + 0.14 * height).min(1.3);
    let push = strength * (1. + 0.54 * (1. - strength));
    let velocity = 2.08 * push * lever * (7.5 + 0.16 * speed.clamp(0., 45.));
    (0.055 * strength, velocity)
}

// Beim Erreichen des Hangs den Anteil des letzten Schritts und die
// Geschwindigkeit vor der Dämpfung zurückgeben.
pub(crate) fn advance(angle: &mut Vec2, velocity: &mut Vec2, dt: f32) -> Option<(f32, f32)> {
    *velocity -= (81. * *angle + 4.85 * *velocity) * dt;
    let before = *angle;
    *angle += *velocity * dt;
    if angle.length_squared() < STOP * STOP {
        return None;
    }
    let distance = angle.length();
    let from = before.length();
    let fraction = ((STOP - from) / (distance - from).max(1e-6)).clamp(0., 1.);
    *angle *= STOP / distance;
    let speed = velocity.length();
    *velocity *= -0.13;
    Some((fraction, speed))
}

// Einmal pro Treffer mit demselben Gelenk wie im Bild vorausrechnen.
// Eine streifende Berührung kehrt vor dem Anschlag um.
pub(crate) fn snow_contact(height: f32, strength: f32, speed: f32) -> Option<(f32, f32)> {
    let (a, v) = impulse(height, strength, speed);
    let (mut angle, mut velocity) = (Vec2::X * a, Vec2::X * v);
    for i in 0..24 {
        if let Some((fraction, speed)) = advance(&mut angle, &mut velocity, STEP) {
            return Some(((i as f32 + fraction) * STEP, speed));
        }
        if velocity.x <= 0. {
            break;
        }
    }
    None
}
