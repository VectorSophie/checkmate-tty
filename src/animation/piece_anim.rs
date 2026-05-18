use glam::Vec3;

use super::tween::Easing;

pub struct PieceMoveAnim {
    pub from: Vec3,
    pub to: Vec3,
    arc_height: f32,
    pub duration: f32,
    pub elapsed: f32,
    easing: Easing,
    pub done: bool,
}

impl PieceMoveAnim {
    pub fn new(from: Vec3, to: Vec3, duration_secs: f32) -> Self {
        let dist = (to - from).length();
        Self {
            from,
            to,
            arc_height: (dist * 0.45).max(0.6),
            duration: duration_secs,
            elapsed: 0.0,
            easing: Easing::EaseInOut,
            done: false,
        }
    }

    pub fn update(&mut self, dt: f32) {
        if self.done { return; }
        self.elapsed = (self.elapsed + dt).min(self.duration);
        if self.elapsed >= self.duration {
            self.done = true;
        }
    }

    /// Returns the world-space XZ lerp position and the arc Y offset separately.
    /// The caller adds PIECE_Y themselves.
    pub fn current_pos(&self) -> Vec3 {
        let t = self.easing.apply(self.elapsed / self.duration.max(1e-6));
        let xz = self.from.lerp(self.to, t);
        let arc_y = self.arc_height * (t * std::f32::consts::PI).sin();
        Vec3::new(xz.x, arc_y, xz.z)
    }
}
