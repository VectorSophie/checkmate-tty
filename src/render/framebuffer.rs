use vcts_ttylib::depth::{DepthBuffer, DepthTest};
use vcts_ttylib::raster::{compose_halfblock_depth, PixelCanvas};
use vcts_ttylib::{Attrs, Cell, Color};

/// Frame being built: a vcts-ttylib cell buffer plus the depth state the 3D
/// renderer needs. Diffing against the previous frame is done by the output
/// renderer (`vcts_ttylib::output::Renderer`).
pub struct FrameBuffer {
    pub width: u16,
    pub height: u16,
    /// When true, 3D scene renders at 2× pixel height via half-block chars (▀/▄).
    pub half_block: bool,
    cells: vcts_ttylib::FrameBuffer,
    /// Inverse depth (1/z) per cell. Higher = closer; earlier writes win ties.
    cell_depth: DepthBuffer,
    /// Scene pixels at (width × pixel_height). Empty when !half_block.
    scene: PixelCanvas,
    scene_depth: DepthBuffer,
}

impl FrameBuffer {
    pub fn new(width: u16, height: u16, half_block: bool) -> Self {
        let ph = if half_block { height.saturating_mul(2) } else { 0 };
        let pw = if half_block { width } else { 0 };
        Self {
            width,
            height,
            half_block,
            cells: vcts_ttylib::FrameBuffer::new(width, height),
            cell_depth: DepthBuffer::new(width, height, DepthTest::Greater),
            scene: PixelCanvas::new(pw, ph),
            scene_depth: DepthBuffer::new(pw, ph, DepthTest::Greater),
        }
    }

    pub fn resize(&mut self, width: u16, height: u16) {
        *self = Self::new(width, height, self.half_block);
    }

    /// Pixel height used for 3D projection (2× terminal height in half-block mode).
    #[inline]
    pub fn pixel_height(&self) -> u16 {
        if self.half_block { self.height * 2 } else { self.height }
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as u16) < self.width && (y as u16) < self.height
    }

    pub fn in_bounds_pixel(&self, x: i32, py: i32) -> bool {
        x >= 0 && py >= 0 && (x as u16) < self.width && (py as u16) < self.pixel_height()
    }

    /// Write a scene pixel at pixel-space coordinates (half-block mode only).
    #[inline]
    pub fn write_pixel(&mut self, x: u16, py: u16, color: Color, depth: f32) {
        if self.scene_depth.test_and_set(x as i32, py as i32, depth) {
            self.scene.set(x as i32, py as i32, color);
        }
    }

    /// Write a cell only if `depth` is closer (larger 1/z) than what is there.
    /// Out-of-bounds writes are ignored.
    pub fn write_depth(&mut self, x: u16, y: u16, cell: Cell, depth: f32) -> bool {
        if self.cell_depth.test_and_set(x as i32, y as i32, depth) {
            self.cells.set(x as i32, y as i32, cell);
            true
        } else {
            false
        }
    }

    /// Write a cell ignoring depth (UI overlays).
    pub fn write_overlay(&mut self, x: u16, y: u16, cell: Cell) {
        if x < self.width && y < self.height {
            self.cells.set(x as i32, y as i32, cell);
            self.cell_depth.set(x as i32, y as i32, f32::MAX);
        }
    }

    /// Clear for a new frame.
    pub fn clear(&mut self) {
        self.cells.clear();
        self.cell_depth.clear();
        if self.half_block {
            self.scene.clear();
            self.scene_depth.clear();
        }
    }

    /// Composite scene pixel buffer → cell buffer using ▀/▄ half-block chars.
    /// Call after all 3D geometry is rasterized, before UI overlays.
    pub fn composite_pixels(&mut self, bg: Color) {
        if !self.half_block {
            return;
        }
        compose_halfblock_depth(&self.scene, &self.scene_depth, &mut self.cells, &mut self.cell_depth, 0, 0, bg);
    }

    /// The finished cells, for `vcts_ttylib::output::Renderer`.
    pub fn cells(&self) -> &vcts_ttylib::FrameBuffer {
        &self.cells
    }

    pub fn size(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    pub fn write_str(&mut self, x: u16, y: u16, s: &str, fg: Color, bg: Color) {
        if y >= self.height {
            return;
        }
        let end = self.cells.put_str(x as i32, y as i32, s, fg, bg, Attrs::NONE);
        let end = (end.max(x as i32) as u16).min(self.width);
        for cx in x..end {
            self.cell_depth.set(cx as i32, y as i32, f32::MAX);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn depth_ties_keep_earlier_write_and_out_of_bounds_is_ignored() {
        let mut fb = FrameBuffer::new(4, 2, false);
        assert!(fb.write_depth(1, 1, Cell::new('a'), 0.5));
        assert!(!fb.write_depth(1, 1, Cell::new('b'), 0.5));
        assert!(fb.write_depth(1, 1, Cell::new('c'), 0.6));
        assert!(!fb.write_depth(4, 0, Cell::new('x'), 1.0));
        assert!(!fb.write_depth(0, 2, Cell::new('x'), 1.0));
        assert_eq!(fb.cells().to_text(), "    \n c  \n");
    }

    #[test]
    fn overlay_text_wins_over_later_depth_writes() {
        let mut fb = FrameBuffer::new(4, 1, false);
        fb.write_str(0, 0, "ab", Color::Indexed(255), Color::Default);
        assert!(!fb.write_depth(0, 0, Cell::new('z'), 1e30));
        assert!(fb.write_depth(2, 0, Cell::new('z'), 1.0));
        assert_eq!(fb.cells().to_text(), "abz \n");
    }

    #[test]
    fn halfblock_composite_uses_closest_pixel_and_theme_background() {
        let mut fb = FrameBuffer::new(3, 1, true);
        let (r, g, bg) = (Color::Indexed(196), Color::Indexed(46), Color::Indexed(0));
        fb.write_pixel(0, 0, r, 0.5);
        fb.write_pixel(0, 0, g, 0.5); // tie: earlier pixel stays
        fb.write_pixel(0, 1, g, 0.7);
        fb.write_pixel(1, 1, g, 0.2);
        fb.write_pixel(2, 2, r, 1.0); // outside the pixel area
        fb.write_depth(1, 0, Cell::new('#'), 0.3); // closer than the lone pixel
        fb.composite_pixels(bg);
        let c = |x| *fb.cells().get(x, 0).unwrap();
        assert_eq!((c(0).ch(), c(0).fg, c(0).bg), ('▀', r, g));
        assert_eq!(c(1).ch(), '#');
        assert_eq!(c(2), Cell::BLANK);
    }

    #[test]
    fn ui_glyphs_are_single_width() {
        // write_str places one character per column; these are all the
        // non-ASCII glyphs the UI and shading ramps use.
        let glyphs = "─│┌┐└┘←→—▶⏸·░▒▓█▀▄";
        let mut fb = FrameBuffer::new(32, 1, false);
        fb.write_str(0, 0, glyphs, Color::Default, Color::Default);
        let row: String = fb.cells().row(0).iter().map(|c| c.ch()).collect();
        assert_eq!(row.trim_end(), glyphs);
    }
}
