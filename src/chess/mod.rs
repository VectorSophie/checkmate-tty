pub mod state;

pub use state::ChessState;

use glam::Vec3;
use shakmaty::Square;

use crate::geometry::board_mesh::SQUARE_SIZE;

/// Map a chess square to 3D world center position (board top surface).
pub fn square_to_world(sq: Square) -> Vec3 {
    let file = sq.file() as i32; // 0=a ... 7=h
    let rank = sq.rank() as i32; // 0=1 ... 7=8
    let x = (file as f32 - 3.5) * SQUARE_SIZE;
    let z = (rank as f32 - 3.5) * SQUARE_SIZE;
    Vec3::new(x, 0.0, z)
}
