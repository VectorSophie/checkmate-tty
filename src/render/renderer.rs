use glam::{Mat4, Vec2, Vec3, Vec4};

use crate::config::{Config, Quality};
use crate::geometry::mesh::{MaterialKind, Mesh, ModelInstance};

use super::{
    camera::Camera,
    cell::Cell,
    framebuffer::FrameBuffer,
    raster::{clip_to_screen, draw_line, rasterize_triangle, rasterize_triangle_pixels},
    shading::Shader,
    theme::Theme,
};

pub struct RenderStats {
    pub frame_index: u64,
    pub frame_time_ms: f32,
    pub fps: f32,
    pub triangles_submitted: usize,
    pub triangles_drawn: usize,
    pub cells_written: usize,
    pub terminal_writes: usize,
}

impl Default for RenderStats {
    fn default() -> Self {
        Self {
            frame_index: 0,
            frame_time_ms: 0.0,
            fps: 0.0,
            triangles_submitted: 0,
            triangles_drawn: 0,
            cells_written: 0,
            terminal_writes: 0,
        }
    }
}

pub struct Renderer {
    pub shader: Shader,
    wireframe: bool,
    use_halfblock: bool,
}

impl Renderer {
    pub fn new(config: &Config) -> Self {
        Self {
            shader: Shader::new(0.25, 0.75, config.render.unicode),
            wireframe: config.render.quality == Quality::Low,
            use_halfblock: config.render.unicode,
        }
    }

    pub fn set_quality(&mut self, quality: &Quality, unicode: bool) {
        self.wireframe = quality == &Quality::Low;
        self.use_halfblock = unicode && quality != &Quality::Low;
        self.shader = Shader::new(0.25, 0.75, unicode);
    }

    /// Render a list of model instances into the framebuffer.
    pub fn render_scene(
        &mut self,
        fb: &mut FrameBuffer,
        instances: &[ModelInstance],
        camera: &Camera,
        theme: &Theme,
        stats: &mut RenderStats,
    ) {
        let (w, h) = fb.size();
        let aspect = (w as f32 / h as f32) * 0.5;
        let view = camera.view_matrix();
        let proj = camera.projection_matrix(aspect);

        // In wireframe mode (low quality), always render at cell resolution.
        let pixel_h = if self.wireframe { h } else { fb.pixel_height() };

        fb.clear();
        stats.triangles_submitted = 0;
        stats.triangles_drawn = 0;

        for instance in instances {
            self.render_instance(fb, instance, view, proj, w, pixel_h, theme, stats);
        }

        // Composite scene pixel buffer → cell buffer (half-block mode only).
        if self.use_halfblock && !self.wireframe && fb.half_block {
            fb.composite_pixels(theme.background);
        }

        stats.cells_written = fb.dirty_count();
    }

    fn render_instance(
        &self,
        fb: &mut FrameBuffer,
        instance: &ModelInstance,
        view: Mat4,
        proj: Mat4,
        width: u16,
        pixel_height: u16,
        theme: &Theme,
        stats: &mut RenderStats,
    ) {
        let mesh: &Mesh = &instance.mesh;
        let mvp = proj * view * instance.transform;
        let normal_mat = instance.transform.inverse().transpose();

        let clip_verts: Vec<Option<(Vec2, f32)>> = mesh
            .vertices
            .iter()
            .map(|v| {
                let clip = mvp * Vec4::new(v.position.x, v.position.y, v.position.z, 1.0);
                clip_to_screen(clip, width, pixel_height)
                    .map(|(sx, sy, inv_w)| (Vec2::new(sx, sy), inv_w))
            })
            .collect();

        let world_normals: Vec<Vec3> = mesh
            .vertices
            .iter()
            .map(|v| normal_mat.transform_vector3(v.normal).normalize_or_zero())
            .collect();

        let hb = self.use_halfblock && !self.wireframe && fb.half_block;

        if hb {
            let (primary, shadow) = self.resolve_hb_colors(instance, theme);
            for tri in &mesh.triangles {
                stats.triangles_submitted += 1;
                let [i0, i1, i2] = tri.indices;
                let (Some(v0), Some(v1), Some(v2)) =
                    (clip_verts[i0], clip_verts[i1], clip_verts[i2])
                else {
                    continue;
                };
                let n0 = world_normals[i0];
                let n1 = world_normals[i1];
                let n2 = world_normals[i2];
                let (p, s) = if tri.material == MaterialKind::Accent {
                    self.resolve_hb_accent_colors(instance, theme)
                } else {
                    (primary, shadow)
                };
                let c0 = self.shader.shade_to_color(n0, p, s);
                let c1 = self.shader.shade_to_color(n1, p, s);
                let c2 = self.shader.shade_to_color(n2, p, s);
                rasterize_triangle_pixels(fb, v0, v1, v2, c0, c1, c2);
                stats.triangles_drawn += 1;
            }
        } else {
            let (fg_primary, fg_accent, bg) = self.resolve_material(instance, theme);
            for tri in &mesh.triangles {
                stats.triangles_submitted += 1;
                let [i0, i1, i2] = tri.indices;
                let (Some(v0), Some(v1), Some(v2)) =
                    (clip_verts[i0], clip_verts[i1], clip_verts[i2])
                else {
                    continue;
                };
                if self.wireframe {
                    let wire_cell = Cell { ch: '+', fg: fg_primary, bg, depth: 0.0 };
                    let d = (v0.1 + v1.1 + v2.1) / 3.0;
                    draw_line(fb, v0.0.x as i32, v0.0.y as i32, v1.0.x as i32, v1.0.y as i32, d, wire_cell);
                    draw_line(fb, v1.0.x as i32, v1.0.y as i32, v2.0.x as i32, v2.0.y as i32, d, wire_cell);
                    draw_line(fb, v2.0.x as i32, v2.0.y as i32, v0.0.x as i32, v0.0.y as i32, d, wire_cell);
                } else {
                    let n0 = world_normals[i0];
                    let n1 = world_normals[i1];
                    let n2 = world_normals[i2];
                    let c0 = self.shader.shade(n0);
                    let c1 = self.shader.shade(n1);
                    let c2 = self.shader.shade(n2);
                    let uses_accent = tri.material == MaterialKind::Accent;
                    let fg = if uses_accent { fg_accent } else { fg_primary };
                    rasterize_triangle(fb, v0, v1, v2, c0, c1, c2, fg, fg, fg, bg);
                }
                stats.triangles_drawn += 1;
            }
        }
    }

    fn resolve_material(
        &self,
        instance: &ModelInstance,
        theme: &Theme,
    ) -> (crossterm::style::Color, crossterm::style::Color, crossterm::style::Color) {
        use crate::geometry::mesh::PieceColor;
        match instance.piece_color {
            Some(PieceColor::White) => (theme.piece_white_primary, theme.piece_white_accent, theme.background),
            Some(PieceColor::Black) => (theme.piece_black_primary, theme.piece_black_accent, theme.background),
            None => {
                let c = if instance.is_light_square { theme.board_light } else { theme.board_dark };
                (c, c, theme.background)
            }
        }
    }

    /// Primary + shadow colors for half-block rendering.
    fn resolve_hb_colors(
        &self,
        instance: &ModelInstance,
        theme: &Theme,
    ) -> (crossterm::style::Color, crossterm::style::Color) {
        use crate::geometry::mesh::PieceColor;
        match instance.piece_color {
            Some(PieceColor::White) => (theme.piece_white_primary, theme.piece_white_shadow),
            Some(PieceColor::Black) => (theme.piece_black_primary, theme.piece_black_shadow),
            None => {
                let c = if instance.is_light_square { theme.board_light } else { theme.board_dark };
                (c, theme.background)
            }
        }
    }

    fn resolve_hb_accent_colors(
        &self,
        instance: &ModelInstance,
        theme: &Theme,
    ) -> (crossterm::style::Color, crossterm::style::Color) {
        use crate::geometry::mesh::PieceColor;
        match instance.piece_color {
            Some(PieceColor::White) => (theme.piece_white_accent, theme.piece_white_shadow),
            Some(PieceColor::Black) => (theme.piece_black_accent, theme.piece_black_shadow),
            None => {
                let c = if instance.is_light_square { theme.board_light } else { theme.board_dark };
                (c, theme.background)
            }
        }
    }
}
