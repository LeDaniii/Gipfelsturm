//! Hörposition. Beide Windaufnahmen laufen bei einem Kamerawechsel weiter.
//! Schalenresonanz, Körperleitung und Außenwelt haben getrennte Signalwege.
use super::sample::Loop;
use std::f32::consts::TAU;

// Atem am Start und in Fahrt um 2,5 dB absenken. Der Perspektivwechsel bleibt erhalten.
const BREATH_GAIN: f32 = 0.75;

pub(super) struct Perspective {
    outside: Loop,
    shell: Loop,
    mountain: Loop,
    preparation: Loop,
    pub helmet: f32,
    target: [f32; 3],
    tuck: f32,
    ambience: f32,
    step: f32,
    // Gedämpfter Schall von außen, Körperschall aus Bindung und Schuh,
    // Strömung bei eingezogenem Kopf, Lautsprecher und Publikumsgeräusch.
    shell_low: [f32; 2],
    transmitted: [f32; 2],
    vent_low: [f32; 2],
    world_low: [f32; 2],
    filters: [f32; 4],
}

impl Perspective {
    pub fn new(rate: f32) -> Self {
        Self {
            outside: Loop::new(include_bytes!("../../assets/ton/wind.mp3"), rate, 0.28),
            shell: Loop::new(include_bytes!("../../assets/ton/helm.mp3"), rate, 0.46),
            mountain: Loop::new(include_bytes!("../../assets/ton/berg.mp3"), rate, 0.06),
            preparation: Loop::new(include_bytes!("../../assets/ton/atem.mp3"), rate, 0.10),
            helmet: 0.,
            tuck: 0.,
            ambience: 0.,
            target: [0.; 3],
            step: (0.16 * rate).recip(),
            shell_low: [0.; 2],
            transmitted: [0.; 2],
            vent_low: [0.; 2],
            world_low: [0.; 2],
            filters: [3050., 370., 1280., 2260.].map(|hz| 1. - (-TAU * hz / rate).exp()),
        }
    }

    pub fn sync(&mut self, word: u32, muted: bool) {
        let [helmet, tuck, summit, _] = word.to_le_bytes();
        self.target = [helmet as f32, tuck as f32 / 255., summit as f32 / 255.];
        if muted {
            self.helmet = self.target[0];
            self.ambience = 0.;
            self.shell_low = [0.; 2];
            self.transmitted = [0.; 2];
            self.vent_low = [0.; 2];
            self.world_low = [0.; 2];
        }
    }

    pub fn wind(&mut self, velocity: f32, turn: f32, pass: f32, exposed: bool) -> [f32; 2] {
        let advance = |a: &mut f32, b: f32| *a += (b - *a).clamp(-self.step, self.step);
        advance(&mut self.helmet, self.target[0]);
        advance(&mut self.tuck, self.target[1]);
        advance(&mut self.ambience, self.target[2]);
        let head = self.helmet;
        let summit = if self.ambience > 0. {
            let breath = self.preparation.next(0.76)[0] * BREATH_GAIN;
            self.mountain.next(1.).map(|v| {
                self.ambience * (v * (0.014 - 0.004 * head) + breath * (0.002 + 0.009 * head))
            })
        } else {
            [0.; 2]
        };
        if velocity <= 0. {
            return summit;
        }
        let flow = velocity * (0.033 + 0.008 * velocity) * if exposed { 1.33 } else { 1. };
        let air = self.outside.next(0.78 + 0.38 * velocity + 0.12 * pass);
        let ear = self.shell.next(0.8 + 0.35 * velocity - 0.045 * self.tuck);
        let gust = flow * (1. - 0.16 * self.tuck) + pass * 0.043;
        std::array::from_fn(|i| {
            let outer = air[i] * (1. - head * 0.82);
            // In der Hocke liegt der Kopf im Windschatten der Hände. Beim
            // Aufrichten öffnen sich die Lüftungsschlitze akustisch wieder.
            self.vent_low[i] += self.filters[2] * (ear[i] - self.vent_low[i]);
            let muffled = ear[i] + (self.vent_low[i] - ear[i]) * 0.47 * self.tuck;
            let side = if i == 0 { -turn } else { turn };
            let inner = muffled * head * (1.38 + 0.17 * side) * (1. - 0.13 * self.tuck);
            summit[i] + gust * (outer + inner)
        })
    }

    pub fn near(&mut self, i: usize, base: f32, hit: f32, breath: f32, world: f32) -> f32 {
        let breath = breath * BREATH_GAIN;
        if self.helmet == 0. {
            return base + hit + breath * 0.60 + world;
        }
        let low = |a: &mut f32, value: f32, k: f32| {
            *a += k * (value - *a);
            if a.abs() < 1e-14 {
                *a = 0.;
            }
            *a
        };
        let filtered = low(&mut self.shell_low[i], base + hit, self.filters[0]);
        let bone = low(&mut self.transmitted[i], base * 0.57 + hit, self.filters[1]);
        let arena = low(&mut self.world_low[i], world, self.filters[3]);
        let close = 0.27 * base + 0.57 * hit + 0.69 * filtered + 0.85 * bone;
        let outside = 0.36 * world + 0.51 * arena;
        let external = base + hit + world + breath * 0.60;
        let helmet = close + outside + breath * 1.45;
        external + self.helmet * (helmet - external)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helmet_changes_wind_spectrum_and_moves_breath_closer() {
        let mut a = Perspective::new(48000.);
        let mut b = Perspective::new(48000.);
        b.sync(1, false);
        let mut power = [0.; 3];
        for i in 0..48000 {
            let x = a.wind(0.82, 0., 0., true)[0];
            let y = b.wind(0.82, 0., 0., true)[0];
            if i >= 10000 {
                power[0] += x * x;
                power[1] += y * y;
                power[2] += x * y;
            }
        }
        let correlation = power[2] / (power[0] * power[1]).sqrt();
        assert!(correlation.abs() < 0.7);
        let breath = |m: &mut Perspective| m.near(0, 0., 0., 0.1, 0.);
        assert!(breath(&mut b) > 2. * breath(&mut a));
        let fans = |m: &mut Perspective| m.near(0, 0., 0., 0., 0.1);
        assert!(fans(&mut b) < 0.6 * fans(&mut a));
    }
}
