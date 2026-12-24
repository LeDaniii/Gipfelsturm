//! Kurze Geräusche an Ausrüstung und Schnee. Der Audiothread bekommt pro
//! Block die bereits gesammelten Kontakte und taktet die Folgeschläge selbst.
use super::{sample::Hit, Cue, SKI_START};

const TUBE: &[u8] = include_bytes!("../../assets/ton/stange.mp3");
pub(super) const SNOW: &[u8] = include_bytes!("../../assets/ton/schlag.mp3");
const PICK: &[u8] = include_bytes!("../../assets/ton/stock.mp3");

// Pro Kontaktpunkt ein Abspielkopf. Der Ort im Stereobild kommt vom
// Fahrer, auch wenn die zugrunde liegende Aufnahme bereits zweikanalig ist.
pub(super) struct Point {
    hit: Hit,
    gains: [f32; 2],
    age: f32,
    duration: f32,
    fade: f32,
}

impl Point {
    pub fn new(data: &'static [u8], rate: f32) -> Self {
        Self {
            hit: Hit::new(data, rate),
            gains: [0.; 2],
            age: 0.,
            duration: 0.,
            fade: 0.,
        }
    }

    pub fn play(&mut self, pitch: f32, gain: f32, pan: f32, duration: f32, delay: f32) {
        self.hit.play(pitch);
        let side = 0.41 * pan.clamp(-1., 1.);
        self.gains = [0.5 - side, 0.5 + side].map(|g| gain * g.sqrt());
        self.age = -delay;
        self.duration = duration;
        self.fade = 3. / duration;
    }

    pub fn stop(&mut self) {
        self.hit.stop();
        self.age = 0.;
        self.duration = 0.;
    }

    pub fn mix(&mut self, dt: f32, out: &mut [f32; 2]) {
        if self.age >= self.duration {
            return;
        }
        let t = self.age;
        self.age += dt;
        if t < 0. {
            return;
        }
        let [l, r] = self.hit.next();
        let fade = ((self.duration - t) * self.fade).min(1.);
        let mono = 0.5 * (l + r) * fade;
        out[0] += self.gains[0] * mono;
        out[1] += self.gains[1] * mono;
    }
}

pub(super) struct Foley {
    dt: f32,
    latch: Point,
    gate: Point,
    left_pick: Point,
    right_pick: Point,
    step: Point,
    landing: Point,
    compressed: bool,
}

impl Foley {
    pub fn new(rate: f32) -> Self {
        Self {
            dt: rate.recip(),
            latch: Point::new(include_bytes!("../../assets/ton/riegel.mp3"), rate),
            gate: Point::new(TUBE, rate),
            left_pick: Point::new(PICK, rate),
            right_pick: Point::new(PICK, rate),
            step: Point::new(SNOW, rate),
            landing: Point::new(SNOW, rate),
            compressed: false,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sync(
        &mut self,
        events: u32,
        gate: u32,
        plant: bool,
        skate: u32,
        impact: f32,
        motion: [f32; 7],
        muted: bool,
    ) {
        let [speed, contact, _, lean, ice, fresh, load] = motion;
        if muted || events & (1 << Cue::Go as u32) != 0 {
            self.latch.stop();
            self.gate.stop();
            self.left_pick.stop();
            self.right_pick.stop();
            self.step.stop();
            self.landing.stop();
            self.compressed = muted && load > 1.4;
            if muted {
                return;
            }
            if events & SKI_START != 0 {
                // Schalter links am Starthaus. Erst beim Auslenken der Stange.
                self.latch
                    .play(1.34, 0.117, -0.62, 0.052, crate::start::SKI_RELEASE);
            } else {
                // Bei der Rodel löst die Sperre sofort und fällt dahinter zurück.
                self.latch.play(0.82, 0.15, -0.42, 0.078, 0.);
                self.gate.play(0.76, 0.087, 0.31, 0.069, 0.224);
            }
        }
        let side = |word: u32| (word & 255) as f32 / 127.5 - 1.;
        if gate != 0 {
            let strength = (gate >> 8) as f32 / 255.;
            self.gate
                .play(0.78 + 0.31 * speed, 0.31 * strength, side(gate), 0.153, 0.);
        }
        if plant {
            // Der Doppelstockschub greift beim Start in beide Matten, später in Schnee.
            let tone = 0.95 + 0.16 * ice + 0.17 * speed - 0.09 * fresh;
            self.left_pick.play(tone, 0.135, -0.74, 0.081, 0.);
            self.right_pick
                .play(tone * 1.076, 0.127, 0.74, 0.074, 0.006);
        }
        if skate != 0 {
            let power = (skate >> 16) as f32 / 255.;
            let pick = ((skate >> 8) & 255) as f32 / 255.;
            let pan = side(skate);
            // Auch nach dem ersten Startsprung setzen die Beläge auf (pan ≈ 0).
            self.step
                .play(1.04 + 0.2 * ice + 0.05 * pan, 0.135 * power, pan, 0.17, 0.);
            if pick > 0. && !plant {
                let tip = if pan < 0. {
                    &mut self.left_pick
                } else {
                    &mut self.right_pick
                };
                tip.play(
                    1.07 + 0.13 * ice + 0.035 * pan,
                    0.145 * power * pick,
                    pan,
                    0.084,
                    0.,
                );
            }
        }
        // Lastspitzen nur beim Einfedern. Die Hysterese verhindert erneute
        // Schläge in derselben Mulde, auch bei sehr kleinen Audioblöcken.
        let compression = contact > 0.9 && speed > 0.18 && load >= 1.94;
        if impact > 0. {
            let pitch = 1.04 - 0.28 * impact + 0.12 * ice - 0.1 * fresh;
            self.landing
                .play(pitch, 0.37 * impact.sqrt(), -0.52 * lean, 0.23, 0.);
        } else if compression && !self.compressed {
            let gain = (0.067 + 0.043 * (load - 1.94) + 0.032 * speed) * (1. - 0.25 * fresh);
            self.landing.play(
                0.72 + 0.21 * speed + 0.09 * ice,
                gain,
                -0.77 * lean,
                0.14,
                0.,
            );
        }
        self.compressed =
            compression || (contact > 0.9 && load > 1.4 && (self.compressed || impact > 0.));
    }

    pub fn sample(&mut self) -> [f32; 2] {
        let mut out = [0.; 2];
        self.latch.mix(self.dt, &mut out);
        self.gate.mix(self.dt, &mut out);
        self.left_pick.mix(self.dt, &mut out);
        self.right_pick.mix(self.dt, &mut out);
        self.step.mix(self.dt, &mut out);
        self.landing.mix(self.dt, &mut out);
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn energy(f: &mut Foley, frames: usize) -> [f32; 2] {
        let mut sum = [0.; 2];
        for _ in 0..frames {
            let frame = f.sample();
            for i in 0..2 {
                sum[i] += frame[i] * frame[i];
            }
        }
        sum
    }

    #[test]
    fn a_compression_loads_the_outer_ski_once_until_release() {
        let mut f = Foley::new(48000.);
        let mut run = |load, contact| {
            f.sync(
                0,
                0,
                false,
                0,
                0.,
                [0.63, contact, 0., 1., 0.4, 0., load],
                false,
            );
            energy(&mut f, 12000)
        };
        assert_eq!(run(2.4, 0.), [0.; 2]);
        let under_load = run(2.4, 1.);
        assert!(under_load[0] > 3. * under_load[1] && under_load[1] > 0.);
        for load in [2.4, 1.65, 2.8, 1.] {
            assert_eq!(run(load, 1.), [0.; 2]);
        }
        assert_eq!(run(2.4, 1.), under_load);
    }

    #[test]
    fn a_landing_is_one_hit_even_at_peak_load() {
        let render = |force, load| {
            let mut f = Foley::new(44100.);
            let motion = [0.63, 1., 0., -0.91, 0., 0., load];
            f.sync(0, 0, false, 0, force, motion, false);
            let e = energy(&mut f, 11500);
            f.sync(0, 0, false, 0, 0., motion, false);
            assert_eq!(energy(&mut f, 11500), [0.; 2]);
            e
        };
        let full = render(1., 3.5);
        assert_eq!(full, render(1., 1.));
        assert!(full[1] > full[0] && full[1] > 2. * render(0.25, 3.5)[1]);
    }

    #[test]
    fn muting_cancels_the_scheduled_latch_and_both_picks() {
        let mut f = Foley::new(48000.);
        f.sync(1 << Cue::Go as u32, 0, true, 0, 0., [0.; 7], false);
        assert!(energy(&mut f, 1000)[0] > 0.);
        f.sync(0, 0, false, 0, 0., [0.; 7], true);
        f.sync(0, 0, false, 0, 0., [0.; 7], false);
        assert_eq!(energy(&mut f, 15000), [0.; 2]);
    }
}
