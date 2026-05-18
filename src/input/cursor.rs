use shakmaty::{File, Rank, Square};

/// Board cursor (0-7 each axis).
#[derive(Debug, Clone, Copy, Default)]
pub struct BoardCursor {
    pub file: u8, // 0=a, 7=h
    pub rank: u8, // 0=rank1, 7=rank8
}

impl BoardCursor {
    pub fn move_up(&mut self) {
        if self.rank < 7 { self.rank += 1; }
    }
    pub fn move_down(&mut self) {
        if self.rank > 0 { self.rank -= 1; }
    }
    pub fn move_left(&mut self) {
        if self.file > 0 { self.file -= 1; }
    }
    pub fn move_right(&mut self) {
        if self.file < 7 { self.file += 1; }
    }

    pub fn square(&self) -> Square {
        Square::from_coords(
            File::new(self.file as u32),
            Rank::new(self.rank as u32),
        )
    }
}
