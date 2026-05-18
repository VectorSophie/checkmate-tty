use glam::{Mat4, Vec3};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraMode {
    Isometric,
    TopDown,
    Orbit,
    Free,
    Cinematic,
}

pub struct Camera {
    pub target: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
    pub fov_y_degrees: f32,
    pub near: f32,
    pub far: f32,
    pub mode: CameraMode,

    // Smooth interpolation targets
    target_yaw: f32,
    target_pitch: f32,
    target_distance: f32,
    smoothness: f32,
}

impl Camera {
    pub fn new(smoothness: f32) -> Self {
        Self {
            target: Vec3::ZERO,
            yaw: -std::f32::consts::FRAC_PI_4,      // 45° side view
            pitch: std::f32::consts::FRAC_PI_4,      // 45° above
            distance: 14.0,
            fov_y_degrees: 45.0,
            near: 0.1,
            far: 100.0,
            mode: CameraMode::Isometric,
            target_yaw: -std::f32::consts::FRAC_PI_4,
            target_pitch: std::f32::consts::FRAC_PI_4,
            target_distance: 14.0,
            smoothness,
        }
    }

    /// Smooth-step toward targets using exponential decay.
    pub fn update(&mut self, dt: f32) {
        let k = 1.0 - (-self.smoothness * dt).exp();
        self.yaw += (self.target_yaw - self.yaw) * k;
        self.pitch += (self.target_pitch - self.pitch) * k;
        self.distance += (self.target_distance - self.distance) * k;
    }

    pub fn position(&self) -> Vec3 {
        let x = self.distance * self.pitch.cos() * self.yaw.sin();
        let y = self.distance * self.pitch.sin();
        let z = self.distance * self.pitch.cos() * self.yaw.cos();
        self.target + Vec3::new(x, y, z)
    }

    pub fn view_matrix(&self) -> Mat4 {
        Mat4::look_at_rh(self.position(), self.target, Vec3::Y)
    }

    pub fn projection_matrix(&self, aspect: f32) -> Mat4 {
        Mat4::perspective_rh(
            self.fov_y_degrees.to_radians(),
            aspect,
            self.near,
            self.far,
        )
    }

    // --- Controls ---

    pub fn rotate_yaw(&mut self, delta: f32) {
        self.target_yaw += delta;
    }

    pub fn rotate_pitch(&mut self, delta: f32) {
        self.target_pitch =
            (self.target_pitch + delta).clamp(0.05, std::f32::consts::FRAC_PI_2 - 0.05);
    }

    pub fn zoom(&mut self, delta: f32) {
        self.target_distance = (self.target_distance + delta).clamp(4.0, 30.0);
    }

    pub fn reset(&mut self) {
        self.target_yaw = -std::f32::consts::FRAC_PI_4;
        self.target_pitch = std::f32::consts::FRAC_PI_4;
        self.target_distance = 14.0;
        self.mode = CameraMode::Isometric;
    }

    pub fn set_top_down(&mut self) {
        self.target_pitch = std::f32::consts::FRAC_PI_2 - 0.01;
        self.target_distance = 14.0;
        self.mode = CameraMode::TopDown;
    }

    pub fn set_isometric(&mut self) {
        self.target_yaw = -std::f32::consts::FRAC_PI_4;
        self.target_pitch = std::f32::consts::FRAC_PI_4;
        self.mode = CameraMode::Isometric;
    }

    /// Instantly set yaw (bypasses smoothing — useful for diagnostics/bench).
    pub fn set_yaw_instant(&mut self, yaw: f32) {
        self.yaw = yaw;
        self.target_yaw = yaw;
    }

    pub fn orbit_tick(&mut self, dt: f32, speed: f32) {
        if self.mode == CameraMode::Orbit {
            self.target_yaw += speed * dt;
            self.yaw = self.target_yaw; // instant for orbit
        }
    }
}
