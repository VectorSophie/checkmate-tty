use std::f32::consts::TAU;

use glam::Vec3;

use super::mesh::{MaterialKind, Mesh, Triangle, Vertex};

/// Build a cylinder with flat caps.
/// `y_bottom` is the Y of the bottom cap center.
pub fn cylinder(radius: f32, height: f32, segments: u32, y_bottom: f32, mat: MaterialKind) -> Mesh {
    frustum(radius, radius, height, segments, y_bottom, mat)
}

/// Build a cone (frustum with r_top = 0).
pub fn cone(base_radius: f32, height: f32, segments: u32, y_bottom: f32, mat: MaterialKind) -> Mesh {
    frustum(base_radius, 0.0, height, segments, y_bottom, mat)
}

/// Build a frustum (truncated cone). If r_top == 0, it is a cone.
pub fn frustum(
    r_bottom: f32,
    r_top: f32,
    height: f32,
    segments: u32,
    y_bottom: f32,
    mat: MaterialKind,
) -> Mesh {
    let mut mesh = Mesh::new();
    let y_top = y_bottom + height;
    let n = segments as usize;

    // Side slope normal helper
    let slope_n = if (r_bottom - r_top).abs() < 1e-6 {
        0.0 // cylinder: outward
    } else {
        (r_bottom - r_top) / height // taper angle
    };

    // Vertices: bottom ring, top ring
    for i in 0..n {
        let theta = i as f32 / n as f32 * TAU;
        let (sin_t, cos_t) = theta.sin_cos();

        // Bottom vertex
        let pos_b = Vec3::new(r_bottom * cos_t, y_bottom, r_bottom * sin_t);
        // Outward normal for side faces (accounting for slope)
        let nx = cos_t;
        let ny = slope_n;
        let nz = sin_t;
        let norm_side = Vec3::new(nx, ny, nz).normalize_or_zero();
        mesh.vertices.push(Vertex { position: pos_b, normal: norm_side });

        // Top vertex
        let pos_t = Vec3::new(r_top * cos_t, y_top, r_top * sin_t);
        mesh.vertices.push(Vertex { position: pos_t, normal: norm_side });
    }

    let base_side = 0usize;

    // Side triangles (two per segment)
    for i in 0..n {
        let next = (i + 1) % n;
        let b0 = base_side + i * 2;     // current bottom
        let t0 = base_side + i * 2 + 1; // current top
        let b1 = base_side + next * 2;  // next bottom
        let t1 = base_side + next * 2 + 1;

        mesh.triangles.push(Triangle { indices: [b0, t0, b1], material: mat });
        mesh.triangles.push(Triangle { indices: [b1, t0, t1], material: mat });
    }

    // Bottom cap (if r_bottom > 0)
    if r_bottom > 1e-6 {
        let center_b_idx = mesh.vertices.len();
        mesh.vertices.push(Vertex {
            position: Vec3::new(0.0, y_bottom, 0.0),
            normal: Vec3::NEG_Y,
        });
        for i in 0..n {
            let b0 = base_side + i * 2;
            let b1 = base_side + ((i + 1) % n) * 2;
            // Winding: bottom cap faces down (NEG_Y), so clockwise from below = ccw from above
            mesh.triangles.push(Triangle { indices: [center_b_idx, b1, b0], material: mat });
        }
    }

    // Top cap (if r_top > 0)
    if r_top > 1e-6 {
        let center_t_idx = mesh.vertices.len();
        mesh.vertices.push(Vertex {
            position: Vec3::new(0.0, y_top, 0.0),
            normal: Vec3::Y,
        });
        for i in 0..n {
            let t0 = base_side + i * 2 + 1;
            let t1 = base_side + ((i + 1) % n) * 2 + 1;
            mesh.triangles.push(Triangle { indices: [center_t_idx, t0, t1], material: mat });
        }
    } else {
        // Apex vertex is shared; add it once
        let apex_idx = mesh.vertices.len();
        mesh.vertices.push(Vertex {
            position: Vec3::new(0.0, y_top, 0.0),
            normal: Vec3::Y,
        });
        for i in 0..n {
            let b0 = base_side + i * 2;
            let b1 = base_side + ((i + 1) % n) * 2;
            mesh.triangles.push(Triangle { indices: [b0, b1, apex_idx], material: mat });
        }
    }

    mesh
}

/// Approximate a sphere as a stack of frustums.
pub fn sphere(radius: f32, y_center: f32, lat_segments: u32, lon_segments: u32, mat: MaterialKind) -> Mesh {
    let mut result = Mesh::new();
    let stacks = lat_segments.max(2);
    for i in 0..stacks {
        let phi0 = std::f32::consts::PI * (i as f32 / stacks as f32 - 0.5);
        let phi1 = std::f32::consts::PI * ((i + 1) as f32 / stacks as f32 - 0.5);
        let r0 = radius * phi0.cos();
        let r1 = radius * phi1.cos();
        let y0 = y_center + radius * phi0.sin();
        let y1 = y_center + radius * phi1.sin();
        let segment = frustum(r0, r1, y1 - y0, lon_segments, y0, mat);
        result.merge(&segment);
    }
    result
}

/// Build a flat quad (top face of a board square).
pub fn flat_quad(x: f32, z: f32, size: f32, y: f32, mat: MaterialKind) -> Mesh {
    let mut mesh = Mesh::new();
    let half = size * 0.5;
    let normal = Vec3::Y;

    let v_idx = mesh.vertices.len();
    mesh.vertices.push(Vertex { position: Vec3::new(x - half, y, z - half), normal });
    mesh.vertices.push(Vertex { position: Vec3::new(x + half, y, z - half), normal });
    mesh.vertices.push(Vertex { position: Vec3::new(x + half, y, z + half), normal });
    mesh.vertices.push(Vertex { position: Vec3::new(x - half, y, z + half), normal });

    mesh.triangles.push(Triangle { indices: [v_idx, v_idx + 1, v_idx + 2], material: mat });
    mesh.triangles.push(Triangle { indices: [v_idx, v_idx + 2, v_idx + 3], material: mat });
    mesh
}

/// Build a thin box (board thickness slab).
pub fn box_slab(x_min: f32, x_max: f32, y_min: f32, y_max: f32, z_min: f32, z_max: f32, mat: MaterialKind) -> Mesh {
    let mut mesh = Mesh::new();

    // 8 corners
    let corners = [
        Vec3::new(x_min, y_min, z_min), // 0
        Vec3::new(x_max, y_min, z_min), // 1
        Vec3::new(x_max, y_min, z_max), // 2
        Vec3::new(x_min, y_min, z_max), // 3
        Vec3::new(x_min, y_max, z_min), // 4
        Vec3::new(x_max, y_max, z_min), // 5
        Vec3::new(x_max, y_max, z_max), // 6
        Vec3::new(x_min, y_max, z_max), // 7
    ];

    let faces: &[(Vec3, [usize; 4])] = &[
        (Vec3::Y,    [4, 5, 6, 7]),  // top
        (Vec3::NEG_Y,[0, 3, 2, 1]),  // bottom
        (Vec3::NEG_Z,[0, 1, 5, 4]),  // front
        (Vec3::Z,    [2, 3, 7, 6]),  // back
        (Vec3::NEG_X,[3, 0, 4, 7]),  // left
        (Vec3::X,    [1, 2, 6, 5]),  // right
    ];

    for (normal, vi) in faces {
        let base = mesh.vertices.len();
        for &idx in vi {
            mesh.vertices.push(Vertex { position: corners[idx], normal: *normal });
        }
        mesh.triangles.push(Triangle { indices: [base, base + 1, base + 2], material: mat });
        mesh.triangles.push(Triangle { indices: [base, base + 2, base + 3], material: mat });
    }

    mesh
}
