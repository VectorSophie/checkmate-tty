use glam::{Mat4, Vec3, Vec4};
use shakmaty::{Color as ChessColor, Move, Role, Square};

use crate::{
    animation::{
        particles::ParticleSystem,
        piece_anim::PieceMoveAnim,
        timeline::Timeline,
    },
    chess::{square_to_world, ChessState},
    config::Config,
    geometry::{
        board_mesh::{build_board_border, build_board_squares, BOARD_TOP_Y, SQUARE_SIZE},
        mesh::{MaterialKind, ModelInstance, PieceColor},
        piece_mesh::build_piece_mesh,
        primitive::flat_quad,
    },
    input::{
        actions::{Action, Direction},
        cursor::BoardCursor,
    },
    render::{
        camera::{Camera, CameraMode},
        cell::Cell,
        framebuffer::FrameBuffer,
        renderer::{RenderStats, Renderer},
        theme::Theme,
    },
    ui::{
        panels::draw_move_list,
        status::{draw_game_over_overlay, draw_help_overlay, draw_perf_overlay, draw_promotion_dialog, draw_status},
    },
};

/// Vertical offset of piece base above board surface.
const PIECE_Y: f32 = BOARD_TOP_Y + 0.01;
/// Height of highlight quad above board.
const HIGHLIGHT_Y: f32 = BOARD_TOP_Y + 0.005;

/// State of a piece that is currently being animated across the board.
pub struct FlyingPiece {
    pub anim: PieceMoveAnim,
    pub role: Role,
    pub color: PieceColor,
    pub to_sq: Square, // where it will land (hidden from chess state during anim)
}

/// Which promotion piece the player chose (or is choosing).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromotionChoice {
    Choosing { from: Square, to: Square },
}

pub struct AppState {
    pub chess: ChessState,
    pub cursor: BoardCursor,
    pub selected: Option<Square>,
    pub legal_targets: Vec<Square>,
    pub camera: Camera,
    pub timeline: Timeline,
    pub particles: ParticleSystem,
    pub flying: Option<FlyingPiece>,
    pub promotion: Option<PromotionChoice>,
    pub promotion_cursor: usize, // 0=Q 1=R 2=B 3=N
    pub show_help: bool,
    pub show_move_list: bool,
    pub show_perf: bool,
    pub orbit: bool,
    pub stats: RenderStats,
    pub running: bool,
    pub check_pulse_t: f32,
}

impl AppState {
    pub fn new(config: &Config) -> Self {
        Self {
            chess: ChessState::new(),
            cursor: BoardCursor::default(),
            selected: None,
            legal_targets: Vec::new(),
            camera: Camera::new(config.camera.smoothness),
            timeline: Timeline::new(),
            particles: ParticleSystem::new(96),
            flying: None,
            promotion: None,
            promotion_cursor: 0,
            show_help: false,
            show_move_list: true,
            show_perf: config.render.show_perf,
            orbit: false,
            stats: RenderStats::default(),
            running: true,
            check_pulse_t: 0.0,
        }
    }

    pub fn handle_action(&mut self, action: Action, config: &Config) {
        // Promotion dialog takes full priority.
        if self.promotion.is_some() {
            self.handle_promotion_input(action);
            return;
        }

        // Block input while a piece is flying.
        let busy = self.flying.as_ref().map(|f| !f.anim.done).unwrap_or(false);
        // Camera controls still work while busy; board controls do not.

        match action {
            Action::Quit => self.running = false,

            Action::MoveCursor(dir) if !busy => {
                match dir {
                    Direction::Up    => self.cursor.move_up(),
                    Direction::Down  => self.cursor.move_down(),
                    Direction::Left  => self.cursor.move_left(),
                    Direction::Right => self.cursor.move_right(),
                }
            }

            Action::SelectOrConfirm if !busy && !self.chess.is_game_over() => {
                self.try_select_or_move(config);
            }

            Action::Cancel if !busy => {
                self.selected = None;
                self.legal_targets.clear();
            }

            Action::Undo if !busy => {
                if self.chess.undo() {
                    self.selected = None;
                    self.legal_targets.clear();
                }
            }

            Action::RotateCameraLeft  => self.camera.rotate_yaw(-0.15),
            Action::RotateCameraRight => self.camera.rotate_yaw(0.15),
            Action::PitchCameraUp     => self.camera.rotate_pitch(0.1),
            Action::PitchCameraDown   => self.camera.rotate_pitch(-0.1),
            Action::ZoomIn            => self.camera.zoom(-1.0),
            Action::ZoomOut           => self.camera.zoom(1.0),
            Action::ResetCamera       => self.camera.reset(),
            Action::SetTopDown        => self.camera.set_top_down(),
            Action::SetIsometric      => self.camera.set_isometric(),

            Action::ToggleOrbit => {
                self.orbit = !self.orbit;
                self.camera.mode = if self.orbit { CameraMode::Orbit } else { CameraMode::Isometric };
            }
            Action::CycleCameraMode => {
                self.camera.mode = match self.camera.mode {
                    CameraMode::Isometric  => CameraMode::TopDown,
                    CameraMode::TopDown    => CameraMode::Orbit,
                    CameraMode::Orbit      => CameraMode::Free,
                    CameraMode::Free | CameraMode::Cinematic => CameraMode::Isometric,
                };
            }

            Action::ToggleHelp        => self.show_help = !self.show_help,
            Action::ToggleMoveList    => self.show_move_list = !self.show_move_list,
            Action::TogglePerfOverlay => self.show_perf = !self.show_perf,

            _ => {}
        }
    }

    fn handle_promotion_input(&mut self, action: Action) {
        let PromotionChoice::Choosing { from, to } = match self.promotion {
            Some(p) => p,
            None    => return,
        };

        // Q R B N — cycling
        let roles = [Role::Queen, Role::Rook, Role::Bishop, Role::Knight];

        match action {
            Action::MoveCursor(Direction::Left)  => {
                self.promotion_cursor = self.promotion_cursor.saturating_sub(1);
            }
            Action::MoveCursor(Direction::Right) => {
                if self.promotion_cursor < 3 { self.promotion_cursor += 1; }
            }
            Action::SelectOrConfirm => {
                let promo_role = roles[self.promotion_cursor];
                self.promotion = None;
                self.promotion_cursor = 0;
                self.apply_promotion(from, to, promo_role);
            }
            Action::Cancel => {
                self.promotion = None;
                self.promotion_cursor = 0;
                self.selected = None;
                self.legal_targets.clear();
            }
            Action::Quit => self.running = false,
            _ => {}
        }
    }

    fn try_select_or_move(&mut self, config: &Config) {
        let sq = self.cursor.square();

        if let Some(sel) = self.selected {
            let legal = self.chess.moves_from_square(sel);

            // Find moves going to target square
            let to_moves: Vec<&Move> = legal.iter().filter(|m| m.to() == sq).collect();

            if !to_moves.is_empty() {
                // Check if this requires promotion
                let needs_promo = to_moves.iter().any(|m| m.promotion().is_some());
                if needs_promo {
                    self.promotion = Some(PromotionChoice::Choosing { from: sel, to: sq });
                    return;
                }

                let mv = to_moves[0].clone();
                self.execute_move(&mv, config);
                return;
            }

            // Clicked same square or invalid → cancel selection
            self.selected = None;
            self.legal_targets.clear();
        }

        // Try to select a friendly piece
        let side = self.chess.side_to_move();
        if let Some(piece) = self.chess.piece_at(sq) {
            if piece.color == side {
                self.selected = Some(sq);
                self.legal_targets = self.chess
                    .moves_from_square(sq)
                    .iter()
                    .map(|m| m.to())
                    .collect();
            }
        }
    }

    fn apply_promotion(&mut self, from: Square, to: Square, promo: Role) {
        let legal = self.chess.moves_from_square(from);
        if let Some(mv) = legal.iter().find(|m| m.to() == to && m.promotion() == Some(promo)) {
            let mv = mv.clone();
            self.execute_move(&mv, &Config::default());
        }
    }

    fn execute_move(&mut self, mv: &Move, config: &Config) {
        let from_sq = mv.from().unwrap_or(mv.to());
        let to_sq   = mv.to();

        let from_world = square_to_world(from_sq);
        let to_world   = square_to_world(to_sq);
        let dur = config.animation.move_duration_ms as f32 / 1000.0;

        // Determine piece identity before applying
        let (role, pc) = if let Some(piece) = self.chess.piece_at(from_sq) {
            let pc = match piece.color {
                ChessColor::White => PieceColor::White,
                ChessColor::Black => PieceColor::Black,
            };
            (piece.role, pc)
        } else {
            (Role::Pawn, PieceColor::White)
        };

        // Apply move to chess state (before animation so we have the new board)
        let captured = self.chess.apply_move(mv);

        // Burst particles for captures
        if captured.is_some() || mv.is_en_passant() {
            let cap_pos = square_to_world(to_sq);
            self.particles.burst(Vec3::new(cap_pos.x, 0.5, cap_pos.z), 20);
        }

        // Start flying piece animation
        self.flying = Some(FlyingPiece {
            anim: PieceMoveAnim::new(from_world, to_world, dur),
            role,
            color: pc,
            to_sq,
        });

        // Reset check pulse on new move
        self.check_pulse_t = 0.0;

        self.selected = None;
        self.legal_targets.clear();
    }

    pub fn update(&mut self, dt: f32, config: &Config) {
        self.timeline.advance(dt);
        self.particles.update(dt);
        self.camera.update(dt);

        if self.orbit {
            self.camera.orbit_tick(dt, config.camera.orbit_speed);
        }

        // Flying piece
        if let Some(ref mut fly) = self.flying {
            fly.anim.update(dt);
        }
        if self.flying.as_ref().map(|f| f.anim.done).unwrap_or(false) {
            self.flying = None;
        }

        // Check pulse
        if self.chess.is_check() {
            self.check_pulse_t += dt * 4.0;
        }
    }

    pub fn build_frame(
        &mut self,
        fb: &mut FrameBuffer,
        renderer: &mut Renderer,
        config: &Config,
        theme: &Theme,
    ) {
        let instances = self.build_scene(config, theme);
        renderer.render_scene(fb, &instances, &self.camera, theme, &mut self.stats);

        // Project and draw particles over 3D scene
        self.draw_particles(fb, &renderer, theme);

        // UI overlays (drawn after 3D, depth-ignored)
        draw_status(fb, &self.chess, &self.stats, theme, self.show_perf);
        if self.show_move_list {
            draw_move_list(fb, &self.chess, theme);
        }
        if self.show_help {
            draw_help_overlay(fb, theme);
        }
        if self.show_perf {
            draw_perf_overlay(fb, &self.stats, theme);
        }
        if let Some(PromotionChoice::Choosing { .. }) = self.promotion {
            draw_promotion_dialog(fb, self.promotion_cursor, theme);
        }
        if self.chess.is_game_over() {
            draw_game_over_overlay(fb, &self.chess, theme, self.timeline.time);
        }
    }

    fn build_scene(&self, config: &Config, _theme: &Theme) -> Vec<ModelInstance> {
        let mut instances = Vec::new();

        // Board geometry
        instances.push(build_board_border());
        for sq in build_board_squares() {
            instances.push(sq);
        }

        // Cursor highlight
        {
            let wp = square_to_world(self.cursor.square());
            let hl = flat_quad(wp.x, wp.z, SQUARE_SIZE * 0.90, HIGHLIGHT_Y + 0.008, MaterialKind::Accent);
            // Use black piece color to get a distinct color (accent from theme)
            instances.push(ModelInstance {
                mesh: hl,
                transform: Mat4::IDENTITY,
                piece_color: None,
                is_light_square: true, // reuse board_light as cursor color
            });
        }

        // Selected square highlight
        if let Some(sel) = self.selected {
            let wp = square_to_world(sel);
            let hl = flat_quad(wp.x, wp.z, SQUARE_SIZE * 0.95, HIGHLIGHT_Y + 0.004, MaterialKind::Accent);
            instances.push(ModelInstance {
                mesh: hl,
                transform: Mat4::IDENTITY,
                piece_color: Some(PieceColor::White),
                is_light_square: false,
            });
        }

        // Legal move dots
        for &tgt in &self.legal_targets {
            let wp = square_to_world(tgt);
            let dot = flat_quad(wp.x, wp.z, SQUARE_SIZE * 0.35, HIGHLIGHT_Y + 0.006, MaterialKind::Accent);
            instances.push(ModelInstance {
                mesh: dot,
                transform: Mat4::IDENTITY,
                piece_color: Some(PieceColor::White),
                is_light_square: false,
            });
        }

        // Check highlight: king square
        if self.chess.is_check() {
            if let Some(ksq) = self.chess.king_square() {
                let wp = square_to_world(ksq);
                let pulse = (self.check_pulse_t.sin() * 0.5 + 0.5).clamp(0.2, 1.0);
                let size  = SQUARE_SIZE * 0.85 * pulse;
                let hl = flat_quad(wp.x, wp.z, size, HIGHLIGHT_Y + 0.010, MaterialKind::Accent);
                instances.push(ModelInstance {
                    mesh: hl,
                    transform: Mat4::IDENTITY,
                    piece_color: Some(PieceColor::Black), // use black accent (typically red-ish in themes)
                    is_light_square: false,
                });
            }
        }

        // Chess pieces (skip the flying piece's destination square during animation)
        let segments = config.segment_count();
        let skip_sq: Option<Square> = self.flying.as_ref().map(|f| f.to_sq);

        for (sq, piece) in self.chess.all_pieces() {
            if skip_sq == Some(sq) {
                continue; // this piece is being shown at animated position
            }
            let wp = square_to_world(sq);
            let mesh = build_piece_mesh(piece.role, segments);
            let t = Mat4::from_translation(Vec3::new(wp.x, PIECE_Y, wp.z));
            let pc = chess_color_to_piece_color(piece.color);
            instances.push(ModelInstance::piece(mesh, t, pc));
        }

        // Flying piece at animated position
        if let Some(ref fly) = self.flying {
            let pos = fly.anim.current_pos();
            let mesh = build_piece_mesh(fly.role, segments);
            let t = Mat4::from_translation(Vec3::new(pos.x, PIECE_Y + pos.y, pos.z));
            instances.push(ModelInstance::piece(mesh, t, fly.color));
        }

        instances
    }

    fn draw_particles(&self, fb: &mut FrameBuffer, renderer: &Renderer, theme: &Theme) {
        let (w, h) = fb.size();
        let aspect = (w as f32 / h as f32) * 0.5;
        let view = self.camera.view_matrix();
        let proj = self.camera.projection_matrix(aspect);
        let vp   = proj * view;

        for particle in &self.particles.particles {
            let p = particle.position;
            let clip = vp * Vec4::new(p.x, p.y, p.z, 1.0);
            if let Some((sx, sy, _)) = crate::render::raster::clip_to_screen(clip, w, h) {
                let brightness = particle.brightness();
                let ch = renderer.shader.shade_char(brightness);
                let cell = Cell {
                    ch,
                    fg: theme.particle_color,
                    bg: theme.background,
                    depth: f32::MAX,
                };
                fb.write_overlay(sx as u16, sy as u16, cell);
            }
        }
    }
}

fn chess_color_to_piece_color(c: ChessColor) -> PieceColor {
    match c {
        ChessColor::White => PieceColor::White,
        ChessColor::Black => PieceColor::Black,
    }
}
