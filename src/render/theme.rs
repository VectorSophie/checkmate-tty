use vcts_ttylib::Color;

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
            board_light: Color::Indexed(250),
            board_dark: Color::Indexed(130),
            piece_white_primary: Color::Indexed(255),
            piece_white_accent: Color::Indexed(226),
            piece_white_shadow: Color::Indexed(238),
            piece_black_primary: Color::Indexed(240),
            piece_black_accent: Color::Indexed(202),
            piece_black_shadow: Color::Indexed(232),
            highlight_selected: Color::Indexed(226),
            highlight_legal: Color::Indexed(82),
            highlight_last_move: Color::Indexed(214),
            highlight_check: Color::Indexed(196),
            ui_border: Color::Indexed(244),
            ui_text: Color::Indexed(255),
            background: Color::Indexed(0), // ANSI black
            particle_color: Color::Indexed(226),
        }
    }

    pub fn neon() -> Self {
        Self {
            name: "neon".into(),
            board_light: Color::Indexed(51),
            board_dark: Color::Indexed(17),
            piece_white_primary: Color::Indexed(231),
            piece_white_accent: Color::Indexed(45),
            piece_white_shadow: Color::Indexed(27),
            piece_black_primary: Color::Indexed(200),
            piece_black_accent: Color::Indexed(165),
            piece_black_shadow: Color::Indexed(91),
            highlight_selected: Color::Indexed(46),
            highlight_legal: Color::Indexed(118),
            highlight_last_move: Color::Indexed(226),
            highlight_check: Color::Indexed(196),
            ui_border: Color::Indexed(51),
            ui_text: Color::Indexed(231),
            background: Color::Indexed(16),
            particle_color: Color::Indexed(46),
        }
    }

    pub fn war_room() -> Self {
        Self {
            name: "war_room".into(),
            board_light: Color::Indexed(28),
            board_dark: Color::Indexed(22),
            piece_white_primary: Color::Indexed(82),
            piece_white_accent: Color::Indexed(46),
            piece_white_shadow: Color::Indexed(22),
            piece_black_primary: Color::Indexed(22),
            piece_black_accent: Color::Indexed(28),
            piece_black_shadow: Color::Indexed(17),
            highlight_selected: Color::Indexed(46),
            highlight_legal: Color::Indexed(82),
            highlight_last_move: Color::Indexed(34),
            highlight_check: Color::Indexed(196),
            ui_border: Color::Indexed(28),
            ui_text: Color::Indexed(82),
            background: Color::Indexed(0), // ANSI black
            particle_color: Color::Indexed(82),
        }
    }

    pub fn void() -> Self {
        Self {
            name: "void".into(),
            board_light: Color::Indexed(236),
            board_dark: Color::Indexed(232),
            piece_white_primary: Color::Indexed(253),
            piece_white_accent: Color::Indexed(244),
            piece_white_shadow: Color::Indexed(234),
            piece_black_primary: Color::Indexed(235),
            piece_black_accent: Color::Indexed(240),
            piece_black_shadow: Color::Indexed(232),
            highlight_selected: Color::Indexed(124),
            highlight_legal: Color::Indexed(88),
            highlight_last_move: Color::Indexed(52),
            highlight_check: Color::Indexed(196),
            ui_border: Color::Indexed(236),
            ui_text: Color::Indexed(244),
            background: Color::Indexed(16),
            particle_color: Color::Indexed(124),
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
