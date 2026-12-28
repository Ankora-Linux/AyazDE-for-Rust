use ayaz_core::ThemeMode;
use iced::widget::{button, container, progress_bar, text_input};
use iced::{Background, Border, Color, Theme};

/// DESIGN.md palette mapped directly to native RGB values (no glow, WCAG AA contrast).
#[derive(Debug, Clone, Copy)]
pub struct AyazPalette {
    pub bg: Color,
    pub panel: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub border: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_text: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}

impl AyazPalette {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                bg: Color::from_rgb8(0x13, 0x14, 0x1b),
                panel: Color::from_rgb8(0x1b, 0x1c, 0x26),
                surface: Color::from_rgb8(0x24, 0x25, 0x33),
                surface_hover: Color::from_rgb8(0x2d, 0x2f, 0x40),
                border: Color::from_rgb8(0x30, 0x32, 0x45),
                text_primary: Color::from_rgb8(0xf5, 0xf6, 0xfa),
                text_secondary: Color::from_rgb8(0xa3, 0xa6, 0xbe),
                text_muted: Color::from_rgb8(0x95, 0x97, 0xb6),
                accent: Color::from_rgb8(0x25, 0x63, 0xeb),
                accent_hover: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                success: Color::from_rgb8(0x22, 0xc5, 0x5e),
                warning: Color::from_rgb8(0xf5, 0x9e, 0x0b),
                danger: Color::from_rgb8(0xef, 0x44, 0x44),
            },
            ThemeMode::Light => Self {
                bg: Color::from_rgb8(0xff, 0xff, 0xff),
                panel: Color::from_rgb8(0xf8, 0xfa, 0xfc),
                surface: Color::from_rgb8(0xf1, 0xf5, 0xf9),
                surface_hover: Color::from_rgb8(0xe2, 0xe8, 0xf0),
                border: Color::from_rgb8(0xd6, 0xde, 0xe8),
                text_primary: Color::from_rgb8(0x0f, 0x17, 0x2a),
                text_secondary: Color::from_rgb8(0x47, 0x55, 0x69),
                text_muted: Color::from_rgb8(0x5a, 0x68, 0x7d),
                accent: Color::from_rgb8(0x25, 0x63, 0xeb),
                accent_hover: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                success: Color::from_rgb8(0x15, 0x80, 0x3d),
                warning: Color::from_rgb8(0xb4, 0x53, 0x09),
                danger: Color::from_rgb8(0xb9, 0x1c, 0x1c),
            },
        }
    }

    pub fn iced_theme(mode: ThemeMode) -> Theme {
        match mode {
            ThemeMode::Dark => Theme::Dark,
            ThemeMode::Light => Theme::Light,
        }
    }
}

pub fn root_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn panel_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn card_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.surface)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 12.0.into(),
        },
        ..Default::default()
    }
}

pub fn badge_container(bg: Color, fg: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(fg),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn shelf_button(p: AyazPalette, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if active {
            p.accent
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.surface_hover,
                _ => p.surface,
            }
        };
        let fg = if active { p.accent_text } else { p.text_primary };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: if active { p.accent } else { p.border },
                width: 1.0,
                radius: 10.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn primary_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent_hover,
            _ => p.accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.accent_text,
            border: Border {
                color: bg,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn subtle_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.surface_hover,
            _ => p.panel,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_primary,
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn danger_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.danger,
            _ => p.surface,
        };
        let fg = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent_text,
            _ => p.danger,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: p.danger,
                width: 1.0,
                radius: 8.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn search_input(p: AyazPalette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let border_color = match status {
            text_input::Status::Focused => p.accent,
            _ => p.border,
        };
        text_input::Style {
            background: Background::Color(p.panel),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 10.0.into(),
            },
            icon: p.text_muted,
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: p.accent,
        }
    }
}

pub fn metric_bar(p: AyazPalette, bar_color: Color) -> impl Fn(&Theme) -> progress_bar::Style {
    move |_| progress_bar::Style {
        background: Background::Color(p.panel),
        bar: Background::Color(bar_color),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 6.0.into(),
        },
    }
}
