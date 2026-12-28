use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Font, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let quick_cmds = ["help", "uname -a", "uptime", "free -m", "df -h", "lsblk", "clear"];
    let mut chips = row![].spacing(6).align_y(Alignment::Center);
    for cmd in quick_cmds {
        chips = chips.push(
            button(text(cmd).size(11).font(Font::MONOSPACE))
                .padding([4, 9])
                .style(theme::subtle_button(palette))
                .on_press(Message::RunTerminalQuick(cmd.to_string())),
        );
    }

    let mut out_col = column![].spacing(4);
    for line in &state.terminal_lines {
        out_col = out_col.push(
            text(line)
                .size(12)
                .font(Font::MONOSPACE)
                .color(if line.starts_with('$') {
                    palette.accent
                } else {
                    palette.text_primary
                }),
        );
    }

    column![
        row![
            chips,
            horizontal_space(),
            button(text("Harici Uçbirim Aç").size(11))
                .padding([5, 10])
                .style(theme::subtle_button(palette))
                .on_press(Message::OpenExternalTerminal),
        ]
        .align_y(Alignment::Center),
        container(scrollable(out_col).height(Length::Fill))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(12)
            .style(theme::root_container(palette)),
        row![
            text("$").size(13).font(Font::MONOSPACE).color(palette.accent),
            text_input("Komut yazın (ör. help, uname -a, free -m)", &state.terminal_input)
                .on_input(Message::TerminalInputChanged)
                .on_submit(Message::RunTerminalCommand)
                .padding([8, 10])
                .size(12)
                .font(Font::MONOSPACE)
                .style(theme::search_input(palette)),
            button(text("Çalıştır").size(12))
                .padding([8, 14])
                .style(theme::primary_button(palette))
                .on_press(Message::RunTerminalCommand),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(10)
    .padding(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
