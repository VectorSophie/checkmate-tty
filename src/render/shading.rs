use glam::Vec3;
use vcts_ttylib::raster::{ramp_char, ASCII_RAMP, BLOCK_RAMP};
use vcts_ttylib::Color;

pub struct Shader {
    ambient: f32,
    diffuse: f32,
    light_dir: Vec3,
    unicode: bool,
}

impl Shader {
    pub fn new(ambient: f32, diffuse: f32, unicode: bool) -> Self {
        let light_dir = Vec3::new(0.5, 1.0, -0.5).normalize();
        Self { ambient, diffuse, light_dir, unicode }
    }

    /// Compute brightness [0,1] from a surface normal.
    pub fn brightness(&self, normal: Vec3) -> f32 {
        let diffuse = self.diffuse * normal.dot(self.light_dir).max(0.0);
        (self.ambient + diffuse).clamp(0.0, 1.0)
    }

    /// Map brightness to an ASCII/Unicode shading character.
    pub fn shade_char(&self, brightness: f32) -> char {
        ramp_char(brightness, if self.unicode { BLOCK_RAMP } else { ASCII_RAMP })
    }

    /// Combined: normal → shading char.
    pub fn shade(&self, normal: Vec3) -> char {
        self.shade_char(self.brightness(normal))
    }

    /// Map normal to a color by interpolating shadow→primary based on brightness.
    /// Used in half-block mode where color encodes depth instead of ASCII char.
    pub fn shade_to_color(&self, normal: Vec3, primary: Color, shadow: Color) -> Color {
        blend_ansi(self.brightness(normal), shadow, primary)
    }
}

/// Linearly blend two 256-colour palette indices by parameter t ∈ [0,1]
/// (0 = a, 1 = b). Indices 0–15 are the named ANSI colours (e.g. a theme's
/// black background) and, like the terminal default colour, are not
/// interpolated: the result switches from `a` to `b` at t > 0.5.
pub fn blend_ansi(t: f32, a: Color, b: Color) -> Color {
    match (a, b) {
        (Color::Indexed(va), Color::Indexed(vb)) if va >= 16 && vb >= 16 => {
            let v = va as f32 + (vb as f32 - va as f32) * t;
            Color::Indexed(v.round() as u8)
        }
        _ => if t > 0.5 { b } else { a },
    }
}
