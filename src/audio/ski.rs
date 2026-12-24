//! Schnee und Eis reagieren je Schi auf Druck, Linie und Entlasten. Die Atemspur
//! bleibt getrennt, damit der Mischer die Perspektive am Helm wechseln kann.
use super::{
    foley,
    sample::{Hit, Loop},
    AtomicU32, AtomicU64, Relaxed, Rider,
};
use crate::race::blend;

#[derive(Default)]
pub(super) struct Controls {
    state: AtomicU64,
    contact: [AtomicU64; 2],
    peaks: [AtomicU32; 2],
}

impl Controls {
    pub fn update(&self, active: bool, r: &Rider, pressure: Option<&crate::slalom::Pressure>) {
        if !active || !crate::sport::ski() {
            self.state.store(0, Relaxed);
            for (contact, peak) in self.contact.iter().zip(&self.peaks) {
                contact.store(0, Relaxed);
                peak.store(0, Relaxed);
            }
            return;
        }
        let lean = r.lean.clamp(-1., 1.);
        // Beim Startsprung und im Schlittschuhschritt heben die Schuhe ab,
        // obwohl der Schwerpunkt weiter der Piste folgt. Die sichtbaren
        // Spuren und die Kontaktgeräusche nutzen dieselbe Auflageprüfung.
        let grounded = if r.air > 0. {
            [false; 2]
        } else if r.s <= 32. || pressure.is_some() && r.shift > 0. {
            crate::rodel::schi::tracks(r).1
        } else {
            [true; 2]
        };
        let ease = if r.finished() {
            (r.speed / 19.).clamp(0., 1.)
        } else {
            1.
        };
        let (skid, lift, flow, chest, effort, forces, normal) = if let Some(p) = pressure {
            let pace = blend(3., 12., r.speed) * (1. - blend(0., 0.05, r.air));
            let load = ((p.load - 0.74) * 0.49).clamp(0., 1.);
            let bite = (0.16 + 0.44 * load + 0.15 * r.brake) * pace;
            let unweight = (-p.compression).clamp(0., 1.) * 0.43;
            let forces = [-1., 1.]
                .map(|side| pace * (0.53 * load + 0.36 * p.setback) * (0.72 - 0.28 * lean * side));
            // Auch zwischen den Toren weiteratmen. Im kurzen Slalom steigt
            // die Atemfrequenz schneller als in der Abfahrt.
            let (chest, flow) =
                (std::f32::consts::TAU * r.time * (0.54 + 0.0025 * r.time.min(90.))).sin_cos();
            let effort = blend(1., 4., r.time)
                * blend(1., 8., r.speed)
                * (0.23 + 0.36 * blend(5., 52., r.time) + 0.21 * load + 0.18 * p.setback);
            (
                lean * bite,
                [unweight; 2],
                flow - 0.62 * p.setback,
                chest,
                effort,
                forces,
                p.load,
            )
        } else {
            let feel = r.ski_feedback();
            let lift = [feel.left, feel.right].map(|h| (h / 0.06).clamp(-1., 1.));
            let forces = lift.map(|h| (0.81 * feel.impact + 0.50 * h.abs()).min(1.));
            (
                feel.skid,
                lift,
                feel.airflow,
                feel.breath,
                feel.effort,
                forces,
                r.streif_load(),
            )
        };
        // Pro Schi einmal im Simulations-Thread abtasten. Auch die Gerade
        // und das Bremsen ohne Lenkeinschlag haben einen eigenen Belag.
        let scrape = (0.73 * lean.abs() + 0.96 * r.brake + 0.038 * r.vx.abs()).min(1.);
        let weight = normal.sqrt() * if r.easing() { 0.65 } else { 1. };
        for (i, side) in [-1., 1.].into_iter().enumerate() {
            let (contact, force) = if grounded[i] {
                let ski = r.ski_response(side);
                let support = (0.77 - 0.44 * lean * side) * weight + 0.55 * ski.load;
                let data = [
                    ski.rattle,
                    ski.release,
                    ski.catch,
                    ski.bank,
                    0.5 * support,
                    ski.polish,
                    ski.rut,
                    scrape,
                ];
                let packed =
                    u64::from_le_bytes(data.map(|x| (255. * x.clamp(0., 1.)).round() as u8));
                let pulse = ski.catch * 0.94 + ski.load * ski.lift * 7.;
                (packed, pulse.max(forces[i] * ease).min(1.))
            } else {
                (0, 0.)
            };
            self.contact[i].store(contact, Relaxed);
            // 0 bedeutet kein neues Bild, 1 bedeutet druckloser Schi.
            self.peaks[i].fetch_max(1 + (255. * force).round() as u32, Relaxed);
        }
        // Die Schi querstellen: S und Lenken zusammen. Der normale
        // Schlupf in einer geschnittenen Kurve bleibt davon unabhängig.
        let drift = blend(0.15, 0.68, lean.abs()) * r.brake.clamp(0., 1.);
        let signed = |x: f32| (x.clamp(-1., 1.) * 127.).round() as i8 as u8;
        self.state.store(
            u64::from_le_bytes([
                signed(skid),
                signed(lift[0]),
                signed(lift[1]),
                signed(flow),
                signed(chest),
                (effort * 255.) as u8,
                (ease * 255.) as u8,
                // 0 = inaktiv, 1 = aktiv ohne Drift, 255 = voll quergestellt.
                1 + (254. * drift).round() as u8,
            ]),
            Relaxed,
        );
    }
}

// Zweipoliger Bandpass. Die festen Resonanzen werden nur beim Öffnen
// des Mischers berechnet. Anregung durch die Schnee- und Eisaufnahmen.
struct Band {
    g: f32,
    damping: f32,
    norm: f32,
    s1: f32,
    s2: f32,
}

impl Band {
    fn new(rate: f32, hz: f32, q: f32) -> Self {
        let g = (std::f32::consts::PI * (hz / rate).min(0.42)).tan();
        let damping = q.recip();
        Self {
            g,
            damping,
            norm: (1. + g * (g + damping)).recip(),
            s1: 0.,
            s2: 0.,
        }
    }

    fn filter(&mut self, input: f32) -> f32 {
        let b = (self.s1 + self.g * (input - self.s2)) * self.norm;
        self.s1 = 2. * b - self.s1;
        self.s2 += 2. * self.g * b;
        self.damping * b
    }
}

struct Edge {
    body: Band,
    binding: Band,
    shavings: Band,
    soft: f32,
    damping: f32,
    force: f32,
    fast: f32,
    slow: f32,
    contact: [f32; 8],
    target: [f32; 8],
    phase: f32,
    rut_depth: f32,
    drift_phase: f32,
    chatter_hit: Hit,
}

impl Edge {
    fn new(rate: f32, pitch: f32) -> Self {
        Self {
            body: Band::new(rate, 102. * pitch, 1.7),
            binding: Band::new(rate, 315. * pitch, 3.1),
            shavings: Band::new(rate, 4830. * pitch, 1.2),
            soft: 0.,
            damping: 1. - (-std::f32::consts::TAU * 1150. / rate).exp(),
            force: 0.,
            fast: 0.,
            slow: 0.,
            contact: [0.; 8],
            target: [0.; 8],
            phase: 0.,
            rut_depth: 0.,
            drift_phase: 0.,
            chatter_hit: Hit::new(foley::SNOW, rate),
        }
    }

    fn sample(
        &mut self,
        dt: f32,
        speed: f32,
        slip: f32,
        drift: f32,
        surface: [f32; 2],
        audio: [f32; 2],
    ) -> f32 {
        // Der Anriss und der Schlag über die Bindung sitzen ausschließlich
        // auf der steigenden Flanke. Eine lang gehaltene Kurve hämmert nicht.
        self.fast += (self.force - self.fast) * (345. * dt).min(1.);
        self.slow += (self.fast - self.slow) * (22. * dt).min(1.);
        let knock = (self.fast - self.slow).max(0.);
        let bite = (self.target[2] - self.contact[2]).max(0.);
        for (level, target) in self.contact.iter_mut().zip(self.target) {
            *level += (target - *level) * (138. * dt).min(1.);
            if (*level - target).abs() < 1e-6 {
                *level = target;
            }
        }
        let [rattle, release, _, bank, support, polish, rut, scrape] = self.contact;
        let [ice, fresh] = surface;
        let [snow, steel] = audio;
        let powder = (fresh + (1. - fresh) * 0.84 * bank).clamp(0., 1.);
        let hard = (ice + (1. - ice) * 0.86 * polish) * (1. - powder);
        // Aufgeschobener Schnee dämpft die scharfen Höhen, am Rand der
        // polierten Rille wandert der Klang auf die andere Schikante.
        self.soft += self.damping * (snow - self.soft);
        let packed = snow + 0.92 * powder * (self.soft - snow);
        let flecks = self.shavings.filter(steel);
        let cut = steel + (0.72 + 0.92 * scrape) * hard * flecks;
        let angle = (scrape + 0.54 * slip).min(1.);
        let weight = 2. * support * speed;
        let grip = (1. - 0.68 * release) * (1. - 0.35 * bank);
        let glide = weight * (0.027 + 0.017 * rut + 0.033 * scrape);
        let shear = weight * (0.009 + 0.058 * angle) + 0.055 * slip;
        let carve = grip
            * (glide * packed * (1. - 0.58 * hard)
                + shear * cut * (0.19 + 0.92 * hard + 0.23 * angle) * (1. - 0.91 * powder));
        let spray = (0.028 * bank + 0.013 * release) * packed + 0.015 * release * cut;
        // Beide Körperschallanteile sind aus demselben Kontakt herausgefiltert.
        let flex = self.body.filter(snow);
        let snap = self.binding.filter(steel);
        let bump = knock * (0.15 * flex + 0.094 * snap + 0.035 * packed);
        let catch = bite * (0.059 * cut + 0.037 * snap + 0.022 * packed);
        // Die Belastung des jeweiligen Außenschis moduliert die Eisaufnahme.
        // Der Schwingungsabstand variiert mit Tempo und Oberflächenstruktur.
        self.phase =
            (self.phase + dt * (31. + 33. * speed + (22. * flex).clamp(-12., 12.))).fract();
        let tick = (1. - 3.8 * (self.phase - 0.5).abs()).max(0.).powi(2);
        let buzz = rattle * (0.11 + 1.79 * tick) * (0.06 * cut + 0.041 * snap);
        // Durch die Rillenwand fällt die Kante kurz ab und schlägt
        // gegenüber wieder an. Der Nachlauf hält auch kurze Querungen
        // hörbar und ist unabhängig von der Größe des Audioblocks.
        self.rut_depth += (rut - self.rut_depth) * (24. * dt).min(1.);
        let wall = ((rut - self.rut_depth).abs() * 3.4).min(1.);
        let grooves = (0.76 * rut + 0.86 * wall).min(1.);
        let pressure = drift * weight * (1. - 0.84 * powder) * (1. - 0.40 * release);
        // Beim Querstellen kommen die Stöße weiter auseinander als
        // beim Vibrieren der Eiskante. Dieselbe Aufnahme läuft weiter.
        let rate = 9. + 13. * speed + 5. * grooves + (12. * flex).clamp(-4., 4.);
        self.drift_phase += dt * rate;
        if self.drift_phase >= 1. {
            self.drift_phase -= 1.;
            if pressure > 0.04 {
                self.chatter_hit
                    .play(1.05 + 0.29 * speed + 0.21 * hard + 0.33 * wall);
            }
        }
        let pulse = (1. - 3.2 * (self.drift_phase - 0.30).abs()).max(0.).powi(2);
        let chatter = pressure
            * (0.49 + 0.26 * hard + 1.34 * grooves)
            * (0.19 + 3.8 * pulse + 0.42 * wall)
            * (0.103 * cut + 0.074 * packed + 0.26 * snap + 0.21 * flex);
        // Kurzer Ausschnitt aus dem Aufsetzgeräusch. Vor dem nächsten
        // Kontakt ausblenden, damit auch im schnellen Drift nichts knackt.
        let hit = self.chatter_hit.next()[0] * (3. - 3.5 * self.drift_phase).clamp(0., 1.);
        let clatter = pressure * (0.14 + 0.22 * hard + 0.55 * grooves) * hit;
        carve + spray + bump + catch + buzz + chatter + clatter
    }
}

pub(super) struct Action {
    snow: Loop,
    ice: Loop,
    breath: Loop,
    edges: [Edge; 2],
    target: [f32; 8],
    levels: [f32; 8],
    active: bool,
    fade: f32,
}

impl Action {
    pub fn new(rate: f32) -> Self {
        Self {
            snow: Loop::new(include_bytes!("../../assets/ton/schnee.mp3"), rate, 0.21),
            ice: Loop::new(include_bytes!("../../assets/ton/eis.mp3"), rate, 0.47),
            breath: Loop::new(include_bytes!("../../assets/ton/atem.mp3"), rate, 0.17),
            edges: [Edge::new(rate, 0.966), Edge::new(rate, 1.034)],
            target: [0.; 8],
            levels: [0.; 8],
            active: false,
            fade: 0.,
        }
    }

    pub fn sync(&mut self, controls: &Controls, muted: bool) {
        let [skid, l, r, flow, chest, effort, ease, active] =
            controls.state.load(Relaxed).to_le_bytes();
        let signed = |v: u8| v as i8 as f32 / 127.;
        self.active = active != 0 && !muted;
        self.target = [
            signed(skid),
            signed(l),
            signed(r),
            signed(flow),
            signed(chest),
            effort as f32 / 255.,
            ease as f32 / 255.,
            active.saturating_sub(1) as f32 / 254.,
        ];
        for (i, edge) in self.edges.iter_mut().enumerate() {
            // Bei mehreren Audioblöcken pro Bild bleibt die Last konstant.
            let value = controls.peaks[i].swap(0, Relaxed);
            edge.target = controls.contact[i]
                .load(Relaxed)
                .to_le_bytes()
                .map(|x| x as f32 / 255.);
            if value != 0 {
                edge.force = (value - 1) as f32 / 255.;
            }
            if !self.active {
                edge.force = 0.;
                edge.target = [0.; 8];
                if muted || self.fade == 0. {
                    edge.fast = 0.;
                    edge.slow = 0.;
                    edge.contact = [0.; 8];
                    edge.phase = 0.;
                    edge.rut_depth = 0.;
                    edge.drift_phase = 0.;
                    edge.chatter_hit.stop();
                }
            }
        }
        if muted || !self.active && self.fade == 0. {
            self.fade = 0.;
            self.levels = [0.; 8];
        }
    }

    pub fn sample(
        &mut self,
        dt: f32,
        velocity: f32,
        contact: f32,
        ice: f32,
        fresh: f32,
    ) -> ([f32; 2], f32, f32) {
        if !self.active && self.fade == 0. {
            return ([0.; 2], 0., 0.);
        }
        self.fade = (self.fade + if self.active { 86. } else { -42. } * dt).clamp(0., 1.);
        for (level, target) in self.levels.iter_mut().zip(self.target) {
            *level += (target - *level) * (92. * dt).min(1.);
            if (*level - target).abs() < 1e-6 {
                *level = target;
            }
        }
        let [skid, left, right, flow, chest, effort, ease, drift] = self.levels;
        // Die Aufnahme bleibt im Flug hörbar. Einziehen hebt die Tonhöhe
        // leicht an, der Körpereinsatz öffnet den Pegel am Brustkorb.
        let lungs = self.breath.next(0.90 + 0.23 * effort + 0.034 * flow);
        let breath = 0.5
            * (lungs[0] + lungs[1])
            * effort
            * ease
            * self.fade
            * (0.022 + 0.017 * flow.abs() - 0.003 * chest);
        let speed = (velocity * (1.63 - 0.53 * velocity)).min(1.05);
        let slip = skid.abs() * speed;
        let snow = self
            .snow
            .next(0.69 + 0.52 * velocity - 0.12 * fresh + 0.07 * slip);
        let steel = self.ice.next(0.75 + 0.38 * velocity + 0.11 * slip);
        let mut out = [0.; 2];
        for (i, edge) in self.edges.iter_mut().enumerate() {
            // Im Rechtsschwung trägt der linke Außenschi mehr Last. Wenn
            // seine Spitze abhebt, bricht auch sein Kratzen kurz ab.
            let outside = if i == 0 { skid } else { -skid };
            let lift = [left, right][i].max(0.);
            let weight = 1. - (1.78 * lift).min(0.92);
            let close = |pair: [f32; 2]| 0.76 * pair[i] + 0.24 * pair[1 - i];
            let sound = edge.sample(
                dt,
                speed,
                slip * (1. + 0.48 * outside),
                drift * (0.64 + 0.36 * outside),
                [ice, fresh],
                [close(snow), close(steel)],
            );
            // Platz für Wind, Musik und den gleichzeitigen Einschlag am Tor.
            let sound = sound / (1. + 7. * sound * sound).sqrt();
            out[i] = self.fade * weight * sound * contact * (velocity * 4.).min(1.);
        }
        (out, self.fade * skid.abs(), breath)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{audio::Audio, course::Track, sport::Sport};

    #[test]
    fn offline_breath_tracks_the_rider_on_all_downhill_skis() {
        let render = |track: Track, sport: Sport, time: f32| {
            track.during(|| {
                sport.during(|| {
                    let mut a = Audio::offline();
                    let mut record = Audio::record_effects();
                    let mut samples = Vec::new();
                    // Im Flug bleibt außer dem Atem nur der geschwindigkeitsabhängige Wind.
                    a.update(
                        true,
                        &Rider {
                            time,
                            s: 368.,
                            speed: 29.,
                            air: 1.,
                            ..Rider::default()
                        },
                        false,
                    );
                    record(&a, &mut samples);
                    assert_eq!(samples.len(), 3200);
                    samples
                })
            })
        };
        for track in crate::course::ALL {
            assert!(
                render(track, Sport::Rodel, 30.) == render(track, Sport::Rodel, 90.),
                "{track:?}"
            );
            let inhale = render(track, Sport::Schi, 30.);
            assert!(inhale != render(track, Sport::Schi, 90.), "{track:?}");
            assert!(inhale == render(track, Sport::Schi, 30.), "{track:?}");
        }
    }

    #[test]
    fn ice_vibration_follows_one_ski_and_the_bite_does_not_repeat() {
        let controls = Controls::default();
        controls
            .state
            .store(u64::from_le_bytes([0, 0, 0, 0, 0, 0, 255, 1]), Relaxed);
        let mut mix = Action::new(48000.);
        let block = |mix: &mut Action, contact: f32| {
            let mut energy = [0.; 2];
            for i in 0..4800 {
                if i % 128 == 0 {
                    mix.sync(&controls, false);
                }
                let (out, _, _) = mix.sample(1. / 48000., 0.8, contact, 1., 0.);
                for (e, v) in energy.iter_mut().zip(out) {
                    *e += v * v;
                }
            }
            energy
        };
        assert_eq!(block(&mut mix, 1.), [0.; 2]);
        controls.contact[0].store(255, Relaxed);
        controls.contact[1].store(255 << 16, Relaxed);
        let [vibration, bite] = block(&mut mix, 1.);
        let [held, decay] = block(&mut mix, 1.);
        assert!(vibration > 0.1 && held > 0.1);
        assert!(bite > 0.001 && decay < 0.001 * bite);
        assert_eq!(block(&mut mix, 0.), [0.; 2]);
        mix.sync(&controls, true);
        assert_eq!(mix.sample(1. / 48000., 0.8, 1., 1., 0.).0, [0.; 2]);
    }

    #[test]
    fn skid_is_directional_and_pressure_does_not_retrigger_on_audio_callbacks() {
        let controls = Controls::default();
        let mut mix = Action::new(48000.);
        let render = |mix: &mut Action, skid: i8, contact: f32| {
            controls.state.store(
                u64::from_le_bytes([skid as u8, 0, 0, 0, 0, 0, 255, 1]),
                Relaxed,
            );
            let mut energy = [0.; 2];
            for i in 0..9600 {
                if i % 128 == 0 {
                    mix.sync(&controls, false);
                }
                let (s, _, _) = mix.sample(1. / 48000., 0.8, contact, 0.7, 0.);
                for (e, v) in energy.iter_mut().zip(s) {
                    *e += v * v;
                }
            }
            energy
        };
        let [left, right] = render(&mut mix, 127, 1.);
        assert!(left > 2. * right);
        let [left, right] = render(&mut mix, -127, 1.);
        assert!(right > 2. * left);
        assert_eq!(render(&mut mix, 0, 0.), [0.; 2]);
        controls.peaks[0].store(256, Relaxed);
        let hit = render(&mut mix, 0, 1.);
        let held = render(&mut mix, 0, 1.);
        assert!(hit[0] > 0.1 && held[0] < hit[0] * 0.01);
        assert_eq!(mix.edges[0].force, 1.);
    }

    #[test]
    fn the_launch_vault_opens_both_ski_contacts() {
        Sport::Schi.during(|| {
            for track in [Track::Streif, Track::Schladming] {
                track.during(|| {
                    let controls = Controls::default();
                    for t in [0.5, 1.] {
                        let r = Rider {
                            time: t * crate::race::SKI_TOUCHDOWN,
                            speed: 6.,
                            ..Rider::new(0.)
                        };
                        let pressure = track.is_slalom().then(|| crate::slalom::pressure(&r));
                        controls.update(true, &r, pressure.as_ref());
                        for foot in &controls.contact {
                            assert_eq!(foot.load(Relaxed) != 0, t == 1.);
                        }
                    }
                });
            }
        });
    }

    #[test]
    fn each_course_uses_local_snow_and_unloads_the_outside_ski() {
        use crate::{
            course,
            race::{piste::Contact, racing_line},
        };
        Sport::Schi.during(|| {
            for track in course::ALL.into_iter().chain(course::SLALOMS) {
                track.during(|| {
                    let s = 0.46 * course::length();
                    let mut r = Rider {
                        s,
                        x: racing_line(s),
                        lean: 0.85,
                        time: 36.,
                        speed: if course::slalom() { 14. } else { 31. },
                        ..Rider::new(0.)
                    };
                    let controls = Controls::default();
                    let read = |rider: &Rider| {
                        let pressure = course::slalom().then(|| crate::slalom::pressure(rider));
                        controls.update(true, rider, pressure.as_ref());
                        controls.contact[0].load(Relaxed).to_le_bytes()
                    };
                    let loaded = read(&r);
                    let response = r.ski_response(-1.);
                    for (byte, level) in [
                        (loaded[0], response.rattle),
                        (loaded[3], response.bank),
                        (loaded[5], response.polish),
                        (loaded[6], response.rut),
                    ] {
                        assert!((byte as f32 / 255. - level).abs() <= 0.002, "{track:?}");
                    }
                    r.contact = Contact::read([24, 0, 0]).unwrap();
                    let eased = read(&r);
                    assert!(eased[4] < loaded[4] && eased[0] <= loaded[0], "{track:?}");
                    r.air = 0.5;
                    assert_eq!(read(&r), [0; 8], "{track:?}");
                    assert!(
                        controls.state.load(Relaxed).to_le_bytes()[5] > 0,
                        "{track:?}"
                    );
                });
            }
        });
    }

    #[test]
    fn breathing_is_a_separate_perspective_track_and_ice_reacts_to_braking() {
        let render = |braking: bool, grounded: bool| {
            let controls = Controls::default();
            controls
                .state
                .store(u64::from_le_bytes([0, 0, 0, 110, 0, 194, 255, 1]), Relaxed);
            let surface =
                u64::from_le_bytes([0, 0, 0, 0, 125, 0, 0, if braking { 255 } else { 0 }]);
            for contact in &controls.contact {
                contact.store(surface, Relaxed);
            }
            let mut action = Action::new(44100.);
            action.sync(&controls, false);
            let mut power = [0.; 2];
            for _ in 0..22050 {
                let (ski, _, breath) =
                    action.sample(1. / 44100., 0.65, if grounded { 1. } else { 0. }, 1., 0.);
                power[0] += ski[0] * ski[0] + ski[1] * ski[1];
                power[1] += breath * breath;
            }
            action.sync(&controls, true);
            assert_eq!(
                action.sample(1. / 44100., 0.65, 1., 1., 0.),
                ([0.; 2], 0., 0.)
            );
            power
        };
        let glide = render(false, true);
        let brake = render(true, true);
        let air = render(true, false);
        assert!(glide[0] > 0. && brake[0] > 2. * glide[0]);
        assert_eq!(air[0], 0.);
        assert!(air[1] > 0.);
        assert_eq!(air[1], brake[1]);
    }

    #[test]
    fn drift_requires_braking_and_steering_on_every_course() {
        use crate::course;
        Sport::Schi.during(|| {
            for track in course::ALL.into_iter().chain(course::SLALOMS) {
                track.during(|| {
                    let controls = Controls::default();
                    let read = |lean: f32, brake: f32| {
                        let s = 0.41 * course::length();
                        let r = Rider {
                            s,
                            x: crate::race::racing_line(s),
                            time: 34.,
                            speed: if track.is_slalom() { 14. } else { 29. },
                            lean,
                            brake,
                            ..Rider::new(0.)
                        };
                        let pressure = track.is_slalom().then(|| crate::slalom::pressure(&r));
                        controls.update(true, &r, pressure.as_ref());
                        controls.state.load(Relaxed).to_le_bytes()[7]
                    };
                    assert_eq!(read(1., 0.), 1);
                    assert_eq!(read(0., 1.), 1);
                    for side in [-1., 1.] {
                        assert_eq!(read(side, 1.), 255);
                    }
                });
            }
        });
    }

    #[test]
    fn drifting_across_ruts_emphasizes_the_loaded_edge_only_on_snow() {
        let energy = |amount: u8, rut: u8, contact: f32| {
            let c = Controls::default();
            c.state.store(
                u64::from_le_bytes([116, 0, 0, 0, 0, 0, 255, amount]),
                Relaxed,
            );
            // Gleiche Auflage auf beiden Seiten, nur der Schräglauf ist gerichtet.
            for e in &c.contact {
                e.store(
                    u64::from_le_bytes([22, 0, 0, 0, 128, 160, rut, 255]),
                    Relaxed,
                );
            }
            let mut action = Action::new(48000.);
            action.sync(&c, false);
            let mut power = [0.; 2];
            for _ in 0..12000 {
                let (ski, _, _) = action.sample(1. / 48000., 0.65, contact, 0.4, 0.);
                for i in 0..2 {
                    power[i] += ski[i] * ski[i];
                }
            }
            power
        };
        let deep = energy(255, 215, 1.);
        let flat = energy(255, 0, 1.);
        let glide = energy(1, 215, 1.);
        assert!(
            deep[0] > 1.20 * flat[0] && deep[0] > 1.4 * glide[0],
            "{deep:?} {flat:?} {glide:?}"
        );
        assert!(deep[0] - glide[0] > deep[1] - glide[1]);
        assert_eq!(energy(255, 215, 0.), [0.; 2]);
    }
}
