use shakmaty::{Color as ChessColor, Outcome};

use crate::chess::ChessState;
use crate::render::framebuffer::FrameBuffer;
use crate::render::renderer::RenderStats;
use crate::render::theme::Theme;

pub fn draw_status(fb: &mut FrameBuffer, chess: &ChessState, stats: &RenderStats, theme: &Theme, show_perf: bool) {
    let (_w, h) = fb.size();
    let y = h.saturating_sub(1);

    let side = side_label(chess.side_to_move());
    let state_str = if let Some(outcome) = chess.outcome() {
        match outcome {
            Outcome::Decisive { winner } => format!("  {} WINS! ", side_label(winner).to_uppercase()),
            Outcome::Draw => "  DRAW ".into(),
        }
    } else if chess.is_check() {
        format!(" {} to move — CHECK! ", side)
    } else {
        format!(" {} to move | move {} ", side, chess.move_count() / 2 + 1)
    };

    let perf = if show_perf {
        format!("| fps:{:.0} tri:{} cells:{} ", stats.fps, stats.triangles_drawn, stats.cells_written)
    } else {
        String::new()
    };

    let line = format!("  [{}] {}{} | F1:help  M:moves  B:perf  q:quit",
        theme.name.to_uppercase(), state_str, perf);
    fb.write_str(0, y, &line, theme.ui_text, theme.background);
}

pub fn draw_perf_overlay(fb: &mut FrameBuffer, stats: &RenderStats, theme: &Theme) {
    let line = format!(
        " FPS:{:.0}  dt:{:.1}ms  tri:{}/{}  cells:{} ",
        stats.fps, stats.frame_time_ms, stats.triangles_drawn, stats.triangles_submitted, stats.cells_written
    );
    fb.write_str(0, 0, &line, theme.ui_text, theme.background);
}

pub fn draw_help_overlay(fb: &mut FrameBuffer, theme: &Theme) {
    let lines = [
        "  checkmate-tty Controls  ",
        "  ────────────────────── ",
        "  Arrows/WASD : cursor   ",
        "  Enter/Space : select   ",
        "  Esc         : cancel   ",
        "  U           : undo     ",
        "  [/]         : yaw cam  ",
        "  R/F         : pitch    ",
        "  Z/X         : zoom     ",
        "  C           : reset cam",
        "  T           : top-down ",
        "  I           : isometric",
        "  O           : orbit    ",
        "  V           : cycle cam",
        "  B           : perf HUD ",
        "  M           : moves    ",
        "  q/Ctrl+C    : quit     ",
        "  F1          : close    ",
    ];

    let (w, _h) = fb.size();
    let pw = 28u16;
    let ph = lines.len() as u16 + 2;
    let x = w.saturating_sub(pw + 2);
    let y = 1u16;

    super::draw_border(fb, x, y, pw, ph, theme.ui_border);
    for (i, line) in lines.iter().enumerate() {
        fb.write_str(x + 1, y + 1 + i as u16, line, theme.ui_text, theme.background);
    }
}

pub fn draw_promotion_dialog(fb: &mut FrameBuffer, cursor: usize, theme: &Theme) {
    let (w, h) = fb.size();
    let pieces = ["Queen", "Rook", "Bishop", "Knight"];
    let pw = 36u16;
    let ph = 5u16;
    let x = (w / 2).saturating_sub(pw / 2);
    let y = h / 2 - 2;

    super::draw_border(fb, x, y, pw, ph, theme.ui_border);
    fb.write_str(x + 1, y, " Promote pawn to: ", theme.ui_text, theme.background);

    let mut label = String::from(" ");
    for (i, p) in pieces.iter().enumerate() {
        if i == cursor {
            label.push_str(&format!("[{}]", p));
        } else {
            label.push_str(&format!(" {} ", p));
        }
    }
    fb.write_str(x + 1, y + 2, &label, theme.ui_text, theme.background);
    fb.write_str(x + 1, y + 3, "  ← → to choose, Enter to confirm", theme.ui_text, theme.background);
}

pub fn draw_game_over_overlay(fb: &mut FrameBuffer, chess: &ChessState, theme: &Theme, time: f32) {
    let (w, h) = fb.size();

    let msg = if let Some(outcome) = chess.outcome() {
        match outcome {
            Outcome::Decisive { winner } => format!("  {}  WINS!  ", side_label(winner).to_uppercase()),
            Outcome::Draw => "  DRAW  ".into(),
        }
    } else {
        return;
    };

    let sub = " Press U to undo or q to quit ";

    // Pulsing effect
    let pulse = ((time * 2.0).sin() * 0.5 + 0.5).clamp(0.0, 1.0);
    let fg = if pulse > 0.5 { theme.ui_text } else { theme.ui_border };

    let pw = (msg.len().max(sub.len()) + 4) as u16;
    let ph = 5u16;
    let x = (w / 2).saturating_sub(pw / 2);
    let y = h / 2 - 2;

    super::draw_border(fb, x, y, pw, ph, theme.ui_border);
    fb.write_str(x + 1, y + 1, &msg, fg, theme.background);
    fb.write_str(x + 1, y + 3, sub, theme.ui_text, theme.background);
}

fn side_label(c: ChessColor) -> &'static str {
    match c { ChessColor::White => "White", ChessColor::Black => "Black" }
}
