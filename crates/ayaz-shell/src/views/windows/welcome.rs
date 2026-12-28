use crate::assets;
use crate::state::{AyazShell, Message, WindowId};
use crate::theme::{self, AyazPalette};
use ayaz_core::{FaceId, KeyboardLayout, ThemePreset};
use iced::widget::{button, checkbox, column, container, horizontal_space, row, text};
use iced::{Alignment, Element, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let steps: [(u8, &str); 5] = [
        (1, "1 Hoş Geldin"),
        (2, "2 Görünüm"),
        (3, "3 Ankora AI"),
        (4, "4 Yazılım"),
        (5, "5 Başla"),
    ];

    let mut stepper = row![].spacing(6).width(Length::Fill);
    for (num, label) in steps {
        stepper = stepper.push(
            button(text(label).size(12))
                .width(Length::FillPortion(1))
                .padding([8, 10])
                .style(theme::nav_pill_button(palette, state.welcome_step == num))
                .on_press(Message::SetWelcomeStep(num)),
        );
    }

    let body: Element<'_, Message> = match state.welcome_step {
        1 => {
            let mut kb_row = row![].spacing(6);
            for layout in KeyboardLayout::ALL {
                kb_row = kb_row.push(
                    button(text(layout.label()).size(11))
                        .padding([6, 12])
                        .style(theme::nav_pill_button(
                            palette,
                            state.config.keyboard_layout == layout,
                        ))
                        .on_press(Message::SetKeyboardLayout(layout)),
                );
            }
            column![
                row![
                    column![
                        text("Ankora Linux 5.2'ye Hoş Geldin")
                            .size(22)
                            .color(palette.text_primary),
                        text("Sade ve düşük kaynak tüketimli günlük çalışma ortamın hazır. Birkaç adımda sistemini düzenleyebilirsin.")
                            .size(12)
                            .color(palette.text_secondary),
                    ]
                    .spacing(6)
                    .width(Length::FillPortion(3)),
                    container(
                        column![
                            text("Aktif Masaüstü Ortamı")
                                .size(11)
                                .color(palette.text_muted),
                            text("AyazDE for Rust")
                                .size(16)
                                .color(palette.accent),
                            text("Sıfır WebKitGTK ve Tauri bağımlılığı ile saf Rust kabuğu.")
                                .size(11)
                                .color(palette.text_secondary),
                        ]
                        .spacing(6),
                    )
                    .padding(14)
                    .width(Length::FillPortion(2))
                    .style(theme::card_container(palette)),
                ]
                .spacing(12),
                container(
                    row![
                        column![
                            text("Klavye Düzeni").size(13).color(palette.text_primary),
                            text(format!("Seçili düzen: {}", state.config.keyboard_layout.label()))
                                .size(11)
                                .color(palette.text_secondary),
                        ]
                        .spacing(2),
                        horizontal_space(),
                        kb_row,
                    ]
                    .align_y(Alignment::Center),
                )
                .padding(14)
                .width(Length::Fill)
                .style(theme::card_container(palette)),
                container(
                    row![
                        column![
                            text("Sistem Güncellemeleri")
                                .size(13)
                                .color(palette.text_primary),
                            text("Paketleri ve güvenlik güncellemelerini denetle.")
                                .size(11)
                                .color(palette.text_secondary),
                        ]
                        .spacing(2),
                        horizontal_space(),
                        button(text("Denetle").size(12))
                            .padding([6, 14])
                            .style(theme::subtle_button(palette))
                            .on_press(Message::OpenWindow(WindowId::Updater)),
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
        2 => {
            let mut face_row = row![].spacing(8);
            for face in [FaceId::Kiyi, FaceId::Arduvaz, FaceId::Bostan, FaceId::Civata] {
                face_row = face_row.push(
                    button(
                        column![
                            text(face.label()).size(12),
                            text(face.description()).size(10).color(palette.text_secondary),
                        ]
                        .spacing(3),
                    )
                    .width(Length::FillPortion(1))
                    .padding(10)
                    .style(theme::choice_card_button(
                        palette,
                        state.config.face == face,
                        state.is_civata(),
                    ))
                    .on_press(Message::SetFace(face)),
                );
            }
            let mut theme_row = row![].spacing(8);
            for p in [
                ThemePreset::KiyiDark,
                ThemePreset::KiyiLight,
                ThemePreset::Bostan,
                ThemePreset::Civata,
            ] {
                theme_row = theme_row.push(
                    button(text(p.label()).size(12))
                        .width(Length::FillPortion(1))
                        .padding([8, 10])
                        .style(theme::nav_pill_button(
                            palette,
                            state.config.theme_preset == p,
                        ))
                        .on_press(Message::SetThemePreset(p)),
                );
            }
            column![
                text("Görünüm ve Masaüstü Yüzü")
                    .size(18)
                    .color(palette.text_primary),
                face_row,
                theme_row,
            ]
            .spacing(12)
            .into()
        }
        3 => column![
            text("Ankora AI (Yerel Gizlilik)")
                .size(18)
                .color(palette.text_primary),
            container(
                column![
                    text(if state.ollama_online {
                        "Ollama hizmeti çevrimiçi (127.0.0.1:11434)."
                    } else {
                        "Yerel Ollama hizmeti kapalı. Hiçbir veri dışarı gönderilmez."
                    })
                    .size(13),
                    button(text("AI Asistanı Aç").size(12))
                        .padding([8, 14])
                        .style(theme::primary_button(palette))
                        .on_press(Message::OpenWindow(WindowId::Ai)),
                ]
                .spacing(10),
            )
            .padding(16)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        ]
        .spacing(12)
        .into(),
        4 => column![
            text("Yazılım Mağazası ve Araçlar")
                .size(18)
                .color(palette.text_primary),
            row![
                button(text("Yazılım Mağazasını Aç").size(12))
                    .padding([10, 14])
                    .style(theme::primary_button(palette))
                    .on_press(Message::OpenWindow(WindowId::Store)),
                button(text("Oyun Merkezini Aç").size(12))
                    .padding([10, 14])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::OpenWindow(WindowId::GamingHub)),
                button(text("Telefon Bağlantısı").size(12))
                    .padding([10, 14])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::OpenWindow(WindowId::PhoneConnect)),
            ]
            .spacing(8),
        ]
        .spacing(12)
        .into(),
        _ => column![
            text("Hazırsın").size(22).color(palette.text_primary),
            text("İstediğin zaman Sistem Ayarlarından yüz, tema veya ekran düzenini değiştirebilirsin.")
                .size(12)
                .color(palette.text_secondary),
            row![
                button(text("Dosyaları Aç").size(12))
                    .padding([8, 14])
                    .style(theme::primary_button(palette))
                    .on_press(Message::OpenWindow(WindowId::Files)),
                button(text("Karşılayıcıyı Kapat").size(12))
                    .padding([8, 14])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::CloseWindow(WindowId::Welcome)),
            ]
            .spacing(8),
        ]
        .spacing(12)
        .into(),
    };

    column![
        row![
            assets::logo_img(&state.logo_handle, 32.0),
            column![
                text("Ankora Linux 5.2").size(15).color(palette.text_primary),
                text("Spark · AyazDE")
                    .size(11)
                    .color(palette.text_secondary),
            ]
            .spacing(1),
            horizontal_space(),
            container(text("Ayaz DE").size(11).color(palette.accent))
                .padding([4, 10])
                .style(theme::outlined_badge(palette, 8.0)),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        stepper,
        container(body).height(Length::Fill),
        container(
            row![
                checkbox("Bir daha gösterme", state.config.hide_welcome)
                    .on_toggle(|_| Message::ToggleHideWelcome)
                    .text_size(12),
                horizontal_space(),
                button(text("Geri").size(12))
                    .padding([6, 14])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::SetWelcomeStep(state.welcome_step.saturating_sub(1).max(1))),
                button(text(if state.welcome_step == 5 { "Bitir" } else { "İleri" }).size(12))
                    .padding([6, 14])
                    .style(theme::primary_button(palette))
                    .on_press(if state.welcome_step == 5 {
                        Message::CloseWindow(WindowId::Welcome)
                    } else {
                        Message::SetWelcomeStep((state.welcome_step + 1).min(5))
                    }),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([10, 0]),
    ]
    .spacing(14)
    .padding(20)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
