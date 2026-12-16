//! Sprunglauf nutzt denselben Audiothread wie die übrigen Schneesportarten.
use super::*;
impl Audio {
    #[allow(clippy::too_many_arguments)]
    pub fn jumping(
        &mut self,
        scene: MusicScene,
        muted: bool,
        music: u8,
        speed: f32,
        progress: f32,
        air: bool,
        lean: f32,
        impact: f32,
        brake: f32,
    ) {
        self.controls.muted.store(muted, Relaxed);
        self.set_scene(
            music,
            scene,
            crowd::jump_listener(scene, progress, speed),
            0,
        );
        let moving = scene == MusicScene::Race && speed > 0.;
        let speed = if speed.is_finite() {
            speed.clamp(0., WIND_RANGE)
        } else {
            0.
        };
        let lean = if lean.is_finite() {
            lean.clamp(-1., 1.)
        } else {
            0.
        };
        let brake = if brake.is_finite() {
            brake.clamp(0., 1.)
        } else {
            0.
        };
        // Im Anlauf klingt die glatte Eisspur heller als der Landeschnee.
        self.controls.surface.store(
            u32::from_le_bytes([
                if progress < 0. { 230 } else { 20 },
                if progress < 0. { 0 } else { 64 },
                2,
                (brake * 255.) as u8,
            ]),
            Relaxed,
        );
        let motion = if moving {
            u32::from_le_bytes([
                (speed / WIND_RANGE * 255.) as u8,
                if air { 0 } else { 255 },
                ((0.09 + 0.12 * lean.abs() + 0.79 * brake) * 255.) as u8,
                (127. + 127. * lean) as u8,
            ])
        } else {
            0
        };
        self.controls.motion.store(motion, Relaxed);
        if moving && !muted && impact.is_finite() && impact > self.last_impact + 0.035 {
            self.controls
                .impact
                .fetch_max((impact.clamp(0., 1.) * 255.) as u32, Relaxed);
        }
        self.last_impact = if moving { impact.max(0.) } else { 0. };
    }
}
