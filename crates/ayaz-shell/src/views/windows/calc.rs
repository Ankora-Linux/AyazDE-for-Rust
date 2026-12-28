use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{button, column, container, horizontal_space, row, text};
use iced::{Alignment, Element, Font, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let rows: [[&str; 4]; 5] = [
        ["C", "BS", "/", "*"],
        ["7", "8", "9", "-"],
        ["4", "5", "6", "+"],
        ["1", "2", "3", "="],
        ["0", ".", "", ""],
    ];

    let mut keypad = column![].spacing(6);
    for r in rows {
        let mut line = row![].spacing(6);
        for key in r {
            if key.is_empty() {
                line = line.push(horizontal_space().width(Length::FillPortion(1)));
                continue;
            }
            let is_eq = key == "=";
            line = line.push(
                button(
                    container(text(key).size(15).font(Font::MONOSPACE))
                        .width(Length::Fill)
                        .center_x(Length::Fill),
                )
                .width(Length::FillPortion(1))
                .height(Length::Fixed(46.0))
                .style(if is_eq {
                    theme::primary_button(palette)
                } else {
                    theme::subtle_button(palette)
                })
                .on_press(Message::CalcPress(key.to_string())),
            );
        }
        keypad = keypad.push(line);
    }

    let mut hist_col = column![].spacing(2);
    for item in state.calc_history.iter().rev().take(3) {
        hist_col = hist_col.push(
            text(item)
                .size(11)
                .font(Font::MONOSPACE)
                .color(palette.text_muted),
        );
    }

    column![
        container(
            column![
                text(&state.calc_expr)
                    .size(12)
                    .font(Font::MONOSPACE)
                    .color(palette.text_muted),
                text(&state.calc_display)
                    .size(30)
                    .font(Font::MONOSPACE)
                    .color(palette.text_primary),
            ]
            .spacing(4)
            .align_x(Alignment::End)
            .width(Length::Fill),
        )
        .padding(14)
        .width(Length::Fill)
        .style(theme::card_container(palette)),
        keypad,
        hist_col,
    ]
    .spacing(10)
    .padding(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
