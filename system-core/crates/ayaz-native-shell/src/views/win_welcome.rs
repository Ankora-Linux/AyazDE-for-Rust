use ayaz_sys::config::{FaceId, ThemeMode};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, text_input, Space};
use iced::{Alignment, Background, Border, Element, Font, Length};

use crate::assets;
use crate::state::{AyazShell, Message, WindowId};
use crate::theme::{input_style, primary_btn, quiet_btn, rgb_hex, surface_row, PaletteTokens};
use crate::views::{hairline_h, section_card};

pub fn view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let topbar = container(
        row![
            assets::logo_widget(&app.assets, 28.0),
            column![
                text("Ankora Linux 5.2").size(15).color(t.text_primary),
                text("Spark · Debian 13 (Trixie) ve systemd").size(11).color(t.text_secondary),
            ]
            .spacing(1),
            horizontal_space(),
            container(text("Ayaz DE · Saf Rust").size(11).color(t.accent_text))
                .padding([4, 10])
                .style(move |_| surface_row(t)),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([12, 18]);

    let steps = [
        (1u8, "Hoş Geldin"),
        (2u8, "Görünüm"),
        (3u8, "Ankora AI"),
        (4u8, "Yazılım"),
        (5u8, "Hazır"),
    ];
    let stepper = row(steps
        .iter()
        .map(|(n, label)| {
            let active = app.welcome_step == *n;
            button(
                row![
                    container(
                        text(format!("{n}"))
                            .size(10)
                            .color(if active { t.on_accent } else { t.text_secondary }),
                    )
                    .padding([2, 6])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(if active {
                            t.accent
                        } else {
                            t.surface
                        })),
                        border: Border {
                            radius: 999.0.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
                    text(*label).size(12).color(t.text_primary),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(quiet_btn(t, active))
            .on_press(Message::WelcomeStep(*n))
            .into()
        })
        .collect::<Vec<_>>())
    .spacing(8)
    .padding([0, 18]);

    let content: Element<'a, Message> = match app.welcome_step {
        1 => slide_welcome(app, t),
        2 => slide_appearance(app, t),
        3 => slide_ai(app, t),
        4 => slide_software(app, t),
        _ => slide_finish(app, t),
    };

    let nav = container(
        row![
            button(text("Geri").size(12))
                .padding([8, 16])
                .style(quiet_btn(t, false))
                .on_press(if app.welcome_step > 1 {
                    Message::WelcomeStep(app.welcome_step - 1)
                } else {
                    Message::NoOp
                }),
            horizontal_space(),
            text(format!("Adım {} / 5", app.welcome_step))
                .size(11)
                .font(Font::MONOSPACE)
                .color(t.text_muted),
            horizontal_space(),
            if app.welcome_step < 5 {
                button(text("Devam").size(12))
                    .padding([8, 18])
                    .style(primary_btn(t))
                    .on_press(Message::WelcomeStep(app.welcome_step + 1))
            } else {
                button(text("Masaüstüne Başla").size(12))
                    .padding([8, 18])
                    .style(primary_btn(t))
                    .on_press(Message::FinishWelcome)
            },
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([12, 18]);

    column![
        topbar,
        stepper,
        Space::with_height(8.0),
        hairline_h(t),
        scrollable(container(content).padding([16, 18]).width(Length::Fill)).height(Length::Fill),
        hairline_h(t),
        nav,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn slide_welcome<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    column![
        section_card(
            "Ankora Linux'a Hoş Geldiniz",
            column![
                text("Bu masaüstü ortamı WebKitGTK, Tauri ve JavaScript olmadan saf Rust ile çalışır.")
                    .size(13)
                    .color(t.text_secondary),
                row![
                    stat_chip("Sistem", &app.telemetry.os_name, t),
                    stat_chip("Init", &app.telemetry.init_system, t),
                    stat_chip("Çekirdek", &app.telemetry.kernel_version, t),
                    stat_chip("Kabuk RSS", &format!("{:.1} MB", app.telemetry.self_rss_mb), t),
                ]
                .spacing(10),
                row![
                    button(text("Güncellemeleri Denetle").size(12))
                        .padding([8, 14])
                        .style(quiet_btn(t, false))
                        .on_press(Message::OpenWindow(WindowId::Updater)),
                    button(text("Sistem Doktoru").size(12))
                        .padding([8, 14])
                        .style(quiet_btn(t, false))
                        .on_press(Message::OpenWindow(WindowId::Doctor)),
                    if app.live_session {
                        Element::from(
                            button(text("Sistemi Diske Kur").size(12))
                                .padding([8, 14])
                                .style(primary_btn(t))
                                .on_press(Message::OpenWindow(WindowId::Installer)),
                        )
                    } else {
                        Space::with_width(0.0).into()
                    },
                ]
                .spacing(8),
            ]
            .spacing(12)
            .into(),
            t,
        ),
        section_card(
            "Masaüstü Öne Çıkanlar",
            column![
                text("1. Beş farklı arayüz yüzü: Arduvaz, Bakır, Bostan, Cıvata ve Klasik 4.7.").size(12).color(t.text_secondary),
                text("2. Düşük bellek hedefi: boşta 650 MB altında çalışma bütçesi.").size(12).color(t.text_secondary),
                text("3. Ctrl + Boşluk ile Başlat menüsü, Alt + Boşluk ile Evrensel Arama, Ctrl + Q ile Hızlı Ayarlar.").size(12).color(t.text_secondary),
            ]
            .spacing(6)
            .into(),
            t,
        ),
    ]
    .spacing(12)
    .into()
}

fn slide_appearance<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let face_row = row(FaceId::ALL
        .iter()
        .map(|f| {
            let active = app.config.face == *f;
            let swatch = match f {
                FaceId::Arduvaz => rgb_hex(0x25, 0x63, 0xeb),
                FaceId::Bakir => rgb_hex(0xd8, 0x8c, 0x5a),
                FaceId::Bostan => rgb_hex(0x3b, 0x72, 0x30),
                FaceId::Civata => rgb_hex(0x1d, 0x4e, 0xd8),
                FaceId::Legacy => rgb_hex(0x4c, 0xc2, 0xff),
            };
            button(
                column![
                    container(Space::new(Length::Fill, Length::Fixed(36.0))).style(move |_| {
                        container::Style {
                            background: Some(Background::Color(swatch)),
                            border: Border {
                                radius: 6.0.into(),
                                ..Border::default()
                            },
                            ..container::Style::default()
                        }
                    }),
                    text(f.label()).size(12).color(t.text_primary),
                    text(f.subtitle()).size(10).color(t.text_muted),
                ]
                .spacing(6),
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
        section_card("Arayüz Yüzü Seçin (5 Yüz)", face_row.into(), t),
        section_card(
            "Tema Modu",
            row![
                button(text("Koyu Tema").size(12))
                    .padding([8, 16])
                    .style(quiet_btn(t, app.config.theme == ThemeMode::Dark))
                    .on_press(Message::SetThemeMode(ThemeMode::Dark)),
                button(text("Açık Tema").size(12))
                    .padding([8, 16])
                    .style(quiet_btn(t, app.config.theme == ThemeMode::Light))
                    .on_press(Message::SetThemeMode(ThemeMode::Light)),
                button(text("Panel Konumunu Değiştir").size(12))
                    .padding([8, 16])
                    .style(quiet_btn(t, false))
                    .on_press(Message::TogglePanelPosition),
            ]
            .spacing(8)
            .into(),
            t,
        ),
    ]
    .spacing(12)
    .into()
}

fn slide_ai<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    column![section_card(
        "Yerel Ankora AI (Ollama)",
        column![
            text(&app.ollama.note).size(13).color(t.text_primary),
            text(format!(
                "Donanımınıza uygun önerilen yerel model: {} (toplam RAM: {} MB)",
                app.ollama.recommended_model, app.telemetry.mem_total_mb
            ))
            .size(12)
            .color(t.text_secondary),
            text("Güvenlik sınırı: Ollama bağlantısı yalnızca yerel 127.0.0.1 adresine izin verir.")
                .size(11)
                .color(t.text_muted),
            row![
                button(text("Bağlantıyı Yeniden Dene").size(12))
                    .padding([8, 14])
                    .style(quiet_btn(t, false))
                    .on_press(Message::AiCheckOllama),
                button(text("AI Penceresini Aç").size(12))
                    .padding([8, 14])
                    .style(primary_btn(t))
                    .on_press(Message::OpenWindow(WindowId::Ai)),
            ]
            .spacing(8),
        ]
        .spacing(10)
        .into(),
        t,
    )]
    .spacing(12)
    .into()
}

fn slide_software<'a>(_app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    column![section_card(
        "Yazılım ve Ekosistem",
        column![
            text("Debian 13 APT deposu, yerel web uygulamaları ve oyun araçları tek merkezden yönetilir.")
                .size(12)
                .color(t.text_secondary),
            row![
                button(text("Yazılım Mağazası").size(12))
                    .padding([8, 14])
                    .style(primary_btn(t))
                    .on_press(Message::OpenWindow(WindowId::Store)),
                button(text("Web Mağazası").size(12))
                    .padding([8, 14])
                    .style(quiet_btn(t, false))
                    .on_press(Message::OpenWindow(WindowId::WebAppStore)),
                button(text("Telefon Bağlantısı").size(12))
                    .padding([8, 14])
                    .style(quiet_btn(t, false))
                    .on_press(Message::OpenWindow(WindowId::PhoneConnect)),
                button(text("Oyun Merkezi").size(12))
                    .padding([8, 14])
                    .style(quiet_btn(t, false))
                    .on_press(Message::OpenWindow(WindowId::GamingHub)),
            ]
            .spacing(8),
        ]
        .spacing(10)
        .into(),
        t,
    )]
    .into()
}

fn slide_finish<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    column![section_card(
        "Oturum Kilidi ve Kapanış",
        column![
            text("İsteğe bağlı olarak kilit ekranı PIN'i belirleyebilirsiniz.")
                .size(12)
                .color(t.text_secondary),
            row![
                text_input("En az 4 haneli PIN...", &app.new_pin_input)
                    .secure(true)
                    .on_input(Message::NewPinChanged)
                    .padding([8, 10])
                    .size(12)
                    .width(Length::Fixed(220.0))
                    .style(input_style(t)),
                button(text("PIN Kaydet").size(12))
                    .padding([8, 14])
                    .style(primary_btn(t))
                    .on_press(Message::SaveLockPin),
            ]
            .spacing(8),
            text(if app.config.lock_pin_hash.is_empty() {
                "PIN ayarlı değil; kilit ekranı Enter ile açılır."
            } else {
                "PIN kayıtlı (SHA-256 tuzlu, sabit zamanlı doğrulama)."
            })
            .size(11)
            .color(t.text_muted),
        ]
        .spacing(10)
        .into(),
        t,
    )]
    .into()
}

fn stat_chip<'a>(label: &'static str, value: &str, t: PaletteTokens) -> Element<'a, Message> {
    container(
        column![
            text(label).size(10).color(t.text_muted),
            text(value.to_string())
                .size(12)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
        ]
        .spacing(2),
    )
    .width(Length::Fill)
    .padding([8, 10])
    .style(move |_| surface_row(t))
    .into()
}
