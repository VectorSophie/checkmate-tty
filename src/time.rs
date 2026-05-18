use std::time::{Duration, Instant};

pub struct FrameTimer {
    last_frame: Instant,
    target_frame_time: Duration,
    pub fps: f32,
    pub dt: f32,
    frame_count: u64,
    fps_accum: f32,
    fps_timer: f32,
}

impl FrameTimer {
    pub fn new(fps_target: u32) -> Self {
        Self {
            last_frame: Instant::now(),
            target_frame_time: Duration::from_secs_f64(1.0 / fps_target as f64),
            fps: 0.0,
            dt: 0.0,
            frame_count: 0,
            fps_accum: 0.0,
            fps_timer: 0.0,
        }
    }

    /// Call at the start of each frame. Returns delta time in seconds.
    pub fn tick(&mut self) -> f32 {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_frame);
        self.last_frame = now;

        self.dt = elapsed.as_secs_f32().min(0.1); // cap at 100ms to avoid spiral of death
        self.frame_count += 1;

        self.fps_accum += 1.0;
        self.fps_timer += self.dt;
        if self.fps_timer >= 0.5 {
            self.fps = self.fps_accum / self.fps_timer;
            self.fps_accum = 0.0;
            self.fps_timer = 0.0;
        }

        self.dt
    }

    /// Sleep the remainder of the frame budget.
    pub fn sleep_remainder(&self) {
        let elapsed = self.last_frame.elapsed();
        if elapsed < self.target_frame_time {
            std::thread::sleep(self.target_frame_time - elapsed);
        }
    }

    pub fn frame_index(&self) -> u64 {
        self.frame_count
    }
}
