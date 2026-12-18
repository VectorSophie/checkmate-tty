use std::time::Instant;

use crate::{
    chess::ChessState,
    config::Config,
    geometry::{
        board_mesh::{build_board_border, build_board_squares},
        mesh::ModelInstance,
        piece_mesh::build_piece_mesh,
    },
    chess::square_to_world,
    render::{
        camera::{Camera, CameraMode},
        framebuffer::FrameBuffer,
        renderer::{RenderStats, Renderer},
        terminal::{output_renderer, terminal_size},
        theme::Theme,
    },
};
use glam::{Mat4, Vec3};
use shakmaty::Color as ChessColor;
use crate::geometry::mesh::PieceColor;

/// Count the cells an output renderer would print for `fb` (no terminal I/O).
fn cells_changed(out: &mut vcts_ttylib::output::Renderer, buf: &mut Vec<u8>, fb: &FrameBuffer) -> usize {
    buf.clear();
    out.render(fb.cells(), buf).cells_written
}

pub fn run_bench(frames: u32, config: &Config) {
    let (w, h) = terminal_size();

    println!("checkmate-tty Renderer Benchmark");
    println!("─────────────────────────────────");
    println!("Terminal size : {}x{}", w, h);
    println!("Quality       : {:?}", config.render.quality);
    println!("Half-block    : {}", config.render.unicode);
    println!("Frames        : {}", frames);
    println!();

    let mut fb = FrameBuffer::new(w, h, config.render.unicode);
    let theme = Theme::by_name(&config.theme.name);
    let mut renderer = Renderer::new(config);
    let mut out = output_renderer(config.render.use_color);
    let mut buf = Vec::new();
    let mut camera = Camera::new(config.camera.smoothness);
    camera.mode = CameraMode::Orbit;

    let chess = ChessState::new();
    let segments = config.segment_count();

    let mut total_ms = 0.0_f64;
    let mut min_ms = f64::MAX;
    let mut max_ms = 0.0_f64;
    let mut total_tris = 0usize;
    let mut total_cells = 0usize;

    for frame in 0..frames {
        let _t = frame as f32 / frames as f32;
        camera.rotate_yaw(0.02);
        camera.update(1.0 / 30.0);

        let mut instances: Vec<ModelInstance> = Vec::new();
        instances.push(build_board_border());
        for sq_inst in build_board_squares() {
            instances.push(sq_inst);
        }
        for (sq, piece) in chess.all_pieces() {
            let wp = square_to_world(sq);
            let mesh = build_piece_mesh(piece.role, segments);
            let transform = Mat4::from_translation(Vec3::new(wp.x, 0.01, wp.z));
            let color = if piece.color == ChessColor::White { PieceColor::White } else { PieceColor::Black };
            instances.push(ModelInstance::piece(mesh, transform, color));
        }

        let frame_start = Instant::now();
        let mut stats = RenderStats::default();
        renderer.render_scene(&mut fb, &instances, &camera, &theme, &mut stats);
        let frame_ms = frame_start.elapsed().as_secs_f64() * 1000.0;

        total_ms += frame_ms;
        min_ms = min_ms.min(frame_ms);
        max_ms = max_ms.max(frame_ms);
        total_tris += stats.triangles_drawn;
        total_cells += cells_changed(&mut out, &mut buf, &fb);
    }

    let avg_ms = total_ms / frames as f64;
    let avg_fps = 1000.0 / avg_ms;
    let avg_tris = total_tris / frames as usize;
    let avg_cells = total_cells / frames as usize;

    println!("Results");
    println!("───────");
    println!("Avg frame time : {:.2}ms", avg_ms);
    println!("Avg FPS        : {:.1}", avg_fps);
    println!("Min frame time : {:.2}ms", min_ms);
    println!("Max frame time : {:.2}ms", max_ms);
    println!("Avg tri/frame  : {}", avg_tris);
    println!("Avg cells/fr   : {}", avg_cells);
}

/// Sweep camera yaw 0→360° and log per-angle culling statistics.
/// Renders board-only and full scene separately to isolate geometry-level issues.
pub fn run_diag(pitch_deg: f32, step_deg: u32, config: &Config) {
    let w = 120u16;
    let h = 30u16;

    println!("checkmate-tty Render Diagnostics");
    println!("──────────────────────────────────");
    println!("Virtual terminal : {}×{}", w, h);
    println!("Camera pitch     : {:.1}°", pitch_deg);
    println!("Camera distance  : 14.0");
    println!("Half-block mode  : {}", config.render.unicode);
    println!("Near / Far       : 0.1 / 100.0");
    println!();

    let mut fb = FrameBuffer::new(w, h, config.render.unicode);
    let theme = Theme::by_name(&config.theme.name);
    let mut renderer = Renderer::new(config);
    let mut out = output_renderer(config.render.use_color);
    let mut buf = Vec::new();

    let mut camera = Camera::new(12.0);
    // Set pitch by applying delta from default 45° to desired pitch, then snap.
    let default_pitch = std::f32::consts::FRAC_PI_4;
    camera.rotate_pitch(pitch_deg.to_radians() - default_pitch);
    // Snap smooth state by calling update with a large dt so it converges.
    for _ in 0..100 { camera.update(1.0); }
    camera.mode = CameraMode::Orbit;

    // Board-only scene
    let board_instances: Vec<ModelInstance> = {
        let mut v = vec![build_board_border()];
        for sq in build_board_squares() { v.push(sq); }
        v
    };
    let board_total_tris: usize = board_instances.iter().map(|i| i.mesh.triangles.len()).sum();

    // Full scene (board + all pieces at starting position)
    let chess = ChessState::new();
    let segments = config.segment_count();
    let full_instances: Vec<ModelInstance> = {
        let mut v = board_instances.clone();
        for (sq, piece) in chess.all_pieces() {
            let wp = square_to_world(sq);
            let mesh = build_piece_mesh(piece.role, segments);
            let t = Mat4::from_translation(Vec3::new(wp.x, 0.01, wp.z));
            let pc = if piece.color == ChessColor::White { PieceColor::White } else { PieceColor::Black };
            v.push(ModelInstance::piece(mesh, t, pc));
        }
        v
    };
    let full_total_tris: usize = full_instances.iter().map(|i| i.mesh.triangles.len()).sum();

    println!("Board triangles  : {}", board_total_tris);
    println!("Full scene tris  : {}", full_total_tris);
    println!();

    // ── Board-only sweep ─────────────────────────────────────────────────────
    println!("── Board-only sweep ──────────────────────────────────────────────");
    println!("{:>8}  {:>6}  {:>6}  {:>7}  {:>12}  note",
        "yaw°", "sub", "drawn", "drawn%", "cells");
    println!("{}", "─".repeat(60));

    let mut anomalies: Vec<(u32, usize, usize)> = Vec::new(); // (yaw, submitted, drawn)

    for deg in (0..360).step_by(step_deg as usize) {
        camera.set_yaw_instant((deg as f32).to_radians());

        let mut stats = RenderStats::default();
        renderer.render_scene(&mut fb, &board_instances, &camera, &theme, &mut stats);
        stats.cells_written = cells_changed(&mut out, &mut buf, &fb);

        let pct = if stats.triangles_submitted > 0 {
            100.0 * stats.triangles_drawn as f32 / stats.triangles_submitted as f32
        } else { 0.0 };

        let expected = board_total_tris; // most triangles should draw when visible from above
        let shortfall = expected.saturating_sub(stats.triangles_drawn);
        let note = if shortfall > 20 {
            anomalies.push((deg, stats.triangles_submitted, stats.triangles_drawn));
            format!("  ← {} tris missing", shortfall)
        } else {
            String::new()
        };

        println!("{:>8}  {:>6}  {:>6}  {:>6.1}%  {:>12}{}",
            deg,
            stats.triangles_submitted,
            stats.triangles_drawn,
            pct,
            stats.cells_written,
            note
        );
    }

    println!();

    // ── Full scene sweep (piece culling) ──────────────────────────────────────
    println!("── Full-scene sweep ──────────────────────────────────────────────");
    println!("{:>8}  {:>6}  {:>6}  {:>7}  {:>12}",
        "yaw°", "sub", "drawn", "drawn%", "cells");
    println!("{}", "─".repeat(56));

    let mut min_drawn = usize::MAX;
    let mut min_drawn_yaw = 0u32;

    for deg in (0..360).step_by(step_deg as usize) {
        camera.set_yaw_instant((deg as f32).to_radians());

        let mut stats = RenderStats::default();
        renderer.render_scene(&mut fb, &full_instances, &camera, &theme, &mut stats);
        stats.cells_written = cells_changed(&mut out, &mut buf, &fb);

        let pct = if stats.triangles_submitted > 0 {
            100.0 * stats.triangles_drawn as f32 / stats.triangles_submitted as f32
        } else { 0.0 };

        if stats.triangles_drawn < min_drawn {
            min_drawn = stats.triangles_drawn;
            min_drawn_yaw = deg;
        }

        println!("{:>8}  {:>6}  {:>6}  {:>6.1}%  {:>12}",
            deg,
            stats.triangles_submitted,
            stats.triangles_drawn,
            pct,
            stats.cells_written
        );
    }

    println!();
    println!("── Summary ───────────────────────────────────────────────────────");
    if anomalies.is_empty() {
        println!("No significant board triangle culling detected.");
    } else {
        println!("Board culling anomalies at: {:?}", anomalies.iter().map(|(d,_,_)| *d).collect::<Vec<_>>());
        println!("Worst: {} tris drawn at yaw={}° (of {} expected)",
            anomalies.iter().map(|(_,_,d)| *d).min().unwrap_or(0),
            anomalies.iter().min_by_key(|(_,_,d)| *d).map(|(y,_,_)| *y).unwrap_or(0),
            board_total_tris
        );
    }
    println!("Fewest full-scene tris drawn: {} at yaw={}°", min_drawn, min_drawn_yaw);
    println!();
    println!("Interpret: submitted=culled-by-NDC, drawn=passed-rasterizer-backface.");
    println!("If submitted drops sharply, the problem is in clip_to_screen (vertex culling).");
    println!("If drawn drops but submitted stays high, the problem is in rasterize (area/backface).");
}
