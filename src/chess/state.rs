use shakmaty::{Chess, Color, Move, Outcome, Piece, Position, Square, san::SanPlus};

#[derive(Clone)]
pub struct ChessState {
    pub position: Chess,
    /// Position snapshots for undo (position BEFORE each move)
    history: Vec<Chess>,
    /// Moves in SAN notation
    pub san_history: Vec<String>,
    pub captured: Vec<Piece>,
}

impl ChessState {
    pub fn new() -> Self {
        Self {
            position: Chess::default(),
            history: Vec::new(),
            san_history: Vec::new(),
            captured: Vec::new(),
        }
    }

    pub fn legal_moves(&self) -> shakmaty::MoveList {
        self.position.legal_moves()
    }

    pub fn moves_from_square(&self, sq: Square) -> Vec<Move> {
        self.legal_moves()
            .into_iter()
            .filter(|m| m.from() == Some(sq))
            .collect()
    }

    /// Apply a move. Returns the captured piece if any.
    pub fn apply_move(&mut self, mv: &Move) -> Option<Piece> {
        let captured = self.position.board().piece_at(mv.to());

        // Record SAN before applying
        let san = SanPlus::from_move(self.position.clone(), mv);
        self.san_history.push(san.to_string());

        // Save position for undo
        self.history.push(self.position.clone());

        self.position = self.position.clone().play(mv).expect("illegal move applied");

        if let Some(p) = captured {
            self.captured.push(p);
        }
        captured
    }

    /// Undo the last move. Returns true if there was a move to undo.
    pub fn undo(&mut self) -> bool {
        if let Some(prev) = self.history.pop() {
            self.position = prev;
            self.san_history.pop();
            // Best effort: remove last captured piece (may not match exactly in all cases)
            self.captured.pop();
            true
        } else {
            false
        }
    }

    pub fn side_to_move(&self) -> Color {
        self.position.turn()
    }

    pub fn is_check(&self) -> bool {
        self.position.is_check()
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.position.outcome()
    }

    pub fn is_game_over(&self) -> bool {
        self.outcome().is_some()
    }

    pub fn piece_at(&self, sq: Square) -> Option<Piece> {
        self.position.board().piece_at(sq)
    }

    pub fn all_pieces(&self) -> impl Iterator<Item = (Square, Piece)> + '_ {
        Square::ALL.iter().filter_map(|&sq| {
            self.position.board().piece_at(sq).map(|p| (sq, p))
        })
    }

    /// Find the king square for the current side to move.
    pub fn king_square(&self) -> Option<Square> {
        let side = self.side_to_move();
        Square::ALL.iter().find(|&&sq| {
            self.position.board().piece_at(sq)
                .map(|p| p.color == side && p.role == shakmaty::Role::King)
                .unwrap_or(false)
        }).copied()
    }

    /// Find the king square for a specific color.
    pub fn king_square_for(&self, color: Color) -> Option<Square> {
        Square::ALL.iter().find(|&&sq| {
            self.position.board().piece_at(sq)
                .map(|p| p.color == color && p.role == shakmaty::Role::King)
                .unwrap_or(false)
        }).copied()
    }

    pub fn move_count(&self) -> usize {
        self.san_history.len()
    }
}

impl Default for ChessState {
    fn default() -> Self {
        Self::new()
    }
}
