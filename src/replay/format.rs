#![allow(dead_code)]
use std::path::Path;

use super::event::ReplayFile;

pub fn save_replay(replay: &ReplayFile, path: &Path) -> anyhow::Result<()> {
    let json = serde_json::to_string_pretty(replay)?;
    std::fs::write(path, json)?;
    Ok(())
}

pub fn load_replay(path: &Path) -> anyhow::Result<ReplayFile> {
    let content = std::fs::read_to_string(path)?;
    let replay: ReplayFile = serde_json::from_str(&content)?;
    Ok(replay)
}
