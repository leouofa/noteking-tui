use ratatui::{
    style::{Color, Modifier, Style},
    widgets::BorderType,
};

// Tokyo Midnight Color Palette
pub const BG_MAIN: Color = Color::Rgb(0x1a, 0x1b, 0x26); // #1a1b26 main background
pub const BG_DARK: Color = Color::Rgb(0x16, 0x16, 0x1e); // #16161e darker panels / modals
pub const BG_HIGHLIGHT: Color = Color::Rgb(0x29, 0x2e, 0x42); // #292e42 selection / highlight row

pub const ACCENT: Color = Color::Rgb(0x7a, 0xa2, 0xf7); // #7aa2f7 primary accent / active border
pub const FG_PRIMARY: Color = Color::Rgb(0xc0, 0xca, 0xf5); // #c0caf5 foreground text
pub const FG_SECONDARY: Color = Color::Rgb(0xa9, 0xb1, 0xd6); // #a9b1d6 secondary text
pub const FG_MUTED: Color = Color::Rgb(0x56, 0x5f, 0x89); // #565f89 muted / inactive elements

pub const PURPLE: Color = Color::Rgb(0xbb, 0x9a, 0xf7); // #bb9af7
pub const CYAN: Color = Color::Rgb(0x7d, 0xcf, 0xff); // #7dcfff
pub const GREEN: Color = Color::Rgb(0x9e, 0xce, 0x6a); // #9ece6a
pub const YELLOW: Color = Color::Rgb(0xe0, 0xaf, 0x68); // #e0af68
pub const ORANGE: Color = Color::Rgb(0xff, 0x9e, 0x64); // #ff9e64
pub const RED: Color = Color::Rgb(0xf7, 0x76, 0x8e); // #f7768e

pub fn pane_border_type(is_active: bool) -> BorderType {
    if is_active {
        BorderType::Thick
    } else {
        BorderType::Plain
    }
}

pub fn pane_border_style(is_active: bool) -> Style {
    if is_active {
        Style::default().fg(ACCENT)
    } else {
        Style::default().fg(FG_MUTED)
    }
}

pub fn pane_title_style(is_active: bool) -> Style {
    if is_active {
        Style::default().fg(ACCENT).add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(FG_MUTED)
    }
}
