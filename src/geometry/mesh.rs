use glam::{Mat4, Vec3};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaterialKind {
    Primary,
    Accent,
    Base,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PieceColor {
    White,
    Black,
}

#[derive(Debug, Clone)]
pub struct Vertex {
    pub position: Vec3,
    pub normal: Vec3,
}

#[derive(Debug, Clone)]
pub struct Triangle {
    pub indices: [usize; 3],
    pub material: MaterialKind,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub triangles: Vec<Triangle>,
}

impl Mesh {
    pub fn new() -> Self {
        Self::default()
    }

    /// Merge another mesh into self, offsetting indices.
    pub fn merge(&mut self, other: &Mesh) {
        let offset = self.vertices.len();
        self.vertices.extend_from_slice(&other.vertices);
        for tri in &other.triangles {
            self.triangles.push(Triangle {
                indices: [
                    tri.indices[0] + offset,
                    tri.indices[1] + offset,
                    tri.indices[2] + offset,
                ],
                material: tri.material,
            });
        }
    }

    pub fn triangle_count(&self) -> usize {
        self.triangles.len()
    }
}

/// A placed instance of a mesh in the scene.
#[derive(Clone)]
pub struct ModelInstance {
    pub mesh: Mesh,
    pub transform: Mat4,
    pub piece_color: Option<PieceColor>,
    pub is_light_square: bool,
}

impl ModelInstance {
    pub fn board_square(mesh: Mesh, transform: Mat4, light: bool) -> Self {
        Self {
            mesh,
            transform,
            piece_color: None,
            is_light_square: light,
        }
    }

    pub fn piece(mesh: Mesh, transform: Mat4, color: PieceColor) -> Self {
        Self {
            mesh,
            transform,
            piece_color: Some(color),
            is_light_square: false,
        }
    }
}
