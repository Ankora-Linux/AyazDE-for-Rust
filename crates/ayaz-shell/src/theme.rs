use ayaz_core::{ThemeMode, ThemePreset};
use iced::border::Radius;
use iced::theme::Palette;
use iced::widget::{button, container, progress_bar, slider, text_input};
use iced::{Background, Border, Color, Shadow, Theme, Vector};

/// Authentic 8-preset AyazDE palette engine mirroring style.css, faces.css and kiyi-shelf.css.
/// Every preset passes WCAG AA (>= 4.5:1) across bg, panel, surface and button fills.
#[derive(Debug, Clone, Copy)]
pub struct AyazPalette {
    pub is_light: bool,
    pub bg: Color,
    pub panel: Color,
    pub surface: Color,
    pub surface_hover: Color,
    pub rail_bg: Color,
    pub widget_bg: Color,
    pub flyout_bg: Color,
    pub capsule_bg: Color,
    pub capsule_hover: Color,
    pub border: Color,
    pub border_strong: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_text: Color,
    pub accent_indicator: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
    pub danger_fill: Color,
    pub window_radius: f32,
}

impl AyazPalette {
    pub fn from_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::from_preset(ThemePreset::KiyiDark),
            ThemeMode::Light => Self::from_preset(ThemePreset::KiyiLight),
        }
    }

    pub fn from_preset(preset: ThemePreset) -> Self {
        match preset {
            ThemePreset::KiyiDark => Self {
                is_light: false,
                bg: Color::from_rgb8(0x12, 0x14, 0x1a),
                panel: Color::from_rgb8(0x18, 0x1a, 0x22),
                surface: Color::from_rgb8(0x21, 0x24, 0x2d),
                surface_hover: Color::from_rgb8(0x2a, 0x2e, 0x39),
                rail_bg: Color::from_rgba8(0x09, 0x0a, 0x0d, 0.94),
                widget_bg: Color::from_rgba8(0x10, 0x12, 0x1a, 0.92),
                flyout_bg: Color::from_rgba8(0x16, 0x18, 0x20, 0.97),
                capsule_bg: Color::from_rgb8(0x22, 0x25, 0x2d),
                capsule_hover: Color::from_rgb8(0x2d, 0x31, 0x3c),
                border: Color::from_rgba8(0xff, 0xff, 0xff, 0.10),
                border_strong: Color::from_rgba8(0xff, 0xff, 0xff, 0.18),
                text_primary: Color::from_rgb8(0xf5, 0xf6, 0xfa),
                text_secondary: Color::from_rgb8(0xb2, 0xb7, 0xc6),
                text_muted: Color::from_rgb8(0x98, 0x9e, 0xb2),
                accent: Color::from_rgb8(0x25, 0x63, 0xeb),
                accent_hover: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                accent_indicator: Color::from_rgb8(0xf5, 0xf6, 0xfa),
                success: Color::from_rgb8(0x4a, 0xde, 0x80),
                warning: Color::from_rgb8(0xf5, 0x9e, 0x0b),
                danger: Color::from_rgb8(0xf8, 0x71, 0x71),
                danger_fill: Color::from_rgb8(0xdc, 0x26, 0x26),
                window_radius: 12.0,
            },
            ThemePreset::KiyiLight => Self {
                is_light: true,
                bg: Color::from_rgb8(0xf2, 0xf5, 0xf9),
                panel: Color::from_rgb8(0xff, 0xff, 0xff),
                surface: Color::from_rgb8(0xed, 0xf1, 0xf7),
                surface_hover: Color::from_rgb8(0xe2, 0xe8, 0xf0),
                rail_bg: Color::from_rgba8(0xf4, 0xf6, 0xfa, 0.94),
                widget_bg: Color::from_rgba8(0xff, 0xff, 0xff, 0.94),
                flyout_bg: Color::from_rgba8(0xff, 0xff, 0xff, 0.97),
                capsule_bg: Color::from_rgb8(0xe4, 0xe9, 0xf2),
                capsule_hover: Color::from_rgb8(0xd7, 0xdf, 0xec),
                border: Color::from_rgba8(0x0f, 0x17, 0x2a, 0.11),
                border_strong: Color::from_rgba8(0x0f, 0x17, 0x2a, 0.20),
                text_primary: Color::from_rgb8(0x0f, 0x17, 0x2a),
                text_secondary: Color::from_rgb8(0x47, 0x55, 0x69),
                text_muted: Color::from_rgb8(0x52, 0x60, 0x75),
                accent: Color::from_rgb8(0x25, 0x63, 0xeb),
                accent_hover: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                accent_indicator: Color::from_rgb8(0x25, 0x63, 0xeb),
                success: Color::from_rgb8(0x16, 0x65, 0x34),
                warning: Color::from_rgb8(0x9a, 0x34, 0x12),
                danger: Color::from_rgb8(0xb9, 0x1c, 0x1c),
                danger_fill: Color::from_rgb8(0xb9, 0x1c, 0x1c),
                window_radius: 12.0,
            },
            ThemePreset::ArduvazDark => Self {
                is_light: false,
                bg: Color::from_rgb8(0x1c, 0x1c, 0x1e),
                panel: Color::from_rgb8(0x24, 0x24, 0x28),
                surface: Color::from_rgb8(0x2b, 0x2b, 0x30),
                surface_hover: Color::from_rgb8(0x36, 0x36, 0x3d),
                rail_bg: Color::from_rgba8(0x18, 0x1c, 0x24, 0.94),
                widget_bg: Color::from_rgba8(0x18, 0x1c, 0x24, 0.92),
                flyout_bg: Color::from_rgba8(0x22, 0x24, 0x2a, 0.97),
                capsule_bg: Color::from_rgb8(0x2f, 0x31, 0x38),
                capsule_hover: Color::from_rgb8(0x3a, 0x3d, 0x46),
                border: Color::from_rgba8(0xff, 0xff, 0xff, 0.10),
                border_strong: Color::from_rgba8(0xff, 0xff, 0xff, 0.18),
                text_primary: Color::from_rgb8(0xf3, 0xf4, 0xf6),
                text_secondary: Color::from_rgb8(0xba, 0xbe, 0xc9),
                text_muted: Color::from_rgb8(0x9e, 0xa3, 0xb0),
                accent: Color::from_rgb8(0x03, 0x69, 0xa1),
                accent_hover: Color::from_rgb8(0x07, 0x59, 0x85),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                accent_indicator: Color::from_rgb8(0x4c, 0xc2, 0xff),
                success: Color::from_rgb8(0x4a, 0xde, 0x80),
                warning: Color::from_rgb8(0xfb, 0xbf, 0x24),
                danger: Color::from_rgb8(0xf8, 0x71, 0x71),
                danger_fill: Color::from_rgb8(0xdc, 0x26, 0x26),
                window_radius: 10.0,
            },
            ThemePreset::ArduvazLight => Self {
                is_light: true,
                bg: Color::from_rgb8(0xea, 0xe7, 0xdf),
                panel: Color::from_rgb8(0xf5, 0xf3, 0xee),
                surface: Color::from_rgb8(0xe4, 0xe1, 0xd8),
                surface_hover: Color::from_rgb8(0xda, 0xd6, 0xcc),
                rail_bg: Color::from_rgba8(0xf5, 0xf3, 0xee, 0.94),
                widget_bg: Color::from_rgba8(0xff, 0xff, 0xff, 0.94),
                flyout_bg: Color::from_rgba8(0xf5, 0xf3, 0xee, 0.98),
                capsule_bg: Color::from_rgb8(0xdf, 0xdc, 0xd2),
                capsule_hover: Color::from_rgb8(0xd2, 0xce, 0xc4),
                border: Color::from_rgba8(0x18, 0x18, 0x1b, 0.11),
                border_strong: Color::from_rgba8(0x18, 0x18, 0x1b, 0.22),
                text_primary: Color::from_rgb8(0x18, 0x18, 0x1b),
                text_secondary: Color::from_rgb8(0x44, 0x44, 0x4c),
                text_muted: Color::from_rgb8(0x52, 0x52, 0x5b),
                accent: Color::from_rgb8(0xb4, 0x41, 0x1b),
                accent_hover: Color::from_rgb8(0x96, 0x35, 0x15),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                accent_indicator: Color::from_rgb8(0xb4, 0x41, 0x1b),
                success: Color::from_rgb8(0x16, 0x65, 0x34),
                warning: Color::from_rgb8(0x92, 0x40, 0x0e),
                danger: Color::from_rgb8(0x99, 0x1b, 0x1b),
                danger_fill: Color::from_rgb8(0xb9, 0x1c, 0x1c),
                window_radius: 10.0,
            },
            ThemePreset::Bakir => Self {
                is_light: false,
                bg: Color::from_rgb8(0x20, 0x1f, 0x1e),
                panel: Color::from_rgb8(0x25, 0x24, 0x23),
                surface: Color::from_rgb8(0x2d, 0x2b, 0x2a),
                surface_hover: Color::from_rgb8(0x36, 0x34, 0x32),
                rail_bg: Color::from_rgba8(0x19, 0x1c, 0x22, 0.94),
                widget_bg: Color::from_rgba8(0x1b, 0x1a, 0x19, 0.92),
                flyout_bg: Color::from_rgba8(0x25, 0x24, 0x23, 0.97),
                capsule_bg: Color::from_rgb8(0x33, 0x31, 0x2f),
                capsule_hover: Color::from_rgb8(0x3f, 0x3c, 0x39),
                border: Color::from_rgba8(0xff, 0xff, 0xff, 0.10),
                border_strong: Color::from_rgba8(0xff, 0xff, 0xff, 0.18),
                text_primary: Color::from_rgb8(0xf5, 0xf4, 0xf2),
                text_secondary: Color::from_rgb8(0xc7, 0xc2, 0xbc),
                text_muted: Color::from_rgb8(0xa6, 0xa0, 0x99),
                accent: Color::from_rgb8(0xa9, 0x4b, 0x14),
                accent_hover: Color::from_rgb8(0x8e, 0x3f, 0x10),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                accent_indicator: Color::from_rgb8(0xd8, 0x8c, 0x5a),
                success: Color::from_rgb8(0x4a, 0xde, 0x80),
                warning: Color::from_rgb8(0xfb, 0xbf, 0x24),
                danger: Color::from_rgb8(0xf8, 0x71, 0x71),
                danger_fill: Color::from_rgb8(0xc8, 0x28, 0x28),
                window_radius: 10.0,
            },
            ThemePreset::Bostan => Self {
                is_light: true,
                bg: Color::from_rgb8(0xee, 0xf1, 0xe2),
                panel: Color::from_rgb8(0xf8, 0xf7, 0xef),
                surface: Color::from_rgb8(0xe6, 0xeb, 0xd8),
                surface_hover: Color::from_rgb8(0xdc, 0xe2, 0xc9),
                rail_bg: Color::from_rgba8(0xef, 0xf2, 0xe4, 0.96),
                widget_bg: Color::from_rgba8(0xf8, 0xf7, 0xef, 0.94),
                flyout_bg: Color::from_rgba8(0xf8, 0xf7, 0xef, 0.98),
                capsule_bg: Color::from_rgb8(0xe1, 0xe6, 0xcf),
                capsule_hover: Color::from_rgb8(0xd4, 0xdc, 0xc0),
                border: Color::from_rgba8(0x23, 0x30, 0x1c, 0.16),
                border_strong: Color::from_rgba8(0x23, 0x30, 0x1c, 0.28),
                text_primary: Color::from_rgb8(0x23, 0x30, 0x1c),
                text_secondary: Color::from_rgb8(0x3e, 0x4c, 0x35),
                text_muted: Color::from_rgb8(0x4b, 0x5a, 0x41),
                accent: Color::from_rgb8(0x2f, 0x61, 0x26),
                accent_hover: Color::from_rgb8(0x24, 0x4d, 0x1d),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                accent_indicator: Color::from_rgb8(0x2f, 0x61, 0x26),
                success: Color::from_rgb8(0x16, 0x65, 0x34),
                warning: Color::from_rgb8(0x92, 0x40, 0x0e),
                danger: Color::from_rgb8(0x99, 0x1b, 0x1b),
                danger_fill: Color::from_rgb8(0xb8, 0x3b, 0x3b),
                window_radius: 10.0,
            },
            ThemePreset::Civata => Self {
                is_light: true,
                bg: Color::from_rgb8(0xf6, 0xf5, 0xef),
                panel: Color::from_rgb8(0xfc, 0xfc, 0xf9),
                surface: Color::from_rgb8(0xec, 0xeb, 0xe3),
                surface_hover: Color::from_rgb8(0xe2, 0xe0, 0xd4),
                rail_bg: Color::from_rgb8(0xfc, 0xfc, 0xf9),
                widget_bg: Color::from_rgb8(0xfc, 0xfc, 0xf9),
                flyout_bg: Color::from_rgb8(0xfc, 0xfc, 0xf9),
                capsule_bg: Color::from_rgb8(0xec, 0xeb, 0xe3),
                capsule_hover: Color::from_rgb8(0xdf, 0xdd, 0xd1),
                border: Color::from_rgb8(0x14, 0x12, 0x0a),
                border_strong: Color::from_rgb8(0x14, 0x12, 0x0a),
                text_primary: Color::from_rgb8(0x14, 0x12, 0x0a),
                text_secondary: Color::from_rgb8(0x3f, 0x3b, 0x30),
                text_muted: Color::from_rgb8(0x4e, 0x4a, 0x3e),
                accent: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                accent_hover: Color::from_rgb8(0x1e, 0x40, 0xaf),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                accent_indicator: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                success: Color::from_rgb8(0x16, 0x65, 0x34),
                warning: Color::from_rgb8(0x92, 0x40, 0x0e),
                danger: Color::from_rgb8(0x99, 0x1b, 0x1b),
                danger_fill: Color::from_rgb8(0xb9, 0x1c, 0x1c),
                window_radius: 2.0,
            },
            ThemePreset::ClassicDark => Self {
                is_light: false,
                bg: Color::from_rgb8(0x13, 0x14, 0x1b),
                panel: Color::from_rgb8(0x1b, 0x1c, 0x26),
                surface: Color::from_rgb8(0x24, 0x25, 0x33),
                surface_hover: Color::from_rgb8(0x2e, 0x30, 0x42),
                rail_bg: Color::from_rgba8(0x0e, 0x10, 0x17, 0.94),
                widget_bg: Color::from_rgba8(0x14, 0x16, 0x1e, 0.92),
                flyout_bg: Color::from_rgba8(0x18, 0x1a, 0x24, 0.97),
                capsule_bg: Color::from_rgb8(0x28, 0x2a, 0x3a),
                capsule_hover: Color::from_rgb8(0x34, 0x36, 0x4a),
                border: Color::from_rgba8(0xf5, 0xf6, 0xfa, 0.10),
                border_strong: Color::from_rgba8(0xf5, 0xf6, 0xfa, 0.18),
                text_primary: Color::from_rgb8(0xf5, 0xf6, 0xfa),
                text_secondary: Color::from_rgb8(0xa9, 0xac, 0xc2),
                text_muted: Color::from_rgb8(0x95, 0x97, 0xb6),
                accent: Color::from_rgb8(0x25, 0x63, 0xeb),
                accent_hover: Color::from_rgb8(0x1d, 0x4e, 0xd8),
                accent_text: Color::from_rgb8(0xff, 0xff, 0xff),
                accent_indicator: Color::from_rgb8(0x60, 0xa5, 0xfa),
                success: Color::from_rgb8(0x4a, 0xde, 0x80),
                warning: Color::from_rgb8(0xf5, 0x9e, 0x0b),
                danger: Color::from_rgb8(0xf8, 0x71, 0x71),
                danger_fill: Color::from_rgb8(0xdc, 0x26, 0x26),
                window_radius: 10.0,
            },
        }
    }

    pub fn iced_theme(preset: ThemePreset) -> Theme {
        let p = Self::from_preset(preset);
        Theme::custom(
            format!("AyazDE {}", preset.label()),
            Palette {
                background: p.bg,
                text: p.text_primary,
                primary: p.accent,
                success: p.success,
                danger: p.danger,
            },
        )
    }

    pub fn border_width(self, is_civata: bool) -> f32 {
        if is_civata {
            1.5
        } else {
            1.0
        }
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

pub fn soft_shadow(p: AyazPalette, strength: f32) -> Shadow {
    let alpha = if p.is_light {
        0.14 * strength
    } else {
        0.38 * strength
    };
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, alpha),
        offset: Vector::new(0.0, 6.0 * strength),
        blur_radius: 18.0 * strength,
    }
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

pub fn rail_container(
    p: AyazPalette,
    border_right: bool,
    is_civata: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let bw = p.border_width(is_civata);
        container::Style {
            background: Some(Background::Color(p.rail_bg)),
            text_color: Some(p.text_primary),
            border: Border {
                color: p.border,
                width: if border_right || is_civata { bw } else { 0.0 },
                radius: 0.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn pill_bar_container(
    p: AyazPalette,
    radius: f32,
    is_civata: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.rail_bg)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: p.border_width(is_civata),
            radius: radius.into(),
        },
        shadow: if is_civata {
            Shadow::default()
        } else {
            soft_shadow(p, 0.7)
        },
    }
}

pub fn desktop_widget_card(p: AyazPalette, is_civata: bool) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.widget_bg)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: p.border_width(is_civata),
            radius: if is_civata { 4.0 } else { 14.0 }.into(),
        },
        shadow: if is_civata {
            Shadow::default()
        } else {
            soft_shadow(p, 0.65)
        },
    }
}

pub fn window_frame(
    p: AyazPalette,
    is_civata: bool,
    focused: bool,
    maximized: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let radius = if maximized { 0.0 } else { p.window_radius };
        let bcolor = if focused {
            if is_civata {
                p.border_strong
            } else {
                p.accent
            }
        } else {
            p.border
        };
        container::Style {
            background: Some(Background::Color(p.panel)),
            text_color: Some(p.text_primary),
            border: Border {
                color: bcolor,
                width: if maximized {
                    0.0
                } else if is_civata {
                    2.0
                } else {
                    1.0
                },
                radius: radius.into(),
            },
            shadow: if maximized || is_civata {
                Shadow::default()
            } else {
                soft_shadow(p, if focused { 1.0 } else { 0.55 })
            },
        }
    }
}

pub fn window_titlebar(
    p: AyazPalette,
    is_civata: bool,
    maximized: bool,
) -> impl Fn(&Theme) -> container::Style {
    move |_| {
        let r = if maximized { 0.0 } else { p.window_radius };
        container::Style {
            background: Some(Background::Color(p.bg)),
            text_color: Some(p.text_primary),
            border: Border {
                color: p.border,
                width: if is_civata { 1.5 } else { 0.0 },
                radius: Radius {
                    top_left: r,
                    top_right: r,
                    bottom_right: 0.0,
                    bottom_left: 0.0,
                },
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn flyout_card(
    p: AyazPalette,
    is_civata: bool,
    radius: f32,
) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.flyout_bg)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border_strong,
            width: p.border_width(is_civata),
            radius: if is_civata { 4.0 } else { radius }.into(),
        },
        shadow: if is_civata {
            Shadow::default()
        } else {
            soft_shadow(p, 1.0)
        },
    }
}

pub fn card_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.surface)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 10.0.into(),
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

pub fn accent_indicator(color: Color, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(color)),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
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

pub fn badge_container(bg: Color, fg: Color, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(fg),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn outlined_badge(p: AyazPalette, radius: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color::TRANSPARENT)),
        text_color: Some(p.text_secondary),
        border: Border {
            color: p.border_strong,
            width: 1.0,
            radius: radius.into(),
        },
        shadow: Shadow::default(),
    }
}

pub fn backdrop_scrim(alpha: f32) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, alpha))),
        ..Default::default()
    }
}

pub fn night_light_tint() -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba(1.0, 0.62, 0.25, 0.11))),
        ..Default::default()
    }
}

pub fn lock_overlay_bg(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba(
            p.bg.r, p.bg.g, p.bg.b, 0.86,
        ))),
        text_color: Some(p.text_primary),
        ..Default::default()
    }
}

pub fn capsule_button(
    p: AyazPalette,
    radius: Radius,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.capsule_hover,
            _ if active => p.surface_hover,
            _ => p.capsule_bg,
        };
        let border_color = if active { p.accent } else { Color::TRANSPARENT };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_primary,
            border: Border {
                color: border_color,
                width: if active { 1.0 } else { 0.0 },
                radius,
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn shelf_button(
    p: AyazPalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.surface_hover,
            _ if active => p.capsule_bg,
            _ => Color::TRANSPARENT,
        };
        let fg = match status {
            button::Status::Disabled => p.text_muted,
            button::Status::Hovered | button::Status::Pressed => p.text_primary,
            _ if active => p.text_primary,
            _ => p.text_secondary,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: fg,
            border: Border {
                color: if active { p.border } else { Color::TRANSPARENT },
                width: if active { 1.0 } else { 0.0 },
                radius: 10.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn desktop_icon_button(
    p: AyazPalette,
    selected: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => {
                Color::from_rgba(p.surface.r, p.surface.g, p.surface.b, 0.72)
            }
            _ if selected => Color::from_rgba(p.accent.r, p.accent.g, p.accent.b, 0.30),
            _ => Color::from_rgba(p.bg.r, p.bg.g, p.bg.b, 0.42),
        };
        let bcolor = if selected {
            p.accent
        } else if matches!(status, button::Status::Hovered) {
            p.border_strong
        } else {
            Color::TRANSPARENT
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_primary,
            border: Border {
                color: bcolor,
                width: 1.0,
                radius: 10.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn qs_tile_button(
    p: AyazPalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = if active {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.accent_hover,
                _ => p.accent,
            }
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.surface_hover,
                _ => p.surface,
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
                radius: 10.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn start_cat_button(
    p: AyazPalette,
    active: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.surface_hover,
            _ if active => p.surface,
            _ => Color::TRANSPARENT,
        };
        let bcolor = if active { p.accent } else { Color::TRANSPARENT };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: if active {
                p.text_primary
            } else {
                p.text_secondary
            },
            border: Border {
                color: bcolor,
                width: if active { 1.0 } else { 0.0 },
                radius: 8.0.into(),
            },
            shadow: Shadow::default(),
        }
    }
}

pub fn app_tile_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.surface_hover,
            _ => p.surface,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_primary,
            border: Border {
                color: match status {
                    button::Status::Hovered => p.border_strong,
                    _ => p.border,
                },
                width: 1.0,
                radius: 10.0.into(),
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
            _ => p.panel,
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

pub fn ghost_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.surface_hover,
            _ => Color::TRANSPARENT,
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: match status {
                button::Status::Hovered | button::Status::Pressed => p.text_primary,
                _ => p.text_secondary,
            },
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 6.0.into(),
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
                _ => p.accent,
            }
        } else {
            match status {
                button::Status::Hovered | button::Status::Pressed => p.surface_hover,
                _ => p.surface,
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

pub fn danger_button(p: AyazPalette) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let (bg, fg, bcolor) = match status {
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
                color: bcolor,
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
            button::Status::Disabled => p.surface,
            _ => p.danger_fill,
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

pub fn choice_card_button(
    p: AyazPalette,
    selected: bool,
    is_civata: bool,
) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |_, status| {
        let bg = match status {
            button::Status::Hovered | button::Status::Pressed => p.surface_hover,
            _ => p.surface,
        };
        let bcolor = if selected { p.accent } else { p.border };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color: p.text_primary,
            border: Border {
                color: bcolor,
                width: if selected {
                    2.0
                } else {
                    p.border_width(is_civata)
                },
                radius: if is_civata { 4.0 } else { 10.0 }.into(),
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
            _ => (p.border, 1.0),
        };
        text_input::Style {
            background: Background::Color(p.panel),
            border: Border {
                color: border_color,
                width: border_width,
                radius: 8.0.into(),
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
        background: Background::Color(p.surface),
        bar: Background::Color(bar_color),
        border: Border {
            color: p.border,
            width: 0.0,
            radius: 4.0.into(),
        },
    }
}

pub fn ayaz_slider(p: AyazPalette) -> impl Fn(&Theme, slider::Status) -> slider::Style {
    move |_, status| {
        let handle_border = match status {
            slider::Status::Hovered | slider::Status::Dragging => p.text_primary,
            slider::Status::Active => p.accent,
        };
        slider::Style {
            rail: slider::Rail {
                backgrounds: (
                    Background::Color(p.accent),
                    Background::Color(p.surface_hover),
                ),
                width: 4.0,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: 2.0.into(),
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle { radius: 7.0 },
                background: Background::Color(p.panel),
                border_width: 2.0,
                border_color: handle_border,
            },
        }
    }
}

pub fn dynamic_island_pill(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(Color::from_rgba8(0x0c, 0x0e, 0x14, 0.94))),
        text_color: Some(Color::from_rgb8(0xf5, 0xf6, 0xfa)),
        border: Border {
            color: if p.is_light {
                Color::from_rgba8(0x0f, 0x17, 0x2a, 0.20)
            } else {
                Color::from_rgba8(0xff, 0xff, 0xff, 0.14)
            },
            width: 1.0,
            radius: 20.0.into(),
        },
        shadow: soft_shadow(p, 0.8),
    }
}

pub fn tooltip_container(p: AyazPalette) -> impl Fn(&Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.surface)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border_strong,
            width: 1.0,
            radius: 6.0.into(),
        },
        shadow: Shadow::default(),
    }
}
