use iced::widget::{button, column, container, horizontal_space, row, text};
use iced::{Alignment, Element, Font, Length};

use crate::state::{AyazShell, Message};
use crate::theme::{primary_btn, quiet_btn, surface_row, PaletteTokens};
use crate::views::section_card;

pub fn view(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let controls = row![
        button(text("Sistem denetimini calistir").size(12))
            .padding([8, 16])
            .style(primary_btn(t))
            .on_press(Message::RunDoctor),
        button(text("Yerel Ollama kontrol et").size(12))
            .padding([8, 14])
            .style(quiet_btn(t, false))
            .on_press(Message::RefreshOllama),
        horizontal_space(),
        text(format!(
            "Init: {} · RSS: {:.1} MB",
            app.doctor_report.init_system, app.doctor_report.self_rss_mb
        ))
        .size(12)
        .font(Font::MONOSPACE)
        .color(t.text_muted),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut checks_col = column![].spacing(8);
    for c in &app.doctor_report.checks {
        let badge = if c.ok { "OK" } else { "UYARI" };
        let color = if c.ok { t.success } else { t.danger };
        checks_col = checks_col.push(
            container(
                row![
                    column![
                        text(&c.name).size(13).color(t.text_primary),
                        text(&c.detail).size(12).color(t.text_secondary),
                    ]
                    .spacing(2),
                    horizontal_space(),
                    text(badge)
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(color),
                ]
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([10, 14])
            .style(move |_theme| surface_row(t)),
        );
    }

    let mut ollama_col = column![text(&app.ollama.note).size(13).color(t.text_secondary)].spacing(6);
    for model in &app.ollama.models {
        ollama_col = ollama_col.push(
            text(model)
                .size(12)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
        );
    }

    column![
        controls,
        section_card("Sistem saglik denetimleri", checks_col.into(), t),
        section_card("Yerel AI (Ollama)", ollama_col.into(), t),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}
