use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, text_input};
use iced::{Alignment, Element, Font, Length};

use crate::assets;
use crate::state::{AyazShell, Message};
use crate::theme::{input_style, primary_btn, quiet_btn, surface_row, PaletteTokens};

pub fn view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let status_bar = container(
        row![
            assets::logo_widget(&app.assets, 22.0),
            column![
                text("Ankora AI · Yerel Ollama").size(13).color(t.text_primary),
                text(&app.ollama.note).size(11).color(t.text_muted),
            ]
            .spacing(1),
            horizontal_space(),
            text(format!("Önerilen: {}", app.ollama.recommended_model))
                .size(11)
                .font(Font::MONOSPACE)
                .color(t.accent_text),
            button(text("Denetle").size(11))
                .padding([5, 10])
                .style(quiet_btn(t, false))
                .on_press(Message::AiCheckOllama),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([10, 12])
    .style(move |_| surface_row(t));

    let quick = row![
        button(text("Sistem Durumu").size(11))
            .padding([5, 10])
            .style(quiet_btn(t, false))
            .on_press(Message::AiQuickPrompt("Sistem durumunu ve RAM kullanımını özetle".to_string())),
        button(text("Sistem Doktoru").size(11))
            .padding([5, 10])
            .style(quiet_btn(t, false))
            .on_press(Message::AiQuickPrompt("Sistem doktoru sonuçlarını özetle".to_string())),
        button(text("Hızlandırma Önerisi").size(11))
            .padding([5, 10])
            .style(quiet_btn(t, false))
            .on_press(Message::AiQuickPrompt("Bu sistemde belleği düşük tutmak için ne yapabilirim?".to_string())),
    ]
    .spacing(6);

    let feed = scrollable(
        column(
            app.ai_messages
                .iter()
                .map(|(who, msg)| {
                    container(
                        column![
                            text(who).size(10).color(t.accent_text),
                            text(msg).size(12).color(t.text_primary),
                        ]
                        .spacing(3),
                    )
                    .padding([10, 12])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(8),
    )
    .height(Length::Fill);

    let composer = row![
        text_input("Yerel asistana soru yazın...", &app.ai_input)
            .on_input(Message::AiInputChanged)
            .on_submit(Message::AiSend)
            .padding([8, 10])
            .size(13)
            .style(input_style(t)),
        button(text("Gönder").size(12))
            .padding([8, 16])
            .style(primary_btn(t))
            .on_press(Message::AiSend),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    column![status_bar, quick, feed, composer]
        .spacing(10)
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
