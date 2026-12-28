use ayaz_sys::config::ThemeMode;
use iced::theme::Palette;
use iced::widget::{button, container, text_input};
use iced::{Background, Border, Color, Shadow, Theme};

// DESIGN.md tokens:
// Dark:  bg #13141b, panel #1b1c26, surface #242533, text #f5f6fa / #a3a6be / #9597b6
// Light: bg #ffffff, panel #f8fafc, surface #f1f5f9, text #0f172a / #475569 / #5a687d
// Accent: #2563eb (single accent, flat surfaces, hairline borders, zero glow)

pub const ACCENT: Color = Color::from_rgb(0.145, 0.388, 0.922);
pub const ACCENT_HOVER: Color = Color::from_rgb(0.114, 0.306, 0.847);
pub const SUCCESS: Color = Color::from_rgb(0.133, 0.600, 0.376);
pub const DANGER: Color = Color::from_rgb(0.863, 0.243, 0.243);
pub const ON_ACCENT: Color = Color::from_rgb(0.980, 0.985, 1.0);

#[derive(Debug, Clone, Copy)]
pub struct PaletteTokens {
    pub bg: Color,
    pub panel: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub border: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub success: Color,
    pub danger: Color,
}

impl PaletteTokens {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                bg: rgb_hex(0x13, 0x14, 0x1b),
                panel: rgb_hex(0x1b, 0x1c, 0x26),
                surface: rgb_hex(0x24, 0x25, 0x33),
                surface_hover: rgb_hex(0x2e, 0x30, 0x42),
                border: Color::from_rgba(0.96, 0.965, 0.98, 0.09),
                text_primary: rgb_hex(0xf5, 0xf6, 0xfa),
                text_secondary: rgb_hex(0xa3, 0xa6, 0xbe),
                text_muted: rgb_hex(0x95, 0x97, 0xb6),
                accent: ACCENT,
                success: SUCCESS,
                danger: DANGER,
            },
            ThemeMode::Light => Self {
                bg: rgb_hex(0xff, 0xff, 0xff),
                panel: rgb_hex(0xf8, 0xfa, 0xfc),
                surface: rgb_hex(0xf1, 0xf5, 0xf9),
                surface_hover: rgb_hex(0xe2, 0xe8, 0xf0),
                border: Color::from_rgba(0.06, 0.09, 0.16, 0.10),
                text_primary: rgb_hex(0x0f, 0x17, 0x2a),
                text_secondary: rgb_hex(0x47, 0x55, 0x69),
                text_muted: rgb_hex(0x5a, 0x68, 0x7d),
                accent: ACCENT,
                success: Color::from_rgb(0.086, 0.486, 0.298),
                danger: Color::from_rgb(0.765, 0.180, 0.180),
            },
        }
    }
}

pub fn build_theme(mode: ThemeMode) -> Theme {
    let t = PaletteTokens::for_mode(mode);
    let palette = Palette {
        background: t.bg,
        text: t.text_primary,
        primary: t.accent,
        success: t.success,
        danger: t.danger,
    };
    let name = match mode {
        ThemeMode::Dark => "Ayaz Koyu",
        ThemeMode::Light => "Ayaz Acik",
    };
    Theme::custom(name.to_string(), palette)
}

pub fn root_bg(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.bg)),
        border: Border::default(),
        shadow: Shadow::default(),
    }
}

pub fn panel_box(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.panel)),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn card_box(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.panel)),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn surface_row(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.surface)),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn active_indicator() -> container::Style {
    container::Style {
        text_color: None,
        background: Some(Background::Color(ACCENT)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 2.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn shelf_btn(t: PaletteTokens, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if active {
            t.surface
        } else {
            match status {
                button::Status::Hovered => t.surface_hover,
                button::Status::Pressed => t.surface,
                _ => Color::TRANSPARENT,
            }
        };
        let border_color = if active { t.border } else { Color::TRANSPARENT };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active { t.text_primary } else { t.text_secondary },
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn primary_btn(t: PaletteTokens) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => ACCENT_HOVER,
            button::Status::Pressed => ACCENT_HOVER,
            button::Status::Disabled => t.surface,
            button::Status::Active => t.accent,
        };
        let fg = match status {
            button::Status::Disabled => t.text_muted,
            _ => ON_ACCENT,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn quiet_btn(t: PaletteTokens, selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if selected {
            t.surface_hover
        } else {
            match status {
                button::Status::Hovered => t.surface_hover,
                button::Status::Pressed => t.surface_hover,
                button::Status::Disabled => Color::TRANSPARENT,
                button::Status::Active => t.surface,
            }
        };
        let border_color = if selected { t.accent } else { t.border };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if matches!(status, button::Status::Disabled) {
                t.text_muted
            } else {
                t.text_primary
            },
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn input_style(t: PaletteTokens) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_theme, status| {
        let border_color = match status {
            text_input::Status::Focused => t.accent,
            text_input::Status::Hovered => t.text_muted,
            _ => t.border,
        };
        text_input::Style {
            background: Background::Color(t.surface),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            icon: t.text_muted,
            placeholder: t.text_muted,
            value: t.text_primary,
            selection: Color::from_rgba(0.145, 0.388, 0.922, 0.30),
        }
    }
}

const fn rgb_hex(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}
