#![allow(dead_code)]
use shakmaty::Move;

use super::event::{ReplayEvent, ReplayFile};

pub struct Recorder {
    pub replay: ReplayFile,
    start_ms: std::time::Instant,
}

impl Recorder {
    pub fn new() -> Self {
        Self {
            replay: ReplayFile::new_standard(),
            start_ms: std::time::Instant::now(),
        }
    }

    pub fn record_move(&mut self, mv: &Move) {
        let time_ms = self.start_ms.elapsed().as_millis() as u64;
        self.replay.events.push(ReplayEvent::Move {
            from: mv.from().map(|s| s.to_string()).unwrap_or_default(),
            to: mv.to().to_string(),
            san: mv.to_string(),
            promotion: mv.promotion().map(|r| format!("{:?}", r)),
            time_ms,
        });
    }

    pub fn finish(&mut self, result: Option<String>) {
        self.replay.result = result;
    }
}

impl Default for Recorder {
    fn default() -> Self {
        Self::new()
    }
}
