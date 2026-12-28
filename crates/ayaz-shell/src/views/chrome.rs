use crate::assets;
use crate::icons;
use crate::state::{ActiveOverlay, AyazShell, Message, WindowId};
use crate::theme::{self, AyazPalette};
use ayaz_core::{FaceId, ShelfEdge};
use iced::border::Radius;
use iced::widget::{
    button, column, container, horizontal_space, row, text, tooltip, vertical_space,
};
use iced::{Alignment, Color, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let base: Element<'_, Message> = match state.config.face {
        FaceId::Kiyi => match state.config.shelf_edge {
            ShelfEdge::Left => kiyi_left_rail(state, palette),
            ShelfEdge::Bottom => kiyi_bottom_bar(state, palette),
        },
        FaceId::Arduvaz => dual_floating_bottom(state, palette, 999.0),
        FaceId::Bakir => dual_floating_bottom(state, palette, 12.0),
        FaceId::Bostan => bostan_chrome(state, palette),
        FaceId::Civata => civata_waybar(state, palette),
        FaceId::Legacy => legacy_taskbar(state, palette),
    };

    if state.config.dynamic_island && state.config.face != FaceId::Kiyi {
        iced::widget::stack![base, dynamic_island_layer(state, palette)].into()
    } else {
        base
    }
}

fn dock_app_icon<'a>(state: &AyazShell, id: WindowId, size: f32) -> Element<'a, Message> {
    match id {
        WindowId::Store => assets::store_img(&state.store_icon_handle, size).into(),
        WindowId::Ai | WindowId::Welcome => assets::logo_img(&state.logo_handle, size).into(),
        other => match other.icon_bytes() {
            Some(bytes) => assets::app_svg(bytes, size).into(),
            None => assets::app_svg(assets::SVG_APPS, size).into(),
        },
    }
}

fn static_dock_apps() -> [(&'static str, WindowId); 6] {
    [
        ("Dosyalar", WindowId::Files),
        ("Mağaza", WindowId::Store),
        ("Uçbirim", WindowId::Terminal),
        ("Ayarlar", WindowId::Settings),
        ("Görev Yöneticisi", WindowId::TaskMgr),
        ("Ankora AI", WindowId::Ai),
    ]
}

fn kiyi_left_rail(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let focused = state.focused_window_id();
    let start_open = state.active_overlay == ActiveOverlay::StartMenu;

    let start_btn = button(
        container(assets::logo_img(&state.logo_handle, 20.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(40.0))
    .height(Length::Fixed(40.0))
    .padding(0)
    .style(theme::capsule_button(palette, 20.0.into(), start_open))
    .on_press(Message::ToggleOverlay(ActiveOverlay::StartMenu));

    let mut apps_col = column![]
        .spacing(6)
        .align_x(Alignment::Center)
        .width(Length::Fixed(56.0));

    for (label, win_id) in static_dock_apps() {
        let is_open = state.is_window_open(win_id);
        let is_active = focused == Some(win_id);
        let indicator_h: f32 = if is_active {
            18.0
        } else if is_open {
            8.0
        } else {
            0.0
        };
        let indicator_color = if is_active {
            palette.accent_indicator
        } else if is_open {
            palette.text_muted
        } else {
            Color::TRANSPARENT
        };

        let btn = button(
            container(dock_app_icon(state, win_id, 28.0))
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(40.0))
        .padding(0)
        .style(theme::shelf_button(palette, is_active))
        .on_press(Message::ToggleWindowFromDock(win_id));

        let slot = row![
            container(text(""))
                .width(Length::Fixed(3.0))
                .height(Length::Fixed(indicator_h.max(1.0)))
                .style(theme::accent_indicator(indicator_color, 2.0)),
            horizontal_space().width(Length::Fixed(5.0)),
            btn,
            horizontal_space().width(Length::Fixed(8.0)),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fixed(56.0));

        let tip = tooltip(
            slot,
            container(text(label).size(12).color(palette.text_primary))
                .padding([5, 9])
                .style(theme::tooltip_container(palette)),
            tooltip::Position::Right,
        )
        .gap(8.0);
        apps_col = apps_col.push(tip);
    }

    // Add any extra open windows not in static list
    for win in &state.open_windows {
        if static_dock_apps().iter().any(|(_, id)| *id == win.id) {
            continue;
        }
        let is_active = focused == Some(win.id);
        let btn = button(
            container(dock_app_icon(state, win.id, 26.0))
                .width(Length::Fill)
                .height(Length::Fill)
                .center_x(Length::Fill)
                .center_y(Length::Fill),
        )
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(40.0))
        .padding(0)
        .style(theme::shelf_button(palette, is_active))
        .on_press(Message::ToggleWindowFromDock(win.id));
        apps_col = apps_col.push(
            row![
                container(text(""))
                    .width(Length::Fixed(3.0))
                    .height(Length::Fixed(if is_active { 18.0 } else { 8.0 }))
                    .style(theme::accent_indicator(
                        if is_active {
                            palette.accent_indicator
                        } else {
                            palette.text_muted
                        },
                        2.0
                    )),
                horizontal_space().width(Length::Fixed(5.0)),
                btn,
                horizontal_space().width(Length::Fixed(8.0)),
            ]
            .align_y(Alignment::Center)
            .width(Length::Fixed(56.0)),
        );
    }

    // ChromeOS stacked status capsules (exact Kıyı geometry)
    let media_btn = button(
        container(icons::icon(icons::ICO_MUSIC, 16.0, palette.text_primary))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(40.0))
    .height(Length::Fixed(40.0))
    .padding(0)
    .style(theme::capsule_button(palette, 20.0.into(), false))
    .on_press(Message::ToggleOverlay(ActiveOverlay::NotificationCenter));

    let notif_badge: Element<'_, Message> = if state.unread_notifs > 0 {
        container(
            text(state.unread_notifs.to_string())
                .size(11)
                .color(palette.accent_text),
        )
        .padding([2, 7])
        .style(theme::badge_container(
            palette.accent,
            palette.accent_text,
            999.0,
        ))
        .into()
    } else {
        container(text("0").size(11).color(palette.text_secondary))
            .padding([1, 7])
            .style(theme::outlined_badge(palette, 999.0))
            .into()
    };

    let notif_btn = button(
        container(notif_badge)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(40.0))
    .height(Length::Fixed(34.0))
    .padding(0)
    .style(theme::capsule_button(
        palette,
        Radius {
            top_left: 16.0,
            top_right: 16.0,
            bottom_right: 6.0,
            bottom_left: 6.0,
        },
        state.active_overlay == ActiveOverlay::NotificationCenter,
    ))
    .on_press(Message::ToggleOverlay(ActiveOverlay::NotificationCenter));

    let cal_btn = button(
        container(
            container(
                text(state.clock_day_num.to_string())
                    .size(10)
                    .font(Font::MONOSPACE)
                    .color(palette.text_primary),
            )
            .width(Length::Fixed(22.0))
            .height(Length::Fixed(20.0))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(theme::outlined_badge(palette, 4.0)),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill),
    )
    .width(Length::Fixed(40.0))
    .height(Length::Fixed(34.0))
    .padding(0)
    .style(theme::capsule_button(
        palette,
        8.0.into(),
        state.active_overlay == ActiveOverlay::Calendar,
    ))
    .on_press(Message::ToggleOverlay(ActiveOverlay::Calendar));

    let (hh, mm) = state
        .clock_time
        .split_once(':')
        .unwrap_or((state.clock_time.as_str(), "00"));
    let status_btn = button(
        column![
            container(text(hh).size(12).font(Font::MONOSPACE))
                .width(Length::Fill)
                .center_x(Length::Fill),
            container(text(mm).size(12).font(Font::MONOSPACE))
                .width(Length::Fill)
                .center_x(Length::Fill),
            container(icons::icon(icons::ICO_WIFI, 14.0, palette.text_secondary))
                .width(Length::Fill)
                .center_x(Length::Fill),
            container(icons::icon(icons::ICO_BATTERY, 14.0, palette.text_secondary))
                .width(Length::Fill)
                .center_x(Length::Fill),
        ]
        .spacing(4)
        .align_x(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fixed(40.0))
    .padding([8, 0])
    .style(theme::capsule_button(
        palette,
        Radius {
            top_left: 8.0,
            top_right: 8.0,
            bottom_right: 20.0,
            bottom_left: 20.0,
        },
        state.active_overlay == ActiveOverlay::QuickSettings,
    ))
    .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings));

    let rail = container(
        column![
            start_btn,
            vertical_space(),
            apps_col,
            vertical_space(),
            column![media_btn, notif_btn, cal_btn, status_btn]
                .spacing(4)
                .align_x(Alignment::Center),
        ]
        .spacing(8)
        .align_x(Alignment::Center)
        .padding(Padding {
            top: 8.0,
            right: 0.0,
            bottom: 10.0,
            left: 0.0,
        })
        .height(Length::Fill),
    )
    .width(Length::Fixed(56.0))
    .height(Length::Fill)
    .style(theme::rail_container(palette, true, false));

    row![rail, horizontal_space()]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn kiyi_bottom_bar(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let focused = state.focused_window_id();

    let start_btn = button(
        container(assets::logo_img(&state.logo_handle, 20.0))
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill),
    )
    .width(Length::Fixed(38.0))
    .height(Length::Fixed(38.0))
    .padding(0)
    .style(theme::capsule_button(
        palette,
        19.0.into(),
        state.active_overlay == ActiveOverlay::StartMenu,
    ))
    .on_press(Message::ToggleOverlay(ActiveOverlay::StartMenu));

    let mut apps_row = row![].spacing(6).align_y(Alignment::Center);
    for (_label, win_id) in static_dock_apps() {
        let is_open = state.is_window_open(win_id);
        let is_active = focused == Some(win_id);
        let ind_w: f32 = if is_active {
            18.0
        } else if is_open {
            8.0
        } else {
            0.0
        };
        let ind_color = if is_active {
            palette.accent_indicator
        } else if is_open {
            palette.text_muted
        } else {
            Color::TRANSPARENT
        };
        let item = column![
            button(dock_app_icon(state, win_id, 26.0))
                .width(Length::Fixed(40.0))
                .height(Length::Fixed(38.0))
                .padding([6, 7])
                .style(theme::shelf_button(palette, is_active))
                .on_press(Message::ToggleWindowFromDock(win_id)),
            container(text(""))
                .width(Length::Fixed(ind_w.max(1.0)))
                .height(Length::Fixed(3.0))
                .style(theme::accent_indicator(ind_color, 2.0)),
        ]
        .spacing(2)
        .align_x(Alignment::Center);
        apps_row = apps_row.push(item);
    }

    let status_pill = button(
        row![
            icons::icon(icons::ICO_WIFI, 14.0, palette.text_secondary),
            icons::icon(icons::ICO_BATTERY, 14.0, palette.text_secondary),
            text(&state.clock_time).size(12).font(Font::MONOSPACE),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([8, 12])
    .style(theme::capsule_button(
        palette,
        18.0.into(),
        state.active_overlay == ActiveOverlay::QuickSettings,
    ))
    .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings));

    let bar = container(
        row![
            start_btn,
            horizontal_space(),
            apps_row,
            horizontal_space(),
            button(text(state.unread_notifs.to_string()).size(11))
                .padding([6, 10])
                .style(theme::capsule_button(
                    palette,
                    12.0.into(),
                    state.active_overlay == ActiveOverlay::NotificationCenter
                ))
                .on_press(Message::ToggleOverlay(ActiveOverlay::NotificationCenter)),
            button(text(state.clock_day_num.to_string()).size(11))
                .padding([6, 10])
                .style(theme::capsule_button(
                    palette,
                    12.0.into(),
                    state.active_overlay == ActiveOverlay::Calendar
                ))
                .on_press(Message::ToggleOverlay(ActiveOverlay::Calendar)),
            status_pill,
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .padding([0, 12]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(52.0))
    .style(theme::rail_container(palette, false, false));

    column![vertical_space(), bar]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn dual_floating_bottom(
    state: &AyazShell,
    palette: AyazPalette,
    radius: f32,
) -> Element<'_, Message> {
    let focused = state.focused_window_id();
    let is_civata = state.is_civata();

    let mut dock_row = row![
        button(assets::logo_img(&state.logo_handle, 20.0))
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(34.0))
            .padding(6)
            .style(theme::shelf_button(
                palette,
                state.active_overlay == ActiveOverlay::StartMenu
            ))
            .on_press(Message::ToggleOverlay(ActiveOverlay::StartMenu)),
        button(icons::icon(icons::ICO_SEARCH, 16.0, palette.text_secondary))
            .width(Length::Fixed(34.0))
            .height(Length::Fixed(34.0))
            .padding(8)
            .style(theme::shelf_button(
                palette,
                state.active_overlay == ActiveOverlay::CommandPalette
            ))
            .on_press(Message::ToggleOverlay(ActiveOverlay::CommandPalette)),
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    for (_label, win_id) in static_dock_apps().into_iter().take(5) {
        let active = focused == Some(win_id);
        let open = state.is_window_open(win_id);
        let item = column![
            button(dock_app_icon(state, win_id, 24.0))
                .width(Length::Fixed(34.0))
                .height(Length::Fixed(34.0))
                .padding(5)
                .style(theme::shelf_button(palette, active))
                .on_press(Message::ToggleWindowFromDock(win_id)),
            container(text(""))
                .width(Length::Fixed(if active {
                    14.0
                } else if open {
                    6.0
                } else {
                    1.0
                }))
                .height(Length::Fixed(2.0))
                .style(theme::accent_indicator(
                    if active {
                        palette.accent_indicator
                    } else if open {
                        palette.text_muted
                    } else {
                        Color::TRANSPARENT
                    },
                    1.0,
                )),
        ]
        .spacing(1)
        .align_x(Alignment::Center);
        dock_row = dock_row.push(item);
    }

    let center_pill = container(dock_row)
        .padding([4, 12])
        .style(theme::pill_bar_container(palette, radius, is_civata));

    let status_pill = container(
        row![
            button(icons::icon(icons::ICO_LAUNCHER, 15.0, palette.text_secondary))
                .padding(6)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
            button(icons::icon(icons::ICO_WIFI, 15.0, palette.text_secondary))
                .padding(6)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
            button(icons::icon(
                if state.config.volume_muted {
                    icons::ICO_VOLUME_MUTE
                } else {
                    icons::ICO_VOLUME
                },
                15.0,
                palette.text_secondary
            ))
            .padding(6)
            .style(theme::ghost_button(palette))
            .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
            button(icons::icon(icons::ICO_BATTERY, 15.0, palette.text_secondary))
                .padding(6)
                .style(theme::ghost_button(palette))
                .on_press(Message::OpenWindow(WindowId::Settings)),
            button(text(&state.clock_time).size(12).font(Font::MONOSPACE))
                .padding([6, 8])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::Calendar)),
        ]
        .spacing(2)
        .align_y(Alignment::Center),
    )
    .padding([4, 10])
    .style(theme::pill_bar_container(palette, radius, is_civata));

    let bar = row![
        horizontal_space(),
        center_pill,
        horizontal_space(),
        status_pill,
    ]
    .align_y(Alignment::Center)
    .padding(Padding {
        top: 0.0,
        right: 12.0,
        bottom: 10.0,
        left: 12.0,
    })
    .width(Length::Fill);

    column![vertical_space(), bar]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn bostan_chrome(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let focused_title = state
        .focused_window_id()
        .map(|w| w.title())
        .unwrap_or("Ankora Masaüstü");

    let top_bar = container(
        row![
            button(assets::logo_img(&state.logo_handle, 16.0))
                .padding([3, 6])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::StartMenu)),
            text(focused_title).size(12).color(palette.text_primary),
            button(text("Uygulamalar").size(12))
                .padding([3, 8])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::StartMenu)),
            button(text("Dosyalar").size(12))
                .padding([3, 8])
                .style(theme::ghost_button(palette))
                .on_press(Message::OpenWindow(WindowId::Files)),
            button(text("Ayarlar").size(12))
                .padding([3, 8])
                .style(theme::ghost_button(palette))
                .on_press(Message::OpenWindow(WindowId::Settings)),
            horizontal_space(),
            button(text(&state.clock_date_short).size(12).font(Font::MONOSPACE))
                .padding([3, 10])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::Calendar)),
            horizontal_space(),
            button(icons::icon(icons::ICO_SEARCH, 14.0, palette.text_secondary))
                .padding(4)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::CommandPalette)),
            button(icons::icon(icons::ICO_WIFI, 14.0, palette.text_secondary))
                .padding(4)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
            button(icons::icon(icons::ICO_VOLUME, 14.0, palette.text_secondary))
                .padding(4)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
            button(assets::logo_img(&state.logo_handle, 14.0))
                .padding(4)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::AiMini)),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .padding([0, 12]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(32.0))
    .style(theme::rail_container(palette, false, false));

    let focused = state.focused_window_id();
    let mut dock_row = row![].spacing(8).align_y(Alignment::Center);
    let apps = [
        WindowId::Files,
        WindowId::Store,
        WindowId::Terminal,
        WindowId::Notepad,
        WindowId::Settings,
        WindowId::Ai,
    ];
    for id in apps {
        let active = focused == Some(id);
        let open = state.is_window_open(id);
        dock_row = dock_row.push(
            column![
                button(dock_app_icon(state, id, 30.0))
                    .padding(4)
                    .style(theme::ghost_button(palette))
                    .on_press(Message::ToggleWindowFromDock(id)),
                container(text(""))
                    .width(Length::Fixed(4.0))
                    .height(Length::Fixed(4.0))
                    .style(theme::accent_indicator(
                        if active {
                            palette.accent
                        } else if open {
                            palette.text_muted
                        } else {
                            Color::TRANSPARENT
                        },
                        2.0,
                    )),
            ]
            .spacing(2)
            .align_x(Alignment::Center),
        );
    }

    let dock_pill = container(dock_row)
        .padding([6, 16])
        .style(theme::pill_bar_container(palette, 20.0, false));

    column![
        top_bar,
        vertical_space(),
        container(dock_pill)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(Padding {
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

fn civata_waybar(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let mut ws_row = row![].spacing(3).align_y(Alignment::Center);
    for ws in 1..=4u8 {
        let active = state.active_workspace == ws;
        ws_row = ws_row.push(
            button(text(ws.to_string()).size(11).font(Font::MONOSPACE))
                .padding([2, 8])
                .style(theme::nav_pill_button(palette, active))
                .on_press(Message::SwitchWorkspace(ws)),
        );
    }

    let focused = state.focused_window_id();
    let mut tabs_row = row![].spacing(4).align_y(Alignment::Center);
    for win in state.visible_windows() {
        let active = focused == Some(win.id);
        tabs_row = tabs_row.push(
            button(text(win.title).size(11))
                .padding([2, 8])
                .style(theme::choice_card_button(palette, active, true))
                .on_press(Message::FocusWindow(win.id)),
        );
    }

    let left_mod = container(
        row![
            button(
                container(assets::logo_img(&state.logo_handle, 14.0))
                    .width(Length::Fixed(20.0))
                    .height(Length::Fixed(18.0))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(Length::Fixed(26.0))
            .height(Length::Fixed(22.0))
            .padding(2)
            .style(theme::subtle_button(palette))
            .on_press(Message::ToggleOverlay(ActiveOverlay::StartMenu)),
            ws_row,
            tabs_row,
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([3, 6])
    .style(theme::pill_bar_container(palette, 2.0, true));

    let center_mod = container(
        button(text(&state.clock_date_short).size(11).font(Font::MONOSPACE))
            .padding([3, 10])
            .style(theme::ghost_button(palette))
            .on_press(Message::ToggleOverlay(ActiveOverlay::Calendar)),
    )
    .padding([3, 6])
    .style(theme::pill_bar_container(palette, 2.0, true));

    let right_mod = container(
        row![
            button(text("Uygulamalar").size(11))
                .padding([2, 7])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::StartMenu)),
            button(text("Term").size(11).font(Font::MONOSPACE))
                .padding([2, 7])
                .style(theme::ghost_button(palette))
                .on_press(Message::OpenWindow(WindowId::Terminal)),
            button(text("AI").size(11).font(Font::MONOSPACE))
                .padding([2, 7])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::AiMini)),
            button(icons::icon(icons::ICO_WIFI, 13.0, palette.text_primary))
                .padding([3, 5])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
            button(icons::icon(icons::ICO_VOLUME, 13.0, palette.text_primary))
                .padding([3, 5])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
            button(text("Ayarlar").size(11))
                .padding([2, 7])
                .style(theme::ghost_button(palette))
                .on_press(Message::OpenWindow(WindowId::Settings)),
        ]
        .spacing(4)
        .align_y(Alignment::Center),
    )
    .padding([3, 6])
    .style(theme::pill_bar_container(palette, 2.0, true));

    column![
        row![left_mod, horizontal_space(), center_mod, horizontal_space(), right_mod]
            .padding([4, 10])
            .align_y(Alignment::Center)
            .width(Length::Fill),
        vertical_space(),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn legacy_taskbar(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let focused = state.focused_window_id();
    let mut tabs = row![
        button(
            row![
                assets::logo_img(&state.logo_handle, 16.0),
                text("Başlat").size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(theme::shelf_button(
            palette,
            state.active_overlay == ActiveOverlay::StartMenu
        ))
        .on_press(Message::ToggleOverlay(ActiveOverlay::StartMenu)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    for win in &state.open_windows {
        let active = focused == Some(win.id) && !win.minimized;
        tabs = tabs.push(
            button(text(win.title).size(12))
                .padding([6, 12])
                .style(theme::shelf_button(palette, active))
                .on_press(Message::ToggleWindowFromDock(win.id)),
        );
    }

    let bar = container(
        row![
            tabs,
            horizontal_space(),
            button(icons::icon(icons::ICO_BELL, 15.0, palette.text_secondary))
                .padding(6)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::NotificationCenter)),
            button(icons::icon(icons::ICO_SLIDERS, 15.0, palette.text_secondary))
                .padding(6)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
            button(text(&state.clock_time).size(12).font(Font::MONOSPACE))
                .padding([6, 10])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::Calendar)),
        ]
        .spacing(6)
        .align_y(Alignment::Center)
        .padding([0, 12]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(44.0))
    .style(theme::rail_container(palette, false, false));

    column![vertical_space(), bar]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn dynamic_island_layer(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let fg = Color::from_rgb8(0xf5, 0xf6, 0xfa);
    let muted = Color::from_rgb8(0xb2, 0xb7, 0xc6);

    let content: Element<'_, Message> = if state.dynamic_island_expanded {
        column![
            row![
                icons::icon(icons::ICO_ZAP, 14.0, fg),
                text("Ankora Durum Kapsülü").size(12).color(fg),
                horizontal_space(),
                button(icons::icon(icons::ICO_CLOSE, 13.0, muted))
                    .padding(2)
                    .style(theme::ghost_button(palette))
                    .on_press(Message::ToggleDynamicIslandExpanded),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                text(format!("CPU %{:.0}", state.telemetry.cpu_percent))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(fg),
                text(format!("RAM {:.1} GB", state.telemetry.memory.used_gb()))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(fg),
                text(format!("Ses %{}", state.config.volume_percent))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(muted),
            ]
            .spacing(12),
            row![
                button(text("Hızlı Ayarlar").size(11))
                    .padding([4, 8])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
                button(text("Bildirimler").size(11))
                    .padding([4, 8])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::ToggleOverlay(ActiveOverlay::NotificationCenter)),
            ]
            .spacing(6),
        ]
        .spacing(8)
        .into()
    } else {
        button(
            row![
                icons::icon(icons::ICO_ZAP, 13.0, fg),
                text("Ankora").size(11).color(fg),
                text(format!("CPU %{:.0}", state.telemetry.cpu_percent))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(muted),
                text(format!("RAM {:.1} GB", state.telemetry.memory.used_gb()))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(muted),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([4, 12])
        .style(theme::ghost_button(palette))
        .on_press(Message::ToggleDynamicIslandExpanded)
        .into()
    };

    column![
        container(
            container(content)
                .padding([4, 10])
                .style(theme::dynamic_island_pill(palette)),
        )
        .width(Length::Fill)
        .center_x(Length::Fill)
        .padding(Padding {
            top: 8.0,
            right: 0.0,
            bottom: 0.0,
            left: 0.0,
        }),
        vertical_space(),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
