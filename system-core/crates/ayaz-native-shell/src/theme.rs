use ayaz_sys::config::{FaceId, ThemeMode};
use iced::theme::Palette;
use iced::widget::{button, container, slider, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

#[derive(Debug, Clone, Copy)]
pub struct PaletteTokens {
    pub is_light: bool,
    pub is_hard_border: bool,
    pub bg: Color,
    pub panel: Color,
    pub header_bg: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub dock_bg: Color,
    pub flyout_bg: Color,
    pub border: Color,
    pub active_window_border: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub desktop_text: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub accent_hover: Color,
    pub on_accent: Color,
    pub success: Color,
    pub danger: Color,
    pub window_radius: f32,
    pub dock_radius: f32,
    pub control_radius: f32,
}

impl PaletteTokens {
    pub fn for_face_and_theme(face: FaceId, theme: ThemeMode) -> Self {
        match (face, theme) {
            (FaceId::Arduvaz, ThemeMode::Dark) => Self {
                is_light: false,
                is_hard_border: false,
                bg: rgb_hex(0x15, 0x18, 0x1e),
                panel: rgb_hex(0x1f, 0x24, 0x2e),
                header_bg: rgb_hex(0x24, 0x24, 0x28),
                surface: rgb_hex(0x25, 0x2b, 0x36),
                surface_hover: rgb_hex(0x2e, 0x36, 0x44),
                dock_bg: rgba_hex(0x18, 0x1c, 0x24, 0.94),
                flyout_bg: rgba_hex(0x18, 0x1c, 0x24, 0.97),
                border: rgba_hex(0xff, 0xff, 0xff, 0.11),
                active_window_border: rgba_hex(0x4c, 0xc2, 0xff, 0.45),
                text_primary: rgb_hex(0xf3, 0xf4, 0xf6),
                text_secondary: rgb_hex(0xb4, 0xb8, 0xc2),
                text_muted: rgb_hex(0x9a, 0xa3, 0xb2),
                desktop_text: rgb_hex(0xf8, 0xfa, 0xfc),
                accent: rgb_hex(0x25, 0x63, 0xeb),
                accent_text: rgb_hex(0x60, 0xa5, 0xfa),
                accent_hover: rgb_hex(0x1d, 0x4e, 0xd8),
                on_accent: rgb_hex(0xff, 0xff, 0xff),
                success: rgb_hex(0x22, 0xc5, 0x5e),
                danger: rgb_hex(0xf8, 0x71, 0x71),
                window_radius: 10.0,
                dock_radius: 23.0,
                control_radius: 8.0,
            },
            (FaceId::Arduvaz, ThemeMode::Light) => Self {
                is_light: true,
                is_hard_border: false,
                bg: rgb_hex(0xee, 0xf2, 0xf6),
                panel: rgb_hex(0xf5, 0xf7, 0xfa),
                header_bg: rgb_hex(0xee, 0xf2, 0xf6),
                surface: rgb_hex(0xed, 0xf1, 0xf6),
                surface_hover: rgb_hex(0xe2, 0xe8, 0xf0),
                dock_bg: rgba_hex(0xf6, 0xf8, 0xfb, 0.95),
                flyout_bg: rgba_hex(0xf8, 0xfa, 0xfc, 0.97),
                border: rgba_hex(0x0f, 0x17, 0x2a, 0.12),
                active_window_border: rgba_hex(0x25, 0x63, 0xeb, 0.38),
                text_primary: rgb_hex(0x0f, 0x17, 0x2a),
                text_secondary: rgb_hex(0x33, 0x41, 0x55),
                text_muted: rgb_hex(0x47, 0x55, 0x69),
                desktop_text: rgb_hex(0x0f, 0x17, 0x2a),
                accent: rgb_hex(0x25, 0x63, 0xeb),
                accent_text: rgb_hex(0x1d, 0x4e, 0xd8),
                accent_hover: rgb_hex(0x1d, 0x4e, 0xd8),
                on_accent: rgb_hex(0xff, 0xff, 0xff),
                success: rgb_hex(0x16, 0x65, 0x34),
                danger: rgb_hex(0xb9, 0x1c, 0x1c),
                window_radius: 10.0,
                dock_radius: 23.0,
                control_radius: 8.0,
            },
            (FaceId::Bakir, _) => Self {
                is_light: false,
                is_hard_border: false,
                bg: rgb_hex(0x14, 0x16, 0x1a),
                panel: rgb_hex(0x1f, 0x23, 0x2b),
                header_bg: rgb_hex(0x1f, 0x23, 0x2b),
                surface: rgb_hex(0x26, 0x2b, 0x35),
                surface_hover: rgb_hex(0x2e, 0x34, 0x40),
                dock_bg: rgba_hex(0x19, 0x1c, 0x22, 0.94),
                flyout_bg: rgba_hex(0x1f, 0x23, 0x2b, 0.97),
                border: rgba_hex(0xff, 0xff, 0xff, 0.11),
                active_window_border: rgba_hex(0xd8, 0x8c, 0x5a, 0.55),
                text_primary: rgb_hex(0xf5, 0xf4, 0xf2),
                text_secondary: rgb_hex(0xc2, 0xbe, 0xb9),
                text_muted: rgb_hex(0xa8, 0xa2, 0x9e),
                desktop_text: rgb_hex(0xf5, 0xf4, 0xf2),
                accent: rgb_hex(0xa8, 0x55, 0x26),
                accent_text: rgb_hex(0xf0, 0xa9, 0x78),
                accent_hover: rgb_hex(0x8c, 0x45, 0x1d),
                on_accent: rgb_hex(0xff, 0xff, 0xff),
                success: rgb_hex(0x4a, 0xde, 0x80),
                danger: rgb_hex(0xf8, 0x71, 0x71),
                window_radius: 10.0,
                dock_radius: 12.0,
                control_radius: 7.0,
            },
            (FaceId::Bostan, _) => Self {
                is_light: true,
                is_hard_border: false,
                bg: rgb_hex(0xf9, 0xf9, 0xf7),
                panel: rgb_hex(0xf2, 0xf3, 0xec),
                header_bg: rgb_hex(0xee, 0xf1, 0xe2),
                surface: rgb_hex(0xe8, 0xec, 0xdb),
                surface_hover: rgb_hex(0xdc, 0xe2, 0xcc),
                dock_bg: rgba_hex(0xfa, 0xfa, 0xf8, 0.86),
                flyout_bg: rgba_hex(0xfa, 0xfa, 0xf7, 0.96),
                border: rgba_hex(0x18, 0x20, 0x18, 0.14),
                active_window_border: rgba_hex(0x3b, 0x72, 0x30, 0.45),
                text_primary: rgb_hex(0x18, 0x20, 0x18),
                text_secondary: rgb_hex(0x3b, 0x4b, 0x34),
                text_muted: rgb_hex(0x4a, 0x5a, 0x42),
                desktop_text: rgb_hex(0xf8, 0xfa, 0xf4),
                accent: rgb_hex(0x3b, 0x72, 0x30),
                accent_text: rgb_hex(0x2f, 0x5c, 0x26),
                accent_hover: rgb_hex(0x2f, 0x5c, 0x26),
                on_accent: rgb_hex(0xff, 0xff, 0xff),
                success: rgb_hex(0x16, 0x65, 0x34),
                danger: rgb_hex(0x99, 0x1b, 0x1b),
                window_radius: 12.0,
                dock_radius: 18.0,
                control_radius: 8.0,
            },
            (FaceId::Civata, _) => Self {
                is_light: true,
                is_hard_border: true,
                bg: rgb_hex(0xfc, 0xfc, 0xf9),
                panel: rgb_hex(0xf3, 0xf2, 0xec),
                header_bg: rgb_hex(0xf1, 0xf2, 0xf6),
                surface: rgb_hex(0xec, 0xeb, 0xe3),
                surface_hover: rgb_hex(0xe2, 0xe0, 0xd6),
                dock_bg: rgba_hex(0xfa, 0xf9, 0xf5, 0.94),
                flyout_bg: rgba_hex(0xfa, 0xf9, 0xf5, 0.98),
                border: rgb_hex(0x14, 0x17, 0x1f),
                active_window_border: rgb_hex(0x1d, 0x4e, 0xd8),
                text_primary: rgb_hex(0x14, 0x17, 0x1f),
                text_secondary: rgb_hex(0x36, 0x3a, 0x45),
                text_muted: rgb_hex(0x4b, 0x52, 0x63),
                desktop_text: rgb_hex(0x14, 0x12, 0x0a),
                accent: rgb_hex(0x1d, 0x4e, 0xd8),
                accent_text: rgb_hex(0x1e, 0x40, 0xaf),
                accent_hover: rgb_hex(0x1e, 0x40, 0xaf),
                on_accent: rgb_hex(0xff, 0xff, 0xff),
                success: rgb_hex(0x16, 0x65, 0x34),
                danger: rgb_hex(0xb9, 0x1c, 0x1c),
                window_radius: 8.0,
                dock_radius: 9.0,
                control_radius: 5.0,
            },
            (FaceId::Legacy, _) => Self {
                is_light: false,
                is_hard_border: false,
                bg: rgb_hex(0x13, 0x14, 0x1b),
                panel: rgb_hex(0x1b, 0x1c, 0x26),
                header_bg: rgb_hex(0x1b, 0x1c, 0x26),
                surface: rgb_hex(0x24, 0x25, 0x33),
                surface_hover: rgb_hex(0x2e, 0x30, 0x42),
                dock_bg: rgba_hex(0x1c, 0x1c, 0x1f, 0.95),
                flyout_bg: rgba_hex(0x1b, 0x1c, 0x26, 0.97),
                border: rgba_hex(0xff, 0xff, 0xff, 0.12),
                active_window_border: rgba_hex(0x4c, 0xc2, 0xff, 0.55),
                text_primary: rgb_hex(0xf5, 0xf6, 0xfa),
                text_secondary: rgb_hex(0xb0, 0xb4, 0xcc),
                text_muted: rgb_hex(0x9a, 0x9e, 0xbc),
                desktop_text: rgb_hex(0xf5, 0xf6, 0xfa),
                accent: rgb_hex(0x25, 0x63, 0xeb),
                accent_text: rgb_hex(0x60, 0xa5, 0xfa),
                accent_hover: rgb_hex(0x1d, 0x4e, 0xd8),
                on_accent: rgb_hex(0xff, 0xff, 0xff),
                success: rgb_hex(0x4a, 0xde, 0x80),
                danger: rgb_hex(0xf8, 0x71, 0x71),
                window_radius: 8.0,
                dock_radius: 0.0,
                control_radius: 6.0,
            },
        }
    }
}

pub fn build_theme(face: FaceId, mode: ThemeMode) -> Theme {
    let t = PaletteTokens::for_face_and_theme(face, mode);
    let palette = Palette {
        background: t.bg,
        text: t.text_primary,
        primary: t.accent,
        success: t.success,
        danger: t.danger,
    };
    let name = match (face, mode) {
        (FaceId::Arduvaz, ThemeMode::Dark) => "Ayaz Arduvaz Koyu",
        (FaceId::Arduvaz, ThemeMode::Light) => "Ayaz Arduvaz Açık",
        (FaceId::Bakir, _) => "Ayaz Bakır",
        (FaceId::Bostan, _) => "Ayaz Bostan",
        (FaceId::Civata, _) => "Ayaz Cıvata",
        (FaceId::Legacy, _) => "Ayaz Klasik",
    };
    Theme::custom(name.to_string(), palette)
}

pub fn dock_pill_style(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.dock_bg)),
        border: Border {
            color: if t.is_hard_border {
                rgba_hex(0x14, 0x17, 0x1f, 0.85)
            } else {
                t.border
            },
            width: if t.is_hard_border { 1.5 } else { 1.0 },
            radius: t.dock_radius.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_light { 0.16 } else { 0.36 }),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 18.0,
        },
    }
}

pub fn flyout_style(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.flyout_bg)),
        border: Border {
            color: t.border,
            width: if t.is_hard_border { 1.5 } else { 1.0 },
            radius: 14.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_light { 0.20 } else { 0.48 }),
            offset: Vector::new(0.0, 14.0),
            blur_radius: 28.0,
        },
    }
}

pub fn window_frame_style(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.bg)),
        border: Border {
            color: t.active_window_border,
            width: if t.is_hard_border { 2.0 } else { 1.2 },
            radius: t.window_radius.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_light { 0.20 } else { 0.46 }),
            offset: Vector::new(0.0, 14.0),
            blur_radius: 30.0,
        },
    }
}

pub fn window_header_style(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.header_bg)),
        border: Border {
            color: if t.is_hard_border {
                rgba_hex(0x14, 0x17, 0x1f, 0.22)
            } else {
                t.border
            },
            width: 0.0,
            radius: iced::border::Radius {
                top_left: t.window_radius,
                top_right: t.window_radius,
                bottom_right: 0.0,
                bottom_left: 0.0,
            },
        },
        shadow: Shadow::default(),
    }
}

pub fn card_box(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.panel)),
        border: Border {
            color: if t.is_hard_border {
                rgba_hex(0x14, 0x17, 0x1f, 0.25)
            } else {
                t.border
            },
            width: 1.0,
            radius: 10.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn surface_row(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(t.surface)),
        border: Border {
            color: if t.is_hard_border {
                rgba_hex(0x14, 0x17, 0x1f, 0.18)
            } else {
                t.border
            },
            width: 1.0,
            radius: 8.0.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn widget_card_style(t: PaletteTokens) -> container::Style {
    container::Style {
        text_color: Some(t.text_primary),
        background: Some(Background::Color(if t.is_light {
            rgba_hex(0xf8, 0xfa, 0xfc, 0.88)
        } else {
            rgba_hex(0x13, 0x14, 0x1b, 0.88)
        })),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 12.0.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.28),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 16.0,
        },
    }
}

pub fn desktop_icon_btn(
    t: PaletteTokens,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered => {
                if t.is_light {
                    rgba_hex(0x0f, 0x17, 0x2a, 0.14)
                } else {
                    rgba_hex(0xff, 0xff, 0xff, 0.14)
                }
            }
            button::Status::Pressed => rgba_hex(0x25, 0x63, 0xeb, 0.25),
            _ => Color::TRANSPARENT,
        };
        let border_c = match status {
            button::Status::Hovered => rgba_hex(0xff, 0xff, 0xff, 0.28),
            _ => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: t.desktop_text,
            border: Border {
                color: border_c,
                width: 1.0,
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn dock_btn(
    t: PaletteTokens,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if active {
            if t.is_light {
                rgb_hex(0xff, 0xff, 0xff)
            } else {
                rgba_hex(0xff, 0xff, 0xff, 0.14)
            }
        } else {
            match status {
                button::Status::Hovered => {
                    if t.is_light {
                        rgba_hex(0x0f, 0x17, 0x2a, 0.08)
                    } else {
                        rgba_hex(0xff, 0xff, 0xff, 0.10)
                    }
                }
                button::Status::Pressed => rgba_hex(0x25, 0x63, 0xeb, 0.18),
                _ => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: t.text_primary,
            border: Border {
                color: if active { t.accent } else { Color::TRANSPARENT },
                width: if active { 1.0 } else { 0.0 },
                radius: 999.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn primary_btn(t: PaletteTokens) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => t.accent_hover,
            button::Status::Disabled => t.surface,
            button::Status::Active => t.accent,
        };
        let fg = match status {
            button::Status::Disabled => t.text_muted,
            _ => t.on_accent,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: t.control_radius.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn quiet_btn(
    t: PaletteTokens,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if selected {
            if t.is_light {
                rgba_hex(0x25, 0x63, 0xeb, 0.12)
            } else {
                t.surface_hover
            }
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => t.surface_hover,
                button::Status::Disabled => Color::TRANSPARENT,
                button::Status::Active => t.surface,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if matches!(status, button::Status::Disabled) {
                t.text_muted
            } else {
                t.text_primary
            },
            border: Border {
                color: if selected {
                    t.accent
                } else if t.is_hard_border {
                    rgba_hex(0x14, 0x17, 0x1f, 0.35)
                } else {
                    t.border
                },
                width: 1.0,
                radius: t.control_radius.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn ghost_btn(
    t: PaletteTokens,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = if selected {
            t.surface_hover
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => t.surface_hover,
                _ => Color::TRANSPARENT,
            }
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: t.text_primary,
            border: Border {
                color: if selected { t.accent } else { Color::TRANSPARENT },
                width: 1.0,
                radius: t.control_radius.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn danger_btn(t: PaletteTokens) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_theme, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => rgba_hex(0xdc, 0x26, 0x26, 0.22),
            _ => rgba_hex(0xdc, 0x26, 0x26, 0.10),
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: t.danger,
            border: Border {
                color: rgba_hex(0xdc, 0x26, 0x26, 0.35),
                width: 1.0,
                radius: t.control_radius.into(),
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
            _ => {
                if t.is_hard_border {
                    rgba_hex(0x14, 0x17, 0x1f, 0.40)
                } else {
                    t.border
                }
            }
        };
        text_input::Style {
            background: Background::Color(t.surface),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: t.control_radius.into(),
            },
            icon: t.text_muted,
            placeholder: t.text_muted,
            value: t.text_primary,
            selection: rgba_hex(0x25, 0x63, 0xeb, 0.32),
        }
    }
}

pub fn slider_style(t: PaletteTokens) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_theme, _status| slider::Style {
        rail: slider::Rail {
            backgrounds: (
                Background::Color(t.accent),
                Background::Color(t.surface_hover),
            ),
            width: 5.0,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 3.0.into(),
            },
        },
        handle: slider::Handle {
            shape: slider::HandleShape::Circle { radius: 7.0 },
            background: Background::Color(t.on_accent),
            border_width: 2.0,
            border_color: t.accent,
        },
    }
}

pub const fn rgb_hex(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

pub const fn rgba_hex(r: u8, g: u8, b: u8, a: f32) -> Color {
    Color::from_rgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rel_luminance(c: Color) -> f32 {
        let ch = |v: f32| {
            if v <= 0.03928 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * ch(c.r) + 0.7152 * ch(c.g) + 0.0722 * ch(c.b)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let l1 = rel_luminance(a);
        let l2 = rel_luminance(b);
        let (hi, lo) = if l1 > l2 { (l1, l2) } else { (l2, l1) };
        (hi + 0.05) / (lo + 0.05)
    }

    #[test]
    fn wcag_aa_contrast_all_faces_pass() {
        let combos = [
            (FaceId::Arduvaz, ThemeMode::Dark),
            (FaceId::Arduvaz, ThemeMode::Light),
            (FaceId::Bakir, ThemeMode::Dark),
            (FaceId::Bostan, ThemeMode::Light),
            (FaceId::Civata, ThemeMode::Light),
            (FaceId::Legacy, ThemeMode::Dark),
        ];
        for (face, mode) in combos {
            let t = PaletteTokens::for_face_and_theme(face, mode);
            for (label, bg) in [("bg", t.bg), ("panel", t.panel), ("surface", t.surface)] {
                let c1 = contrast(t.text_primary, bg);
                let c2 = contrast(t.text_secondary, bg);
                let c3 = contrast(t.accent_text, bg);
                assert!(c1 >= 4.5, "{face:?}/{mode:?} primary on {label}: {c1:.2}");
                assert!(c2 >= 4.5, "{face:?}/{mode:?} secondary on {label}: {c2:.2}");
                assert!(c3 >= 4.5, "{face:?}/{mode:?} accent_text on {label}: {c3:.2}");
            }
            let btn_c = contrast(t.on_accent, t.accent);
            assert!(btn_c >= 4.5, "{face:?}/{mode:?} on_accent on accent: {btn_c:.2}");
        }
    }
}
