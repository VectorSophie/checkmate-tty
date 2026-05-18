#![allow(dead_code)]
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ReplayEvent {
    Move {
        from: String,
        to: String,
        san: String,
        promotion: Option<String>,
        time_ms: u64,
    },
    Resign {
        color: String,
        time_ms: u64,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayFile {
    pub version: u32,
    pub initial_fen: String,
    pub events: Vec<ReplayEvent>,
    pub result: Option<String>,
}

impl ReplayFile {
    pub fn new_standard() -> Self {
        Self {
            version: 1,
            initial_fen: "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1".into(),
            events: Vec::new(),
            result: None,
        }
    }
}
