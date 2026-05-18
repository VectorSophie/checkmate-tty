use crossterm::style::Color;
use glam::{Vec2, Vec4};

use super::{cell::Cell, framebuffer::FrameBuffer};

/// Project a clip-space Vec4 to screen (x_px, y_px, depth_1_over_z).
/// Returns None if behind camera (w <= 0) or outside the NDC cube.
pub fn clip_to_screen(clip: Vec4, width: u16, height: u16) -> Option<(f32, f32, f32)> {
    if clip.w <= 0.0 {
        return None;
    }
    let ndc_x = clip.x / clip.w;
    let ndc_y = clip.y / clip.w;
    let ndc_z = clip.z / clip.w;

    if ndc_x < -1.0 || ndc_x > 1.0 || ndc_y < -1.0 || ndc_y > 1.0 || ndc_z < -1.0 || ndc_z > 1.0 {
        return None;
    }

    let sx = (ndc_x + 1.0) * 0.5 * (width as f32);
    let sy = (1.0 - ndc_y) * 0.5 * (height as f32);
    let inv_z = 1.0 / clip.w;

    Some((sx, sy, inv_z))
}

/// Signed edge function. Positive if P is to the left of edge AB.
#[inline]
fn edge(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
}

/// Rasterize a triangle into the framebuffer.
/// Vertices are in screen space (pixels). cell_fn produces the Cell to write.
pub fn rasterize_triangle(
    fb: &mut FrameBuffer,
    v0: (Vec2, f32),  // (screen_pos, inv_w)
    v1: (Vec2, f32),
    v2: (Vec2, f32),
    shade0: char,
    shade1: char,
    shade2: char,
    fg0: crossterm::style::Color,
    fg1: crossterm::style::Color,
    fg2: crossterm::style::Color,
    bg: crossterm::style::Color,
) {
    let (p0, w0) = v0;
    let (p1, w1) = v1;
    let (p2, w2) = v2;

    // Bounding box clamped to screen
    let min_x = p0.x.min(p1.x).min(p2.x).floor().max(0.0) as i32;
    let max_x = p0.x.max(p1.x).max(p2.x).ceil().min(fb.width as f32 - 1.0) as i32;
    let min_y = p0.y.min(p1.y).min(p2.y).floor().max(0.0) as i32;
    let max_y = p0.y.max(p1.y).max(p2.y).ceil().min(fb.height as f32 - 1.0) as i32;

    let area = edge(p0, p1, p2);
    if area.abs() < 1e-6 {
        return; // degenerate triangle
    }
    // Back-face culling (area < 0 = back-face in right-handed screen space)
    if area < 0.0 {
        return;
    }

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let p = Vec2::new(px as f32 + 0.5, py as f32 + 0.5);

            let e0 = edge(p1, p2, p);
            let e1 = edge(p2, p0, p);
            let e2 = edge(p0, p1, p);

            if e0 < 0.0 || e1 < 0.0 || e2 < 0.0 {
                continue;
            }

            // Barycentric weights (normalized)
            let l0 = e0 / area;
            let l1 = e1 / area;
            let l2 = e2 / area;

            // Perspective-correct depth interpolation
            let inv_w = l0 * w0 + l1 * w1 + l2 * w2;

            // Interpolate character (pick by max weight for now)
            let ch = if l0 >= l1 && l0 >= l2 { shade0 } else if l1 >= l2 { shade1 } else { shade2 };
            let fg = if l0 >= l1 && l0 >= l2 { fg0 } else if l1 >= l2 { fg1 } else { fg2 };

            let cell = Cell { ch, fg, bg, depth: inv_w };
            fb.write_depth(px as u16, py as u16, cell);
        }
    }
}

/// Rasterize a triangle writing pixel colors to the scene buffer (half-block mode).
/// Vertices are in pixel-space (0..pixel_height for y).
pub fn rasterize_triangle_pixels(
    fb: &mut FrameBuffer,
    v0: (Vec2, f32),
    v1: (Vec2, f32),
    v2: (Vec2, f32),
    c0: Color,
    c1: Color,
    c2: Color,
) {
    let (p0, w0) = v0;
    let (p1, w1) = v1;
    let (p2, w2) = v2;

    let ph = fb.pixel_height() as f32;
    let min_x = p0.x.min(p1.x).min(p2.x).floor().max(0.0) as i32;
    let max_x = p0.x.max(p1.x).max(p2.x).ceil().min(fb.width as f32 - 1.0) as i32;
    let min_y = p0.y.min(p1.y).min(p2.y).floor().max(0.0) as i32;
    let max_y = p0.y.max(p1.y).max(p2.y).ceil().min(ph - 1.0) as i32;

    let area = edge(p0, p1, p2);
    if area.abs() < 1e-6 || area < 0.0 {
        return;
    }

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let p = Vec2::new(px as f32 + 0.5, py as f32 + 0.5);
            let e0 = edge(p1, p2, p);
            let e1 = edge(p2, p0, p);
            let e2 = edge(p0, p1, p);
            if e0 < 0.0 || e1 < 0.0 || e2 < 0.0 {
                continue;
            }
            let l0 = e0 / area;
            let l1 = e1 / area;
            let l2 = e2 / area;
            let inv_w = l0 * w0 + l1 * w1 + l2 * w2;
            let color = if l0 >= l1 && l0 >= l2 { c0 } else if l1 >= l2 { c1 } else { c2 };
            fb.write_pixel(px as u16, py as u16, color, inv_w);
        }
    }
}

/// Draw a line using Bresenham's algorithm (for wireframe).
pub fn draw_line(
    fb: &mut FrameBuffer,
    mut x0: i32,
    mut y0: i32,
    x1: i32,
    y1: i32,
    depth: f32,
    cell: Cell,
) {
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        if fb.in_bounds(x0, y0) {
            let c = Cell { depth, ..cell };
            fb.write_depth(x0 as u16, y0 as u16, c);
        }
        if x0 == x1 && y0 == y1 { break; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x0 += sx; }
        if e2 <= dx { err += dx; y0 += sy; }
    }
}
