use crate::assets;
use crate::icons;
use crate::state::{AyazShell, Message, ServiceFilter, SettingsPane};
use crate::theme::{self, AyazPalette};
use ayaz_core::{FaceId, KeyboardLayout, ShelfEdge, ThemePreset, WallpaperId};
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, slider, text, text_input,
    toggler,
};
use iced::{Alignment, Element, Font, Length, Padding};

fn pane_icon(pane: SettingsPane) -> &'static [u8] {
    match pane {
        SettingsPane::Appearance => icons::ICO_SUN,
        SettingsPane::Display => icons::ICO_MONITOR,
        SettingsPane::PanelClock => icons::ICO_LAYOUT,
        SettingsPane::AudioNotif => icons::ICO_VOLUME,
        SettingsPane::Network => icons::ICO_WIFI,
        SettingsPane::Bluetooth => icons::ICO_BLUETOOTH,
        SettingsPane::PowerKiosk => icons::ICO_ZAP,
        SettingsPane::Storage => icons::ICO_USB,
        SettingsPane::Hardware => icons::ICO_CPU,
        SettingsPane::Services => icons::ICO_SERVER,
        SettingsPane::About => icons::ICO_ACTIVITY,
        SettingsPane::LockSecurity => icons::ICO_LOCK,
        SettingsPane::Shortcuts => icons::ICO_KEYBOARD,
        SettingsPane::RegionLang => icons::ICO_GLOBE,
        SettingsPane::Recovery => icons::ICO_SHIELD,
        SettingsPane::Users => icons::ICO_USER,
    }
}

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let q = state.settings_filter.trim().to_lowercase();
    let mut nav_col = column![
        text_input("Ayar ara", &state.settings_filter)
            .on_input(Message::SettingsFilterChanged)
            .padding([6, 10])
            .size(12)
            .style(theme::search_input(palette)),
    ]
    .spacing(4);

    for (pane, label) in SettingsPane::ALL {
        if !q.is_empty() && !label.to_lowercase().contains(&q) {
            continue;
        }
        let active = state.settings_pane == pane;
        nav_col = nav_col.push(
            button(
                row![
                    icons::icon(
                        pane_icon(pane),
                        14.0,
                        if active {
                            palette.accent
                        } else {
                            palette.text_secondary
                        }
                    ),
                    text(label).size(12),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(theme::start_cat_button(palette, active))
            .on_press(Message::SelectSettingsPane(pane)),
        );
    }

    let body: Element<'_, Message> = match state.settings_pane {
        SettingsPane::Appearance => appearance_pane(state, palette),
        SettingsPane::Display => display_pane(state, palette),
        SettingsPane::PanelClock => panel_clock_pane(state, palette),
        SettingsPane::AudioNotif => audio_pane(state, palette),
        SettingsPane::Network => network_pane(state, palette),
        SettingsPane::Bluetooth => bluetooth_pane(state, palette),
        SettingsPane::PowerKiosk => power_pane(state, palette),
        SettingsPane::Storage => storage_pane(state, palette),
        SettingsPane::Hardware => hardware_pane(state, palette),
        SettingsPane::Services => services_pane(state, palette),
        SettingsPane::About => about_pane(state, palette),
        SettingsPane::LockSecurity => lock_pane(state, palette),
        SettingsPane::Shortcuts => shortcuts_pane(palette),
        SettingsPane::RegionLang => region_pane(state, palette),
        SettingsPane::Recovery => recovery_pane(state, palette),
        SettingsPane::Users => users_pane(state, palette),
    };

    row![
        container(scrollable(container(nav_col).padding(Padding {
            top: 0.0,
            right: 8.0,
            bottom: 0.0,
            left: 0.0,
        })))
            .width(Length::Fixed(226.0))
            .height(Length::Fill)
            .padding(10)
            .style(theme::root_container(palette)),
        container(text(""))
            .width(Length::Fixed(1.0))
            .height(Length::Fill)
            .style(theme::hairline_container(palette)),
        scrollable(container(body).padding(Padding {
            top: 18.0,
            right: 22.0,
            bottom: 20.0,
            left: 22.0,
        }))
        .width(Length::Fill)
        .height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn appearance_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let is_civata = state.is_civata();

    // 6 Face Cards (3 x 2)
    let mut face_cards = Vec::new();
    for face in FaceId::ALL {
        let selected = state.config.face == face;
        face_cards.push(
            button(
                column![
                    text(face.label()).size(13).color(palette.text_primary),
                    text(face.description())
                        .size(10)
                        .color(palette.text_secondary),
                ]
                .spacing(4),
            )
            .width(Length::FillPortion(1))
            .padding([10, 12])
            .style(theme::choice_card_button(palette, selected, is_civata))
            .on_press(Message::SetFace(face)),
        );
    }
    let mut fi = face_cards.into_iter();
    let face_grid = column![
        row![fi.next().unwrap(), fi.next().unwrap(), fi.next().unwrap()].spacing(8),
        row![fi.next().unwrap(), fi.next().unwrap(), fi.next().unwrap()].spacing(8),
    ]
    .spacing(8);

    // 8 Theme Presets (4 x 2)
    let mut theme_cards = Vec::new();
    for preset in ThemePreset::ALL {
        let selected = state.config.theme_preset == preset;
        let preview = AyazPalette::from_preset(preset);
        theme_cards.push(
            button(
                column![
                    row![
                        container(text(""))
                            .width(Length::Fixed(18.0))
                            .height(Length::Fixed(12.0))
                            .style(theme::accent_indicator(preview.bg, 3.0)),
                        container(text(""))
                            .width(Length::Fixed(18.0))
                            .height(Length::Fixed(12.0))
                            .style(theme::accent_indicator(preview.accent, 3.0)),
                    ]
                    .spacing(4),
                    text(preset.label()).size(12).color(palette.text_primary),
                    text(preset.description())
                        .size(10)
                        .color(palette.text_secondary),
                ]
                .spacing(4),
            )
            .width(Length::FillPortion(1))
            .padding([10, 10])
            .style(theme::choice_card_button(palette, selected, is_civata))
            .on_press(Message::SetThemePreset(preset)),
        );
    }
    let mut ti = theme_cards.into_iter();
    let theme_grid = column![
        row![
            ti.next().unwrap(),
            ti.next().unwrap(),
            ti.next().unwrap(),
            ti.next().unwrap()
        ]
        .spacing(8),
        row![
            ti.next().unwrap(),
            ti.next().unwrap(),
            ti.next().unwrap(),
            ti.next().unwrap()
        ]
        .spacing(8),
    ]
    .spacing(8);

    // 6 Wallpapers (3 x 2)
    let mut wp_btns = Vec::new();
    for wp in WallpaperId::ALL {
        let selected = state.config.wallpaper == wp;
        wp_btns.push(
            button(text(wp.label()).size(11))
                .width(Length::FillPortion(1))
                .padding([8, 10])
                .style(theme::choice_card_button(palette, selected, is_civata))
                .on_press(Message::SetWallpaper(wp)),
        );
    }
    let mut wi = wp_btns.into_iter();
    let wp_grid = column![
        row![wi.next().unwrap(), wi.next().unwrap(), wi.next().unwrap()].spacing(8),
        row![wi.next().unwrap(), wi.next().unwrap(), wi.next().unwrap()].spacing(8),
    ]
    .spacing(8);

    column![
        text("Görünüm ve Tema").size(20).color(palette.text_primary),
        text("6 masaüstü yüzü, 8 doğrulanmış WCAG AA tema ve fotoğraf duvar kâğıtları")
            .size(12)
            .color(palette.text_secondary),
        text("Arayüz Yüzleri (Faces)")
            .size(14)
            .color(palette.text_primary),
        face_grid,
        text("Tema Paketleri").size(14).color(palette.text_primary),
        theme_grid,
        text("Duvar Kâğıtları").size(14).color(palette.text_primary),
        wp_grid,
    ]
    .spacing(12)
    .into()
}

fn display_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let mut col = column![
        text("Ekran ve Görüntü").size(20).color(palette.text_primary),
        text("xrandr üzerinden çoklu monitör algılama, birincil ekran ve çözünürlük ayarı")
            .size(12)
            .color(palette.text_secondary),
    ]
    .spacing(12);

    // Spatial Multi-Monitor Map matching screenshots 22-04-04 / 22-03-37
    if state.monitors.is_empty() {
        col = col.push(
            container(
                row![
                    icons::icon(icons::ICO_MONITOR, 18.0, palette.text_muted),
                    text("Bu oturumda xrandr ekran çıkışı okunamadı")
                        .size(12)
                        .color(palette.text_secondary),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding(16)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else {
        let mut tiles = row![].spacing(12).align_y(Alignment::Center);
        for mon in &state.monitors {
            let selected = state.selected_monitor.as_deref() == Some(mon.name.as_str());
            tiles = tiles.push(
                button(
                    column![
                        text(&mon.name).size(13).font(Font::MONOSPACE),
                        text(if mon.active_mode.is_empty() {
                            "Etkin"
                        } else {
                            &mon.active_mode
                        })
                        .size(11)
                        .font(Font::MONOSPACE)
                        .color(palette.text_secondary),
                        text(if mon.primary { "Birincil" } else { "İkincil" })
                            .size(10)
                            .color(if mon.primary {
                                palette.accent
                            } else {
                                palette.text_muted
                            }),
                    ]
                    .spacing(4)
                    .align_x(Alignment::Center),
                )
                .width(Length::Fixed(180.0))
                .height(Length::Fixed(96.0))
                .padding(10)
                .style(theme::choice_card_button(palette, selected, state.is_civata()))
                .on_press(Message::SelectMonitor(mon.name.clone())),
            );
        }

        col = col.push(
            container(tiles)
                .padding(18)
                .width(Length::Fill)
                .center_x(Length::Fill)
                .style(theme::card_container(palette)),
        );

        let sel = state
            .monitors
            .iter()
            .find(|m| state.selected_monitor.as_deref() == Some(m.name.as_str()))
            .unwrap_or(&state.monitors[0]);

        let mut modes_row = row![].spacing(6);
        for mode in sel.modes.iter().take(6) {
            let active = sel.active_mode == *mode;
            modes_row = modes_row.push(
                button(text(mode).size(11).font(Font::MONOSPACE))
                    .padding([5, 10])
                    .style(theme::nav_pill_button(palette, active))
                    .on_press(Message::SetMonitorMode(sel.name.clone(), mode.clone())),
            );
        }

        col = col.push(
            container(
                column![
                    row![
                        text(format!("Seçili ekran: {}", sel.name))
                            .size(13)
                            .color(palette.text_primary),
                        horizontal_space(),
                        if sel.primary {
                            text("Birincil ekran")
                                .size(11)
                                .color(palette.success)
                        } else {
                            text("").size(11)
                        },
                        button(text("Birincil Yap").size(11))
                            .padding([6, 12])
                            .style(theme::primary_button(palette))
                            .on_press(Message::SetPrimaryMonitor(sel.name.clone())),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                    modes_row,
                ]
                .spacing(10),
            )
            .padding(14)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    }

    if let Some((out, prev, secs)) = &state.pending_display_revert {
        col = col.push(
            container(
                row![
                    icons::icon(icons::ICO_ALERT, 16.0, palette.warning),
                    text(format!(
                        "{out} modu değişti. {secs} sn içinde onaylanmazsa {prev} moduna dönülecek."
                    ))
                    .size(12)
                    .color(palette.text_primary),
                    horizontal_space(),
                    button(text("Bu Ayarı Koru").size(11))
                        .padding([6, 10])
                        .style(theme::primary_button(palette))
                        .on_press(Message::ConfirmDisplayChange),
                    button(text("Geri Al").size(11))
                        .padding([6, 10])
                        .style(theme::subtle_button(palette))
                        .on_press(Message::RevertDisplayChange),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding(12)
            .width(Length::Fill)
            .style(theme::confirm_container(palette)),
        );
    }

    col = col.push(
        container(
            row![
                text("Gece Işığı Modu").size(13).color(palette.text_primary),
                horizontal_space(),
                toggler(state.config.night_light)
                    .on_toggle(|_| Message::ToggleNightLight),
            ]
            .align_y(Alignment::Center),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    );

    col.into()
}

fn panel_clock_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Alt Panel ve Saat").size(20).color(palette.text_primary),
        container(
            column![
                text("Kıyı rafı konumu").size(13).color(palette.text_primary),
                row![
                    button(text("Sol Dikey Raf (56 px)").size(12))
                        .padding([8, 12])
                        .style(theme::nav_pill_button(
                            palette,
                            state.config.shelf_edge == ShelfEdge::Left
                        ))
                        .on_press(Message::SetShelfEdge(ShelfEdge::Left)),
                    button(text("Alt Yatay Çubuk (52 px)").size(12))
                        .padding([8, 12])
                        .style(theme::nav_pill_button(
                            palette,
                            state.config.shelf_edge == ShelfEdge::Bottom
                        ))
                        .on_press(Message::SetShelfEdge(ShelfEdge::Bottom)),
                ]
                .spacing(8),
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
        container(
            column![
                row![
                    text("Saat Widget'ı").size(13),
                    horizontal_space(),
                    toggler(state.config.show_clock_widget)
                        .on_toggle(|_| Message::ToggleClockWidget),
                ]
                .align_y(Alignment::Center),
                row![
                    text("Hava Durumu Widget'ı").size(13),
                    horizontal_space(),
                    toggler(state.config.show_weather_widget)
                        .on_toggle(|_| Message::ToggleWeatherWidget),
                ]
                .align_y(Alignment::Center),
                row![
                    text("Bellek Widget'ı").size(13),
                    horizontal_space(),
                    toggler(state.config.show_memory_widget)
                        .on_toggle(|_| Message::ToggleMemoryWidget),
                ]
                .align_y(Alignment::Center),
                row![
                    text("Dinamik Ada (Üst Durum Kapsülü)").size(13),
                    horizontal_space(),
                    toggler(state.config.dynamic_island)
                        .on_toggle(|_| Message::ToggleDynamicIsland),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn audio_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Ses ve Bildirimler").size(20).color(palette.text_primary),
        container(
            column![
                row![
                    text("Sistem Sesi").size(13),
                    horizontal_space(),
                    text(format!("%{}", state.config.volume_percent))
                        .size(12)
                        .font(Font::MONOSPACE),
                ],
                slider(0..=100, state.config.volume_percent, Message::SetVolume)
                    .style(theme::ayaz_slider(palette)),
                row![
                    text("Odaklanma Modu (Bildirimleri Sustur)").size(13),
                    horizontal_space(),
                    toggler(state.config.focus_mode).on_toggle(|_| Message::ToggleFocusMode),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(12),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn network_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Ağ ve İnternet").size(20).color(palette.text_primary),
        container(
            column![
                text(format!("Durum: {}", state.network.label))
                    .size(14)
                    .color(palette.text_primary),
                text(if state.network.manager_available {
                    "NetworkManager (nmcli) etkin"
                } else {
                    "nmcli bulunamadı; /sys/class/net üzerinden okundu"
                })
                .size(12)
                .color(palette.text_secondary),
            ]
            .spacing(6),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn bluetooth_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Bluetooth").size(20).color(palette.text_primary),
        container(
            text(format!("Denetleyici durumu: {}", state.bluetooth.label))
                .size(13)
                .color(palette.text_primary),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn power_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let mut budgets = row![].spacing(8);
    for mb in [512u64, 650, 1024] {
        budgets = budgets.push(
            button(text(format!("{mb} MB")).size(12).font(Font::MONOSPACE))
                .padding([6, 12])
                .style(theme::nav_pill_button(
                    palette,
                    state.config.ram_budget_mb == mb,
                ))
                .on_press(Message::SetRamBudget(mb)),
        );
    }

    column![
        text("Güç ve Kiosk").size(20).color(palette.text_primary),
        container(
            column![
                text(&state.battery.label).size(13),
                row![
                    text("Pil Tasarrufu").size(13),
                    horizontal_space(),
                    toggler(state.config.battery_saver)
                        .on_toggle(|_| Message::ToggleBatterySaver),
                ]
                .align_y(Alignment::Center),
                row![
                    text("Ekonomik RAM Modu").size(13),
                    horizontal_space(),
                    toggler(state.config.eco_ram_mode)
                        .on_toggle(|_| Message::ToggleEcoRamMode),
                ]
                .align_y(Alignment::Center),
                text("RAM Bütçe Eşiği").size(12).color(palette.text_secondary),
                budgets,
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn storage_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Depolama ve Disk").size(20).color(palette.text_primary),
        container(
            column![
                text(format!(
                    "Kök disk: {:.1} / {:.1} GB",
                    state.telemetry.disk_used_gb, state.telemetry.disk_total_gb
                ))
                .size(13)
                .font(Font::MONOSPACE),
                text(format!("Bağlı çıkarılabilir disk sayısı: {}", state.drives.len()))
                    .size(12)
                    .color(palette.text_secondary),
            ]
            .spacing(6),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn hardware_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Donanım ve Sürücü").size(20).color(palette.text_primary),
        container(
            column![
                text(format!("İşlemci: {}", state.telemetry.cpu_model)).size(12),
                text(format!("Çekirdek sayısı: {}", state.telemetry.cpu_cores)).size(12),
                text(format!("Çekirdek (Kernel): {}", state.telemetry.kernel_release))
                    .size(12)
                    .font(Font::MONOSPACE),
            ]
            .spacing(6),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn services_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let services = state.filtered_services();
    let mut list = column![].spacing(6);
    for svc in services {
        let color = if svc.active_state == "failed" {
            palette.danger
        } else {
            palette.success
        };
        list = list.push(
            container(
                row![
                    column![
                        text(&svc.unit).size(12).font(Font::MONOSPACE),
                        text(&svc.description)
                            .size(10)
                            .color(palette.text_secondary),
                    ]
                    .spacing(2),
                    horizontal_space(),
                    text(format!("{} ({})", svc.active_state, svc.sub_state))
                        .size(11)
                        .font(Font::MONOSPACE)
                        .color(color),
                ]
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::row_surface_container(palette)),
        );
    }

    column![
        text("Geliştirici ve Servisler")
            .size(20)
            .color(palette.text_primary),
        row![
            text_input("Servis ara", &state.service_filter)
                .on_input(Message::ServiceFilterChanged)
                .padding([6, 10])
                .size(12)
                .style(theme::search_input(palette)),
            button(text("Tümü").size(11))
                .padding([6, 10])
                .style(theme::nav_pill_button(
                    palette,
                    state.service_state_filter == ServiceFilter::All
                ))
                .on_press(Message::SelectServiceStateFilter(ServiceFilter::All)),
            button(text("Etkin").size(11))
                .padding([6, 10])
                .style(theme::nav_pill_button(
                    palette,
                    state.service_state_filter == ServiceFilter::Active
                ))
                .on_press(Message::SelectServiceStateFilter(ServiceFilter::Active)),
            button(text("Hatalı").size(11))
                .padding([6, 10])
                .style(theme::nav_pill_button(
                    palette,
                    state.service_state_filter == ServiceFilter::Failed
                ))
                .on_press(Message::SelectServiceStateFilter(ServiceFilter::Failed)),
        ]
        .spacing(6),
        list,
    ]
    .spacing(12)
    .into()
}

fn about_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Sistem ve Dağıtım Bilgisi")
            .size(20)
            .color(palette.text_primary),
        text("Ankora Linux 5.2 masaüstü ve kiosk işletim sistemi.")
            .size(12)
            .color(palette.text_secondary),
        container(
            row![
                assets::logo_img(&state.logo_handle, 54.0),
                column![
                    text("ANKORA LINUX 5.2")
                        .size(16)
                        .color(palette.text_primary),
                    text("Spark · Debian 13 + systemd Masaüstü Platformu")
                        .size(12)
                        .color(palette.accent),
                    text("WebKitGTK, Tauri ve JavaScript olmadan saf Rust + iced (tiny-skia) kabuğu")
                        .size(11)
                        .color(palette.text_secondary),
                ]
                .spacing(4),
            ]
            .spacing(14)
            .align_y(Alignment::Center),
        )
        .padding(16)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
        row![
            info_kv(palette, "İşletim Sistemi", state.telemetry.os_name.clone()),
            info_kv(palette, "Masaüstü Ortamı", "AyazDE for Rust".to_string()),
        ]
        .spacing(8),
        row![
            info_kv(palette, "İnit Sistemi", state.telemetry.init_system.clone()),
            info_kv(palette, "Çekirdek", state.telemetry.kernel_release.clone()),
        ]
        .spacing(8),
        row![
            info_kv(
                palette,
                "Bellek (RAM)",
                format!(
                    "{:.1} / {:.1} GB",
                    state.telemetry.memory.used_gb(),
                    state.telemetry.memory.total_gb()
                ),
            ),
            info_kv(
                palette,
                "Kabuk RSS",
                format!("{:.1} MB", state.telemetry.self_rss_mb),
            ),
        ]
        .spacing(8),
    ]
    .spacing(12)
    .into()
}

fn info_kv<'a>(palette: AyazPalette, k: &'a str, v: String) -> Element<'a, Message> {
    container(
        row![
            text(k).size(11).color(palette.text_muted),
            horizontal_space(),
            text(v)
                .size(11)
                .font(Font::MONOSPACE)
                .color(palette.text_primary),
        ]
        .align_y(Alignment::Center),
    )
    .width(Length::FillPortion(1))
    .padding([10, 12])
    .style(theme::card_container(palette))
    .into()
}

fn lock_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Kilit Ekranı ve Güvenlik")
            .size(20)
            .color(palette.text_primary),
        container(
            row![
                text(format!("Etkin kullanıcı: {}", state.telemetry.username)).size(13),
                horizontal_space(),
                button(text("Ekranı Şimdi Kilitle").size(12))
                    .padding([8, 12])
                    .style(theme::primary_button(palette))
                    .on_press(Message::LockSession),
            ]
            .align_y(Alignment::Center),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn shortcuts_pane(palette: AyazPalette) -> Element<'static, Message> {
    let items: [(&str, &str); 9] = [
        ("Ctrl + Boşluk", "Başlat menüsünü aç / kapat"),
        ("Alt + Boşluk", "Komut Merkezini aç"),
        ("Alt + Tab", "Pencere Değiştirici"),
        ("Ctrl + Q", "Hızlı Ayarlar paneli"),
        ("Ctrl + T", "Koyu / açık tema değiştir"),
        ("Ctrl + L", "Oturumu kilitle"),
        ("Ctrl + R", "Sistem verilerini yenile"),
        ("Alt + Yukarı", "Dosyalarda üst dizine çık"),
        ("Esc", "Etkin panel veya onayı kapat"),
    ];
    let mut list = column![].spacing(6);
    for (keys, desc) in items {
        list = list.push(
            container(
                row![
                    container(text(keys).size(11).font(Font::MONOSPACE))
                        .padding([4, 8])
                        .style(theme::keycap_container(palette)),
                    text(desc).size(12).color(palette.text_primary),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::row_surface_container(palette)),
        );
    }
    column![
        text("Klavye Kısayolları").size(20).color(palette.text_primary),
        list,
    ]
    .spacing(12)
    .into()
}

fn region_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let mut kb_row = row![].spacing(8);
    for layout in KeyboardLayout::ALL {
        kb_row = kb_row.push(
            button(text(layout.label()).size(12))
                .padding([8, 14])
                .style(theme::nav_pill_button(
                    palette,
                    state.config.keyboard_layout == layout,
                ))
                .on_press(Message::SetKeyboardLayout(layout)),
        );
    }
    column![
        text("Bölge ve Dil").size(20).color(palette.text_primary),
        container(
            column![
                text("Arayüz dili: Türkçe (tr_TR.UTF-8)").size(13),
                text("Klavye düzeni").size(12).color(palette.text_secondary),
                kb_row,
            ]
            .spacing(10),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn recovery_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Kurtarma ve Yedek").size(20).color(palette.text_primary),
        container(
            column![
                text("Ayar dosyası konumu: ~/.config/ankora/ayaz-rust.json")
                    .size(12)
                    .font(Font::MONOSPACE),
                text(format!("Etkin yüz: {} · Tema: {}", state.config.face.label(), state.config.theme_preset.label()))
                    .size(12)
                    .color(palette.text_secondary),
            ]
            .spacing(6),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}

fn users_pane(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    column![
        text("Kullanıcı Hesapları")
            .size(20)
            .color(palette.text_primary),
        container(
            row![
                assets::logo_img(&state.logo_handle, 38.0),
                column![
                    text(&state.telemetry.username).size(14),
                    text("Yerel masaüstü oturumu")
                        .size(11)
                        .color(palette.text_secondary),
                ]
                .spacing(2),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
    ]
    .spacing(12)
    .into()
}
