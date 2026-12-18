// Future-versioned APIs are intentionally present but not yet wired up.
#![allow(dead_code)]

mod animation;
mod app;
mod bench;
mod chess;
mod cli;
mod config;
mod error;
mod geometry;
mod input;
mod render;
mod replay;
mod time;
mod ui;

use clap::Parser;

use app::AppState;
use cli::{Cli, Command};
use config::Config;
use render::{
    camera::CameraMode,
    framebuffer::FrameBuffer,
    renderer::Renderer,
    terminal::{
        flush_framebuffer, install_panic_hook, is_quit_event, output_renderer, poll_event,
        setup_terminal, terminal_size,
    },
    theme::Theme,
};
use crate::time::FrameTimer;

fn main() {
    let cli = Cli::parse();

    let mut config = Config::load_or_default();
    if let Some(q) = &cli.quality {
        config.render.quality = match q.as_str() {
            "low"  => config::Quality::Low,
            "high" => config::Quality::High,
            _      => config::Quality::Medium,
        };
    }
    if let Some(fps) = cli.fps         { config.render.fps_target = fps; }
    if let Some(t)   = &cli.theme      { config.theme.name = t.clone(); }
    if cli.no_color                    { config.render.use_color = false; }
    if cli.ascii                       { config.render.unicode = false; }
    if cli.debug_render                { config.render.show_perf = true; }
    if let Some(a) = cli.aspect        { config.render.terminal_aspect = a; }

    match &cli.command {
        Some(Command::Bench { frames }) => {
            bench::run_bench(*frames, &config);
        }
        Some(Command::Diag { pitch, step }) => {
            bench::run_diag(*pitch, *step, &config);
        }
        Some(Command::Demo) => {
            run_with(config, run_demo_loop);
        }
        Some(Command::Replay { path, cinematic, speed }) => {
            run_replay(&config, path, *cinematic, *speed);
        }
        Some(Command::Pgn { path }) => {
            eprintln!("PGN import planned for a future release. Path: {path}");
        }
        None => {
            run_with(config, run_game_loop);
        }
    }
}

fn run_with(config: Config, f: fn(&Config) -> error::Result<()>) {
    install_panic_hook();
    let session = match setup_terminal() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Terminal setup failed: {e}");
            return;
        }
    };
    let result = f(&config);
    drop(session); // restore the terminal before printing errors
    if let Err(e) = result {
        eprintln!("Error: {e}");
    }
}

// ─── Game loop ───────────────────────────────────────────────────────────────

fn run_game_loop(config: &Config) -> error::Result<()> {
    let (w, h) = terminal_size();
    let mut fb       = FrameBuffer::new(w, h, config.render.unicode);
    let theme        = Theme::by_name(&config.theme.name);
    let mut renderer = Renderer::new(config);
    let mut timer    = FrameTimer::new(config.render.fps_target);
    let mut app      = AppState::new(config);
    let mut out      = output_renderer(config.render.use_color);

    loop {
        let dt = timer.tick();

        while let Some(event) = poll_event() {
            if is_quit_event(&event) { return Ok(()); }
            if let Some(action) = input::bindings::map_event(&event, config.input.vim_keys) {
                app.handle_action(action, config);
            }
        }
        if !app.running { break; }

        handle_resize(&mut fb, config);
        app.stats.fps           = timer.fps;
        app.stats.frame_time_ms = dt * 1000.0;
        app.stats.frame_index   = timer.frame_index();

        app.update(dt, config);
        app.build_frame(&mut fb, &mut renderer, config, &theme);

        let written = flush_framebuffer(&mut out, &fb)?;
        app.stats.cells_written  = written.cells_written;
        app.stats.terminal_bytes = written.bytes;
        timer.sleep_remainder();
    }
    Ok(())
}

// ─── Demo loop ───────────────────────────────────────────────────────────────

fn run_demo_loop(config: &Config) -> error::Result<()> {
    let (w, h) = terminal_size();
    let mut fb       = FrameBuffer::new(w, h, config.render.unicode);
    let theme        = Theme::by_name(&config.theme.name);
    let mut renderer = Renderer::new(config);
    let mut timer    = FrameTimer::new(config.render.fps_target);
    let mut app      = AppState::new(config);

    let mut out      = output_renderer(config.render.use_color);

    app.orbit       = true;
    app.camera.mode = CameraMode::Orbit;
    app.show_perf   = true;

    // Drain any buffered input that arrived before the loop starts
    // (e.g. the Enter keypress used to run the binary from the shell).
    std::thread::sleep(std::time::Duration::from_millis(80));
    while poll_event().is_some() {}

    // Auto-play Scholar's Mate for demo
    let demo_moves = [
        ("e2", "e4"), ("e7", "e5"),
        ("f1", "c4"), ("b8", "c6"),
        ("d1", "h5"), ("g8", "f6"),
        ("h5", "f7"),
    ];
    let mut demo_idx    = 0usize;
    let mut demo_timer  = 0.0f32;
    let demo_move_delay = 2.5f32;

    loop {
        let dt = timer.tick();

        while let Some(event) = poll_event() {
            if is_quit_event(&event) { return Ok(()); }
        }

        handle_resize(&mut fb, config);
        app.stats.fps           = timer.fps;
        app.stats.frame_time_ms = dt * 1000.0;

        // Advance demo moves
        demo_timer += dt;
        if demo_timer >= demo_move_delay
            && demo_idx < demo_moves.len()
            && app.flying.is_none()
        {
            demo_timer = 0.0;
            let (from_str, to_str) = demo_moves[demo_idx];
            demo_idx += 1;

            if let (Some(from_sq), Some(to_sq)) = (parse_sq(from_str), parse_sq(to_str)) {
                let legal = app.chess.moves_from_square(from_sq);
                if let Some(mv) = legal.iter().find(|m| m.to() == to_sq) {
                    let mv = mv.clone();
                    let dur = config.animation.move_duration_ms as f32 / 1000.0;
                    app.flying = Some(crate::app::FlyingPiece {
                        anim: crate::animation::piece_anim::PieceMoveAnim::new(
                            crate::chess::square_to_world(from_sq),
                            crate::chess::square_to_world(to_sq),
                            dur,
                        ),
                        role: app.chess.piece_at(from_sq).map(|p| p.role)
                            .unwrap_or(shakmaty::Role::Pawn),
                        color: app.chess.piece_at(from_sq).map(|p| match p.color {
                            shakmaty::Color::White => crate::geometry::mesh::PieceColor::White,
                            shakmaty::Color::Black => crate::geometry::mesh::PieceColor::Black,
                        }).unwrap_or(crate::geometry::mesh::PieceColor::White),
                        to_sq,
                    });
                    app.chess.apply_move(&mv);
                }
            }
        }

        // Loop demo
        if demo_idx >= demo_moves.len() && demo_timer >= 5.0 {
            app.chess  = crate::chess::ChessState::new();
            demo_idx   = 0;
            demo_timer = 0.0;
        }

        app.update(dt, config);
        app.build_frame(&mut fb, &mut renderer, config, &theme);
        let written = flush_framebuffer(&mut out, &fb)?;
        app.stats.cells_written  = written.cells_written;
        app.stats.terminal_bytes = written.bytes;
        timer.sleep_remainder();
    }
}

// ─── Replay loop ─────────────────────────────────────────────────────────────

fn run_replay(config: &Config, path: &str, cinematic: bool, speed: f32) {
    let replay = match replay::format::load_replay(std::path::Path::new(path)) {
        Ok(r)  => r,
        Err(e) => { eprintln!("Failed to load replay '{path}': {e}"); return; }
    };

    install_panic_hook();
    let session = match setup_terminal() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Terminal setup failed: {e}");
            return;
        }
    };
    let result = replay_loop(config, replay, cinematic, speed);
    drop(session); // restore the terminal before printing errors
    if let Err(e) = result {
        eprintln!("Error: {e}");
    }
}

fn replay_loop(
    config:      &Config,
    replay_file: replay::event::ReplayFile,
    cinematic:   bool,
    speed:       f32,
) -> error::Result<()> {
    use replay::playback::ReplayPlayer;

    let (w, h)   = terminal_size();
    let mut fb   = FrameBuffer::new(w, h, config.render.unicode);
    let theme    = Theme::by_name(&config.theme.name);
    let mut renderer = Renderer::new(config);
    let mut timer    = FrameTimer::new(config.render.fps_target);

    let mut player = ReplayPlayer::new(replay_file, speed, cinematic);
    let mut out    = output_renderer(config.render.use_color);

    let mut app    = AppState::new(config);
    app.orbit      = cinematic;
    if cinematic { app.camera.mode = CameraMode::Orbit; }

    loop {
        let dt = timer.tick();

        while let Some(event) = poll_event() {
            if is_quit_event(&event) { return Ok(()); }
            if let Some(action) = input::bindings::map_event(&event, config.input.vim_keys) {
                match action {
                    input::actions::Action::Quit => return Ok(()),
                    input::actions::Action::SelectOrConfirm
                    | input::actions::Action::MoveCursor(input::actions::Direction::Right) => {
                        player.step_forward();
                    }
                    input::actions::Action::Cancel
                    | input::actions::Action::MoveCursor(input::actions::Direction::Left) => {
                        player.step_backward();
                    }
                    input::actions::Action::ToggleOrbit => {
                        player.playing = !player.playing;
                    }
                    input::actions::Action::RotateCameraLeft  => app.camera.rotate_yaw(-0.15),
                    input::actions::Action::RotateCameraRight => app.camera.rotate_yaw(0.15),
                    input::actions::Action::ZoomIn  => app.camera.zoom(-1.0),
                    input::actions::Action::ZoomOut => app.camera.zoom(1.0),
                    _ => {}
                }
            }
        }

        handle_resize(&mut fb, config);

        if cinematic { app.camera.orbit_tick(dt, config.camera.orbit_speed); }
        app.camera.update(dt);

        player.tick(dt);
        app.chess = player.chess.clone();

        app.stats.fps           = timer.fps;
        app.stats.frame_time_ms = dt * 1000.0;

        let instances = build_replay_scene(&app.chess, config);
        let mut stats = crate::render::renderer::RenderStats::default();
        renderer.render_scene(&mut fb, &instances, &app.camera, &theme, &mut stats);

        let step_label = format!(
            " Replay: {}/{} {} | ←→ step | Space play/pause | q quit",
            player.step, player.replay.events.len(),
            if player.playing { "▶" } else { "⏸" }
        );
        fb.write_str(0, fb.height.saturating_sub(1), &step_label, theme.ui_text, theme.background);

        ui::panels::draw_move_list(&mut fb, &app.chess, &theme);

        flush_framebuffer(&mut out, &fb)?;
        timer.sleep_remainder();
    }
}

fn build_replay_scene(chess: &ChessState, config: &Config) -> Vec<crate::geometry::mesh::ModelInstance> {
    use geometry::{
        board_mesh::{build_board_border, build_board_squares},
        mesh::ModelInstance,
        piece_mesh::build_piece_mesh,
    };
    use crate::geometry::mesh::PieceColor;
    use glam::{Mat4, Vec3};

    let mut instances = Vec::new();
    instances.push(build_board_border());
    for sq in build_board_squares() { instances.push(sq); }

    let segments = config.segment_count();
    for (sq, piece) in chess.all_pieces() {
        let wp = crate::chess::square_to_world(sq);
        let mesh = build_piece_mesh(piece.role, segments);
        let t = Mat4::from_translation(Vec3::new(wp.x, 0.01, wp.z));
        let pc = match piece.color {
            shakmaty::Color::White => PieceColor::White,
            shakmaty::Color::Black => PieceColor::Black,
        };
        instances.push(ModelInstance::piece(mesh, t, pc));
    }
    instances
}

// ─── Helpers ─────────────────────────────────────────────────────────────────

fn handle_resize(fb: &mut FrameBuffer, config: &Config) {
    let (nw, nh) = terminal_size();
    if nw != fb.width || nh != fb.height {
        *fb = FrameBuffer::new(nw, nh, config.render.unicode);
    }
}

fn parse_sq(s: &str) -> Option<shakmaty::Square> {
    use std::str::FromStr;
    shakmaty::Square::from_str(s).ok()
}

use chess::ChessState;
