use iced::widget::{button, column, container, row, text, text_input};
use iced::{Element, Font, Length};

use crate::state::{AyazShell, Message};
use crate::theme::{input_style, primary_btn, quiet_btn, surface_row, PaletteTokens};

pub fn view(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let cwd_line = text(format!("Dizin: {}", app.terminal_cwd.display()))
        .size(12)
        .font(Font::MONOSPACE)
        .color(t.text_muted);

    let mut lines_col = column![].spacing(4);
    for line in &app.terminal_lines {
        lines_col = lines_col.push(
            text(line)
                .size(12)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
        );
    }

    let output_box = container(lines_col)
        .width(Length::Fill)
        .padding(16)
        .style(move |_theme| surface_row(t));

    let prompt = row![
        text_input("Komut yaz (ornek: uname -a)", &app.terminal_input)
            .padding([10, 12])
            .size(13)
            .font(Font::MONOSPACE)
            .style(input_style(t))
            .on_input(Message::TerminalInputChanged)
            .on_submit(Message::TerminalRun),
        button(text("Calistir").size(12))
            .padding([10, 16])
            .style(primary_btn(t))
            .on_press(Message::TerminalRun),
        button(text("Temizle").size(12))
            .padding([10, 14])
            .style(quiet_btn(t, false))
            .on_press(Message::TerminalClear),
    ]
    .spacing(8);

    column![cwd_line, prompt, output_box]
        .spacing(12)
        .width(Length::Fill)
        .into()
}
