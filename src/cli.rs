use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "checkmate-tty",
    version,
    about = "A real-time 3D ASCII chess arena running entirely in your terminal."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Render quality: low | medium | high
    #[arg(long, global = true)]
    pub quality: Option<String>,

    /// Target FPS
    #[arg(long, global = true)]
    pub fps: Option<u32>,

    /// Theme name: classic | neon | war_room | void
    #[arg(long, global = true)]
    pub theme: Option<String>,

    /// Disable color output
    #[arg(long, global = true, default_value_t = false)]
    pub no_color: bool,

    /// Use ASCII-only shading (no Unicode block chars)
    #[arg(long, global = true, default_value_t = false)]
    pub ascii: bool,

    /// Show render stats overlay
    #[arg(long, global = true, default_value_t = false)]
    pub debug_render: bool,

    /// Terminal cell aspect ratio override (default 0.5)
    #[arg(long, global = true)]
    pub aspect: Option<f32>,

    /// Path to config file
    #[arg(long, global = true)]
    pub config: Option<String>,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Replay a saved game
    Replay {
        path: String,
        /// Cinematic camera mode
        #[arg(long, default_value_t = false)]
        cinematic: bool,
        /// Playback speed multiplier
        #[arg(long, default_value_t = 1.0)]
        speed: f32,
    },
    /// Run renderer benchmark
    Bench {
        /// Number of frames to render
        #[arg(long, default_value_t = 300)]
        frames: u32,
    },
    /// Run demo mode (rotating board, suitable for recording)
    Demo,
    /// Import and replay a PGN file
    Pgn {
        path: String,
    },
    /// Sweep camera yaw 0-360° and log per-angle rendering stats (debug)
    Diag {
        /// Camera pitch in degrees (default 30)
        #[arg(long, default_value_t = 30.0)]
        pitch: f32,
        /// Step size in degrees (default 5)
        #[arg(long, default_value_t = 5)]
        step: u32,
    },
}
