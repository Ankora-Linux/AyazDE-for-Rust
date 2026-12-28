use ayaz_sys::config::{FaceId, PanelPosition, PowerProfile, TaskbarAlign, ThemeMode};
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, slider, text, text_input, Space,
};
use iced::{Alignment, Background, Border, Element, Font, Length};

use crate::state::{AyazShell, Message, SettingsPane};
use crate::theme::{
    ghost_btn, input_style, primary_btn, quiet_btn, rgb_hex, slider_style, surface_row,
    PaletteTokens,
};
use crate::views::{hairline_v, section_card};

pub fn view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let sidebar = scrollable(
        column(
            SettingsPane::ALL
                .iter()
                .map(|pane| {
                    let active = app.settings_pane == *pane;
                    button(text(pane.label()).size(12).color(t.text_primary))
                        .width(Length::Fill)
                        .padding([7, 10])
                        .style(ghost_btn(t, active))
                        .on_press(Message::SetSettingsPane(*pane))
                        .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(2)
        .padding(10),
    )
    .width(Length::Fixed(214.0))
    .height(Length::Fill);

    let pane_body: Element<'a, Message> = match app.settings_pane {
        SettingsPane::Appearance => pane_appearance(app, t),
        SettingsPane::Display => pane_display(app, t),
        SettingsPane::Panel => pane_panel(app, t),
        SettingsPane::Audio => pane_audio(app, t),
        SettingsPane::Network => pane_network(app, t),
        SettingsPane::Bluetooth => pane_bluetooth(app, t),
        SettingsPane::Power => pane_power(app, t),
        SettingsPane::Storage => pane_storage(app, t),
        SettingsPane::Lock => pane_lock(app, t),
        SettingsPane::Shortcuts => pane_shortcuts(t),
        SettingsPane::Region => pane_region(app, t),
        SettingsPane::Recovery => pane_recovery(app, t),
        SettingsPane::Users => pane_users(app, t),
        SettingsPane::About => pane_about(app, t),
    };

    row![
        sidebar,
        hairline_v(t),
        scrollable(
            column![
                text(app.settings_pane.label()).size(18).color(t.text_primary),
                pane_body,
            ]
            .spacing(12)
            .padding(18)
            .width(Length::Fill),
        )
        .height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn pane_appearance<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let cards = row(FaceId::ALL
        .iter()
        .map(|f| {
            let active = app.config.face == *f;
            let bar = match f {
                FaceId::Arduvaz => rgb_hex(0x25, 0x63, 0xeb),
                FaceId::Bakir => rgb_hex(0xd8, 0x8c, 0x5a),
                FaceId::Bostan => rgb_hex(0x3b, 0x72, 0x30),
                FaceId::Civata => rgb_hex(0x1d, 0x4e, 0xd8),
                FaceId::Legacy => rgb_hex(0x4c, 0xc2, 0xff),
            };
            button(
                column![
                    container(Space::new(Length::Fill, Length::Fixed(28.0))).style(move |_| {
                        container::Style {
                            background: Some(Background::Color(bar)),
                            border: Border {
                                radius: 5.0.into(),
                                ..Border::default()
                            },
                            ..container::Style::default()
                        }
                    }),
                    text(f.label()).size(12).color(t.text_primary),
                    text(f.subtitle()).size(10).color(t.text_muted),
                ]
                .spacing(5),
            )
            .width(Length::Fill)
            .padding(10)
            .style(quiet_btn(t, active))
            .on_press(Message::SelectFace(*f))
            .into()
        })
        .collect::<Vec<_>>())
    .spacing(8);

    column![
        section_card("Masaüstü Yüzü (5 Mimari)", cards.into(), t),
        section_card(
            "Renk Teması ve Köşe Kavisi",
            row![
                button(text("Koyu").size(12))
                    .padding([7, 14])
                    .style(quiet_btn(t, app.config.theme == ThemeMode::Dark))
                    .on_press(Message::SetThemeMode(ThemeMode::Dark)),
                button(text("Açık").size(12))
                    .padding([7, 14])
                    .style(quiet_btn(t, app.config.theme == ThemeMode::Light))
                    .on_press(Message::SetThemeMode(ThemeMode::Light)),
                Space::with_width(12.0),
                button(text("6 px").size(12))
                    .padding([7, 12])
                    .style(quiet_btn(t, app.config.corner_radius == 6))
                    .on_press(Message::SetCornerRadius(6)),
                button(text("10 px").size(12))
                    .padding([7, 12])
                    .style(quiet_btn(t, app.config.corner_radius == 10))
                    .on_press(Message::SetCornerRadius(10)),
                button(text("14 px").size(12))
                    .padding([7, 12])
                    .style(quiet_btn(t, app.config.corner_radius == 14))
                    .on_press(Message::SetCornerRadius(14)),
            ]
            .spacing(6)
            .into(),
            t,
        ),
        section_card(
            "Aktif Duvar Kağıdı",
            text(format!("Seçili: {}", app.config.wallpaper))
                .size(12)
                .font(Font::MONOSPACE)
                .color(t.text_secondary)
                .into(),
            t,
        ),
    ]
    .spacing(12)
    .into()
}

fn pane_display<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let list: Element<'a, Message> = if app.displays.is_empty() {
        text("Bu ortamda bağlı ekran bilgisi (xrandr) alınamadı.").size(12).color(t.text_muted).into()
    } else {
        column(
            app.displays
                .iter()
                .map(|d| {
                    container(
                        row![
                            text(&d.name).size(12).font(Font::MONOSPACE).color(t.text_primary),
                            horizontal_space(),
                            text(if d.connected {
                                d.current_mode.as_deref().unwrap_or("bağlı")
                            } else {
                                "bağlı değil"
                            })
                            .size(11)
                            .color(t.text_secondary),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(6)
        .into()
    };

    column![
        section_card("Bağlı Ekranlar", list, t),
        section_card(
            "Parlaklık ve Gece Işığı",
            column![
                row![
                    text("Parlaklık").size(12).color(t.text_primary),
                    slider(20..=100, app.power.brightness_percent, Message::BrightnessChanged)
                        .style(slider_style(t)),
                    text(format!("%{}", app.power.brightness_percent))
                        .size(11)
                        .font(Font::MONOSPACE)
                        .color(t.text_secondary),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                button(text(if app.config.night_light { "Gece Işığını Kapat" } else { "Gece Işığını Aç" }).size(12))
                    .padding([7, 14])
                    .style(quiet_btn(t, app.config.night_light))
                    .on_press(Message::ToggleNightLight),
            ]
            .spacing(10)
            .into(),
            t,
        ),
    ]
    .spacing(12)
    .into()
}

fn pane_panel<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    section_card(
        "Panel ve Kapsül Ayarları",
        column![
            row![
                button(text(match app.config.panel_position {
                    PanelPosition::Bottom => "Panel: Altta",
                    PanelPosition::Top => "Panel: Üstte",
                })
                .size(12))
                .padding([7, 14])
                .style(quiet_btn(t, false))
                .on_press(Message::TogglePanelPosition),
                button(text(match app.config.taskbar_align {
                    TaskbarAlign::Center => "Hizalama: Orta",
                    TaskbarAlign::Left => "Hizalama: Sol",
                })
                .size(12))
                .padding([7, 14])
                .style(quiet_btn(t, false))
                .on_press(Message::ToggleTaskbarAlign),
                button(text(if app.config.dynamic_island_enabled {
                    "Dinamik Ada: Açık"
                } else {
                    "Dinamik Ada: Kapalı"
                })
                .size(12))
                .padding([7, 14])
                .style(quiet_btn(t, app.config.dynamic_island_enabled))
                .on_press(Message::ToggleDynamicIsland),
            ]
            .spacing(8),
            row![
                text("Panel Yüksekliği").size(12).color(t.text_primary),
                slider(36..=60, app.config.taskbar_height, Message::SetTaskbarHeight)
                    .style(slider_style(t)),
                text(format!("{} px", app.config.taskbar_height))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(t.text_secondary),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .into(),
        t,
    )
}

fn pane_audio<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    section_card(
        "Ses Düzeyi",
        column![
            row![
                slider(0..=100, app.audio.volume_percent, Message::VolumeChanged)
                    .style(slider_style(t)),
                text(format!("%{}", app.audio.volume_percent))
                    .size(12)
                    .font(Font::MONOSPACE)
                    .color(t.text_primary),
                button(text(if app.audio.muted { "Sesi Aç" } else { "Sessiz" }).size(12))
                    .padding([7, 12])
                    .style(quiet_btn(t, app.audio.muted))
                    .on_press(Message::ToggleMute),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        ]
        .into(),
        t,
    )
}

fn pane_network<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let wifi_rows: Element<'a, Message> = if app.wifi_list.is_empty() {
        text("Ağları listelemek için Tara düğmesine basın.").size(12).color(t.text_muted).into()
    } else {
        column(
            app.wifi_list
                .iter()
                .map(|w| {
                    container(
                        row![
                            text(&w.ssid).size(12).color(t.text_primary),
                            horizontal_space(),
                            text(format!("{} · %{}", w.security, w.signal))
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(t.text_muted),
                        ],
                    )
                    .padding([6, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(5)
        .into()
    };
    section_card(
        "Ağ ve Wi-Fi",
        column![
            row![
                text(format!("Durum: {} {}", app.network.connection_kind, app.network.ssid_or_device))
                    .size(12)
                    .color(t.text_secondary),
                horizontal_space(),
                button(text(if app.network.wifi_enabled { "Wi-Fi Kapat" } else { "Wi-Fi Aç" }).size(12))
                    .padding([6, 12])
                    .style(quiet_btn(t, app.network.wifi_enabled))
                    .on_press(Message::ToggleWifi),
                button(text("Ağları Tara").size(12))
                    .padding([6, 12])
                    .style(primary_btn(t))
                    .on_press(Message::ScanWifi),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            wifi_rows,
        ]
        .spacing(10)
        .into(),
        t,
    )
}

fn pane_bluetooth<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    section_card(
        "Bluetooth",
        row![
            text(if !app.bluetooth.available {
                "Bluetooth bağdaştırıcısı bulunamadı."
            } else if app.bluetooth.powered {
                "Bluetooth açık."
            } else {
                "Bluetooth kapalı."
            })
            .size(12)
            .color(t.text_secondary),
            horizontal_space(),
            button(text(if app.bluetooth.powered { "Kapat" } else { "Aç" }).size(12))
                .padding([7, 14])
                .style(quiet_btn(t, app.bluetooth.powered))
                .on_press(Message::ToggleBluetooth),
        ]
        .align_y(Alignment::Center)
        .into(),
        t,
    )
}

fn pane_power<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    section_card(
        "Güç Profili ve Bellek Bütçesi",
        column![
            text(format!("Pil durumu: {}", app.power.battery_state))
                .size(12)
                .color(t.text_secondary),
            row![
                button(text("Pil Tasarrufu").size(12))
                    .padding([7, 12])
                    .style(quiet_btn(t, app.config.power_profile == PowerProfile::PowerSaver))
                    .on_press(Message::SetPowerProfile(PowerProfile::PowerSaver)),
                button(text("Dengeli").size(12))
                    .padding([7, 12])
                    .style(quiet_btn(t, app.config.power_profile == PowerProfile::Balanced))
                    .on_press(Message::SetPowerProfile(PowerProfile::Balanced)),
                button(text("Performans").size(12))
                    .padding([7, 12])
                    .style(quiet_btn(t, app.config.power_profile == PowerProfile::Performance))
                    .on_press(Message::SetPowerProfile(PowerProfile::Performance)),
            ]
            .spacing(8),
            row![
                text("Hedef RAM Bütçesi:").size(12).color(t.text_secondary),
                button(text("512 MB").size(11))
                    .padding([6, 10])
                    .style(quiet_btn(t, app.config.ram_budget_mb == 512))
                    .on_press(Message::SetRamBudget(512)),
                button(text("650 MB").size(11))
                    .padding([6, 10])
                    .style(quiet_btn(t, app.config.ram_budget_mb == 650))
                    .on_press(Message::SetRamBudget(650)),
                button(text("1024 MB").size(11))
                    .padding([6, 10])
                    .style(quiet_btn(t, app.config.ram_budget_mb == 1024))
                    .on_press(Message::SetRamBudget(1024)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .into(),
        t,
    )
}

fn pane_storage<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let rows: Element<'a, Message> = if app.drives.is_empty() {
        text("Sürücü listesi okunamadı.").size(12).color(t.text_muted).into()
    } else {
        column(
            app.drives
                .iter()
                .map(|d| {
                    container(
                        row![
                            text(&d.dev_path).size(12).font(Font::MONOSPACE).color(t.text_primary),
                            text(format!("{} · {}", d.size, d.drive_kind))
                                .size(11)
                                .color(t.text_muted),
                            horizontal_space(),
                            text(d.mountpoint.as_deref().unwrap_or("bağlı değil"))
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(t.text_secondary),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(6)
        .into()
    };
    section_card("Diskler ve Bölümler", rows, t)
}

fn pane_lock<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    section_card(
        "Kilit Ekranı Güvenliği",
        column![
            row![
                text_input("Yeni PIN (en az 4 hane)", &app.new_pin_input)
                    .secure(true)
                    .on_input(Message::NewPinChanged)
                    .padding([7, 10])
                    .size(12)
                    .width(Length::Fixed(220.0))
                    .style(input_style(t)),
                button(text("PIN Kaydet").size(12))
                    .padding([7, 14])
                    .style(primary_btn(t))
                    .on_press(Message::SaveLockPin),
                button(text("Ekranı Kilitle").size(12))
                    .padding([7, 14])
                    .style(quiet_btn(t, false))
                    .on_press(Message::LockScreen),
            ]
            .spacing(8),
            text("PIN değerleri düz metin saklanmaz; tuzlu SHA-256 özeti ile sabit zamanlı doğrulanır.")
                .size(11)
                .color(t.text_muted),
        ]
        .spacing(10)
        .into(),
        t,
    )
}

fn pane_shortcuts<'a>(t: PaletteTokens) -> Element<'a, Message> {
    let pairs = [
        ("Ctrl + Boşluk", "Başlat menüsünü aç / kapat"),
        ("Alt + Boşluk", "Evrensel Komut Merkezi"),
        ("Ctrl + Q", "Hızlı Ayarlar paneli"),
        ("Ctrl + T", "Koyu / Açık tema değiştir"),
        ("Ctrl + L", "Ekranı kilitle"),
        ("Ctrl + 1..4", "Çalışma alanına geç"),
        ("Alt + 1..7", "Temel sistem uygulamalarını aç"),
        ("F5", "Sistem verilerini yenile"),
        ("Esc", "Açık katman ve menüleri kapat"),
    ];
    section_card(
        "Klavye Kısayolları",
        column(
            pairs
                .iter()
                .map(|(k, v)| {
                    row![
                        container(text(*k).size(11).font(Font::MONOSPACE).color(t.text_primary))
                            .padding([4, 8])
                            .style(move |_| surface_row(t)),
                        text(*v).size(12).color(t.text_secondary),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center)
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(6)
        .into(),
        t,
    )
}

fn pane_region<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    section_card(
        "Bölge, Dil ve Klavye",
        column![
            row![
                text("Klavye:").size(12).color(t.text_secondary),
                button(text("Türkçe Q").size(12))
                    .padding([6, 12])
                    .style(quiet_btn(t, app.region.keyboard == "tr"))
                    .on_press(Message::ApplyKeyboard("tr")),
                button(text("Türkçe F").size(12))
                    .padding([6, 12])
                    .style(quiet_btn(t, app.region.keyboard == "tr_f"))
                    .on_press(Message::ApplyKeyboard("tr_f")),
                button(text("İngilizce US").size(12))
                    .padding([6, 12])
                    .style(quiet_btn(t, app.region.keyboard == "us"))
                    .on_press(Message::ApplyKeyboard("us")),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                text("Dil:").size(12).color(t.text_secondary),
                button(text("tr_TR.UTF-8").size(12))
                    .padding([6, 12])
                    .style(quiet_btn(t, app.region.language == "tr_TR.UTF-8"))
                    .on_press(Message::ApplyLanguage("tr_TR.UTF-8")),
                button(text("en_US.UTF-8").size(12))
                    .padding([6, 12])
                    .style(quiet_btn(t, app.region.language == "en_US.UTF-8"))
                    .on_press(Message::ApplyLanguage("en_US.UTF-8")),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            row![
                text("Saat Dilimi:").size(12).color(t.text_secondary),
                button(text("Europe/Istanbul").size(12))
                    .padding([6, 12])
                    .style(quiet_btn(t, app.region.timezone == "Europe/Istanbul"))
                    .on_press(Message::ApplyTimezone("Europe/Istanbul")),
                button(text("UTC").size(12))
                    .padding([6, 12])
                    .style(quiet_btn(t, app.region.timezone == "UTC"))
                    .on_press(Message::ApplyTimezone("UTC")),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(10)
        .into(),
        t,
    )
}

fn pane_recovery<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let snaps: Element<'a, Message> = if app.snapshots.is_empty() {
        text("Timeshift veya Btrfs anlık görüntüsü bulunamadı.")
            .size(12)
            .color(t.text_muted)
            .into()
    } else {
        column(
            app.snapshots
                .iter()
                .map(|s| {
                    text(format!("{} · {}", s.date, s.description))
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(t.text_primary)
                        .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(4)
        .into()
    };
    section_card("Sistem Anlık Görüntüleri", snaps, t)
}

fn pane_users<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let list: Element<'a, Message> = if app.users.is_empty() {
        text(format!("Aktif kullanıcı: {}", app.username))
            .size(12)
            .color(t.text_secondary)
            .into()
    } else {
        column(
            app.users
                .iter()
                .map(|u| {
                    container(
                        row![
                            text(&u.username).size(12).color(t.text_primary),
                            horizontal_space(),
                            text(format!("UID {} · {}", u.uid, u.shell))
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(t.text_muted),
                        ],
                    )
                    .padding([6, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(5)
        .into()
    };
    section_card("Sistem Kullanıcıları", list, t)
}

fn pane_about<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let hw_line = if app.hardware.is_empty() {
        "Donanım taraması bu ortamda boş.".to_string()
    } else {
        format!("Algılanan PCI aygıtları: {}", app.hardware.len())
    };
    let clip_info = if app.clipboard_preview.is_empty() {
        "Pano: boş".to_string()
    } else {
        format!("Pano: {} karakter", app.clipboard_preview.chars().count())
    };
    section_card(
        "Ankora Linux ve AyazDE Hakkında",
        column![
            text(format!("Dağıtım: {}", app.telemetry.os_name)).size(12).color(t.text_primary),
            text(format!("Sürüm: {}", app.update_summary.system_version)).size(12).color(t.text_secondary),
            text(format!("Çekirdek: {}", app.telemetry.kernel_version)).size(12).font(Font::MONOSPACE).color(t.text_secondary),
            text(format!("Init Sistemi: {}", app.telemetry.init_system)).size(12).color(t.text_secondary),
            text("Masaüstü: AyazDE Native Rust (iced 0.13.1 + tiny-skia)").size(12).color(t.text_secondary),
            text(hw_line).size(11).color(t.text_muted),
            text(clip_info).size(11).color(t.text_muted),
            text(format!("Kabuk Bellek Kullanımı (RSS): {:.1} MB", app.telemetry.self_rss_mb))
                .size(12)
                .font(Font::MONOSPACE)
                .color(t.accent_text),
        ]
        .spacing(6)
        .into(),
        t,
    )
}
