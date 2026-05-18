use crossterm::style::Color;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cell {
    pub ch: char,
    pub fg: Color,
    pub bg: Color,
    /// Inverse depth (1/z). Higher = closer.
    pub depth: f32,
}

impl Cell {
    pub const EMPTY: Self = Self {
        ch: ' ',
        fg: Color::Reset,
        bg: Color::Reset,
        depth: 0.0,
    };
}
