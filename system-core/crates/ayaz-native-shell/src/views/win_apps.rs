use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, text, text_editor, text_input,
};
use iced::{Alignment, Element, Font, Length};

use crate::state::{AyazShell, Message, WindowId};
use crate::theme::{danger_btn, input_style, primary_btn, quiet_btn, surface_row, PaletteTokens};
use crate::views::section_card;

pub fn view<'a>(app: &'a AyazShell, id: WindowId, t: PaletteTokens) -> Element<'a, Message> {
    match id {
        WindowId::Notepad => notepad_view(app, t),
        WindowId::Calc => calc_view(app, t),
        WindowId::Updater => updater_view(app, t),
        WindowId::Installer => installer_view(app, t),
        WindowId::Screenshot => screenshot_view(app, t),
        WindowId::PhoneConnect => phone_view(app, t),
        WindowId::WebAppStore => webapp_view(app, t),
        WindowId::GamingHub => gaming_view(app, t),
        WindowId::Flasher => flasher_view(app, t),
        WindowId::Report => report_view(app, t),
        _ => doctor_view(app, t),
    }
}

fn notepad_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    column![
        row![
            text("Hızlı Notlar ve Taslaklar").size(13).color(t.text_primary),
            horizontal_space(),
            button(text("Temizle").size(11))
                .padding([5, 10])
                .style(quiet_btn(t, false))
                .on_press(Message::NotepadClear),
        ]
        .align_y(Alignment::Center),
        text_editor(&app.notepad_content)
            .on_action(Message::NotepadAction)
            .height(Length::Fill),
    ]
    .spacing(10)
    .padding(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn calc_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let display = container(
        column![
            text(if app.calc_expr.is_empty() {
                "0"
            } else {
                app.calc_expr.as_str()
            })
            .size(16)
            .font(Font::MONOSPACE)
            .color(t.text_secondary),
            text(&app.calc_result)
                .size(30)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
        ]
        .spacing(4)
        .align_x(Alignment::End)
        .width(Length::Fill),
    )
    .padding(14)
    .width(Length::Fill)
    .style(move |_| surface_row(t));

    let k = |ch: char, label: &'static str| {
        button(text(label).size(16).font(Font::MONOSPACE))
            .width(Length::Fill)
            .padding([12, 0])
            .style(quiet_btn(t, false))
            .on_press(Message::CalcKey(ch))
    };

    let pad = column![
        row![
            button(text("C").size(15))
                .width(Length::Fill)
                .padding([12, 0])
                .style(danger_btn(t))
                .on_press(Message::CalcClear),
            button(text("Sil").size(14))
                .width(Length::Fill)
                .padding([12, 0])
                .style(quiet_btn(t, false))
                .on_press(Message::CalcBackspace),
            k('%', "%"),
            k('/', "/"),
        ]
        .spacing(6),
        row![k('7', "7"), k('8', "8"), k('9', "9"), k('*', "*")].spacing(6),
        row![k('4', "4"), k('5', "5"), k('6', "6"), k('-', "-")].spacing(6),
        row![k('1', "1"), k('2', "2"), k('3', "3"), k('+', "+")].spacing(6),
        row![
            k('0', "0"),
            k('.', "."),
            button(text("=").size(16))
                .width(Length::FillPortion(2))
                .padding([12, 0])
                .style(primary_btn(t))
                .on_press(Message::CalcEval),
        ]
        .spacing(6),
    ]
    .spacing(6);

    let history = column(
        app.calc_history
            .iter()
            .take(4)
            .map(|h| text(h).size(11).font(Font::MONOSPACE).color(t.text_muted).into())
            .collect::<Vec<_>>(),
    )
    .spacing(2);

    column![display, pad, history]
        .spacing(12)
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn updater_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let list: Element<'a, Message> = if app.update_summary.upgradable.is_empty() {
        text(&app.update_summary.note).size(12).color(t.text_secondary).into()
    } else {
        column(
            app.update_summary
                .upgradable
                .iter()
                .map(|p| {
                    container(
                        row![
                            text(&p.name).size(12).font(Font::MONOSPACE).color(t.text_primary),
                            horizontal_space(),
                            text(format!("{} -> {}", p.current_version, p.candidate_version))
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(t.accent_text),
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

    scrollable(
        column![section_card(
            "Sistem Güncellemeleri",
            column![
                text(format!("{} · Sürüm {}", app.update_summary.os_pretty_name, app.update_summary.system_version))
                    .size(12)
                    .color(t.text_secondary),
                button(text("Güncellemeleri Denetle").size(12))
                    .padding([8, 14])
                    .style(primary_btn(t))
                    .on_press(Message::CheckUpdates),
                list,
            ]
            .spacing(10)
            .into(),
            t,
        )]
        .padding(16),
    )
    .height(Length::Fill)
    .into()
}

fn installer_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    column![section_card(
        "Ankora Linux Kurulumu (Calamares)",
        column![
            text(if app.live_session {
                "Canlı (Live) oturum algılandı. Disk kurulumu Calamares ile başlatılır."
            } else {
                "Bu sistem kurulu bir oturum olarak çalışıyor."
            })
            .size(13)
            .color(t.text_secondary),
            button(text("Calamares Kurulum Sihirbazını Başlat").size(12))
                .padding([9, 16])
                .style(primary_btn(t))
                .on_press(Message::LaunchCalamares),
        ]
        .spacing(12)
        .into(),
        t,
    )]
    .padding(16)
    .into()
}

fn screenshot_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    column![section_card(
        "Ekran Alıntısı",
        column![
            text("Tam ekran görüntüsü Resimler/Screenshots klasörüne kaydedilir.")
                .size(12)
                .color(t.text_secondary),
            button(text("Tam Ekran Görüntüsü Al").size(12))
                .padding([9, 16])
                .style(primary_btn(t))
                .on_press(Message::TakeScreenshot),
            if !app.screenshot_last_path.is_empty() {
                text(format!("Son kayıt: {}", app.screenshot_last_path))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(t.success)
            } else {
                text("Henüz görüntü alınmadı.").size(11).color(t.text_muted)
            },
        ]
        .spacing(10)
        .into(),
        t,
    )]
    .padding(16)
    .into()
}

fn phone_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let body: Element<'a, Message> = if !app.phone.installed {
        text("KDE Connect bu sistemde kurulu değil. Mağazadan kdeconnect paketini kurabilirsiniz.")
            .size(12)
            .color(t.text_muted)
            .into()
    } else if app.phone.devices.is_empty() {
        text("Eşleşmiş veya erişilebilir telefon bulunamadı.").size(12).color(t.text_secondary).into()
    } else {
        column(
            app.phone
                .devices
                .iter()
                .map(|d| text(d).size(12).color(t.text_primary).into())
                .collect::<Vec<_>>(),
        )
        .spacing(6)
        .into()
    };
    column![section_card("Telefon Bağlantısı (KDE Connect)", body, t)]
        .padding(16)
        .into()
}

fn webapp_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let list = column(
        app.webapps
            .iter()
            .map(|w| {
                container(
                    row![
                        column![
                            text(&w.name).size(12).color(t.text_primary),
                            text(&w.url).size(10).font(Font::MONOSPACE).color(t.text_muted),
                        ]
                        .spacing(2),
                        horizontal_space(),
                        button(text("Kaldır").size(10))
                            .padding([4, 8])
                            .style(danger_btn(t))
                            .on_press(Message::WebAppRemove(w.id.clone())),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding([7, 10])
                .width(Length::Fill)
                .style(move |_| surface_row(t))
                .into()
            })
            .collect::<Vec<_>>(),
    )
    .spacing(6);

    scrollable(
        column![
            section_card(
                "Yeni Web Uygulaması Ekle",
                row![
                    text_input("Ad (ör. EBA)", &app.webapp_name_input)
                        .on_input(Message::WebAppNameChanged)
                        .padding([7, 10])
                        .size(12)
                        .style(input_style(t)),
                    text_input("https://...", &app.webapp_url_input)
                        .on_input(Message::WebAppUrlChanged)
                        .padding([7, 10])
                        .size(12)
                        .style(input_style(t)),
                    button(text("Ekle").size(12))
                        .padding([7, 14])
                        .style(primary_btn(t))
                        .on_press(Message::WebAppAdd),
                ]
                .spacing(8)
                .into(),
                t,
            ),
            section_card("Kayıtlı Web Uygulamaları", list.into(), t),
        ]
        .spacing(12)
        .padding(16),
    )
    .height(Length::Fill)
    .into()
}

fn gaming_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let badge = |label: &'static str, ok: bool| {
        container(
            row![
                text(label).size(12).color(t.text_primary),
                horizontal_space(),
                text(if ok { "Kurulu" } else { "Yok" })
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(if ok { t.success } else { t.text_muted }),
            ]
            .align_y(Alignment::Center),
        )
        .padding([7, 10])
        .width(Length::Fill)
        .style(move |_| surface_row(t))
    };

    column![section_card(
        "Oyun ve Windows Uyumluluk Durumu",
        column![
            badge("Wine", app.gaming.wine),
            badge("Steam", app.gaming.steam),
            badge("Lutris", app.gaming.lutris),
            badge("GameMode", app.gaming.gamemode),
            badge("Vulkan Desteği", app.gaming.vulkan),
        ]
        .spacing(6)
        .into(),
        t,
    )]
    .padding(16)
    .into()
}

fn flasher_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let body: Element<'a, Message> = if app.flash_targets.is_empty() {
        text("Takılı çıkarılabilir USB hedef disk bulunamadı (sistem diski korunur).")
            .size(12)
            .color(t.text_muted)
            .into()
    } else {
        column(
            app.flash_targets
                .iter()
                .map(|d| {
                    container(
                        row![
                            text(&d.dev_path).size(12).font(Font::MONOSPACE).color(t.text_primary),
                            text(&d.label).size(12).color(t.text_secondary),
                            horizontal_space(),
                            text(&d.size).size(11).font(Font::MONOSPACE).color(t.text_muted),
                        ]
                        .spacing(8),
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
    column![section_card("USB Hedef Sürücüleri (Sistem Diski Korumalı)", body, t)]
        .padding(16)
        .into()
}

fn report_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    column![section_card(
        "Ankora Report (Geri Bildirim)",
        column![
            text("Karşılaştığınız hatayı veya önerinizi yazıp GitHub sorun kaydına ekleyebilirsiniz.")
                .size(12)
                .color(t.text_secondary),
            text_input("Kısa hata açıklaması...", &app.report_text)
                .on_input(Message::ReportTextChanged)
                .padding([8, 10])
                .size(12)
                .style(input_style(t)),
            button(text("Taslak Hazırla").size(12))
                .padding([8, 14])
                .style(primary_btn(t))
                .on_press(Message::ReportCopyNote),
        ]
        .spacing(10)
        .into(),
        t,
    )]
    .padding(16)
    .into()
}

fn doctor_view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    scrollable(
        column![section_card(
            "Ankora Sistem Doktoru (Debian 13 + systemd)",
            column(
                app.doctor
                    .checks
                    .iter()
                    .map(|c| {
                        container(
                            row![
                                text(if c.ok { "TAMAM" } else { "UYARI" })
                                    .size(10)
                                    .font(Font::MONOSPACE)
                                    .color(if c.ok { t.success } else { t.danger })
                                    .width(Length::Fixed(52.0)),
                                column![
                                    text(&c.name).size(12).color(t.text_primary),
                                    text(&c.detail).size(11).color(t.text_secondary),
                                ]
                                .spacing(2),
                            ]
                            .spacing(10)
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
            .into(),
            t,
        )]
        .padding(16),
    )
    .height(Length::Fill)
    .into()
}
