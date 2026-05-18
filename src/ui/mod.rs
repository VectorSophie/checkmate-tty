pub mod panels;
pub mod status;

use crossterm::style::Color;

use crate::render::framebuffer::FrameBuffer;

pub fn draw_border(fb: &mut FrameBuffer, x: u16, y: u16, w: u16, h: u16, color: Color) {
    let bg = Color::Reset;

    // Top/bottom edges
    for dx in 0..w {
        fb.write_str(x + dx, y, "─", color, bg);
        fb.write_str(x + dx, y + h - 1, "─", color, bg);
    }
    // Left/right edges
    for dy in 1..h - 1 {
        fb.write_str(x, y + dy, "│", color, bg);
        fb.write_str(x + w - 1, y + dy, "│", color, bg);
    }
    // Corners
    fb.write_str(x, y, "┌", color, bg);
    fb.write_str(x + w - 1, y, "┐", color, bg);
    fb.write_str(x, y + h - 1, "└", color, bg);
    fb.write_str(x + w - 1, y + h - 1, "┘", color, bg);
}
