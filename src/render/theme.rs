use crossterm::style::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    pub name: String,
    pub board_light: Color,
    pub board_dark: Color,
    pub piece_white_primary: Color,
    pub piece_white_accent: Color,
    /// Shadow/dark-face color for white pieces (used in half-block shading).
    pub piece_white_shadow: Color,
    pub piece_black_primary: Color,
    pub piece_black_accent: Color,
    /// Shadow/dark-face color for black pieces (used in half-block shading).
    pub piece_black_shadow: Color,
    pub highlight_selected: Color,
    pub highlight_legal: Color,
    pub highlight_last_move: Color,
    pub highlight_check: Color,
    pub ui_border: Color,
    pub ui_text: Color,
    pub background: Color,
    pub particle_color: Color,
}

impl Theme {
    pub fn classic() -> Self {
        Self {
            name: "classic".into(),
            board_light: Color::AnsiValue(250),
            board_dark: Color::AnsiValue(130),
            piece_white_primary: Color::AnsiValue(255),
            piece_white_accent: Color::AnsiValue(226),
            piece_white_shadow: Color::AnsiValue(238),
            piece_black_primary: Color::AnsiValue(240),
            piece_black_accent: Color::AnsiValue(202),
            piece_black_shadow: Color::AnsiValue(232),
            highlight_selected: Color::AnsiValue(226),
            highlight_legal: Color::AnsiValue(82),
            highlight_last_move: Color::AnsiValue(214),
            highlight_check: Color::AnsiValue(196),
            ui_border: Color::AnsiValue(244),
            ui_text: Color::AnsiValue(255),
            background: Color::Black,
            particle_color: Color::AnsiValue(226),
        }
    }

    pub fn neon() -> Self {
        Self {
            name: "neon".into(),
            board_light: Color::AnsiValue(51),
            board_dark: Color::AnsiValue(17),
            piece_white_primary: Color::AnsiValue(231),
            piece_white_accent: Color::AnsiValue(45),
            piece_white_shadow: Color::AnsiValue(27),
            piece_black_primary: Color::AnsiValue(200),
            piece_black_accent: Color::AnsiValue(165),
            piece_black_shadow: Color::AnsiValue(91),
            highlight_selected: Color::AnsiValue(46),
            highlight_legal: Color::AnsiValue(118),
            highlight_last_move: Color::AnsiValue(226),
            highlight_check: Color::AnsiValue(196),
            ui_border: Color::AnsiValue(51),
            ui_text: Color::AnsiValue(231),
            background: Color::AnsiValue(16),
            particle_color: Color::AnsiValue(46),
        }
    }

    pub fn war_room() -> Self {
        Self {
            name: "war_room".into(),
            board_light: Color::AnsiValue(28),
            board_dark: Color::AnsiValue(22),
            piece_white_primary: Color::AnsiValue(82),
            piece_white_accent: Color::AnsiValue(46),
            piece_white_shadow: Color::AnsiValue(22),
            piece_black_primary: Color::AnsiValue(22),
            piece_black_accent: Color::AnsiValue(28),
            piece_black_shadow: Color::AnsiValue(17),
            highlight_selected: Color::AnsiValue(46),
            highlight_legal: Color::AnsiValue(82),
            highlight_last_move: Color::AnsiValue(34),
            highlight_check: Color::AnsiValue(196),
            ui_border: Color::AnsiValue(28),
            ui_text: Color::AnsiValue(82),
            background: Color::Black,
            particle_color: Color::AnsiValue(82),
        }
    }

    pub fn void() -> Self {
        Self {
            name: "void".into(),
            board_light: Color::AnsiValue(236),
            board_dark: Color::AnsiValue(232),
            piece_white_primary: Color::AnsiValue(253),
            piece_white_accent: Color::AnsiValue(244),
            piece_white_shadow: Color::AnsiValue(234),
            piece_black_primary: Color::AnsiValue(235),
            piece_black_accent: Color::AnsiValue(240),
            piece_black_shadow: Color::AnsiValue(232),
            highlight_selected: Color::AnsiValue(124),
            highlight_legal: Color::AnsiValue(88),
            highlight_last_move: Color::AnsiValue(52),
            highlight_check: Color::AnsiValue(196),
            ui_border: Color::AnsiValue(236),
            ui_text: Color::AnsiValue(244),
            background: Color::AnsiValue(16),
            particle_color: Color::AnsiValue(124),
        }
    }

    pub fn by_name(name: &str) -> Self {
        match name {
            "neon" => Self::neon(),
            "war_room" | "war-room" => Self::war_room(),
            "void" => Self::void(),
            _ => Self::classic(),
        }
    }
}
