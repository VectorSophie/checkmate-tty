use std::io::stdout;

use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    terminal,
};
use vcts_ttylib::output::{FrameStats, Renderer};
use vcts_ttylib::session::{
    self,
    crossterm_backend::{self, restore_if_active, CrosstermBackend},
    SessionOptions,
};
use vcts_ttylib::ColorMode;

use super::framebuffer::FrameBuffer;
use crate::error::Result;

/// Terminal session guard: restores the terminal when dropped.
pub type TerminalSession = session::Session<CrosstermBackend>;

/// Install a panic hook that restores the terminal before printing the panic.
pub fn install_panic_hook() {
    session::install_panic_hook(restore_if_active);
}

/// Raw mode, alternate screen, hidden cursor, cleared screen.
pub fn setup_terminal() -> Result<TerminalSession> {
    Ok(crossterm_backend::enter(SessionOptions::fullscreen())?)
}

pub fn terminal_size() -> (u16, u16) {
    terminal::size().unwrap_or((80, 24))
}

/// Output renderer for the terminal. Colours are emitted as 256-colour
/// palette indices (as the themes define them); with `use_color == false`
/// output is monochrome.
pub fn output_renderer(use_color: bool) -> Renderer {
    Renderer::new(if use_color { ColorMode::Ansi256 } else { ColorMode::NoColor })
}

/// Write the changes since the previous frame to the terminal.
pub fn flush_framebuffer(renderer: &mut Renderer, fb: &FrameBuffer) -> Result<FrameStats> {
    Ok(renderer.present(fb.cells(), &mut stdout().lock())?)
}

/// Poll for an input event with zero timeout. Returns None if no event ready.
pub fn poll_event() -> Option<Event> {
    if event::poll(std::time::Duration::ZERO).unwrap_or(false) {
        event::read().ok()
    } else {
        None
    }
}

/// Check if an event is Ctrl+C or 'q' (quit keys).
pub fn is_quit_event(event: &Event) -> bool {
    matches!(
        event,
        Event::Key(KeyEvent {
            code: KeyCode::Char('c'),
            modifiers: KeyModifiers::CONTROL,
            ..
        }) | Event::Key(KeyEvent {
            code: KeyCode::Char('q'),
            modifiers: KeyModifiers::NONE,
            ..
        })
    )
}
