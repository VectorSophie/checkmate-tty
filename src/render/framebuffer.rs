use crossterm::style::Color;

use super::cell::Cell;

#[derive(Clone, Copy, PartialEq)]
struct ScenePx {
    color: Color,
    depth: f32,
}

impl ScenePx {
    const EMPTY: Self = Self { color: Color::Reset, depth: 0.0 };
}

pub struct FrameBuffer {
    pub width: u16,
    pub height: u16,
    /// When true, 3D scene renders at 2× pixel height via half-block chars (▀/▄).
    pub half_block: bool,
    /// Scene pixel buffer at (width × pixel_height). Empty when !half_block.
    scene: Vec<ScenePx>,
    current: Vec<Cell>,
    previous: Vec<Cell>,
}

impl FrameBuffer {
    pub fn new(width: u16, height: u16, half_block: bool) -> Self {
        let cells = width as usize * height as usize;
        let px = if half_block { width as usize * height as usize * 2 } else { 0 };
        Self {
            width,
            height,
            half_block,
            scene: vec![ScenePx::EMPTY; px],
            current: vec![Cell::EMPTY; cells],
            previous: vec![Cell { ch: '\x01', ..Cell::EMPTY }; cells],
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

    #[inline]
    fn idx(&self, x: u16, y: u16) -> usize {
        y as usize * self.width as usize + x as usize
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
        if x >= self.width || py >= self.pixel_height() {
            return;
        }
        let idx = py as usize * self.width as usize + x as usize;
        if depth > self.scene[idx].depth {
            self.scene[idx] = ScenePx { color, depth };
        }
    }

    /// Write a cell only if new depth is closer (larger 1/z).
    pub fn write_depth(&mut self, x: u16, y: u16, cell: Cell) -> bool {
        let idx = self.idx(x, y);
        if cell.depth > self.current[idx].depth {
            self.current[idx] = cell;
            true
        } else {
            false
        }
    }

    /// Write a cell ignoring depth (UI overlays).
    pub fn write_overlay(&mut self, x: u16, y: u16, cell: Cell) {
        if x < self.width && y < self.height {
            let idx = self.idx(x, y);
            self.current[idx] = cell;
        }
    }

    /// Clear for a new frame.
    pub fn clear(&mut self) {
        for cell in &mut self.current {
            *cell = Cell::EMPTY;
        }
        if self.half_block {
            for px in &mut self.scene {
                *px = ScenePx::EMPTY;
            }
        }
    }

    /// Composite scene pixel buffer → cell buffer using ▀/▄ half-block chars.
    /// Call after all 3D geometry is rasterized, before UI overlays.
    pub fn composite_pixels(&mut self, bg: Color) {
        if !self.half_block {
            return;
        }
        for y in 0..self.height {
            for x in 0..self.width {
                let top = self.scene[(y * 2) as usize * self.width as usize + x as usize];
                let bot = self.scene[(y * 2 + 1) as usize * self.width as usize + x as usize];
                let th = top.depth > 0.0;
                let bh = bot.depth > 0.0;
                if !th && !bh {
                    continue;
                }
                let (ch, fg, bg_out, depth) = if th && bh {
                    ('▀', top.color, bot.color, top.depth.max(bot.depth))
                } else if th {
                    ('▀', top.color, bg, top.depth)
                } else {
                    ('▄', bot.color, bg, bot.depth)
                };
                let idx = y as usize * self.width as usize + x as usize;
                let cell = Cell { ch, fg, bg: bg_out, depth };
                if cell.depth > self.current[idx].depth {
                    self.current[idx] = cell;
                }
            }
        }
    }

    pub fn dirty_iter(&self) -> impl Iterator<Item = (u16, u16, &Cell)> {
        let width = self.width as usize;
        self.current.iter().enumerate().filter_map(move |(idx, cell)| {
            if cell != &self.previous[idx] {
                Some(((idx % width) as u16, (idx / width) as u16, cell))
            } else {
                None
            }
        })
    }

    pub fn swap(&mut self) {
        self.previous.copy_from_slice(&self.current);
    }

    pub fn cell_at(&self, x: u16, y: u16) -> &Cell {
        &self.current[self.idx(x, y)]
    }

    pub fn size(&self) -> (u16, u16) {
        (self.width, self.height)
    }

    pub fn dirty_count(&self) -> usize {
        self.current
            .iter()
            .zip(self.previous.iter())
            .filter(|(c, p)| c != p)
            .count()
    }

    pub fn fill_rect(&mut self, x: u16, y: u16, w: u16, h: u16, cell: Cell) {
        for row in y..(y + h).min(self.height) {
            for col in x..(x + w).min(self.width) {
                let idx = self.idx(col, row);
                self.current[idx] = cell;
            }
        }
    }

    pub fn write_str(&mut self, x: u16, y: u16, s: &str, fg: Color, bg: Color) {
        for (i, ch) in s.chars().enumerate() {
            let cx = x as usize + i;
            if cx >= self.width as usize || y >= self.height {
                break;
            }
            self.write_overlay(cx as u16, y, Cell { ch, fg, bg, depth: f32::MAX });
        }
    }
}
