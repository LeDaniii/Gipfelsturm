//! Die Stockspitzen setzen beim Doppelstockschub nach der Ausholbewegung auf.
use super::*;
use crate::biathlon::Runner;
use crate::hochfilzen::LAP;
use crate::race::blend;

impl Audio {
    #[allow(clippy::too_many_arguments)]
    pub fn nordic(
        &mut self,
        id: u8,
        r: &Runner,
        previous: &Runner,
        playing: bool,
        muted: bool,
        music: u8,
        scene: MusicScene,
    ) {
        let timing = playing && r.state == 1;
        // Die Musik tritt beim Anhalten zurück. Die Glocken und Stimmen
        // klingen während der Vorbereitung etwas länger nach.
        let quiet = if timing {
            1 + (254. * blend(0.13, 1.16, r.time - r.since)) as u8
        } else {
            0
        };
        self.controls.muted.store(muted, Relaxed);
        self.set_scene(music, scene, crowd::arena_listener(scene, r, id), quiet);
        self.last_impact = 0.;
        let gliding = playing && matches!(r.state, 0 | 2 | 4);
        let entry = if r.state == 0 && r.lap < 2 {
            (r.s - (LAP - 16.)).max(0.)
        } else {
            0.
        };
        let stride = (1. - r.tuck) * (1. - blend(0., 6., entry));
        let motion = if gliding {
            // Am Ende der Einfahrt gleiten die Schi mit weniger Kantendruck aus.
            let braking = blend(0., 9., entry) * (1. - 0.58 * blend(12., 16., entry));
            // Gepresste Loipe ohne die Eisfelder der Abfahrtsstrecken.
            self.controls.surface.store(
                u32::from_le_bytes([0, 43, 1, (255. * braking) as u8]),
                Relaxed,
            );
            let shift = -(TAU * r.stride - 0.25).cos() * stride;
            let pressure = (1. - shift.abs()) * stride;
            let scrape = 18. + pressure * (25. + 59. * r.effort);
            u32::from_le_bytes([
                (r.speed * 255. / WIND_RANGE) as u8,
                255,
                (scrape + (242. - scrape) * braking) as u8,
                (127. + 72. * shift) as u8,
            ])
        } else {
            0
        };
        self.controls.motion.store(motion, Relaxed);
        if muted || r.time < previous.time {
            return;
        }
        if r.state == 3 && previous.state != 3 && scene == MusicScene::Finish {
            self.play(Cue::Finish);
        }
        if !playing {
            return;
        }
        if r.attempts > previous.attempts && r.attempts <= 10 {
            self.play(if r.hits & (1 << (r.attempts - 1)) != 0 {
                Cue::RhythmGood
            } else {
                Cue::RhythmMiss
            });
        } else if timing
            && (r.beat.floor() > previous.beat.floor()
                || (r.beat > 0. && previous.beat == 0. && r.attempts == r.lap * 5))
        {
            self.play(Cue::Pulse);
        }
        if !gliding || stride < 0.18 {
            return;
        }
        let step = |phase: f32| (2. * phase - 0.39).floor();
        if step(r.stride) > step(previous.stride) {
            let side = if step(r.stride) as i32 & 1 == 0 {
                -1.
            } else {
                1.
            };
            let intensity = (0.50 + 0.48 * r.effort) * stride;
            self.skate_push(side, intensity, 0.);
        }
        if previous.pole < 0.18 && r.pole >= 0.18 {
            self.plant();
            self.play(Cue::DoublePole);
        } else if r.stride.floor() > previous.stride.floor() && !(0.08..0.82).contains(&r.pole) {
            self.plant();
        }
    }
}
