use std::io::{stdout, Write};

use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    execute, queue,
    style::{self, Color},
    terminal::{self, ClearType},
};

use super::framebuffer::FrameBuffer;
use crate::error::Result;

/// Install a panic hook that restores the terminal before printing the panic.
pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        default_hook(info);
    }));
}

pub fn setup_terminal() -> Result<()> {
    terminal::enable_raw_mode()?;
    execute!(
        stdout(),
        terminal::EnterAlternateScreen,
        cursor::Hide,
        terminal::Clear(ClearType::All),
    )?;
    Ok(())
}

pub fn restore_terminal() -> Result<()> {
    let _ = execute!(
        stdout(),
        cursor::Show,
        style::ResetColor,
        terminal::LeaveAlternateScreen,
    );
    let _ = terminal::disable_raw_mode();
    Ok(())
}

pub fn terminal_size() -> (u16, u16) {
    terminal::size().unwrap_or((80, 24))
}

/// Flush the framebuffer to the terminal, writing only dirty cells.
/// When `use_color` is false, colors are suppressed (monochrome output).
pub fn flush_framebuffer(fb: &FrameBuffer, use_color: bool) -> Result<usize> {
    let mut out = stdout().lock();
    let mut writes = 0usize;

    queue!(out, terminal::BeginSynchronizedUpdate)?;

    if !use_color {
        queue!(out, style::ResetColor)?;
    }

    let mut last_fg = Color::Reset;
    let mut last_bg = Color::Reset;

    for (x, y, cell) in fb.dirty_iter() {
        queue!(out, cursor::MoveTo(x, y))?;

        if use_color {
            if cell.fg != last_fg {
                queue!(out, style::SetForegroundColor(cell.fg))?;
                last_fg = cell.fg;
            }
            if cell.bg != last_bg {
                queue!(out, style::SetBackgroundColor(cell.bg))?;
                last_bg = cell.bg;
            }
        }

        queue!(out, style::Print(cell.ch))?;
        writes += 1;
    }

    queue!(out, terminal::EndSynchronizedUpdate)?;
    out.flush()?;

    Ok(writes)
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
