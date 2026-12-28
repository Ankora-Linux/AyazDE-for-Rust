use crate::assets;
use crate::icons;
use crate::state::{
    command_search_id, start_search_id, turkish_month_name, ActiveOverlay, AyazShell, Message,
    SnapZone, StartCategory, WindowId, BUILTIN_APPS,
};
use crate::theme::{self, AyazPalette};
use ayaz_core::{FaceId, PowerAction, ShelfEdge};
use chrono::{Datelike, NaiveDate};
use iced::widget::{
    button, column, container, horizontal_space, mouse_area, opaque, row, scrollable, slider,
    text, text_input, vertical_space,
};
use iced::{Alignment, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Option<Element<'_, Message>> {
    let overlay = state.active_overlay;
    if overlay == ActiveOverlay::None {
        return None;
    }

    let card: Element<'_, Message> = match overlay {
        ActiveOverlay::StartMenu => start_menu_card(state, palette),
        ActiveOverlay::QuickSettings => quick_settings_card(state, palette),
        ActiveOverlay::NotificationCenter => notification_center_card(state, palette),
        ActiveOverlay::Calendar => calendar_card(state, palette),
        ActiveOverlay::CommandPalette => command_palette_card(state, palette),
        ActiveOverlay::WindowSwitcher => window_switcher_card(state, palette),
        ActiveOverlay::AiMini => ai_mini_card(state, palette),
        ActiveOverlay::SnapMenu(win_id) => snap_menu_card(palette, win_id),
        ActiveOverlay::DesktopContextMenu => context_menu_card(state, palette),
        ActiveOverlay::None => return None,
    };

    let positioned = place_overlay(state, overlay, opaque(card));
    let scrim_alpha = match overlay {
        ActiveOverlay::CommandPalette | ActiveOverlay::WindowSwitcher => 0.45,
        _ => 0.14,
    };

    Some(
        opaque(
            mouse_area(
                container(positioned)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .style(theme::backdrop_scrim(scrim_alpha)),
            )
            .on_press(Message::CloseOverlay),
        )
        .into(),
    )
}

fn place_overlay<'a>(
    state: &'a AyazShell,
    overlay: ActiveOverlay,
    card: Element<'a, Message>,
) -> Element<'a, Message> {
    let kiyi_left = state.config.face == FaceId::Kiyi && state.config.shelf_edge == ShelfEdge::Left;
    match overlay {
        ActiveOverlay::StartMenu => {
            if kiyi_left {
                container(card)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .padding(Padding {
                        top: 12.0,
                        right: 12.0,
                        bottom: 12.0,
                        left: 68.0,
                    })
                    .into()
            } else {
                container(card)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .padding(16)
                    .into()
            }
        }
        ActiveOverlay::QuickSettings
        | ActiveOverlay::Calendar
        | ActiveOverlay::NotificationCenter
        | ActiveOverlay::AiMini => {
            if kiyi_left {
                column![
                    vertical_space(),
                    container(card).padding(Padding {
                        top: 12.0,
                        right: 12.0,
                        bottom: 12.0,
                        left: 68.0,
                    }),
                ]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            } else {
                column![
                    vertical_space(),
                    row![
                        horizontal_space(),
                        container(card).padding(Padding {
                            top: 12.0,
                            right: 16.0,
                            bottom: 64.0,
                            left: 16.0,
                        }),
                    ],
                ]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
            }
        }
        _ => container(card)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(24)
            .into(),
    }
}

fn app_icon_el<'a>(state: &AyazShell, win_id: WindowId, size: f32) -> Element<'a, Message> {
    match win_id {
        WindowId::Store => assets::store_img(&state.store_icon_handle, size).into(),
        WindowId::Ai | WindowId::Welcome => assets::logo_img(&state.logo_handle, size).into(),
        other => match other.icon_bytes() {
            Some(bytes) => assets::app_svg(bytes, size).into(),
            None => assets::app_svg(assets::SVG_APPS, size).into(),
        },
    }
}

fn category_icon(cat: StartCategory) -> &'static [u8] {
    match cat {
        StartCategory::Favorites => icons::ICO_STAR,
        StartCategory::All => icons::ICO_GRID,
        StartCategory::Internet => icons::ICO_GLOBE,
        StartCategory::Office => icons::ICO_FILE,
        StartCategory::Media => icons::ICO_PLAY,
        StartCategory::Dev => icons::ICO_CODE,
        StartCategory::Games => icons::ICO_GAMEPAD,
        StartCategory::System => icons::ICO_SERVER,
        StartCategory::Settings => icons::ICO_SETTINGS,
    }
}

fn start_menu_card(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let is_civata = state.is_civata();

    // 1. Top search bar
    let search_bar = row![
        icons::icon(icons::ICO_SEARCH, 16.0, palette.text_muted),
        text_input("Uygulama, ayar veya dosya arayın", &state.start_search)
            .id(start_search_id())
            .on_input(Message::StartSearchChanged)
            .on_submit(Message::LaunchFirstStartResult)
            .padding([8, 10])
            .size(13)
            .style(theme::search_input(palette)),
        container(text("Ctrl + Boşluk").size(10).font(Font::MONOSPACE))
            .padding([4, 8])
            .style(theme::keycap_container(palette)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    // 2. Left category sidebar with real counts
    let mut cat_col = column![].spacing(4).width(Length::Fixed(180.0));
    for (cat, label) in StartCategory::ALL {
        let active = state.start_category == cat && state.start_search.trim().is_empty();
        let count = count_for_start_category(state, cat);
        cat_col = cat_col.push(
            button(
                row![
                    icons::icon(
                        category_icon(cat),
                        14.0,
                        if active {
                            palette.text_primary
                        } else {
                            palette.text_secondary
                        }
                    ),
                    text(label).size(12),
                    horizontal_space(),
                    if count > 0 {
                        text(count.to_string())
                            .size(11)
                            .font(Font::MONOSPACE)
                            .color(palette.text_muted)
                    } else {
                        text("").size(11)
                    },
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::start_cat_button(palette, active))
            .on_press(Message::SelectStartCategory(cat)),
        );
    }

    // 3. Right 2-column app grid
    let builtins = state.filtered_builtin_apps();
    let externals = state.filtered_external_apps();
    let total_found = builtins.len() + externals.len();

    let mut cards: Vec<Element<'_, Message>> = Vec::new();
    for item in builtins {
        cards.push(
            button(
                row![
                    app_icon_el(state, item.window, 28.0),
                    column![
                        text(item.title).size(12).color(palette.text_primary),
                        text(item.subtitle).size(10).color(palette.text_secondary),
                    ]
                    .spacing(2),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([10, 12])
            .style(theme::app_tile_button(palette))
            .on_press(Message::OpenWindow(item.window))
            .into(),
        );
    }
    for (idx, app) in externals {
        cards.push(
            button(
                row![
                    assets::app_svg(assets::SVG_APPS, 24.0),
                    column![
                        text(&app.name).size(12).color(palette.text_primary),
                        text(&app.category).size(10).color(palette.text_secondary),
                    ]
                    .spacing(2),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([10, 12])
            .style(theme::app_tile_button(palette))
            .on_press(Message::LaunchExternalApp(idx))
            .into(),
        );
    }

    let mut grid_col = column![].spacing(8).width(Length::Fill);
    if cards.is_empty() {
        grid_col = grid_col.push(
            container(
                text("Bu kategori veya aramada eşleşen uygulama yok")
                    .size(12)
                    .color(palette.text_secondary),
            )
            .padding(16)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else {
        let mut iter = cards.into_iter();
        while let Some(left) = iter.next() {
            let right = iter
                .next()
                .unwrap_or_else(|| horizontal_space().width(Length::Fill).into());
            grid_col = grid_col.push(row![left, right].spacing(8).width(Length::Fill));
        }
    }

    let cat_title = StartCategory::ALL
        .iter()
        .find(|(c, _)| *c == state.start_category)
        .map(|(_, l)| *l)
        .unwrap_or("Uygulamalar");

    let right_pane = column![
        row![
            text(cat_title).size(13).color(palette.text_primary),
            text(format!("{total_found} Uygulama"))
                .size(11)
                .color(palette.text_muted),
            horizontal_space(),
            button(
                text(if state.start_category == StartCategory::All {
                    "Sık Kullanılanlar"
                } else {
                    "Tümü"
                })
                .size(11),
            )
            .padding([4, 8])
            .style(theme::ghost_button(palette))
            .on_press(Message::SelectStartCategory(
                if state.start_category == StartCategory::All {
                    StartCategory::Favorites
                } else {
                    StartCategory::All
                },
            )),
            button(text("Mağaza").size(11))
                .padding([4, 8])
                .style(theme::ghost_button(palette))
                .on_press(Message::OpenWindow(WindowId::Store)),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        scrollable(container(grid_col).padding(Padding {
            top: 0.0,
            right: 8.0,
            bottom: 0.0,
            left: 0.0,
        }))
        .height(Length::Fixed(310.0)),
        container(
            row![
                button(
                    row![
                        icons::icon(icons::ICO_FILE, 13.0, palette.text_secondary),
                        text("Sistem Rehberi").size(11),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([5, 8])
                .style(theme::subtle_button(palette))
                .on_press(Message::OpenWindow(WindowId::Guide)),
                button(
                    row![
                        icons::icon(icons::ICO_REFRESH, 13.0, palette.text_secondary),
                        text("Yenile").size(11),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([5, 8])
                .style(theme::subtle_button(palette))
                .on_press(Message::RefreshSystem),
                button(
                    row![
                        icons::icon(icons::ICO_DOWNLOAD, 13.0, palette.text_secondary),
                        text("Güncelle").size(11),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([5, 8])
                .style(theme::subtle_button(palette))
                .on_press(Message::OpenWindow(WindowId::Updater)),
                button(
                    row![
                        icons::icon(icons::ICO_ALERT, 13.0, palette.text_secondary),
                        text("Bildir").size(11),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([5, 8])
                .style(theme::subtle_button(palette))
                .on_press(Message::OpenWindow(WindowId::TaskMgr)),
            ]
            .spacing(6),
        )
        .padding([8, 0]),
    ]
    .spacing(10)
    .width(Length::Fill);

    // 4. Footer user profile + 5 power actions
    let mut footer_col = column![].spacing(8);
    if let Some(action) = state.pending_power_confirm {
        let label = match action {
            PowerAction::Reboot => "Bilgisayar yeniden başlatılsın mı?",
            PowerAction::PowerOff => "Bilgisayar kapatılsın mı?",
            _ => "İşlem onaylansın mı?",
        };
        footer_col = footer_col.push(
            container(
                row![
                    icons::icon(icons::ICO_ALERT, 15.0, palette.danger),
                    text(label).size(12).color(palette.text_primary),
                    horizontal_space(),
                    button(text("Vazgeç").size(11))
                        .padding([5, 10])
                        .style(theme::subtle_button(palette))
                        .on_press(Message::CancelPower),
                    button(text("Onayla").size(11))
                        .padding([5, 10])
                        .style(theme::danger_confirm_button(palette))
                        .on_press(Message::ConfirmPower),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::confirm_container(palette)),
        );
    }

    footer_col = footer_col.push(
        row![
            assets::logo_img(&state.logo_handle, 26.0),
            column![
                text(&state.telemetry.username)
                    .size(12)
                    .color(palette.text_primary),
                text("Ankora Linux 5.2.0 (Spark)")
                    .size(10)
                    .color(palette.text_secondary),
            ]
            .spacing(1),
            horizontal_space(),
            power_icon_btn(palette, icons::ICO_LOCK, PowerAction::Lock, false),
            power_icon_btn(palette, icons::ICO_MOON, PowerAction::Suspend, false),
            power_icon_btn(palette, icons::ICO_REBOOT, PowerAction::Reboot, false),
            power_icon_btn(palette, icons::ICO_POWER, PowerAction::PowerOff, true),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );

    container(
        column![
            search_bar,
            container(text(""))
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(theme::hairline_container(palette)),
            row![cat_col, right_pane].spacing(14),
            container(text(""))
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(theme::hairline_container(palette)),
            footer_col,
        ]
        .spacing(12),
    )
    .width(Length::Fixed(660.0))
    .padding(16)
    .style(theme::flyout_card(palette, is_civata, 16.0))
    .into()
}

fn power_icon_btn(
    palette: AyazPalette,
    ico: &'static [u8],
    action: PowerAction,
    danger: bool,
) -> Element<'static, Message> {
    let btn = button(icons::icon(
        ico,
        15.0,
        if danger {
            palette.danger
        } else {
            palette.text_primary
        },
    ))
    .padding([7, 9]);
    let btn = if danger {
        btn.style(theme::danger_button(palette))
    } else {
        btn.style(theme::subtle_button(palette))
    };
    btn.on_press(Message::RequestPower(action)).into()
}

fn count_for_start_category(state: &AyazShell, cat: StartCategory) -> usize {
    let b = BUILTIN_APPS
        .iter()
        .filter(|i| match cat {
            StartCategory::Favorites => i.favorite,
            StartCategory::All => true,
            other => i.category == other,
        })
        .count();
    let e = state
        .apps
        .iter()
        .filter(|a| match cat {
            StartCategory::Favorites => false,
            StartCategory::All => true,
            StartCategory::Internet => a.category == "İnternet",
            StartCategory::Office => a.category == "Ofis",
            StartCategory::Media => a.category == "Medya",
            StartCategory::Dev => a.category == "Geliştirme",
            StartCategory::Games => a.category == "Oyun",
            StartCategory::System => a.category == "Sistem" || a.category == "Araçlar",
            StartCategory::Settings => a.category == "Ayarlar",
        })
        .count();
    b + e
}

fn qs_tile<'a>(
    palette: AyazPalette,
    ico: &'static [u8],
    title: &'a str,
    subtitle: &'a str,
    active: bool,
    on_press: Message,
) -> Element<'a, Message> {
    let fg = if active {
        palette.accent_text
    } else {
        palette.text_primary
    };
    let sub = if active {
        palette.accent_text
    } else {
        palette.text_secondary
    };
    button(
        column![
            icons::icon(ico, 16.0, fg),
            column![
                text(title).size(11).color(fg),
                text(subtitle).size(10).color(sub),
            ]
            .spacing(1),
        ]
        .spacing(6),
    )
    .width(Length::Fill)
    .height(Length::Fixed(64.0))
    .padding([8, 10])
    .style(theme::qs_tile_button(palette, active))
    .on_press(on_press)
    .into()
}

fn quick_settings_card(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let is_civata = state.is_civata();
    let theme_sub = state.config.theme_preset.label();

    let grid = column![
        row![
            qs_tile(
                palette,
                icons::ICO_WIFI,
                "Wi-Fi",
                &state.network.label,
                state.network.connected,
                Message::OpenWindow(WindowId::Settings),
            ),
            qs_tile(
                palette,
                icons::ICO_BLUETOOTH,
                "Bluetooth",
                &state.bluetooth.label,
                state.bluetooth.present,
                Message::OpenWindow(WindowId::Settings),
            ),
            qs_tile(
                palette,
                icons::ICO_MOON,
                "Gece Işığı",
                if state.config.night_light {
                    "Açık"
                } else {
                    "Kapalı"
                },
                state.config.night_light,
                Message::ToggleNightLight,
            ),
        ]
        .spacing(8),
        row![
            qs_tile(
                palette,
                icons::ICO_SUN,
                "Tema",
                theme_sub,
                state.config.theme_preset.is_light(),
                Message::ToggleTheme,
            ),
            qs_tile(
                palette,
                icons::ICO_FOCUS,
                "Odaklanma",
                if state.config.focus_mode {
                    "Açık"
                } else {
                    "Kapalı"
                },
                state.config.focus_mode,
                Message::ToggleFocusMode,
            ),
            qs_tile(
                palette,
                icons::ICO_ZAP,
                "Pil Tasarrufu",
                if state.config.battery_saver {
                    "Açık"
                } else {
                    "Kapalı"
                },
                state.config.battery_saver,
                Message::ToggleBatterySaver,
            ),
        ]
        .spacing(8),
        row![
            qs_tile(
                palette,
                icons::ICO_ISLAND,
                "Dinamik Ada",
                if state.config.dynamic_island {
                    "Açık"
                } else {
                    "Kapalı"
                },
                state.config.dynamic_island,
                Message::ToggleDynamicIsland,
            ),
            qs_tile(
                palette,
                icons::ICO_LAYOUT,
                "Raf Konumu",
                if state.config.shelf_edge == ShelfEdge::Left {
                    "Sol"
                } else {
                    "Alt"
                },
                false,
                Message::ToggleShelfEdge,
            ),
            horizontal_space().width(Length::Fill),
        ]
        .spacing(8),
    ]
    .spacing(8);

    let sliders_box = container(
        column![
            row![
                button(icons::icon(
                    if state.config.volume_muted {
                        icons::ICO_VOLUME_MUTE
                    } else {
                        icons::ICO_VOLUME
                    },
                    16.0,
                    palette.text_secondary
                ))
                .padding(4)
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleMute),
                slider(0..=100, state.config.volume_percent, Message::SetVolume)
                    .style(theme::ayaz_slider(palette)),
                text(format!("%{}", state.config.volume_percent))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .width(Length::Fixed(38.0)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                icons::icon(icons::ICO_SUN, 16.0, palette.text_secondary),
                slider(
                    20..=100,
                    state.config.brightness_percent,
                    Message::SetBrightness
                )
                .style(theme::ayaz_slider(palette)),
                text(format!("%{}", state.config.brightness_percent))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .width(Length::Fixed(38.0)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(10),
    )
    .padding([10, 12])
    .style(theme::card_container(palette));

    let footer = row![
        icons::icon(icons::ICO_BATTERY, 15.0, palette.text_secondary),
        text(&state.battery.label)
            .size(11)
            .color(palette.text_secondary),
        horizontal_space(),
        button(icons::icon(icons::ICO_REFRESH, 14.0, palette.text_secondary))
            .padding([5, 7])
            .style(theme::subtle_button(palette))
            .on_press(Message::RefreshSystem),
        button(icons::icon(icons::ICO_SETTINGS, 14.0, palette.text_secondary))
            .padding([5, 7])
            .style(theme::subtle_button(palette))
            .on_press(Message::OpenWindow(WindowId::Settings)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    container(
        column![
            row![
                text("Hızlı Ayarlar").size(14).color(palette.text_primary),
                horizontal_space(),
                button(text("Esc").size(10).font(Font::MONOSPACE))
                    .padding([3, 7])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::CloseOverlay),
            ]
            .align_y(Alignment::Center),
            grid,
            sliders_box,
            footer,
        ]
        .spacing(12),
    )
    .width(Length::Fixed(392.0))
    .padding(16)
    .style(theme::flyout_card(palette, is_civata, 14.0))
    .into()
}

fn notification_center_card(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let is_civata = state.is_civata();

    let body: Element<'_, Message> = if state.notifications.is_empty() {
        container(
            column![
                icons::icon(icons::ICO_INBOX, 28.0, palette.text_muted),
                text("Yeni Bildirim Yok")
                    .size(13)
                    .color(palette.text_primary),
                text("Uygulama ve sistem bildirimleri burada toplanır.")
                    .size(11)
                    .color(palette.text_secondary),
            ]
            .spacing(6)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fixed(240.0))
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
    } else {
        let mut list = column![].spacing(8);
        for item in &state.notifications {
            list = list.push(
                container(
                    column![
                        row![
                            text(&item.title).size(12).color(palette.text_primary),
                            horizontal_space(),
                            text(&item.time)
                                .size(10)
                                .font(Font::MONOSPACE)
                                .color(palette.text_muted),
                        ],
                        text(&item.body).size(11).color(palette.text_secondary),
                    ]
                    .spacing(4),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(theme::card_container(palette)),
            );
        }
        scrollable(list).height(Length::Fixed(240.0)).into()
    };

    container(
        column![
            row![
                icons::icon(icons::ICO_BELL, 16.0, palette.text_primary),
                text("Bildirim Merkezi").size(14).color(palette.text_primary),
                horizontal_space(),
                button(text("Tümünü Temizle").size(11))
                    .padding([4, 8])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::ClearNotifications),
                button(icons::icon(icons::ICO_CLOSE, 14.0, palette.text_secondary))
                    .padding(4)
                    .style(theme::ghost_button(palette))
                    .on_press(Message::CloseOverlay),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            body,
        ]
        .spacing(12),
    )
    .width(Length::Fixed(348.0))
    .padding(16)
    .style(theme::flyout_card(palette, is_civata, 14.0))
    .into()
}

fn calendar_card(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let is_civata = state.is_civata();
    let first_of_month = NaiveDate::from_ymd_opt(state.calendar_year, state.calendar_month, 1)
        .unwrap_or(NaiveDate::MIN);
    let offset = first_of_month.weekday().num_days_from_monday();
    let next_month_first = if state.calendar_month == 12 {
        NaiveDate::from_ymd_opt(state.calendar_year + 1, 1, 1)
    } else {
        NaiveDate::from_ymd_opt(state.calendar_year, state.calendar_month + 1, 1)
    };
    let days_in_month = next_month_first
        .and_then(|d| d.pred_opt())
        .map(|d| d.day())
        .unwrap_or(30);

    let day_headers = ["Pt", "Sa", "Ça", "Pe", "Cu", "Ct", "Pz"];
    let mut head_row = row![].spacing(4);
    for dh in day_headers {
        head_row = head_row.push(
            container(text(dh).size(11).color(palette.text_muted))
                .width(Length::Fixed(36.0))
                .center_x(Length::Fill),
        );
    }

    let mut weeks_col = column![head_row].spacing(4);
    let mut cells: Vec<Option<u32>> = vec![None; offset as usize];
    for d in 1..=days_in_month {
        cells.push(Some(d));
    }
    while cells.len() % 7 != 0 {
        cells.push(None);
    }

    let today = chrono::Local::now();
    for chunk in cells.chunks(7) {
        let mut r = row![].spacing(4);
        for cell in chunk {
            let el: Element<'_, Message> = match cell {
                Some(day) => {
                    let is_today = today.year() == state.calendar_year
                        && today.month() == state.calendar_month
                        && today.day() == *day;
                    container(
                        text(day.to_string())
                            .size(11)
                            .font(Font::MONOSPACE)
                            .color(if is_today {
                                palette.accent_text
                            } else {
                                palette.text_primary
                            }),
                    )
                    .width(Length::Fixed(36.0))
                    .height(Length::Fixed(28.0))
                    .center_x(Length::Fill)
                    .center_y(Length::Fill)
                    .style(if is_today {
                        theme::badge_container(palette.accent, palette.accent_text, 6.0)
                    } else {
                        theme::badge_container(palette.panel, palette.text_primary, 6.0)
                    })
                    .into()
                }
                None => container(text(""))
                    .width(Length::Fixed(36.0))
                    .height(Length::Fixed(28.0))
                    .into(),
            };
            r = r.push(el);
        }
        weeks_col = weeks_col.push(r);
    }

    container(
        column![
            text(&state.clock_time).size(28).font(Font::MONOSPACE),
            text(&state.clock_date_long)
                .size(12)
                .color(palette.text_secondary),
            row![
                text(format!(
                    "{} {}",
                    turkish_month_name(state.calendar_month),
                    state.calendar_year
                ))
                .size(13)
                .color(palette.text_primary),
                horizontal_space(),
                button(text("<").size(12))
                    .padding([3, 8])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::CalendarPrevMonth),
                button(text(">").size(12))
                    .padding([3, 8])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::CalendarNextMonth),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
            weeks_col,
            container(
                column![
                    text("Bugün Ne Var").size(11).color(palette.text_muted),
                    text("Bugün için açık görev yok.")
                        .size(11)
                        .color(palette.text_secondary),
                ]
                .spacing(4),
            )
            .padding(10)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        ]
        .spacing(10),
    )
    .width(Length::Fixed(316.0))
    .padding(16)
    .style(theme::flyout_card(palette, is_civata, 14.0))
    .into()
}

fn command_palette_card(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let q = state.cmd_query.trim().to_lowercase();
    let mut results = column![].spacing(4);
    for item in BUILTIN_APPS.iter().filter(|b| {
        q.is_empty()
            || b.title.to_lowercase().contains(&q)
            || b.subtitle.to_lowercase().contains(&q)
    }) {
        results = results.push(
            button(
                row![
                    app_icon_el(state, item.window, 20.0),
                    text(item.title).size(13),
                    horizontal_space(),
                    text(item.subtitle).size(11).color(palette.text_secondary),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(theme::shelf_button(palette, false))
            .on_press(Message::OpenWindow(item.window)),
        );
    }

    container(
        column![
            row![
                container(text("Komut").size(11).color(palette.accent_text))
                    .padding([3, 8])
                    .style(theme::badge_container(
                        palette.accent,
                        palette.accent_text,
                        6.0
                    )),
                text_input("Uygulama veya ayar ara", &state.cmd_query)
                    .id(command_search_id())
                    .on_input(Message::CommandQueryChanged)
                    .on_submit(Message::ExecuteFirstCommand)
                    .padding([8, 10])
                    .size(14)
                    .style(theme::search_input(palette)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            scrollable(results).height(Length::Fixed(280.0)),
            row![
                text("Enter açar").size(11).color(palette.text_muted),
                horizontal_space(),
                text("Esc kapatır").size(11).color(palette.text_muted),
            ],
        ]
        .spacing(10),
    )
    .width(Length::Fixed(560.0))
    .padding(14)
    .style(theme::flyout_card(palette, state.is_civata(), 14.0))
    .into()
}

fn window_switcher_card(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let mut list = row![].spacing(8);
    if state.open_windows.is_empty() {
        list = list.push(
            text("Açık pencere bulunmuyor")
                .size(12)
                .color(palette.text_secondary),
        );
    } else {
        for win in &state.open_windows {
            list = list.push(
                button(
                    column![
                        app_icon_el(state, win.id, 28.0),
                        text(win.title).size(11),
                    ]
                    .spacing(6)
                    .align_x(Alignment::Center),
                )
                .width(Length::Fixed(118.0))
                .padding([12, 8])
                .style(theme::app_tile_button(palette))
                .on_press(Message::FocusWindow(win.id)),
            );
        }
    }

    container(
        column![
            text("Pencere Değiştirici (Alt+Tab)")
                .size(12)
                .color(palette.text_secondary),
            list,
        ]
        .spacing(10),
    )
    .padding(16)
    .style(theme::flyout_card(palette, state.is_civata(), 14.0))
    .into()
}

fn ai_mini_card(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    container(
        column![
            row![
                assets::logo_img(&state.logo_handle, 18.0),
                text("Ankora AI Mini").size(13).color(palette.text_primary),
                horizontal_space(),
                button(text("Tam Pencere").size(11))
                    .padding([3, 8])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::OpenWindow(WindowId::Ai)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            text(if state.ollama_online {
                "Yerel Ollama çevrimiçi (127.0.0.1:11434)"
            } else {
                "Yerel Ollama kapalı. Harici sunucuya veri gönderilmez."
            })
            .size(11)
            .color(palette.text_secondary),
            row![
                text_input("Kısa soru yazın", &state.ai_input)
                    .on_input(Message::AiInputChanged)
                    .on_submit(Message::AiSendPrompt)
                    .padding([6, 8])
                    .size(12)
                    .style(theme::search_input(palette)),
                button(text("Gönder").size(11))
                    .padding([6, 10])
                    .style(theme::primary_button(palette))
                    .on_press(Message::AiSendPrompt),
            ]
            .spacing(6),
        ]
        .spacing(10),
    )
    .width(Length::Fixed(340.0))
    .padding(14)
    .style(theme::flyout_card(palette, state.is_civata(), 14.0))
    .into()
}

fn snap_menu_card(palette: AyazPalette, win_id: WindowId) -> Element<'static, Message> {
    container(
        column![
            text("Pencere Yerleşimi").size(12).color(palette.text_secondary),
            row![
                button(text("Sol Yarı").size(12))
                    .padding([10, 14])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::SnapWindow(win_id, SnapZone::LeftHalf)),
                button(text("Sağ Yarı").size(12))
                    .padding([10, 14])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::SnapWindow(win_id, SnapZone::RightHalf)),
                button(text("Orta").size(12))
                    .padding([10, 14])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::SnapWindow(win_id, SnapZone::Center)),
                button(text("Tam Ekran").size(12))
                    .padding([10, 14])
                    .style(theme::primary_button(palette))
                    .on_press(Message::SnapWindow(win_id, SnapZone::Maximized)),
            ]
            .spacing(8),
        ]
        .spacing(10),
    )
    .padding(14)
    .style(theme::flyout_card(palette, false, 12.0))
    .into()
}

fn context_menu_card(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    container(
        column![
            ctx_item(palette, "Dosyalar", Message::OpenWindow(WindowId::Files)),
            ctx_item(
                palette,
                "Uçbirim Aç",
                Message::OpenWindow(WindowId::Terminal)
            ),
            ctx_item(
                palette,
                "Görünüm ve Duvar Kâğıdı",
                Message::OpenWindow(WindowId::Settings),
            ),
            ctx_item(
                palette,
                if state.config.shelf_edge == ShelfEdge::Left {
                    "Alt Yatay Rafa Geç"
                } else {
                    "Sol Dikey Rafa Geç"
                },
                Message::ToggleShelfEdge,
            ),
            ctx_item(palette, "Tema Değiştir", Message::ToggleTheme),
            ctx_item(
                palette,
                "Görev Yöneticisi",
                Message::OpenWindow(WindowId::TaskMgr),
            ),
            ctx_item(palette, "Masaüstünü Göster", Message::ShowDesktop),
            ctx_item(palette, "Ekranı Kilitle", Message::LockSession),
        ]
        .spacing(4),
    )
    .width(Length::Fixed(220.0))
    .padding(8)
    .style(theme::flyout_card(palette, state.is_civata(), 10.0))
    .into()
}

fn ctx_item<'a>(palette: AyazPalette, label: &'a str, msg: Message) -> Element<'a, Message> {
    button(text(label).size(12))
        .width(Length::Fill)
        .padding([7, 10])
        .style(theme::ghost_button(palette))
        .on_press(msg)
        .into()
}

pub fn lock_screen_view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let card = container(
        column![
            assets::logo_img(&state.logo_handle, 56.0),
            text(&state.telemetry.username)
                .size(16)
                .color(palette.text_primary),
            text_input("Parola veya Enter", &state.lock_password)
                .secure(true)
                .on_input(Message::LockPasswordChanged)
                .on_submit(Message::UnlockSession)
                .padding([8, 12])
                .size(13)
                .style(theme::search_input(palette)),
            button(text("Oturumu Aç").size(13))
                .width(Length::Fill)
                .padding([8, 14])
                .style(theme::primary_button(palette))
                .on_press(Message::UnlockSession),
        ]
        .spacing(12)
        .align_x(Alignment::Center),
    )
    .width(Length::Fixed(300.0))
    .padding(24)
    .style(theme::flyout_card(palette, state.is_civata(), 16.0));

    let content = column![
        text(&state.clock_time).size(56).color(palette.text_primary),
        text(&state.clock_date_long)
            .size(16)
            .color(palette.text_secondary),
        container(text("")).height(Length::Fixed(24.0)),
        opaque(card),
    ]
    .spacing(6)
    .align_x(Alignment::Center);

    opaque(
        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(theme::lock_overlay_bg(palette)),
    )
    .into()
}
