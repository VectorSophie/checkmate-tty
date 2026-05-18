use crate::chess::ChessState;
use crate::render::framebuffer::FrameBuffer;
use crate::render::theme::Theme;

pub fn draw_move_list(fb: &mut FrameBuffer, chess: &ChessState, theme: &Theme) {
    let (w, h) = fb.size();
    if w < 50 {
        return;
    }

    let panel_w = 20u16;
    let panel_h = (h.saturating_sub(4)).min(24);
    let x = w - panel_w - 1;
    let y = 1u16;

    super::draw_border(fb, x, y, panel_w, panel_h, theme.ui_border);
    fb.write_str(x + 1, y, " Move List ", theme.ui_text, theme.background);

    let history = &chess.san_history;
    let lines_available = (panel_h as usize).saturating_sub(2);

    // Build move pairs (1. e4 e5  2. Nf3 ...)
    let mut pairs: Vec<String> = Vec::new();
    let mut i = 0;
    while i < history.len() {
        let wm = &history[i];
        let bm = if i + 1 < history.len() { history[i + 1].as_str() } else { "" };
        pairs.push(format!("{:2}. {:6} {}", i / 2 + 1, wm, bm));
        i += 2;
    }

    // Scroll to show the last moves
    let start = pairs.len().saturating_sub(lines_available);
    for (row, line) in pairs[start..].iter().enumerate() {
        fb.write_str(x + 1, y + 1 + row as u16, line, theme.ui_text, theme.background);
    }
}
