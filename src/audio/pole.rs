//! Der Schützer trifft den Schaft. Nur wenn das Gelenk ganz umklappt,
//! folgt das zweite, deutlich breitere Geräusch auf der Piste.
use super::{foley::Point, AtomicU32, AtomicU64, Relaxed, WIND_RANGE};
use crate::{race::blend, slalom::pole::snow_contact};

// Vier verschiedene Verläufe von Kontakt und Schneeschlag. Jede
// Aufnahme wird vor dem Start dekodiert, nie im Audioblock.
const TAKES: [(&[u8], &[u8]); 4] = [
    (
        include_bytes!("../../assets/ton/schutz.mp3"),
        include_bytes!("../../assets/ton/schaft.mp3"),
    ),
    (
        include_bytes!("../../assets/ton/schutz1.mp3"),
        include_bytes!("../../assets/ton/schaft1.mp3"),
    ),
    (
        include_bytes!("../../assets/ton/schutz2.mp3"),
        include_bytes!("../../assets/ton/schaft2.mp3"),
    ),
    (
        include_bytes!("../../assets/ton/schutz3.mp3"),
        include_bytes!("../../assets/ton/schaft3.mp3"),
    ),
];

// Zwei Stangen einer Vertikale können in dasselbe Bild fallen. Die
// Rennzeit im oberen Wort erhält ihren Abstand im Audioblock.
#[derive(Default)]
pub(super) struct Contacts {
    hits: [AtomicU64; 2],
    block: AtomicU32,
}

impl Contacts {
    // Gleicher Bewegungsverlauf wie die vorgestreckte Hand. Beim
    // Andriften und bei großem Torabstand geht der Wert gegen null.
    pub fn approach(&self, block: f32) {
        self.block.store(block.to_bits(), Relaxed);
    }

    pub fn push(&self, side: f32, strength: f32, height: f32, speed: f32, time: f32) -> bool {
        if strength <= 0.
            || ![side, strength, height, speed, time]
                .into_iter()
                .all(f32::is_finite)
        {
            return false;
        }
        let unit = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
        let event = u32::from_le_bytes([
            unit(0.5 + 0.5 * side),
            unit(height / 2.4),
            unit(speed / WIND_RANGE),
            unit(strength).max(1),
        ]);
        let data = ((time.max(0.).to_bits() as u64) << 32) | event as u64;
        self.hits
            .iter()
            .any(|slot| slot.compare_exchange(0, data, Relaxed, Relaxed).is_ok())
    }
}

struct Strike {
    close: Point,
    tip: Point,
}

pub(super) struct Pole {
    strikes: [Strike; TAKES.len()],
    block: f32,
    target: f32,
    pressure: f32,
    hold: f32,
    bass: [f32; 2],
    smoothing: f32,
    sequence: usize,
}

impl Pole {
    pub fn new(rate: f32) -> Self {
        Self {
            strikes: TAKES.map(|(contact, snow)| Strike {
                close: Point::new(contact, rate),
                tip: Point::new(snow, rate),
            }),
            sequence: 0,
            block: 0.,
            target: 0.,
            pressure: 0.,
            hold: 0.,
            bass: [0.; 2],
            smoothing: 1. - (-std::f32::consts::TAU * 720. / rate).exp(),
        }
    }

    pub fn sync(&mut self, contacts: &Contacts, reset: bool) {
        let mut events = contacts.hits.each_ref().map(|slot| slot.swap(0, Relaxed));
        if reset {
            self.stop();
            return;
        }
        self.target = f32::from_bits(contacts.block.load(Relaxed));
        events.sort_unstable();
        let mut first = None;
        for data in events.into_iter().filter(|v| *v != 0) {
            let time = f32::from_bits((data >> 32) as u32);
            let delay = time - *first.get_or_insert(time);
            self.strike(data as u32, delay.min(0.15));
        }
    }

    fn strike(&mut self, event: u32, offset: f32) {
        let [side, height, speed, strength] = event.to_le_bytes().map(|b| b as f32 / 255.);
        let height = height * 2.4;
        let speed = speed * WIND_RANGE;
        let pace = (speed / 18.).min(1.);
        let high = blend(0.26, 1.16, height);
        let pan = 2. * side - 1.;
        // Ungerade Folge, damit die gleiche Stange bei Links- und
        // Rechtsschwüngen hörbar ist. Kein Nachbar wird abgeschnitten.
        const ORDER: [usize; 9] = [0, 1, 2, 3, 0, 2, 1, 3, 2];
        let index = ORDER[self.sequence % ORDER.len()];
        let take = &mut self.strikes[index];
        let tension = [1., 1.024, 0.981, 1.012, 0.989][self.sequence % 5];
        self.sequence = self.sequence.wrapping_add(1);

        // Der Schutz trifft den hohlen Schaft. Der kurze Nachklang
        // gehört zur Aufnahme und darf vollständig ausschwingen.
        let pitch = (1.01 + 0.046 * pace - 0.086 * high) * tension;
        let level = strength.powf(0.84) * (0.23 + 0.24 * pace);
        take.close.play(pitch, level, 0.78 * pan, 0.068, offset);

        // Die Spitze trifft inzwischen hinter dem Fahrer auf. Die
        // Ankunftszeit folgt dem Gelenk und ca. 4 ms Schalllaufzeit.
        if let Some((delay, velocity)) = snow_contact(height, strength, speed) {
            let force = (velocity / 9.).min(1.).sqrt();
            let gain = (level * (0.92 + 0.65 * force)).min(0.625);
            take.tip.play(
                (0.955 + 0.055 * pace) / tension,
                gain,
                0.46 * pan,
                0.060,
                offset + delay + 0.004,
            );
        } else {
            take.tip.stop();
        }
    }

    // Die Stange teilt sich die oberen Mitten mit dem Schaben der
    // Kanten. Den Grundton unter den Schiern auch beim Treffer behalten.
    pub fn surface(&mut self, i: usize, input: f32) -> f32 {
        if self.pressure == 0. && self.block == 0. {
            self.bass[i] = input;
            return input;
        }
        self.bass[i] += self.smoothing * (input - self.bass[i]);
        let ski = input + 0.53 * self.block * (self.bass[i] - input);
        ski + self.pressure * (0.49 * self.bass[i] - 0.72 * ski)
    }

    pub fn stop(&mut self) {
        self.block = 0.;
        self.target = 0.;
        self.pressure = 0.;
        self.hold = 0.;
        self.bass = [0.; 2];
        for strike in &mut self.strikes {
            strike.close.stop();
            strike.tip.stop();
        }
    }

    pub fn sample(&mut self, dt: f32) -> ([f32; 2], [f32; 2]) {
        let follow = if self.target > self.block { 100. } else { 14. };
        self.block += (self.target - self.block) * (dt * follow).min(1.);
        if self.block < 1e-5 {
            self.block = 0.;
        }
        let mut close = [0.; 2];
        let mut snow = [0.; 2];
        for strike in &mut self.strikes {
            strike.close.mix(dt, &mut close);
            strike.tip.mix(dt, &mut snow);
        }
        // Der erste Kontakt und das Aufsetzen kommen getrennt an.
        // Der Pegel folgt nur den tatsächlich spielenden Aufnahmen.
        let peak = close[0]
            .abs()
            .max(close[1].abs())
            .max(snow[0].abs())
            .max(snow[1].abs());
        let target = (peak * 4.6).min(1.);
        if target > self.pressure {
            self.pressure += (target - self.pressure) * (dt * 3800.).min(1.);
            self.hold = 0.058;
        } else if self.hold > 0. {
            self.hold -= dt;
        } else {
            self.pressure = (self.pressure - dt * 10.).max(0.);
        }
        (close, snow)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Audio, Mixer, Relaxed, Rider};
    use crate::{course::Track, sport::Sport};

    #[test]
    fn ski_touch_after_the_hand_does_not_double_the_hit() {
        Track::Schladming.during(|| {
            Sport::Schi.during(|| {
                let gate = crate::course::gates()[0].s;
                let mut audio = Audio::offline();
                let mut r = Rider {
                    s: gate - 0.6,
                    speed: 15.,
                    ..Default::default()
                };
                audio.slalom_hit(1., 1., 0.9, r.speed, 0.);
                audio.update(true, &r, false);
                r.s = gate + 0.1;
                r.impact = 0.42;
                r.next_gate = 1;
                audio.update(true, &r, false);
                assert_eq!(audio.controls.impact.load(Relaxed), 0);
                r.impact = 0.9;
                audio.update(true, &r, false);
                assert!(audio.controls.impact.load(Relaxed) > 0);
            })
        });
    }

    fn render(side: f32, strength: f32, height: f32, speed: f32) -> Vec<[f32; 2]> {
        let audio = Audio::offline();
        let mut mixer = Mixer::new(48000.);
        audio.slalom_hit(side, strength, height, speed, 0.);
        mixer.sync(&audio.controls);
        (0..12000).map(|_| mixer.sample()).collect()
    }

    #[test]
    fn pole_contact_has_a_direction_and_a_delayed_snow_hit() {
        let energy =
            |frames: &[[f32; 2]], ch: usize| frames.iter().map(|s| s[ch].powi(2)).sum::<f32>();
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let hard = render(side, 1., 1.1, 18.);
            let brush = render(side, 0.21, 1.1, 18.);
            let contact = energy(&hard[..1800], i);
            let snow = energy(&hard[3300..5300], i);
            assert!(contact > 2. * energy(&hard[..1800], 1 - i));
            assert!(snow > 0.30 * contact && energy(&brush[3300..5300], i) == 0.);
            assert!(hard.iter().flatten().all(|v| v.abs() < 0.55));
            assert_eq!(hard.last(), Some(&[0.; 2]));
        }
    }

    #[test]
    fn only_a_fully_folded_pole_hits_the_snow() {
        let (fast, hard) = super::snow_contact(1.1, 1., 18.).unwrap();
        let (slow, soft) = super::snow_contact(1.1, 1., 8.).unwrap();
        let (low, _) = super::snow_contact(0.22, 1., 18.).unwrap();
        assert!((0.07..0.095).contains(&fast));
        assert!(fast < slow && fast < low && low < 0.14);
        assert!(hard >= soft && soft > 0.);
        assert!(super::snow_contact(1.1, 0.62, 18.).is_none());
    }

    #[test]
    fn short_contacts_vary_without_ringing_between_gates() {
        let event = u32::from_le_bytes([255, 115, 93, 255]);
        for rate in [22050., 44100., 48000., 96000.] {
            let mut pole = super::Pole::new(rate);
            let mut hit = || {
                pole.strike(event, 0.);
                let mut first = 0f32;
                for i in 0..(rate * 0.23) as usize {
                    let (guard, tip) = pole.sample(1. / rate);
                    let v = guard[1] + tip[1];
                    assert!(v.is_finite() && v.abs() < 0.55);
                    if (i as f32) < rate * 0.012 {
                        first = first.max(v.abs());
                    } else if (i as f32) > rate * 0.2 {
                        assert_eq!(v, 0.);
                    }
                }
                assert!(first > 0.18);
                first
            };
            assert_ne!(hit(), hit());
            pole.strike(event, 0.);
            pole.stop();
            assert_eq!(pole.sample(1. / rate), ([0.; 2], [0.; 2]));
        }
    }

    #[test]
    fn a_second_touch_does_not_cancel_the_first_folding_pole() {
        let mut pole = super::Pole::new(48000.);
        pole.strike(u32::from_le_bytes([0, 117, 102, 255]), 0.);
        let dt = 1. / 48000.;
        for _ in 0..2000 {
            pole.sample(dt);
        }
        // Eine streifende Berührung rechts überlappt den kräftigen
        // Anschlag links, erreicht aber selbst nie den Schnee.
        pole.strike(u32::from_le_bytes([255, 117, 102, 35]), 0.);
        let mut sum = [0.; 2];
        for i in 2000..5400 {
            let (_, frame) = pole.sample(dt);
            if i > 3300 {
                for ch in 0..2 {
                    sum[ch] += frame[ch].powi(2);
                }
            }
        }
        assert!(sum[0] > sum[1] && sum[1] > 0.);
    }

    #[test]
    fn two_poles_in_one_frame_keep_their_order_and_both_impacts() {
        let c = super::Contacts::default();
        // 90 cm Abstand bei 15 m/s. Die beiden Seiten eines Tors
        // werden im Spiel in fester, nicht zeitlicher Reihenfolge geprüft.
        assert!(c.push(1., 1., 0.74, 15., 4.06));
        assert!(c.push(-1., 1., 0.74, 15., 4.));
        let mut pole = super::Pole::new(48000.);
        pole.sync(&c, false);
        let mut peaks = [[0f32; 2]; 4];
        for i in 0..11040 {
            let (close, tip) = pole.sample(1. / 48000.);
            let ms = i / 48;
            let hand = usize::from(ms >= 60);
            let snow = 2 + usize::from(ms >= 150);
            for ch in 0..2 {
                peaks[hand][ch] = peaks[hand][ch].max(close[ch].abs());
                peaks[snow][ch] = peaks[snow][ch].max(tip[ch].abs());
            }
            if !(90..225).contains(&ms) {
                assert_eq!(tip, [0.; 2]);
            }
        }
        for (i, peak) in peaks.into_iter().enumerate() {
            assert!(
                peak[i % 2] > 0.15 && peak[i % 2] > peak[1 - i % 2],
                "{i} {peak:?}"
            );
        }
        pole.sync(&c, false);
        assert!((0..12000).all(|_| pole.sample(1. / 48000.) == ([0.; 2], [0.; 2])));
    }

    #[test]
    fn shin_hit_folds_and_a_muted_block_cancels_the_snow_hit() {
        let c = super::Contacts::default();
        let mut pole = super::Pole::new(48000.);
        for muted in [false, true] {
            assert!(c.push(1., 1., 0.22, 15., 0.));
            pole.sync(&c, false);
            for _ in 0..2500 {
                assert_eq!(pole.sample(1. / 48000.).1, [0.; 2]);
            }
            pole.sync(&c, muted);
            let mut peak = 0f32;
            for _ in 0..9500 {
                peak = peak.max(pole.sample(1. / 48000.).1[1].abs());
            }
            if muted {
                assert_eq!(peak, 0.);
            } else {
                assert!(peak > 0.2);
            }
        }
    }

    #[test]
    fn only_a_nearby_pole_makes_room_in_the_ski_noise() {
        let c = super::Contacts::default();
        let mut pole = super::Pole::new(48000.);
        let dt = 1. / 48000.;
        assert_eq!(pole.surface(0, 0.3), 0.3);
        c.approach(1.);
        pole.sync(&c, false);
        for _ in 0..2000 {
            pole.sample(dt);
            pole.surface(0, 0.);
        }
        assert!(pole.surface(0, 0.3) < 0.20);
        c.approach(0.);
        pole.sync(&c, false);
        for _ in 0..48000 {
            pole.sample(dt);
        }
        assert_eq!(pole.surface(0, 0.3), 0.3);
        assert!(c.push(1., 1., 0.9, 15., 0.));
        pole.sync(&c, false);
        for _ in 0..950 {
            pole.sample(dt);
            pole.surface(0, 0.);
        }
        assert!(pole.surface(0, 0.3) < 0.2);
        pole.stop();
        assert_eq!(pole.surface(0, 0.3), 0.3);
    }

    #[test]
    fn pole_timbre_depends_on_height_and_speed_and_ignores_invalid_events() {
        let guard = render(1., 1., 1.1, 18.);
        assert_ne!(guard[..500], render(1., 1., 0.22, 18.)[..500]);
        assert_ne!(guard[..500], render(1., 1., 1.1, 8.)[..500]);
        assert!(render(1., f32::NAN, 1., 15.).iter().all(|s| *s == [0.; 2]));
    }
}
