use checkmate_tty::geometry::piece_mesh::build_piece_mesh;
use shakmaty::Role;

#[test]
fn test_all_pieces_have_geometry() {
    let roles = [
        Role::Pawn,
        Role::Rook,
        Role::Knight,
        Role::Bishop,
        Role::Queen,
        Role::King,
    ];

    for role in roles {
        let mesh = build_piece_mesh(role, 8);
        assert!(!mesh.vertices.is_empty(), "{:?} mesh has no vertices", role);
        assert!(!mesh.triangles.is_empty(), "{:?} mesh has no triangles", role);
    }
}

#[test]
fn test_piece_mesh_normals_valid() {
    let mesh = build_piece_mesh(Role::Queen, 8);
    for (i, v) in mesh.vertices.iter().enumerate() {
        assert!(!v.normal.x.is_nan(), "vertex {} normal.x is NaN", i);
        assert!(!v.normal.y.is_nan(), "vertex {} normal.y is NaN", i);
        assert!(!v.normal.z.is_nan(), "vertex {} normal.z is NaN", i);
    }
}

#[test]
fn test_triangle_indices_in_bounds() {
    let mesh = build_piece_mesh(Role::King, 8);
    let n = mesh.vertices.len();
    for tri in &mesh.triangles {
        assert!(tri.indices[0] < n);
        assert!(tri.indices[1] < n);
        assert!(tri.indices[2] < n);
    }
}
