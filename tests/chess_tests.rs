use checkmate_tty::chess::ChessState;
use shakmaty::{Color, Square};

#[test]
fn test_initial_position() {
    let state = ChessState::new();
    assert_eq!(state.side_to_move(), Color::White);
    assert!(!state.is_check());
    assert!(state.outcome().is_none());
}

#[test]
fn test_legal_moves_from_e2() {
    let state = ChessState::new();
    let sq = Square::E2;
    let moves = state.moves_from_square(sq);
    // Pawn on e2 can go to e3 or e4
    assert_eq!(moves.len(), 2);
}

#[test]
fn test_move_count_initial() {
    let state = ChessState::new();
    let moves = state.legal_moves();
    // White has 20 legal moves in starting position
    assert_eq!(moves.len(), 20);
}
