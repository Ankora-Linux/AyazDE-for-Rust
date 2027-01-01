use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Element, Font, Length};

use crate::state::{AyazShell, Message};
use crate::theme::{input_style, primary_btn, quiet_btn, rgb_hex, PaletteTokens};

pub fn view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let quick = row![
        quick_chip("uname -a", t),
        quick_chip("free -m", t),
        quick_chip("df -h", t),
        quick_chip("ls -la", t),
        quick_chip("uptime", t),
        horizontal_space(),
        button(text("Temizle").size(11))
            .padding([5, 10])
            .style(quiet_btn(t, false))
            .on_press(Message::TerminalClear),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let output = container(
        scrollable(
            column(
                app.terminal_lines
                    .iter()
                    .map(|l| {
                        text(l)
                            .size(12)
                            .font(Font::MONOSPACE)
                            .color(rgb_hex(0xe2, 0xe8, 0xf0))
                            .into()
                    })
                    .collect::<Vec<_>>(),
            )
            .spacing(3)
            .width(Length::Fill),
        )
        .height(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(12)
    .style(|_| container::Style {
        background: Some(Background::Color(rgb_hex(0x0f, 0x11, 0x17))),
        border: Border {
            color: rgb_hex(0x24, 0x29, 0x36),
            width: 1.0,
            radius: 8.0.into(),
        },
        ..container::Style::default()
    });

    let prompt = row![
        text(format!("{}$", app.terminal_cwd.file_name().and_then(|s| s.to_str()).unwrap_or("/")))
            .size(12)
            .font(Font::MONOSPACE)
            .color(t.accent_text),
        text_input("Komut yazın (kabuksuz doğrudan yürütme)...", &app.terminal_input)
            .on_input(Message::TerminalInputChanged)
            .on_submit(Message::TerminalSubmit)
            .padding([8, 10])
            .size(12)
            .style(input_style(t)),
        button(text("Çalıştır").size(12))
            .padding([8, 14])
            .style(primary_btn(t))
            .on_press(Message::TerminalSubmit),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    column![quick, output, prompt]
        .spacing(10)
        .padding(14)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn quick_chip<'a>(cmd: &'static str, t: PaletteTokens) -> Element<'a, Message> {
    button(text(cmd).size(11).font(Font::MONOSPACE).color(t.text_primary))
        .padding([4, 9])
        .style(quiet_btn(t, false))
        .on_press(Message::TerminalQuick(cmd.to_string()))
        .into()
}
