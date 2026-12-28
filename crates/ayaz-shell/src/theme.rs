use ayaz_core::ThemeMode;
use iced::theme::Palette;
use iced::widget::{button, container, progress_bar, text_input};
use iced::{Background, Border, Color, Shadow, Theme};

/// DESIGN.md palette mapped to native RGB values with verified WCAG AA contrast.
/// Zero glow, zero hue gradients, hairline borders and nested 4px-scale radii.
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
    pub danger_fill: Color,
}

impl AyazPalette {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self {
                bg: Color::from_rgb8(0x13, 0x14, 0x1b),
                panel: Color::from_rgb8(0x1b, 0x1c, 0x26),
                surface: Color::from_rgb8(0x24, 0x25, 0x33),
                surface_hover: Color::from_rgb8(0x2d, 0x2f, 0x40),
                border: Color::from_rgba8(0xf5, 0xf6, 0xfa, 0.09),
                text_primary: Color::from_rgb8(0xf5, 0xf6, 0xfa),
                text_secondary: Color::from_rgb8(0xa3, 0xa6, 0xbe),
                text_muted: Color::from_rgb8(0x95, 0x97, 0xb6),
                accent: Color::from_rgb8(0x25, 0x63, 0xeb),
                accent_hover: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                success: Color::from_rgb8(0x4a, 0xde, 0x80),
                warning: Color::from_rgb8(0xf5, 0x9e, 0x0b),
                danger: Color::from_rgb8(0xf8, 0x71, 0x71),
                danger_fill: Color::from_rgb8(0xdc, 0x26, 0x26),
            },
            ThemeMode::Light => Self {
                bg: Color::from_rgb8(0xff, 0xff, 0xff),
                panel: Color::from_rgb8(0xf8, 0xfa, 0xfc),
                surface: Color::from_rgb8(0xf1, 0xf5, 0xf9),
                surface_hover: Color::from_rgb8(0xe2, 0xe8, 0xf0),
                border: Color::from_rgba8(0x0f, 0x17, 0x2a, 0.11),
                text_primary: Color::from_rgb8(0x0f, 0x17, 0x2a),
                text_secondary: Color::from_rgb8(0x47, 0x55, 0x69),
                text_muted: Color::from_rgb8(0x5a, 0x68, 0x7d),
                accent: Color::from_rgb8(0x25, 0x63, 0xeb),
                accent_hover: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                success: Color::from_rgb8(0x16, 0x65, 0x34),
                warning: Color::from_rgb8(0x9a, 0x34, 0x12),
                danger: Color::from_rgb8(0xb9, 0x1c, 0x1c),
                danger_fill: Color::from_rgb8(0xb9, 0x1c, 0x1c),
            },
        }
    }

    pub fn iced_theme(mode: ThemeMode) -> Theme {
        let p = Self::from_mode(mode);
        let name = match mode {
            ThemeMode::Dark => "Ayaz Koyu (Kıyı)",
            ThemeMode::Light => "Ayaz Açık (Kıyı)",
        };
        Theme::custom(
            name.to_string(),
            Palette {
                background: p.bg,
                text: p.text_primary,
                primary: p.accent,
                success: p.success,
                danger: p.danger,
            },
        )
    }
}

#[cfg(test)]
fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

#[cfg(test)]
fn relative_luminance(c: Color) -> f32 {
    0.2126 * srgb_to_linear(c.r) + 0.7152 * srgb_to_linear(c.g) + 0.0722 * srgb_to_linear(c.b)
}

#[cfg(test)]
pub fn contrast_ratio(fg: Color, bg: Color) -> f32 {
    let l1 = relative_luminance(fg);
    let l2 = relative_luminance(bg);
    let (bright, dark) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (bright + 0.05) / (dark + 0.05)
}

pub fn root_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.bg)),
        text_color: Some(p.text_primary),
        border: Border::default(),
        shadow: Shadow::default(),
    }
}

pub fn panel_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        text_color: Some(p.text_primary),
        border: Border::default(),
        shadow: Shadow::default(),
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
        shadow: Shadow::default(),
    }
}

pub fn row_surface_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn confirm_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.surface)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.danger,
            width: 1.5,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn tooltip_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.surface)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn badge_container(bg: Color, fg: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(fg),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn keycap_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.panel)),
        text_color: Some(p.text_secondary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn accent_indicator(color: Color) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 2.0.into(),
        },
        ..Default::default()
    }
}

pub fn hairline_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.border)),
        border: Border::default(),
        shadow: Shadow::default(),
        text_color: None,
    }
}

pub fn shelf_button(p: AyazPalette, active: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if active {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.surface_hover,
                button::Status::Active | button::Status::Disabled => p.surface,
            }
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.surface_hover,
                button::Status::Active | button::Status::Disabled => Color::TRANSPARENT,
            }
        };
        let fg = if active {
            p.text_primary
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.text_primary,
                button::Status::Disabled => p.text_muted,
                button::Status::Active => p.text_secondary,
            }
        };
        let border_color = if active { p.border } else { Color::TRANSPARENT };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: border_color,
                width: if active { 1.0 } else { 0.0 },
                radius: 10.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn nav_pill_button(
    p: AyazPalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if active {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.accent_hover,
                button::Status::Active | button::Status::Disabled => p.accent,
            }
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.surface_hover,
                button::Status::Active | button::Status::Disabled => p.surface,
            }
        };
        let fg = if active {
            p.accent_text
        } else {
            p.text_primary
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: if active { p.accent } else { p.border },
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn primary_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.accent_hover,
            button::Status::Disabled => p.surface,
            button::Status::Active => p.accent,
        };
        let fg = match status {
            button::Status::Disabled => p.text_muted,
            _ => p.accent_text,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: if matches!(status, button::Status::Disabled) {
                    p.border
                } else {
                    bg
                },
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn subtle_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.surface_hover,
            button::Status::Active | button::Status::Disabled => p.panel,
        };
        let fg = match status {
            button::Status::Disabled => p.text_muted,
            _ => p.text_primary,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: p.border,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn danger_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, fg, border_color) = match status {
            button::Status::Hovered | button::Status::Pressed => {
                (p.danger_fill, p.accent_text, p.danger_fill)
            }
            button::Status::Disabled => (p.surface, p.text_muted, p.border),
            button::Status::Active => (p.surface, p.danger, p.danger),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn danger_confirm_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.danger_fill,
            button::Status::Disabled => p.surface,
            button::Status::Active => p.danger_fill,
        };
        let fg = match status {
            button::Status::Disabled => p.text_muted,
            _ => p.accent_text,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: bg,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn search_input(p: AyazPalette) -> impl Fn(&Theme, text_input::Status) -> text_input::Style {
    move |_, status| {
        let (border_color, border_width) = match status {
            text_input::Status::Focused => (p.accent, 1.5),
            text_input::Status::Hovered => (p.text_muted, 1.0),
            text_input::Status::Active | text_input::Status::Disabled => (p.border, 1.0),
        };
        text_input::Style {
            background: Background::Color(p.panel),
            border: Border {
                color: border_color,
                width: border_width,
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
