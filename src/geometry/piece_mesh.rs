use std::f32::consts::TAU;

use super::{
    mesh::{MaterialKind, Mesh},
    primitive::{cone, cylinder, frustum, sphere},
};

pub fn build_pawn(segments: u32) -> Mesh {
    let mut m = Mesh::new();
    m.merge(&cylinder(0.30, 0.18, segments, 0.00, MaterialKind::Base));
    m.merge(&frustum(0.22, 0.16, 0.22, segments, 0.18, MaterialKind::Primary));
    m.merge(&cylinder(0.14, 0.08, segments, 0.40, MaterialKind::Primary));
    m.merge(&cylinder(0.20, 0.06, segments, 0.48, MaterialKind::Primary)); // collar
    m.merge(&sphere(0.18, 0.65, 4, segments, MaterialKind::Primary));
    m
}

pub fn build_rook(segments: u32) -> Mesh {
    let mut m = Mesh::new();
    m.merge(&cylinder(0.32, 0.16, segments, 0.00, MaterialKind::Base));
    m.merge(&frustum(0.28, 0.26, 0.18, segments, 0.16, MaterialKind::Primary));
    m.merge(&cylinder(0.26, 0.56, segments, 0.34, MaterialKind::Primary)); // tower
    m.merge(&cylinder(0.30, 0.10, segments, 0.90, MaterialKind::Primary)); // top ring

    // Crenellations: 4 small cylinders around the top
    let crenel_r = 0.22_f32;
    for i in 0..4 {
        let theta = i as f32 / 4.0 * TAU + std::f32::consts::FRAC_PI_4;
        let cx = crenel_r * theta.cos();
        let cz = crenel_r * theta.sin();
        let mut crenel = cylinder(0.07, 0.12, 4, 1.00, MaterialKind::Accent);
        for v in &mut crenel.vertices {
            v.position.x += cx;
            v.position.z += cz;
        }
        m.merge(&crenel);
    }
    m
}

pub fn build_knight(segments: u32) -> Mesh {
    let mut m = Mesh::new();
    m.merge(&cylinder(0.30, 0.18, segments, 0.00, MaterialKind::Base));
    m.merge(&frustum(0.26, 0.20, 0.26, segments, 0.18, MaterialKind::Primary));
    m.merge(&cylinder(0.18, 0.10, segments, 0.44, MaterialKind::Primary));

    // Neck angled block — approximate with two stacked frustums
    m.merge(&frustum(0.18, 0.14, 0.16, segments, 0.54, MaterialKind::Primary));
    m.merge(&frustum(0.14, 0.20, 0.18, segments, 0.70, MaterialKind::Primary)); // head base

    // Head wedge — asymmetric, use two overlapping frustums offset in X
    let mut head = frustum(0.16, 0.10, 0.16, segments, 0.88, MaterialKind::Primary);
    for v in &mut head.vertices {
        v.position.x += 0.05; // slight forward tilt
    }
    m.merge(&head);

    // Ear spike
    let mut ear = cone(0.05, 0.08, 4, 1.04, MaterialKind::Accent);
    for v in &mut ear.vertices {
        v.position.x += 0.06;
    }
    m.merge(&ear);
    m
}

pub fn build_bishop(segments: u32) -> Mesh {
    let mut m = Mesh::new();
    m.merge(&cylinder(0.28, 0.16, segments, 0.00, MaterialKind::Base));
    m.merge(&frustum(0.24, 0.18, 0.22, segments, 0.16, MaterialKind::Primary));
    m.merge(&frustum(0.18, 0.10, 0.32, segments, 0.38, MaterialKind::Primary));
    m.merge(&frustum(0.10, 0.08, 0.22, segments, 0.70, MaterialKind::Primary));
    m.merge(&sphere(0.10, 0.98, 3, segments, MaterialKind::Primary));
    // Ball finial
    m.merge(&cone(0.05, 0.10, 5, 1.06, MaterialKind::Accent));
    m
}

pub fn build_queen(segments: u32) -> Mesh {
    let mut m = Mesh::new();
    m.merge(&cylinder(0.32, 0.18, segments, 0.00, MaterialKind::Base));
    m.merge(&frustum(0.28, 0.22, 0.20, segments, 0.18, MaterialKind::Primary));
    m.merge(&frustum(0.22, 0.18, 0.48, segments, 0.38, MaterialKind::Primary)); // body
    m.merge(&cylinder(0.18, 0.08, segments, 0.86, MaterialKind::Primary)); // waist
    m.merge(&cylinder(0.22, 0.12, segments, 0.94, MaterialKind::Primary)); // crown ring

    // Crown spikes: 5 evenly spaced
    for i in 0..5 {
        let theta = i as f32 / 5.0 * TAU;
        let sr = 0.16_f32;
        let sx = sr * theta.cos();
        let sz = sr * theta.sin();
        let mut spike = cone(0.04, 0.12, 4, 1.06, MaterialKind::Accent);
        for v in &mut spike.vertices {
            v.position.x += sx;
            v.position.z += sz;
        }
        m.merge(&spike);
    }
    m
}

pub fn build_king(segments: u32) -> Mesh {
    let mut m = Mesh::new();
    m.merge(&cylinder(0.32, 0.18, segments, 0.00, MaterialKind::Base));
    m.merge(&frustum(0.28, 0.22, 0.20, segments, 0.18, MaterialKind::Primary));
    m.merge(&frustum(0.22, 0.18, 0.48, segments, 0.38, MaterialKind::Primary));
    m.merge(&cylinder(0.18, 0.08, segments, 0.86, MaterialKind::Primary));
    m.merge(&cylinder(0.22, 0.10, segments, 0.94, MaterialKind::Primary)); // crown cap

    // Cross: vertical bar
    let vert_bar = frustum(0.04, 0.04, 0.22, 4, 1.04, MaterialKind::Accent);
    m.merge(&vert_bar);

    // Cross: horizontal bar (rotated 90° around Z — achieved by swapping y/x manually)
    let bar_y = 1.16_f32;
    let bar_half = 0.12_f32;
    let bar_r = 0.035_f32;
    let mut horiz = Mesh::new();
    // Build a thin horizontal capsule as a box
    use super::primitive::box_slab;
    horiz.merge(&box_slab(-bar_half, bar_half, bar_y - bar_r, bar_y + bar_r, -bar_r, bar_r, MaterialKind::Accent));
    m.merge(&horiz);

    m
}

/// All 6 piece mesh builders indexed by shakmaty Role.
/// Returns the mesh for the given role and quality (segment count).
pub fn build_piece_mesh(role: shakmaty::Role, segments: u32) -> Mesh {
    match role {
        shakmaty::Role::Pawn => build_pawn(segments),
        shakmaty::Role::Rook => build_rook(segments),
        shakmaty::Role::Knight => build_knight(segments),
        shakmaty::Role::Bishop => build_bishop(segments),
        shakmaty::Role::Queen => build_queen(segments),
        shakmaty::Role::King => build_king(segments),
    }
}
