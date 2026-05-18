use glam::Mat4;

use super::{
    mesh::{MaterialKind, ModelInstance},
    primitive::{box_slab, flat_quad},
};

/// Square size in world units.
pub const SQUARE_SIZE: f32 = 1.0;
/// Board top surface Y.
pub const BOARD_TOP_Y: f32 = 0.0;
/// Board thickness (extends downward).
pub const BOARD_THICKNESS: f32 = 0.2;
/// Border width on each side.
pub const BORDER_WIDTH: f32 = 0.3;

/// Build all 64 board square quads as ModelInstances.
pub fn build_board_squares() -> Vec<ModelInstance> {
    let mut instances = Vec::with_capacity(64);

    for rank in 0..8i32 {
        for file in 0..8i32 {
            let cx = (file as f32 - 3.5) * SQUARE_SIZE;
            let cz = (rank as f32 - 3.5) * SQUARE_SIZE;
            let light = (file + rank) % 2 == 0;

            let mesh = flat_quad(cx, cz, SQUARE_SIZE, BOARD_TOP_Y, MaterialKind::Primary);
            instances.push(ModelInstance::board_square(mesh, Mat4::IDENTITY, light));
        }
    }

    instances
}

/// Build the board border/frame as a single slab mesh.
pub fn build_board_border() -> ModelInstance {
    let half = 4.0 * SQUARE_SIZE + BORDER_WIDTH;
    let mesh = box_slab(
        -half, half,
        BOARD_TOP_Y - BOARD_THICKNESS, BOARD_TOP_Y,
        -half, half,
        MaterialKind::Primary,
    );
    // Light square = false (border is its own neutral color — treated as dark)
    ModelInstance::board_square(mesh, Mat4::IDENTITY, false)
}
