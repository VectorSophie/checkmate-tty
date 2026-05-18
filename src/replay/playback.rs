use shakmaty::uci::UciMove;
use std::str::FromStr;

use crate::chess::ChessState;
use super::event::{ReplayEvent, ReplayFile};

pub struct ReplayPlayer {
    pub replay: ReplayFile,
    pub step: usize,
    pub chess: ChessState,
    pub elapsed_ms: f64,
    pub speed: f32,
    pub playing: bool,
    /// Cinematic mode: orbit camera between moves.
    pub cinematic: bool,
}

impl ReplayPlayer {
    pub fn new(replay: ReplayFile, speed: f32, cinematic: bool) -> Self {
        Self {
            replay,
            step: 0,
            chess: ChessState::new(),
            elapsed_ms: 0.0,
            speed,
            playing: true,
            cinematic,
        }
    }

    /// Advance time; returns true if a move was applied this tick.
    pub fn tick(&mut self, dt: f32) -> bool {
        if !self.playing || self.is_finished() {
            return false;
        }

        let target_ms = self.next_move_time_ms();
        self.elapsed_ms += dt as f64 * 1000.0 * self.speed as f64;

        if self.elapsed_ms >= target_ms {
            return self.step_forward();
        }
        false
    }

    pub fn step_forward(&mut self) -> bool {
        if self.step >= self.replay.events.len() {
            return false;
        }

        let event = &self.replay.events[self.step].clone();
        self.step += 1;

        if let ReplayEvent::Move { from, to, promotion, .. } = event {
            let uci_str = format!("{}{}{}", from, to,
                promotion.as_deref().map(|p| p.chars().next().unwrap_or('q').to_lowercase().to_string()).unwrap_or_default()
            );
            if let Ok(uci) = UciMove::from_str(&uci_str) {
                if let Ok(mv) = uci.to_move(&self.chess.position) {
                    self.chess.apply_move(&mv);
                    return true;
                }
            }
        }
        false
    }

    pub fn step_backward(&mut self) -> bool {
        self.chess.undo()
    }

    pub fn is_finished(&self) -> bool {
        self.step >= self.replay.events.len()
    }

    pub fn toggle_play(&mut self) {
        self.playing = !self.playing;
    }

    fn next_move_time_ms(&self) -> f64 {
        if self.step >= self.replay.events.len() {
            return f64::MAX;
        }
        match &self.replay.events[self.step] {
            ReplayEvent::Move { time_ms, .. } => *time_ms as f64,
            ReplayEvent::Resign { time_ms, .. } => *time_ms as f64,
        }
    }
}
