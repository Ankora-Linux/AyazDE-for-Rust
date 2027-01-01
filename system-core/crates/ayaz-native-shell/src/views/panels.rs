use ayaz_sys::config::{FaceId, PanelPosition};
use iced::widget::{button, column, container, horizontal_space, row, stack, text, Space};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Shadow, Vector};

use crate::assets;
use crate::icons;
use crate::state::{AyazShell, Message, WindowId};
use crate::theme::{dock_btn, dock_pill_style, ghost_btn, rgb_hex, rgba_hex, PaletteTokens};

pub fn chrome_layer<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    match app.config.face {
        FaceId::Arduvaz => dual_capsule_bar(app, t, 46.0, 23.0, app.config.panel_position == PanelPosition::Top),
        FaceId::Bakir => dual_capsule_bar(app, t, 44.0, 12.0, false),
        FaceId::Bostan => bostan_chrome(app, t),
        FaceId::Civata => civata_waybar(app, t),
        FaceId::Legacy => legacy_taskbar(app, t),
    }
}

fn dual_capsule_bar<'a>(
    app: &'a AyazShell,
    t: PaletteTokens,
    bar_h: f32,
    radius: f32,
    at_top: bool,
) -> Element<'a, Message> {
    let is_open = |id: WindowId| app.open_windows.iter().any(|w| w.id == id);
    let is_active = |id: WindowId| app.active_window == Some(id);

    let search_color = if t.is_light {
        rgb_hex(0x0a, 0x84, 0xff)
    } else {
        rgb_hex(0x38, 0xbd, 0xf8)
    };

    let mut left_items: Vec<Element<'a, Message>> = vec![
        button(assets::logo_widget(&app.assets, 20.0))
            .padding(6)
            .style(dock_btn(t, app.start_menu_open))
            .on_press(Message::ToggleStartMenu)
            .into(),
        button(icons::icon(icons::ICO_SEARCH, 17.0, search_color))
            .padding(7)
            .style(dock_btn(t, app.spotlight_open))
            .on_press(Message::ToggleSpotlight)
            .into(),
        button(icons::icon(icons::ICO_WORKSPACES, 16.0, t.text_secondary))
            .padding(7)
            .style(dock_btn(t, false))
            .on_press(Message::CycleWorkspace)
            .into(),
        container(Space::new(Length::Fixed(1.0), Length::Fixed(20.0)))
            .style(move |_| container::Style {
                background: Some(Background::Color(t.border)),
                ..container::Style::default()
            })
            .into(),
    ];

    let pins: [(Element<'a, Message>, WindowId); 5] = [
        (assets::svg_raw(assets::SVG_FILES, 21.0), WindowId::Files),
        (assets::svg_raw(assets::SVG_TERMINAL, 21.0), WindowId::Terminal),
        (assets::store_icon_widget(&app.assets, 21.0), WindowId::Store),
        (assets::svg_raw(assets::SVG_TASKMGR, 21.0), WindowId::TaskMgr),
        (assets::svg_raw(assets::SVG_SETTINGS, 21.0), WindowId::Settings),
    ];

    for (ico, win_id) in pins {
        left_items.push(dock_app_btn(ico, is_open(win_id), is_active(win_id), Message::OpenWindow(win_id), t));
    }

    // Brave yerel tarayıcı kısayolu
    left_items.push(dock_app_btn(
        assets::svg_raw(assets::SVG_BRAVE, 21.0),
        false,
        false,
        Message::LaunchExternal("brave-browser".to_string()),
        t,
    ));

    let center_pill = container(
        row(left_items)
            .spacing(4)
            .align_y(Alignment::Center),
    )
    .height(Length::Fixed(bar_h))
    .padding([0, 10])
    .align_y(Alignment::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(t.dock_bg)),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: radius.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_light { 0.14 } else { 0.36 }),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 18.0,
        },
        ..container::Style::default()
    });

    let batt_label = app
        .power
        .battery_percent
        .map(|p| format!("{p}%"))
        .unwrap_or_else(|| "AC".to_string());

    let status_pill = container(
        row![
            button(icons::icon(icons::ICO_GRID, 15.0, t.text_primary))
                .padding(6)
                .style(dock_btn(t, app.quick_settings_open))
                .on_press(Message::ToggleQuickSettings),
            button(icons::icon(icons::ICO_WIFI, 15.0, t.text_primary))
                .padding(6)
                .style(dock_btn(t, false))
                .on_press(Message::ToggleQuickSettings),
            button(icons::icon(
                if app.audio.muted {
                    icons::ICO_VOLUME_MUTE
                } else {
                    icons::ICO_VOLUME
                },
                15.0,
                t.text_primary
            ))
            .padding(6)
            .style(dock_btn(t, false))
            .on_press(Message::ToggleMute),
            button(
                row![
                    icons::icon(icons::ICO_BATTERY, 15.0, t.success),
                    text(batt_label).size(11).color(t.text_secondary),
                ]
                .spacing(4)
                .align_y(Alignment::Center)
            )
            .padding([5, 6])
            .style(dock_btn(t, false))
            .on_press(Message::OpenWindow(WindowId::Settings)),
            button(
                text(&app.clock.time_hm)
                    .size(12)
                    .font(Font::DEFAULT)
                    .color(t.text_primary),
            )
            .padding([5, 8])
            .style(dock_btn(t, app.calendar_open))
            .on_press(Message::ToggleCalendar),
            show_desktop_strip(t),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .height(Length::Fixed(bar_h))
    .padding([0, 8])
    .align_y(Alignment::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(t.dock_bg)),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: radius.into(),
        },
        shadow: Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, if t.is_light { 0.14 } else { 0.36 }),
            offset: Vector::new(0.0, 6.0),
            blur_radius: 18.0,
        },
        ..container::Style::default()
    });

    let bar_row = stack![
        container(center_pill)
            .width(Length::Fill)
            .center_x(Length::Fill),
        row![horizontal_space(), status_pill]
            .width(Length::Fill)
            .align_y(Alignment::Center),
    ]
    .width(Length::Fill);

    let bar_padded = container(bar_row)
        .width(Length::Fill)
        .padding([0, 12]);

    if at_top {
        column![
            container(bar_padded).padding(iced::Padding {
                top: 10.0,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            }),
            Space::with_height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        column![
            Space::with_height(Length::Fill),
            container(bar_padded).padding(iced::Padding {
                top: 0.0,
                right: 0.0,
                bottom: 10.0,
                left: 0.0,
            }),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

fn bostan_chrome<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let active_title = app
        .active_window
        .map(WindowId::title)
        .unwrap_or("Ankora Masaüstü");

    let top_bar = container(
        row![
            row![
                button(assets::logo_widget(&app.assets, 15.0))
                    .padding([3, 6])
                    .style(ghost_btn(t, app.start_menu_open))
                    .on_press(Message::ToggleStartMenu),
                text(active_title).size(12).color(t.text_primary),
                button(text("Uygulamalar").size(12).color(t.text_secondary))
                    .padding([3, 7])
                    .style(ghost_btn(t, false))
                    .on_press(Message::ToggleStartMenu),
                button(text("Dosyalar").size(12).color(t.text_secondary))
                    .padding([3, 7])
                    .style(ghost_btn(t, false))
                    .on_press(Message::OpenWindow(WindowId::Files)),
                button(text("Ayarlar").size(12).color(t.text_secondary))
                    .padding([3, 7])
                    .style(ghost_btn(t, false))
                    .on_press(Message::OpenWindow(WindowId::Settings)),
            ]
            .spacing(2)
            .align_y(Alignment::Center)
            .width(Length::FillPortion(1)),
            container(
                button(
                    text(format!("{} · {}", app.clock.date_short, app.clock.time_hm))
                        .size(12)
                        .color(t.text_primary),
                )
                .padding([2, 10])
                .style(ghost_btn(t, app.calendar_open))
                .on_press(Message::ToggleCalendar),
            )
            .width(Length::FillPortion(1))
            .center_x(Length::Fill),
            row![
                horizontal_space(),
                button(icons::icon(icons::ICO_SEARCH, 13.0, t.text_primary))
                    .padding([3, 6])
                    .style(ghost_btn(t, app.spotlight_open))
                    .on_press(Message::ToggleSpotlight),
                button(icons::icon(icons::ICO_WIFI, 14.0, t.text_primary))
                    .padding([3, 6])
                    .style(ghost_btn(t, app.quick_settings_open))
                    .on_press(Message::ToggleQuickSettings),
                button(icons::icon(icons::ICO_VOLUME, 14.0, t.text_primary))
                    .padding([3, 6])
                    .style(ghost_btn(t, false))
                    .on_press(Message::ToggleMute),
                button(assets::logo_widget(&app.assets, 14.0))
                    .padding([3, 6])
                    .style(ghost_btn(t, app.ai_mini_open))
                    .on_press(Message::ToggleAiMini),
            ]
            .spacing(2)
            .align_y(Alignment::Center)
            .width(Length::FillPortion(1)),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(30.0))
    .padding([0, 12])
    .align_y(Alignment::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(rgba_hex(0xfc, 0xfc, 0xfa, 0.88))),
        border: Border {
            color: rgba_hex(0x0f, 0x16, 0x10, 0.12),
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    });

    let is_open = |id: WindowId| app.open_windows.iter().any(|w| w.id == id);
    let is_active = |id: WindowId| app.active_window == Some(id);

    let dock = container(
        row![
            dock_app_btn(assets::svg_raw(assets::SVG_FILES, 34.0), is_open(WindowId::Files), is_active(WindowId::Files), Message::OpenWindow(WindowId::Files), t),
            dock_app_btn(assets::svg_raw(assets::SVG_BRAVE, 34.0), false, false, Message::LaunchExternal("brave-browser".to_string()), t),
            dock_app_btn(assets::store_icon_widget(&app.assets, 34.0), is_open(WindowId::Store), is_active(WindowId::Store), Message::OpenWindow(WindowId::Store), t),
            dock_app_btn(assets::svg_raw(assets::SVG_TERMINAL, 34.0), is_open(WindowId::Terminal), is_active(WindowId::Terminal), Message::OpenWindow(WindowId::Terminal), t),
            dock_app_btn(assets::svg_raw(assets::SVG_NOTES, 34.0), is_open(WindowId::Notepad), is_active(WindowId::Notepad), Message::OpenWindow(WindowId::Notepad), t),
            dock_app_btn(assets::svg_raw(assets::SVG_SETTINGS, 34.0), is_open(WindowId::Settings), is_active(WindowId::Settings), Message::OpenWindow(WindowId::Settings), t),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .height(Length::Fixed(56.0))
    .padding([0, 12])
    .align_y(Alignment::Center)
    .style(move |_| dock_pill_style(t));

    column![
        top_bar,
        Space::with_height(Length::Fill),
        container(dock)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(iced::Padding {
                top: 0.0,
                right: 0.0,
                bottom: 10.0,
                left: 0.0,
            }),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn civata_waybar<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let mut ws_btns: Vec<Element<'a, Message>> = Vec::new();
    for ws in 1..=4u8 {
        let active = app.config.active_workspace == ws;
        ws_btns.push(
            button(
                text(format!("{ws}"))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(if active { t.on_accent } else { t.text_secondary }),
            )
            .padding([3, 8])
            .style(move |_theme, _status| button::Style {
                background: Some(Background::Color(if active {
                    t.accent
                } else {
                    Color::TRANSPARENT
                })),
                text_color: if active { t.on_accent } else { t.text_secondary },
                border: Border {
                    color: if active { t.accent } else { Color::TRANSPARENT },
                    width: 1.0,
                    radius: 5.0.into(),
                },
                shadow: Shadow::default(),
            })
            .on_press(Message::SetWorkspace(ws))
            .into(),
        );
    }

    let mut left_content: Vec<Element<'a, Message>> = vec![
        button(
            container(assets::logo_widget(&app.assets, 14.0))
                .padding(4)
                .style(|_| container::Style {
                    background: Some(Background::Color(rgb_hex(0x14, 0x17, 0x1f))),
                    border: Border {
                        radius: 6.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
        )
        .padding(0)
        .style(ghost_btn(t, false))
        .on_press(Message::ToggleStartMenu)
        .into(),
        row(ws_btns).spacing(3).into(),
    ];

    for win in app.open_windows.iter().take(3) {
        let active = app.active_window == Some(win.id);
        left_content.push(
            button(
                text(win.id.title())
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(if active {
                        Color::WHITE
                    } else {
                        t.text_primary
                    }),
            )
            .padding([3, 8])
            .style(move |_, _| button::Style {
                background: Some(Background::Color(if active {
                    rgb_hex(0x14, 0x17, 0x1f)
                } else {
                    rgba_hex(0x14, 0x17, 0x1f, 0.06)
                })),
                text_color: if active {
                    Color::WHITE
                } else {
                    t.text_primary
                },
                border: Border {
                    color: rgba_hex(0x14, 0x17, 0x1f, 0.25),
                    width: 1.0,
                    radius: 5.0.into(),
                },
                shadow: Shadow::default(),
            })
            .on_press(Message::OpenWindow(win.id))
            .into(),
        );
    }

    let left_mod = container(row(left_content).spacing(6).align_y(Alignment::Center))
        .height(Length::Fixed(34.0))
        .padding([0, 8])
        .align_y(Alignment::Center)
        .style(move |_| dock_pill_style(t));

    let center_mod = container(
        button(
            text(format!("{} · {}", app.clock.date_short, app.clock.time_hm))
                .size(12)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
        )
        .padding([3, 10])
        .style(ghost_btn(t, app.calendar_open))
        .on_press(Message::ToggleCalendar),
    )
    .height(Length::Fixed(34.0))
    .padding([0, 6])
    .align_y(Alignment::Center)
    .style(move |_| dock_pill_style(t));

    let right_mod = container(
        row![
            button(text("Uygulamalar").size(11).font(Font::MONOSPACE).color(t.text_primary))
                .padding([3, 7])
                .style(ghost_btn(t, app.start_menu_open))
                .on_press(Message::ToggleStartMenu),
            button(text("Term").size(11).font(Font::MONOSPACE).color(t.text_primary))
                .padding([3, 7])
                .style(ghost_btn(t, false))
                .on_press(Message::OpenWindow(WindowId::Terminal)),
            button(text("AI").size(11).font(Font::MONOSPACE).color(t.text_primary))
                .padding([3, 7])
                .style(ghost_btn(t, app.ai_mini_open))
                .on_press(Message::ToggleAiMini),
            button(icons::icon(icons::ICO_WIFI, 13.0, t.text_primary))
                .padding([4, 6])
                .style(ghost_btn(t, app.quick_settings_open))
                .on_press(Message::ToggleQuickSettings),
            button(icons::icon(icons::ICO_VOLUME, 13.0, t.text_primary))
                .padding([4, 6])
                .style(ghost_btn(t, false))
                .on_press(Message::ToggleMute),
            button(text("Ayarlar").size(11).font(Font::MONOSPACE).color(t.text_primary))
                .padding([3, 7])
                .style(ghost_btn(t, false))
                .on_press(Message::OpenWindow(WindowId::Settings)),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .height(Length::Fixed(34.0))
    .padding([0, 8])
    .align_y(Alignment::Center)
    .style(move |_| dock_pill_style(t));

    column![
        container(
            row![
                left_mod,
                horizontal_space(),
                center_mod,
                horizontal_space(),
                right_mod,
            ]
            .width(Length::Fill)
            .align_y(Alignment::Center),
        )
        .padding(iced::Padding {
            top: 8.0,
            right: 12.0,
            bottom: 0.0,
            left: 12.0,
        }),
        Space::with_height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn legacy_taskbar<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let tb_h = f32::from(app.config.taskbar_height.clamp(36, 56));
    let mut tabs: Vec<Element<'a, Message>> = Vec::new();
    for win in &app.open_windows {
        let active = app.active_window == Some(win.id) && !win.minimized;
        tabs.push(
            button(text(win.id.title()).size(11).color(t.text_primary))
                .padding([4, 10])
                .style(dock_btn(t, active))
                .on_press(Message::OpenWindow(win.id))
                .into(),
        );
    }

    let bar = container(
        row![
            button(
                row![
                    assets::logo_widget(&app.assets, 16.0),
                    text("Uygulamalar").size(12).color(t.text_primary),
                ]
                .spacing(6)
                .align_y(Alignment::Center)
            )
            .padding([5, 10])
            .style(dock_btn(t, app.start_menu_open))
            .on_press(Message::ToggleStartMenu),
            button(assets::svg_raw(assets::SVG_FILES, 22.0))
                .padding(4)
                .style(dock_btn(t, false))
                .on_press(Message::OpenWindow(WindowId::Files)),
            button(assets::svg_raw(assets::SVG_BRAVE, 22.0))
                .padding(4)
                .style(dock_btn(t, false))
                .on_press(Message::LaunchExternal("brave-browser".to_string())),
            button(assets::store_icon_widget(&app.assets, 22.0))
                .padding(4)
                .style(dock_btn(t, false))
                .on_press(Message::OpenWindow(WindowId::Store)),
            button(assets::svg_raw(assets::SVG_TERMINAL, 22.0))
                .padding(4)
                .style(dock_btn(t, false))
                .on_press(Message::OpenWindow(WindowId::Terminal)),
            button(assets::svg_raw(assets::SVG_SETTINGS, 22.0))
                .padding(4)
                .style(dock_btn(t, false))
                .on_press(Message::OpenWindow(WindowId::Settings)),
            row(tabs).spacing(4),
            horizontal_space(),
            button(icons::icon(icons::ICO_WIFI, 14.0, t.text_primary))
                .padding([5, 6])
                .style(dock_btn(t, app.quick_settings_open))
                .on_press(Message::ToggleQuickSettings),
            button(icons::icon(icons::ICO_VOLUME, 14.0, t.text_primary))
                .padding([5, 6])
                .style(dock_btn(t, false))
                .on_press(Message::ToggleMute),
            button(icons::icon(icons::ICO_BELL, 14.0, t.text_primary))
                .padding([5, 6])
                .style(dock_btn(t, app.calendar_open))
                .on_press(Message::ToggleCalendar),
            button(text(&app.clock.time_hm).size(12).color(t.text_primary))
                .padding([5, 8])
                .style(dock_btn(t, app.calendar_open))
                .on_press(Message::ToggleCalendar),
            show_desktop_strip(t),
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(tb_h))
    .padding([0, 10])
    .align_y(Alignment::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(t.dock_bg)),
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..container::Style::default()
    });

    column![Space::with_height(Length::Fill), bar]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn show_desktop_strip<'a>(t: PaletteTokens) -> Element<'a, Message> {
    button(
        container(Space::new(Length::Fixed(3.0), Length::Fixed(18.0))).style(move |_| {
            container::Style {
                background: Some(Background::Color(t.border)),
                border: Border {
                    radius: 2.0.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }
        }),
    )
    .padding([4, 4])
    .style(ghost_btn(t, false))
    .on_press(Message::ShowDesktop)
    .into()
}

fn dock_app_btn<'a>(
    ico: Element<'a, Message>,
    running: bool,
    active: bool,
    on_press: Message,
    t: PaletteTokens,
) -> Element<'a, Message> {
    let dot_color = if active {
        t.accent
    } else if running {
        t.text_muted
    } else {
        Color::TRANSPARENT
    };
    let dot_w = if active { 12.0 } else { 5.0 };

    button(
        column![
            ico,
            container(Space::new(Length::Fixed(dot_w), Length::Fixed(3.0))).style(move |_| {
                container::Style {
                    background: Some(Background::Color(dot_color)),
                    border: Border {
                        radius: 2.0.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }
            }),
        ]
        .spacing(2)
        .align_x(Alignment::Center),
    )
    .padding([4, 6])
    .style(dock_btn(t, active))
    .on_press(on_press)
    .into()
}
