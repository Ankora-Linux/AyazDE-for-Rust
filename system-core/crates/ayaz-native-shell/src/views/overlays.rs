use ayaz_sys::apps::{launcher_norm, MenuCategory};
use ayaz_sys::systemd::PowerAction;
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, slider, text, text_input, Space,
};
use iced::{Alignment, Background, Border, Color, Element, Font, Length, Padding};

use crate::assets;
use crate::icons;
use crate::state::{
    days_in_month, first_weekday_mon0, month_name_tr, static_menu_apps, AyazShell, Message,
    StaticMenuApp, WindowId,
};
use crate::theme::{
    danger_btn, flyout_style, ghost_btn, input_style, primary_btn, quiet_btn, rgba_hex,
    slider_style, surface_row, PaletteTokens,
};
use crate::views::{hairline_h, hairline_v};

pub fn dynamic_island_layer<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let pill = button(
        row![
            icons::icon(icons::ICO_ZAP, 13.0, t.accent),
            text("Ankora").size(12).color(t.text_primary),
            text(format!("RSS {:.0} MB", app.telemetry.self_rss_mb))
                .size(11)
                .font(Font::MONOSPACE)
                .color(t.text_secondary),
            text(format!(
                "RAM {}/{} MB",
                app.telemetry.mem_used_mb, app.telemetry.mem_total_mb
            ))
            .size(11)
            .font(Font::MONOSPACE)
            .color(t.text_muted),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([6, 14])
    .style(move |_, _| button::Style {
        background: Some(Background::Color(rgba_hex(0x11, 0x13, 0x18, 0.94))),
        text_color: t.text_primary,
        border: Border {
            color: t.border,
            width: 1.0,
            radius: 18.0.into(),
        },
        shadow: iced::Shadow {
            color: Color::from_rgba(0.0, 0.0, 0.0, 0.42),
            offset: iced::Vector::new(0.0, 6.0),
            blur_radius: 16.0,
        },
    })
    .on_press(Message::ToggleIslandExpanded);

    let mut stack_col = column![pill].spacing(8).align_x(Alignment::Center);

    if app.dynamic_island_expanded {
        let card = container(
            column![
                row![
                    icons::icon(icons::ICO_ISLAND, 14.0, t.accent),
                    text("Hızlı Denetim Kapsülü").size(13).color(t.text_primary),
                    horizontal_space(),
                    button(text("Gizle").size(11).color(t.text_secondary))
                        .padding([3, 8])
                        .style(quiet_btn(t, false))
                        .on_press(Message::ToggleDynamicIsland),
                    button(icons::icon(icons::ICO_CLOSE, 12.0, t.text_primary))
                        .padding([4, 6])
                        .style(ghost_btn(t, false))
                        .on_press(Message::ToggleIslandExpanded),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                row![
                    island_tile(icons::ICO_ZAP, "Bellek Temizle", Message::TrimHeap, t),
                    island_tile(icons::ICO_DND, "Rahatsız Etme", Message::ToggleDnd, t),
                ]
                .spacing(8),
                row![
                    island_tile(icons::ICO_CAMERA, "Ekran Alıntısı", Message::OpenWindow(WindowId::Screenshot), t),
                    island_tile(icons::ICO_LOCK, "Kilitle", Message::LockScreen, t),
                ]
                .spacing(8),
                row![
                    text(format!("RAM: {}/{} MB", app.telemetry.mem_used_mb, app.telemetry.mem_total_mb))
                        .size(11)
                        .font(Font::MONOSPACE)
                        .color(t.text_muted),
                    horizontal_space(),
                    button(text("Ayaz AI").size(11))
                        .padding([4, 10])
                        .style(primary_btn(t))
                        .on_press(Message::OpenWindow(WindowId::Ai)),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(10)
            .width(Length::Fixed(320.0)),
        )
        .padding(14)
        .style(move |_| flyout_style(t));
        stack_col = stack_col.push(card);
    }

    column![
        container(stack_col)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(Padding {
                top: 8.0,
                right: 0.0,
                bottom: 0.0,
                left: 0.0,
            }),
        Space::with_height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn island_tile<'a>(
    ico: &'static [u8],
    label: &'static str,
    msg: Message,
    t: PaletteTokens,
) -> Element<'a, Message> {
    button(
        row![
            icons::icon(ico, 14.0, t.accent),
            text(label).size(12).color(t.text_primary),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([9, 10])
    .style(quiet_btn(t, false))
    .on_press(msg)
    .into()
}

pub fn start_menu_overlay<'a>(
    app: &'a AyazShell,
    t: PaletteTokens,
    _top_inset: f32,
    bottom_inset: f32,
) -> Element<'a, Message> {
    let search_bar = container(
        row![
            icons::icon(icons::ICO_SEARCH, 15.0, t.text_muted),
            text_input("Uygulama, ayar veya dosya arayın...", &app.start_query)
                .on_input(Message::StartQueryChanged)
                .padding([6, 8])
                .size(13)
                .style(input_style(t)),
            container(text("Ctrl + Boşluk").size(10).color(t.text_muted))
                .padding([4, 7])
                .style(move |_| surface_row(t)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .padding([12, 14]);

    let all_static = static_menu_apps();
    let q_norm = launcher_norm(&app.start_query);

    let mut seen_names: std::collections::HashSet<String> = all_static
        .iter()
        .map(|a| launcher_norm(a.name))
        .collect();
    let ext_apps: Vec<&'a ayaz_sys::apps::DesktopApp> = app
        .installed_apps
        .iter()
        .filter(|d| seen_names.insert(launcher_norm(&d.name)))
        .collect();

    let cat_buttons: Vec<Element<'a, Message>> = MenuCategory::ALL
        .iter()
        .map(|cat| {
            let static_count = all_static
                .iter()
                .filter(|a| match cat {
                    MenuCategory::Favorites => a.favorite,
                    MenuCategory::All => true,
                    c => a.cats.contains(c),
                })
                .count();
            let ext_count = if matches!(cat, MenuCategory::Favorites) {
                0
            } else {
                ext_apps
                    .iter()
                    .filter(|d| match cat {
                        MenuCategory::All => true,
                        c => d.menu_category() == *c,
                    })
                    .take(24)
                    .count()
            };
            let count = static_count + ext_count;
            let active = app.start_cat == *cat && q_norm.is_empty();
            let ico = match cat {
                MenuCategory::Favorites => icons::ICO_STAR,
                MenuCategory::All => icons::ICO_GRID,
                MenuCategory::Internet => icons::ICO_GLOBE,
                MenuCategory::Office => icons::ICO_DOC,
                MenuCategory::Media => icons::ICO_PLAY,
                MenuCategory::Dev => icons::ICO_CODE,
                MenuCategory::Games => icons::ICO_GAME,
                MenuCategory::System => icons::ICO_SERVER,
                MenuCategory::Settings => icons::ICO_SLIDERS,
            };
            button(
                row![
                    icons::icon(ico, 14.0, if active { t.accent } else { t.text_secondary }),
                    text(cat.label()).size(12).color(t.text_primary),
                    horizontal_space(),
                    text(format!("{count}"))
                        .size(11)
                        .font(Font::MONOSPACE)
                        .color(t.text_muted),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(ghost_btn(t, active))
            .on_press(Message::SelectStartCat(*cat))
            .into()
        })
        .collect();

    enum MenuEntry<'m> {
        Static(StaticMenuApp),
        External(&'m ayaz_sys::apps::DesktopApp),
    }

    let mut filtered: Vec<MenuEntry<'a>> = all_static
        .into_iter()
        .filter(|a| {
            if !q_norm.is_empty() {
                launcher_norm(a.name).contains(&q_norm) || launcher_norm(a.desc).contains(&q_norm)
            } else {
                match app.start_cat {
                    MenuCategory::Favorites => a.favorite,
                    MenuCategory::All => true,
                    c => a.cats.contains(&c),
                }
            }
        })
        .map(MenuEntry::Static)
        .collect();

    let ext_matches = ext_apps
        .into_iter()
        .filter(|d| {
            if !q_norm.is_empty() {
                launcher_norm(&d.name).contains(&q_norm)
                    || launcher_norm(&d.comment).contains(&q_norm)
            } else {
                match app.start_cat {
                    MenuCategory::Favorites => false,
                    MenuCategory::All => true,
                    c => d.menu_category() == c,
                }
            }
        })
        .take(24)
        .map(MenuEntry::External);
    filtered.extend(ext_matches);

    let mut grid_rows: Vec<Element<'a, Message>> = Vec::new();
    for pair in filtered.chunks(2) {
        let mut r = row![].spacing(8).width(Length::Fill);
        for item in pair {
            let card = match item {
                MenuEntry::Static(st) => menu_app_card(app, st, t),
                MenuEntry::External(ext) => menu_ext_app_card(ext, t),
            };
            r = r.push(card);
        }
        if pair.len() == 1 {
            r = r.push(Space::new(Length::Fill, Length::Fixed(0.0)));
        }
        grid_rows.push(r.into());
    }
    if grid_rows.is_empty() {
        grid_rows.push(
            text("Bu aramaya uygun uygulama bulunamadı.")
                .size(12)
                .color(t.text_muted)
                .into(),
        );
    }

    let heading_label = if q_norm.is_empty() {
        app.start_cat.label().to_string()
    } else {
        format!("Arama: {}", app.start_query.trim())
    };

    let right_pane = column![
        row![
            text(heading_label).size(13).color(t.text_primary),
            horizontal_space(),
            text(format!("{} uygulama", filtered.len()))
                .size(11)
                .color(t.text_muted),
        ]
        .align_y(Alignment::Center),
        scrollable(column(grid_rows).spacing(8).width(Length::Fill)).height(Length::Fill),
    ]
    .spacing(10)
    .padding(12)
    .width(Length::Fill);

    let body = row![
            column(cat_buttons)
            .spacing(2)
            .padding(10)
            .width(Length::Fixed(218.0)),
        hairline_v(t),
        right_pane,
    ]
    .height(Length::Fill);

    let footer = container(
        row![
            row![
                assets::logo_widget(&app.assets, 22.0),
                column![
                    text(&app.username).size(12).color(t.text_primary),
                    text("Ankora Linux 5.2").size(10).color(t.text_muted),
                ]
                .spacing(1),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            horizontal_space(),
            button(icons::icon(icons::ICO_LOCK, 15.0, t.text_primary))
                .padding(7)
                .style(quiet_btn(t, false))
                .on_press(Message::PowerRequest(PowerAction::Lock)),
            button(icons::icon(icons::ICO_MOON, 15.0, t.text_primary))
                .padding(7)
                .style(quiet_btn(t, false))
                .on_press(Message::PowerRequest(PowerAction::Suspend)),
            button(icons::icon(icons::ICO_LOGOUT, 15.0, t.text_primary))
                .padding(7)
                .style(quiet_btn(t, false))
                .on_press(Message::PowerRequest(PowerAction::Logout)),
            button(icons::icon(icons::ICO_REFRESH, 15.0, t.text_primary))
                .padding(7)
                .style(quiet_btn(t, false))
                .on_press(Message::PowerRequest(PowerAction::Reboot)),
            button(icons::icon(icons::ICO_POWER, 15.0, t.danger))
                .padding(7)
                .style(danger_btn(t))
                .on_press(Message::PowerRequest(PowerAction::Poweroff)),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([10, 14]);

    let menu_card = container(
        column![search_bar, hairline_h(t), body, hairline_h(t), footer]
            .width(Length::Fixed(660.0))
            .height(Length::Fixed(500.0)),
    )
    .style(move |_| flyout_style(t));

    column![
        Space::with_height(Length::Fill),
        container(menu_card)
            .width(Length::Fill)
            .center_x(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 0.0,
                bottom: bottom_inset + 6.0,
                left: 0.0,
            }),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn menu_app_card<'a>(
    app: &'a AyazShell,
    item: &StaticMenuApp,
    t: PaletteTokens,
) -> Element<'a, Message> {
    let ico: Element<'a, Message> = match item.id {
        "files" => assets::svg_raw(assets::SVG_FILES, 22.0),
        "store" => assets::store_icon_widget(&app.assets, 22.0),
        "terminal" => assets::svg_raw(assets::SVG_TERMINAL, 22.0),
        "brave" => assets::svg_raw(assets::SVG_BRAVE, 22.0),
        "ai" | "welcome" | "doctor" => assets::logo_widget(&app.assets, 22.0),
        "taskmgr" => assets::svg_raw(assets::SVG_TASKMGR, 22.0),
        "notepad" => assets::svg_raw(assets::SVG_NOTES, 22.0),
        "calc" => icons::icon(icons::ICO_CALC, 20.0, t.text_primary),
        "settings" => assets::svg_raw(assets::SVG_SETTINGS, 22.0),
        "updater" => assets::svg_raw(assets::SVG_UPDATER, 22.0),
        "installer" => assets::svg_raw(assets::SVG_INSTALLER, 22.0),
        "screenshot" => assets::svg_raw(assets::SVG_SCREENSHOT, 22.0),
        "phone" => assets::svg_raw(assets::SVG_PHONE, 22.0),
        "webapp" => assets::svg_raw(assets::SVG_WEBAPP, 22.0),
        "gaming" => assets::svg_raw(assets::SVG_GAMING, 22.0),
        "flasher" => icons::icon(icons::ICO_USB, 20.0, t.text_primary),
        _ => icons::icon(icons::ICO_FLAG, 20.0, t.text_primary),
    };
    let msg = if let Some(win) = item.window {
        Message::OpenWindow(win)
    } else {
        Message::LaunchExternal(item.exec.unwrap_or("").to_string())
    };
    button(
        row![
            ico,
            column![
                text(item.name).size(12).color(t.text_primary),
                text(item.desc).size(10).color(t.text_muted),
            ]
            .spacing(1),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([8, 10])
    .style(quiet_btn(t, false))
    .on_press(msg)
    .into()
}

fn menu_ext_app_card<'a>(
    item: &'a ayaz_sys::apps::DesktopApp,
    t: PaletteTokens,
) -> Element<'a, Message> {
    let desc = if item.comment.trim().is_empty() {
        "Sistem Uygulaması"
    } else {
        item.comment.as_str()
    };
    button(
        row![
            icons::icon(icons::ICO_GRID, 20.0, t.text_secondary),
            column![
                text(&item.name).size(12).color(t.text_primary),
                text(desc).size(10).color(t.text_muted),
            ]
            .spacing(1),
        ]
        .spacing(10)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([8, 10])
    .style(quiet_btn(t, false))
    .on_press(Message::LaunchExternal(item.exec.clone()))
    .into()
}

pub fn quick_settings_overlay<'a>(
    app: &'a AyazShell,
    t: PaletteTokens,
    top_inset: f32,
    bottom_inset: f32,
) -> Element<'a, Message> {
    let wifi_sub = if app.network.connected {
        app.network.connection_kind.as_str()
    } else if app.network.wifi_enabled {
        "Açık"
    } else {
        "Kapalı"
    };
    let bt_sub = if app.bluetooth.powered {
        "Açık"
    } else {
        "Kapalı"
    };
    let theme_sub = match app.config.theme {
        ayaz_sys::config::ThemeMode::Light => "Açık Mod",
        ayaz_sys::config::ThemeMode::Dark => "Koyu Mod",
    };

    let card = container(
        column![
            row![
                text("Hızlı Ayarlar").size(13).color(t.text_primary),
                horizontal_space(),
                button(icons::icon(icons::ICO_CLOSE, 12.0, t.text_primary))
                    .padding([4, 6])
                    .style(ghost_btn(t, false))
                    .on_press(Message::CloseOverlays),
            ]
            .align_y(Alignment::Center),
            row![
                qs_tile(icons::ICO_WIFI, "Wi-Fi", wifi_sub, app.network.wifi_enabled, Message::ToggleWifi, t),
                qs_tile(icons::ICO_BLUETOOTH, "Bluetooth", bt_sub, app.bluetooth.powered, Message::ToggleBluetooth, t),
            ]
            .spacing(8),
            row![
                qs_tile(icons::ICO_MOON, "Gece Işığı", if app.config.night_light { "Açık" } else { "Kapalı" }, app.config.night_light, Message::ToggleNightLight, t),
                qs_tile(icons::ICO_SUN, "Tema", theme_sub, app.config.theme == ayaz_sys::config::ThemeMode::Light, Message::ToggleTheme, t),
            ]
            .spacing(8),
            row![
                qs_tile(icons::ICO_DND, "Odaklanma", if app.config.dnd_mode { "Açık" } else { "Kapalı" }, app.config.dnd_mode, Message::ToggleDnd, t),
                qs_tile(icons::ICO_ZAP, "Pil Tasarrufu", if app.config.battery_saver { "Açık" } else { "Kapalı" }, app.config.battery_saver, Message::ToggleBatterySaver, t),
            ]
            .spacing(8),
            hairline_h(t),
            row![
                button(icons::icon(
                    if app.audio.muted {
                        icons::ICO_VOLUME_MUTE
                    } else {
                        icons::ICO_VOLUME
                    },
                    15.0,
                    t.text_primary
                ))
                .padding(4)
                .style(ghost_btn(t, app.audio.muted))
                .on_press(Message::ToggleMute),
                slider(0..=100, app.audio.volume_percent, Message::VolumeChanged)
                    .style(slider_style(t)),
                text(format!("%{}", app.audio.volume_percent))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(t.text_secondary),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                icons::icon(icons::ICO_SUN, 15.0, t.text_primary),
                slider(20..=100, app.power.brightness_percent, Message::BrightnessChanged)
                    .style(slider_style(t)),
                text(format!("%{}", app.power.brightness_percent))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(t.text_secondary),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            if let Some(ref media) = app.media {
                let subtitle = if media.artist.is_empty() {
                    media.player.as_str()
                } else {
                    media.artist.as_str()
                };
                Element::from(
                    container(
                        column![
                            row![
                                column![
                                    text(&media.title).size(12).color(t.text_primary),
                                    text(subtitle).size(10).color(t.text_muted),
                                ]
                                .spacing(1)
                                .width(Length::Fill),
                            ]
                            .align_y(Alignment::Center),
                            row![
                                button(text("Önceki").size(10))
                                    .padding([4, 8])
                                    .style(quiet_btn(t, false))
                                    .on_press(Message::MprisCommand("previous")),
                                button(text(if media.playing { "Duraklat" } else { "Oynat" }).size(10))
                                    .padding([4, 10])
                                    .style(primary_btn(t))
                                    .on_press(Message::MprisCommand("play-pause")),
                                button(text("Sonraki").size(10))
                                    .padding([4, 8])
                                    .style(quiet_btn(t, false))
                                    .on_press(Message::MprisCommand("next")),
                            ]
                            .spacing(6),
                        ]
                        .spacing(6),
                    )
                    .padding([8, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t)),
                )
            } else {
                Space::with_height(0.0).into()
            },
            hairline_h(t),
            row![
                icons::icon(icons::ICO_BATTERY, 15.0, t.success),
                text(app.power.battery_state.clone())
                    .size(11)
                    .color(t.text_secondary),
                horizontal_space(),
                button(text("Güncelle").size(11))
                    .padding([4, 8])
                    .style(quiet_btn(t, false))
                    .on_press(Message::OpenWindow(WindowId::Updater)),
                button(text("Ayarlar").size(11))
                    .padding([4, 8])
                    .style(primary_btn(t))
                    .on_press(Message::OpenWindow(WindowId::Settings)),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .width(Length::Fixed(326.0)),
    )
    .padding(14)
    .style(move |_| flyout_style(t));

    if app.config.face == ayaz_sys::config::FaceId::Bostan
        || app.config.face == ayaz_sys::config::FaceId::Civata
    {
        column![
            row![horizontal_space(), card].padding(Padding {
                top: top_inset + 6.0,
                right: 14.0,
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
            row![horizontal_space(), card].padding(Padding {
                top: 0.0,
                right: 14.0,
                bottom: bottom_inset + 6.0,
                left: 0.0,
            }),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

fn qs_tile<'a>(
    ico: &'static [u8],
    title: &'static str,
    sub: &'a str,
    active: bool,
    msg: Message,
    t: PaletteTokens,
) -> Element<'a, Message> {
    button(
        row![
            icons::icon(ico, 15.0, if active { t.on_accent } else { t.text_primary }),
            column![
                text(title)
                    .size(12)
                    .color(if active { t.on_accent } else { t.text_primary }),
                text(sub)
                    .size(10)
                    .color(if active { t.on_accent } else { t.text_muted }),
            ]
            .spacing(1),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding([9, 10])
    .style(move |_, status| {
        if active {
            primary_btn(t)(&iced::Theme::Dark, status)
        } else {
            quiet_btn(t, false)(&iced::Theme::Dark, status)
        }
    })
    .on_press(msg)
    .into()
}

pub fn calendar_overlay<'a>(
    app: &'a AyazShell,
    t: PaletteTokens,
    top_inset: f32,
    bottom_inset: f32,
) -> Element<'a, Message> {
    let day_names = ["Pt", "Sa", "Ça", "Pe", "Cu", "Ct", "Pz"];
    let header_row = row(day_names
        .iter()
        .map(|d| {
            container(text(*d).size(10).color(t.text_muted))
                .width(Length::Fixed(34.0))
                .center_x(Length::Fixed(34.0))
                .into()
        })
        .collect::<Vec<Element<'a, Message>>>())
    .spacing(2);

    let first_offset = first_weekday_mon0(app.cal_year, app.cal_month);
    let total_days = days_in_month(app.cal_year, app.cal_month);
    let mut week_rows: Vec<Element<'a, Message>> = vec![header_row.into()];
    let total_slots = first_offset + total_days as usize;
    let num_weeks = total_slots.div_ceil(7);
    for w in 0..num_weeks {
        let mut r = row![].spacing(2);
        for dow in 0..7 {
            let slot = w * 7 + dow;
            if slot < first_offset || slot >= total_slots {
                r = r.push(Space::new(Length::Fixed(34.0), Length::Fixed(28.0)));
            } else {
                let day = (slot - first_offset + 1) as u32;
                let is_today = app.cal_year == app.clock.year
                    && app.cal_month == app.clock.month
                    && day == app.clock.day;
                r = r.push(
                    container(
                        text(format!("{day}"))
                            .size(11)
                            .font(Font::MONOSPACE)
                            .color(if is_today { t.on_accent } else { t.text_primary }),
                    )
                    .width(Length::Fixed(34.0))
                    .height(Length::Fixed(28.0))
                    .center_x(Length::Fixed(34.0))
                    .center_y(Length::Fixed(28.0))
                    .style(move |_| container::Style {
                        background: Some(Background::Color(if is_today {
                            t.accent
                        } else {
                            Color::TRANSPARENT
                        })),
                        border: Border {
                            radius: 6.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                );
            }
        }
        week_rows.push(r.into());
    }

    let notif_list: Element<'a, Message> = if app.notifications.is_empty() {
        text("Yeni bildirim yok.").size(11).color(t.text_muted).into()
    } else {
        column(
            app.notifications
                .iter()
                .map(|n| {
                    container(
                        column![
                            row![
                                text(&n.title).size(11).color(t.text_primary),
                                horizontal_space(),
                                text(&n.timestamp).size(10).color(t.text_muted),
                            ],
                            text(&n.body).size(10).color(t.text_secondary),
                        ]
                        .spacing(2),
                    )
                    .padding([6, 8])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(5)
        .into()
    };

    let card = container(
        column![
            text(&app.clock.time_hm).size(30).color(t.text_primary),
            text(&app.clock.date_full).size(12).color(t.text_secondary),
            hairline_h(t),
            row![
                text(format!("{} {}", month_name_tr(app.cal_month), app.cal_year))
                    .size(12)
                    .color(t.text_primary),
                horizontal_space(),
                button(text("<").size(12))
                    .padding([2, 8])
                    .style(quiet_btn(t, false))
                    .on_press(Message::CalPrevMonth),
                button(text(">").size(12))
                    .padding([2, 8])
                    .style(quiet_btn(t, false))
                    .on_press(Message::CalNextMonth),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
            column(week_rows).spacing(2),
            hairline_h(t),
            row![
                text("Sistem Bildirimleri").size(12).color(t.text_primary),
                horizontal_space(),
                button(text("Temizle").size(10))
                    .padding([3, 7])
                    .style(quiet_btn(t, false))
                    .on_press(Message::ClearNotifications),
            ]
            .align_y(Alignment::Center),
            notif_list,
        ]
        .spacing(8)
        .width(Length::Fixed(276.0)),
    )
    .padding(14)
    .style(move |_| flyout_style(t));

    if matches!(app.config.face, ayaz_sys::config::FaceId::Bostan | ayaz_sys::config::FaceId::Civata) {
        column![
            container(card)
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding(Padding {
                    top: top_inset + 6.0,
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
            row![horizontal_space(), card].padding(Padding {
                top: 0.0,
                right: 14.0,
                bottom: bottom_inset + 6.0,
                left: 0.0,
            }),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}

pub fn spotlight_overlay<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let hits = app.filtered_spotlight();
    let results: Vec<Element<'a, Message>> = if hits.is_empty() {
        vec![text("Eşleşen sonuç bulunamadı.").size(12).color(t.text_muted).into()]
    } else {
        hits.into_iter()
            .map(|(title, sub, msg)| {
                button(
                    row![
                        text(title).size(13).color(t.text_primary),
                        horizontal_space(),
                        text(sub).size(11).color(t.text_muted),
                    ]
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([9, 12])
                .style(ghost_btn(t, false))
                .on_press(msg)
                .into()
            })
            .collect()
    };

    let panel = container(
        column![
            row![
                icons::icon(icons::ICO_SEARCH, 16.0, t.accent),
                text_input("Uygulama, ayar veya dosya ara (Alt + Boşluk)...", &app.spotlight_query)
                    .on_input(Message::SpotlightQueryChanged)
                    .padding([8, 10])
                    .size(14)
                    .style(input_style(t)),
                button(icons::icon(icons::ICO_CLOSE, 13.0, t.text_primary))
                    .padding([6, 8])
                    .style(ghost_btn(t, false))
                    .on_press(Message::CloseOverlays),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            hairline_h(t),
            scrollable(column(results).spacing(4)).height(Length::Fixed(280.0)),
        ]
        .spacing(10)
        .width(Length::Fixed(580.0)),
    )
    .padding(14)
    .style(move |_| flyout_style(t));

    container(
        column![
            Space::with_height(Length::Fixed(84.0)),
            container(panel).width(Length::Fill).center_x(Length::Fill),
            Space::with_height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.03, 0.04, 0.06, 0.45))),
        ..container::Style::default()
    })
    .into()
}

pub fn ai_mini_overlay<'a>(
    app: &'a AyazShell,
    t: PaletteTokens,
    bottom_inset: f32,
) -> Element<'a, Message> {
    let feed = scrollable(
        column(
            app.ai_mini_log
                .iter()
                .map(|(who, msg)| {
                    container(
                        column![
                            text(who).size(10).color(t.accent_text),
                            text(msg).size(12).color(t.text_primary),
                        ]
                        .spacing(2),
                    )
                    .padding([7, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(6),
    )
    .height(Length::Fixed(180.0));

    let prompt_now = app.ai_mini_input.clone();
    let card = container(
        column![
            row![
                assets::logo_widget(&app.assets, 18.0),
                text("Ankora AI").size(13).color(t.text_primary),
                horizontal_space(),
                button(text("Pencere").size(11))
                    .padding([3, 8])
                    .style(quiet_btn(t, false))
                    .on_press(Message::OpenWindow(WindowId::Ai)),
                button(icons::icon(icons::ICO_CLOSE, 12.0, t.text_primary))
                    .padding([4, 6])
                    .style(ghost_btn(t, false))
                    .on_press(Message::CloseOverlays),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            row![
                button(text("Sistem Durumu").size(10))
                    .padding([4, 7])
                    .style(quiet_btn(t, false))
                    .on_press(Message::AiMiniSend("Sistem durumunu özetle".to_string())),
                button(text("Sistem Doktoru").size(10))
                    .padding([4, 7])
                    .style(quiet_btn(t, false))
                    .on_press(Message::AiMiniSend("Sistem doktoru özeti ver".to_string())),
            ]
            .spacing(6),
            feed,
            row![
                text_input("Kısa bir soru yazın...", &app.ai_mini_input)
                    .on_input(Message::AiMiniInputChanged)
                    .on_submit(Message::AiMiniSend(prompt_now.clone()))
                    .padding([6, 8])
                    .size(12)
                    .style(input_style(t)),
                button(text("Gönder").size(12))
                    .padding([6, 10])
                    .style(primary_btn(t))
                    .on_press(Message::AiMiniSend(prompt_now)),
            ]
            .spacing(6),
        ]
        .spacing(8)
        .width(Length::Fixed(332.0)),
    )
    .padding(12)
    .style(move |_| flyout_style(t));

    column![
        Space::with_height(Length::Fill),
        row![horizontal_space(), card].padding(Padding {
            top: 0.0,
            right: 14.0,
            bottom: bottom_inset + 8.0,
            left: 0.0,
        }),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

pub fn power_confirm_overlay<'a>(
    action: PowerAction,
    t: PaletteTokens,
) -> Element<'a, Message> {
    let label = match action {
        PowerAction::Reboot => "Bilgisayarı yeniden başlatmak istiyor musunuz?",
        PowerAction::Poweroff => "Bilgisayarı kapatmak istiyor musunuz?",
        _ => "Bu güç eylemini onaylıyor musunuz?",
    };
    let card = container(
        column![
            text("Güç Eylemi Onayı").size(15).color(t.text_primary),
            text(label).size(13).color(t.text_secondary),
            row![
                horizontal_space(),
                button(text("Vazgeç").size(12))
                    .padding([7, 14])
                    .style(quiet_btn(t, false))
                    .on_press(Message::PowerCancel),
                button(text("Onayla").size(12))
                    .padding([7, 14])
                    .style(danger_btn(t))
                    .on_press(Message::PowerConfirm),
            ]
            .spacing(8),
        ]
        .spacing(12)
        .width(Length::Fixed(360.0)),
    )
    .padding(18)
    .style(move |_| flyout_style(t));

    container(card)
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .style(|_| container::Style {
            background: Some(Background::Color(Color::from_rgba(0.02, 0.03, 0.05, 0.62))),
            ..container::Style::default()
        })
        .into()
}

pub fn lock_screen_overlay<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let batt = app
        .power
        .battery_percent
        .map(|p| format!("Pil: %{p}"))
        .unwrap_or_else(|| "AC".to_string());
    let wifi = if app.network.connected {
        "Bağlı"
    } else {
        "Çevrimdışı"
    };

    let top_bar = row![
        row![
            assets::logo_widget(&app.assets, 20.0),
            text("Ankora Linux").size(13).color(Color::WHITE),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        horizontal_space(),
        container(text(wifi).size(11).color(Color::WHITE))
            .padding([4, 10])
            .style(|_| container::Style {
                background: Some(Background::Color(rgba_hex(0xff, 0xff, 0xff, 0.14))),
                border: Border {
                    color: rgba_hex(0xff, 0xff, 0xff, 0.22),
                    width: 1.0,
                    radius: 999.0.into(),
                },
                ..container::Style::default()
            }),
        container(text(batt).size(11).color(Color::WHITE))
            .padding([4, 10])
            .style(|_| container::Style {
                background: Some(Background::Color(rgba_hex(0xff, 0xff, 0xff, 0.14))),
                border: Border {
                    color: rgba_hex(0xff, 0xff, 0xff, 0.22),
                    width: 1.0,
                    radius: 999.0.into(),
                },
                ..container::Style::default()
            }),
    ]
    .spacing(8)
    .width(Length::Fill)
    .padding([18, 26])
    .align_y(Alignment::Center);

    let pass_field = text_input("PIN veya Enter...", &app.lock_input)
        .secure(!app.lock_show_pass)
        .on_input(Message::LockInputChanged)
        .on_submit(Message::LockSubmit)
        .padding([10, 14])
        .size(14)
        .width(Length::Fixed(220.0))
        .style(move |_, _| iced::widget::text_input::Style {
            background: Background::Color(rgba_hex(0xff, 0xff, 0xff, 0.16)),
            border: Border {
                color: rgba_hex(0xff, 0xff, 0xff, 0.30),
                width: 1.0,
                radius: 999.0.into(),
            },
            icon: Color::WHITE,
            placeholder: rgba_hex(0xff, 0xff, 0xff, 0.72),
            value: Color::WHITE,
            selection: rgba_hex(0x25, 0x63, 0xeb, 0.5),
        });

    let center = column![
        text(&app.clock.time_hm).size(72).color(Color::WHITE),
        text(&app.clock.date_full)
            .size(16)
            .color(rgba_hex(0xff, 0xff, 0xff, 0.88)),
        Space::with_height(26.0),
        assets::logo_widget(&app.assets, 64.0),
        text(&app.username).size(15).color(Color::WHITE),
        Space::with_height(8.0),
        row![
            pass_field,
            button(icons::icon(icons::ICO_EYE, 15.0, Color::WHITE))
                .padding([10, 10])
                .style(|_, _| button::Style {
                    background: Some(Background::Color(rgba_hex(0xff, 0xff, 0xff, 0.14))),
                    text_color: Color::WHITE,
                    border: Border {
                        color: rgba_hex(0xff, 0xff, 0xff, 0.24),
                        width: 1.0,
                        radius: 999.0.into(),
                    },
                    shadow: iced::Shadow::default(),
                })
                .on_press(Message::ToggleLockShowPass),
            button(icons::icon(icons::ICO_ARROW_RIGHT, 16.0, Color::WHITE))
                .padding([10, 12])
                .style(|_, _| button::Style {
                    background: Some(Background::Color(rgba_hex(0xff, 0xff, 0xff, 0.24))),
                    text_color: Color::WHITE,
                    border: Border {
                        color: rgba_hex(0xff, 0xff, 0xff, 0.34),
                        width: 1.0,
                        radius: 999.0.into(),
                    },
                    shadow: iced::Shadow::default(),
                })
                .on_press(Message::LockSubmit),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        if !app.lock_error.is_empty() {
            text(&app.lock_error).size(12).color(t.danger)
        } else {
            text(if app.config.lock_pin_hash.is_empty() {
                "Kilidi açmak için Enter tuşuna basın"
            } else {
                ""
            })
            .size(11)
            .color(rgba_hex(0xff, 0xff, 0xff, 0.72))
        },
    ]
    .spacing(8)
    .align_x(Alignment::Center);

    let power_bar = row![
        lock_power_pill(icons::ICO_MOON, "Askıya Al", Message::PowerRequest(PowerAction::Suspend)),
        lock_power_pill(icons::ICO_REFRESH, "Yeniden Başlat", Message::PowerRequest(PowerAction::Reboot)),
        lock_power_pill(icons::ICO_POWER, "Kapat", Message::PowerRequest(PowerAction::Poweroff)),
    ]
    .spacing(12)
    .align_y(Alignment::Center);

    container(
        column![
            top_bar,
            Space::with_height(Length::Fill),
            container(center).width(Length::Fill).center_x(Length::Fill),
            Space::with_height(Length::Fill),
            container(power_bar)
                .width(Length::Fill)
                .center_x(Length::Fill)
                .padding(Padding {
                    top: 0.0,
                    right: 0.0,
                    bottom: 24.0,
                    left: 0.0,
                }),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .style(|_| container::Style {
        background: Some(Background::Color(Color::from_rgba(0.04, 0.06, 0.09, 0.72))),
        ..container::Style::default()
    })
    .into()
}

fn lock_power_pill<'a>(
    ico: &'static [u8],
    label: &'static str,
    msg: Message,
) -> Element<'a, Message> {
    button(
        row![
            icons::icon(ico, 14.0, Color::WHITE),
            text(label).size(12).color(Color::WHITE),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([8, 16])
    .style(|_, _| button::Style {
        background: Some(Background::Color(rgba_hex(0xff, 0xff, 0xff, 0.14))),
        text_color: Color::WHITE,
        border: Border {
            color: rgba_hex(0xff, 0xff, 0xff, 0.24),
            width: 1.0,
            radius: 999.0.into(),
        },
        shadow: iced::Shadow::default(),
    })
    .on_press(msg)
    .into()
}
