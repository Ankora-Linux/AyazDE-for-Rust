use crate::assets;
use crate::state::{AyazShell, Message, WindowId};
use crate::theme::{self, AyazPalette};
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Font, Length};

pub fn ai_view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let mut msgs = column![].spacing(8);
    for (is_user, body) in &state.ai_messages {
        msgs = msgs.push(
            container(
                column![
                    text(if *is_user { "Siz" } else { "Ankora AI" })
                        .size(10)
                        .color(palette.text_muted),
                    text(body).size(12).color(palette.text_primary),
                ]
                .spacing(3),
            )
            .padding(10)
            .width(Length::Fill)
            .style(if *is_user {
                theme::card_container(palette)
            } else {
                theme::row_surface_container(palette)
            }),
        );
    }

    column![
        row![
            assets::logo_img(&state.logo_handle, 24.0),
            text("Ankora AI (Yerel Ollama İstemcisi)")
                .size(15)
                .color(palette.text_primary),
            horizontal_space(),
            container(
                text(if state.ollama_online {
                    "Ollama Çevrimiçi"
                } else {
                    "Ollama Kapalı"
                })
                .size(11)
                .color(if state.ollama_online {
                    palette.success
                } else {
                    palette.warning
                }),
            )
            .padding([3, 8])
            .style(theme::outlined_badge(palette, 6.0)),
            button(text("Denetle").size(11))
                .padding([5, 10])
                .style(theme::subtle_button(palette))
                .on_press(Message::RecheckOllama),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        scrollable(msgs).height(Length::Fill),
        row![
            text_input("Yerel modele soru yazın", &state.ai_input)
                .on_input(Message::AiInputChanged)
                .on_submit(Message::AiSendPrompt)
                .padding([8, 10])
                .size(12)
                .style(theme::search_input(palette)),
            button(text("Gönder").size(12))
                .padding([8, 14])
                .style(theme::primary_button(palette))
                .on_press(Message::AiSendPrompt),
        ]
        .spacing(8),
    ]
    .spacing(12)
    .padding(16)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

pub fn updater_view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    info_window(
        palette,
        assets::app_svg(assets::SVG_UPDATER, 36.0).into(),
        "Ankora Linux 5.2 Güncelleyici",
        "Debian 13 (Trixie) ve systemd paket depoları için yerel güncelleme denetimi",
        vec![
            ("İşletim Sistemi", state.telemetry.os_name.clone()),
            ("İnit Sistemi", state.telemetry.init_system.clone()),
            ("Komut", "sudo apt update && sudo apt upgrade".to_string()),
        ],
        Some(("Uçbirimi Aç", Message::OpenWindow(WindowId::Terminal))),
    )
}

pub fn gaming_hub_view(_state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    info_window(
        palette,
        assets::app_svg(assets::SVG_GAMING_HUB, 36.0).into(),
        "Oyun ve Windows Merkezi",
        "Steam Proton, Heroic, Bottles ve Wine uyumluluk araçları için tek merkez",
        vec![
            ("Katmanlar", "Proton, Wine, DXVK, Vulkan".to_string()),
            ("Not", "Kurulumlar Yazılım Mağazasından yönetilir.".to_string()),
        ],
        Some(("Mağazayı Aç", Message::OpenWindow(WindowId::Store))),
    )
}

pub fn webapp_store_view(_state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    info_window(
        palette,
        assets::app_svg(assets::SVG_WEBAPP_STORE, 36.0).into(),
        "Web Mağazası",
        "Web sitelerini yalıtılmış masaüstü uygulama kısayolları olarak düzenleyin",
        vec![
            ("Durum", "Dış ağ gerektiren işlemler bu önizlemede kapalıdır.".to_string()),
        ],
        None,
    )
}

pub fn phone_connect_view(_state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    info_window(
        palette,
        assets::app_svg(assets::SVG_PHONE_CONNECT, 36.0).into(),
        "Telefon Bağlantısı (KDE Connect)",
        "Aynı yerel ağdaki telefon ile bildirim, pano ve dosya aktarımı",
        vec![
            ("Protokol", "Yerel LAN (TCP/UDP 1714-1764)".to_string()),
            ("Paket", "kdeconnect (Yazılım Mağazasında denetlenebilir)".to_string()),
        ],
        Some(("Mağazayı Aç", Message::OpenWindow(WindowId::Store))),
    )
}

pub fn guide_view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    info_window(
        palette,
        assets::logo_img(&state.logo_handle, 36.0).into(),
        "Ankora Linux 5.2 Sistem Rehberi",
        "AyazDE for Rust klavye kısayolları ve düşük RAM mimarisi özeti",
        vec![
            ("Başlat Menüsü", "Ctrl + Boşluk".to_string()),
            ("Komut Merkezi", "Alt + Boşluk".to_string()),
            ("Pencere Değiştirici", "Alt + Tab".to_string()),
            ("Hızlı Ayarlar", "Ctrl + Q".to_string()),
            ("Tema Değiştir", "Ctrl + T".to_string()),
            ("Oturumu Kilitle", "Ctrl + L".to_string()),
        ],
        Some(("Ayarları Aç", Message::OpenWindow(WindowId::Settings))),
    )
}

fn info_window<'a>(
    palette: AyazPalette,
    icon_el: Element<'a, Message>,
    title: &'a str,
    subtitle: &'a str,
    rows: Vec<(&'a str, String)>,
    action: Option<(&'a str, Message)>,
) -> Element<'a, Message> {
    let mut cards = column![].spacing(8);
    for (k, v) in rows {
        cards = cards.push(
            container(
                row![
                    text(k).size(12).color(palette.text_muted),
                    horizontal_space(),
                    text(v)
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(palette.text_primary),
                ]
                .align_y(Alignment::Center),
            )
            .padding([10, 12])
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    }

    let mut col = column![
        row![
            icon_el,
            column![
                text(title).size(18).color(palette.text_primary),
                text(subtitle).size(12).color(palette.text_secondary),
            ]
            .spacing(3),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        cards,
    ]
    .spacing(14)
    .padding(18)
    .width(Length::Fill)
    .height(Length::Fill);

    if let Some((lbl, msg)) = action {
        col = col.push(
            button(text(lbl).size(12))
                .padding([8, 14])
                .style(theme::primary_button(palette))
                .on_press(msg),
        );
    }

    col.into()
}
