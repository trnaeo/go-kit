use iced::border::Radius;
use iced::widget::{button, container};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

// Curated dark UI palette
pub const BG_DARK: Color = Color::from_rgb(0.09, 0.10, 0.13); // #171a21
pub const BG_SURFACE: Color = Color::from_rgb(0.13, 0.15, 0.19); // #212630
pub const BG_CARD: Color = Color::from_rgb(0.17, 0.19, 0.24); // #2b303d
pub const BG_HIGHLIGHT: Color = Color::from_rgb(0.22, 0.25, 0.32); // #384052

pub const ACCENT_GOLD: Color = Color::from_rgb(0.92, 0.72, 0.38); // #ebbe61
pub const ACCENT_BLUE: Color = Color::from_rgb(0.25, 0.55, 0.95); // #408cf2
pub const ACCENT_GREEN: Color = Color::from_rgb(0.22, 0.78, 0.45); // #38c773
pub const ACCENT_RED: Color = Color::from_rgb(0.92, 0.32, 0.32); // #eb5252

pub const TEXT_PRIMARY: Color = Color::from_rgb(0.94, 0.95, 0.96);
pub const TEXT_MUTED: Color = Color::from_rgb(0.60, 0.64, 0.72);
pub const TEXT_DARK: Color = Color::from_rgb(0.12, 0.12, 0.14);

pub const BORDER_COLOR: Color = Color::from_rgba(0.35, 0.40, 0.50, 0.35);

/// Container style for main application window and background panels.
pub fn dark_window_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_DARK)),
        text_color: Some(TEXT_PRIMARY),
        ..Default::default()
    }
}

/// Container style for header and toolbars.
pub fn surface_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_SURFACE)),
        border: Border {
            color: BORDER_COLOR,
            width: 1.0,
            radius: Radius::from(8.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.25),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 6.0,
        },
        ..Default::default()
    }
}

/// Container style for floating cards, sidebar panels, and dialogs.
pub fn card_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(BG_CARD)),
        border: Border {
            color: BORDER_COLOR,
            width: 1.0,
            radius: Radius::from(6.0),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.2),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 4.0,
        },
        ..Default::default()
    }
}

/// Container style for console log area.
pub fn console_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb(0.06, 0.07, 0.09))),
        border: Border {
            color: BORDER_COLOR,
            width: 1.0,
            radius: Radius::from(6.0),
        },
        ..Default::default()
    }
}

/// Button style for primary action buttons.
pub fn primary_button(_theme: &Theme, status: button::Status) -> button::Style {
    let base_bg = ACCENT_BLUE;
    let (bg, text) = match status {
        button::Status::Active => (base_bg, TEXT_PRIMARY),
        button::Status::Hovered => (Color::from_rgb(0.35, 0.65, 1.0), TEXT_PRIMARY),
        button::Status::Pressed => (Color::from_rgb(0.18, 0.45, 0.85), TEXT_PRIMARY),
        button::Status::Disabled => (Color::from_rgba(0.25, 0.55, 0.95, 0.4), TEXT_MUTED),
    };

    button::Style {
        background: Some(Background::Color(bg)),
        text_color: text,
        border: Border {
            radius: Radius::from(6.0),
            ..Default::default()
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.2),
            offset: Vector::new(0.0, 1.0),
            blur_radius: 3.0,
        },
        ..Default::default()
    }
}

/// Button style for secondary / mode buttons.
pub fn secondary_button(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, text, border_c) = if is_active {
            (
                ACCENT_GOLD,
                TEXT_DARK,
                Color::from_rgba(1.0, 1.0, 1.0, 0.5),
            )
        } else {
            match status {
                button::Status::Active => (BG_HIGHLIGHT, TEXT_PRIMARY, BORDER_COLOR),
                button::Status::Hovered => (
                    Color::from_rgb(0.28, 0.32, 0.40),
                    TEXT_PRIMARY,
                    Color::from_rgba(1.0, 1.0, 1.0, 0.25),
                ),
                button::Status::Pressed => (Color::from_rgb(0.18, 0.20, 0.26), TEXT_PRIMARY, BORDER_COLOR),
                button::Status::Disabled => (Color::from_rgba(0.2, 0.2, 0.25, 0.5), TEXT_MUTED, BORDER_COLOR),
            }
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color: text,
            border: Border {
                color: border_c,
                width: 1.0,
                radius: Radius::from(6.0),
            },
            ..Default::default()
        }
    }
}

/// Button style for tool palette in Edit mode.
pub fn tool_button(is_active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let (bg, text, border_c) = if is_active {
            (
                ACCENT_BLUE,
                TEXT_PRIMARY,
                Color::from_rgb(0.6, 0.8, 1.0),
            )
        } else {
            match status {
                button::Status::Active => (BG_CARD, TEXT_PRIMARY, BORDER_COLOR),
                button::Status::Hovered => (BG_HIGHLIGHT, TEXT_PRIMARY, Color::from_rgba(1.0, 1.0, 1.0, 0.25)),
                button::Status::Pressed => (BG_SURFACE, TEXT_PRIMARY, BORDER_COLOR),
                button::Status::Disabled => (BG_DARK, TEXT_MUTED, BORDER_COLOR),
            }
        };

        button::Style {
            background: Some(Background::Color(bg)),
            text_color: text,
            border: Border {
                color: border_c,
                width: if is_active { 1.5 } else { 1.0 },
                radius: Radius::from(6.0),
            },
            ..Default::default()
        }
    }
}

/// Button style for danger / stop / delete buttons.
pub fn danger_button(_theme: &Theme, status: button::Status) -> button::Style {
    let (bg, text) = match status {
        button::Status::Active => (ACCENT_RED, TEXT_PRIMARY),
        button::Status::Hovered => (Color::from_rgb(1.0, 0.40, 0.40), TEXT_PRIMARY),
        button::Status::Pressed => (Color::from_rgb(0.75, 0.20, 0.20), TEXT_PRIMARY),
        button::Status::Disabled => (Color::from_rgba(0.92, 0.32, 0.32, 0.4), TEXT_MUTED),
    };

    button::Style {
        background: Some(Background::Color(bg)),
        text_color: text,
        border: Border {
            radius: Radius::from(6.0),
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Container style for an active player's clock badge.
pub fn clock_active_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.92, 0.72, 0.38, 0.15))),
        border: Border {
            color: ACCENT_GOLD,
            width: 1.5,
            radius: Radius::from(4.0),
        },
        ..Default::default()
    }
}

/// Container style for a player in overtime / urgent time.
pub fn clock_urgent_container(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.92, 0.32, 0.32, 0.20))),
        border: Border {
            color: ACCENT_RED,
            width: 1.5,
            radius: Radius::from(4.0),
        },
        ..Default::default()
    }
}
