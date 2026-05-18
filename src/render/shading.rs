use crossterm::style::Color;
use glam::Vec3;

const RAMP_ASCII: &str = " .:-=+*#%@";
const RAMP_UNICODE: &str = " \u{00B7}\u{2591}\u{2592}\u{2593}\u{2588}";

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
        let ramp = if self.unicode { RAMP_UNICODE } else { RAMP_ASCII };
        let chars: Vec<char> = ramp.chars().collect();
        let idx = (brightness * (chars.len() - 1) as f32) as usize;
        chars[idx.min(chars.len() - 1)]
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

/// Linearly blend two ANSI 256 colors by parameter t ∈ [0,1] (0 = a, 1 = b).
pub fn blend_ansi(t: f32, a: Color, b: Color) -> Color {
    match (a, b) {
        (Color::AnsiValue(va), Color::AnsiValue(vb)) => {
            let v = va as f32 + (vb as f32 - va as f32) * t;
            Color::AnsiValue(v.round() as u8)
        }
        _ => if t > 0.5 { b } else { a },
    }
}
