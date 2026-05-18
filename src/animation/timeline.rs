/// Simple animation state tracker.
/// For v0.1-v0.4 this is minimal; expanded in v0.6.
pub struct Timeline {
    pub time: f32,
}

impl Timeline {
    pub fn new() -> Self {
        Self { time: 0.0 }
    }

    pub fn advance(&mut self, dt: f32) {
        self.time += dt;
    }
}

impl Default for Timeline {
    fn default() -> Self {
        Self::new()
    }
}
