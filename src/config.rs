use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub render: RenderConfig,
    pub camera: CameraConfig,
    pub input: InputConfig,
    pub theme: ThemeConfig,
    pub animation: AnimationConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenderConfig {
    pub quality: Quality,
    pub fps_target: u32,
    pub terminal_aspect: f32,
    pub use_color: bool,
    pub unicode: bool,
    pub depth_test: bool,
    pub dirty_flush: bool,
    pub show_perf: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CameraConfig {
    pub mode: String,
    pub smoothness: f32,
    pub orbit_speed: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InputConfig {
    pub vim_keys: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnimationConfig {
    pub enabled: bool,
    pub move_duration_ms: u32,
    pub capture_duration_ms: u32,
    pub particles: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            render: RenderConfig {
                quality: Quality::Medium,
                fps_target: 30,
                terminal_aspect: 0.5,
                use_color: true,
                unicode: true,
                depth_test: true,
                dirty_flush: true,
                show_perf: false,
            },
            camera: CameraConfig {
                mode: "isometric".into(),
                smoothness: 12.0,
                orbit_speed: 0.25,
            },
            input: InputConfig { vim_keys: false },
            theme: ThemeConfig { name: "classic".into() },
            animation: AnimationConfig {
                enabled: true,
                move_duration_ms: 220,
                capture_duration_ms: 420,
                particles: true,
            },
        }
    }
}

impl Config {
    pub fn load_or_default() -> Self {
        if let Ok(path) = config_path() {
            if let Ok(content) = std::fs::read_to_string(&path) {
                if let Ok(cfg) = toml::from_str(&content) {
                    return cfg;
                }
            }
        }
        Self::default()
    }

    pub fn segment_count(&self) -> u32 {
        match self.render.quality {
            Quality::Low  => 6,
            Quality::Medium => 12,
            Quality::High => 20,
        }
    }
}

fn config_path() -> anyhow::Result<std::path::PathBuf> {
    let base = if cfg!(windows) {
        std::path::PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
    } else {
        std::env::var("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|_| {
                let home = std::env::var("HOME").unwrap_or_default();
                std::path::PathBuf::from(home).join(".config")
            })
    };
    Ok(base.join("checkmate-tty").join("config.toml"))
}
