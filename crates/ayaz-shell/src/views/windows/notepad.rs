use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{button, column, horizontal_space, row, text, text_editor};
use iced::{Alignment, Element, Font, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let status = if state.notepad_dirty {
        "Kaydedilmemiş değişiklikler var"
    } else {
        "Kayıtlı"
    };

    column![
        row![
            text(&state.notepad_filename)
                .size(12)
                .font(Font::MONOSPACE)
                .color(palette.text_primary),
            text(status).size(11).color(if state.notepad_dirty {
                palette.warning
            } else {
                palette.text_muted
            }),
            horizontal_space(),
            button(text("Kaydet").size(12))
                .padding([6, 14])
                .style(theme::primary_button(palette))
                .on_press(Message::SaveNotepad),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        text_editor(&state.notepad_content)
            .on_action(Message::NotepadAction)
            .height(Length::Fill)
            .font(Font::MONOSPACE),
    ]
    .spacing(10)
    .padding(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
