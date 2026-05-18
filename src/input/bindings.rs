use crossterm::event::{Event, KeyCode, KeyEvent, KeyModifiers};

use super::actions::{Action, Direction};

pub fn map_event(event: &Event, vim_keys: bool) -> Option<Action> {
    let Event::Key(KeyEvent { code, modifiers, .. }) = event else {
        return None;
    };

    // Quit
    if *code == KeyCode::Char('q') && modifiers.is_empty() {
        return Some(Action::Quit);
    }
    if *code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL) {
        return Some(Action::Quit);
    }

    match code {
        // Cursor movement
        KeyCode::Up | KeyCode::Char('w') => Some(Action::MoveCursor(Direction::Up)),
        KeyCode::Down | KeyCode::Char('s') => Some(Action::MoveCursor(Direction::Down)),
        KeyCode::Left | KeyCode::Char('a') => Some(Action::MoveCursor(Direction::Left)),
        KeyCode::Right | KeyCode::Char('d') => Some(Action::MoveCursor(Direction::Right)),

        // Vim keys
        KeyCode::Char('k') if vim_keys => Some(Action::MoveCursor(Direction::Up)),
        KeyCode::Char('j') if vim_keys => Some(Action::MoveCursor(Direction::Down)),
        KeyCode::Char('h') if vim_keys => Some(Action::MoveCursor(Direction::Left)),
        KeyCode::Char('l') if vim_keys => Some(Action::MoveCursor(Direction::Right)),

        // Select / cancel
        KeyCode::Enter | KeyCode::Char(' ') => Some(Action::SelectOrConfirm),
        KeyCode::Esc => Some(Action::Cancel),

        // Undo
        KeyCode::Char('u') => Some(Action::Undo),

        // Camera rotation ([/] don't conflict with quit)
        KeyCode::Char('[') => Some(Action::RotateCameraLeft),
        KeyCode::Char(']') => Some(Action::RotateCameraRight),
        KeyCode::Char('r') => Some(Action::PitchCameraUp),
        KeyCode::Char('f') => Some(Action::PitchCameraDown),
        KeyCode::Char('z') => Some(Action::ZoomIn),
        KeyCode::Char('x') => Some(Action::ZoomOut),
        KeyCode::Char('c') => Some(Action::ResetCamera),
        KeyCode::Char('v') => Some(Action::CycleCameraMode),
        KeyCode::Char('o') => Some(Action::ToggleOrbit),
        KeyCode::Char('t') => Some(Action::SetTopDown),
        KeyCode::Char('i') => Some(Action::SetIsometric),

        // UI toggles
        KeyCode::Char('m') => Some(Action::ToggleMoveList),
        KeyCode::Char('b') => Some(Action::TogglePerfOverlay),
        KeyCode::F(1) => Some(Action::ToggleHelp),

        _ => None,
    }
}
