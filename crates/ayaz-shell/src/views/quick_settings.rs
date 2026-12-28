use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use ayaz_core::PowerAction;
use iced::widget::{button, column, container, horizontal_space, row, text, vertical_space};
use iced::{Alignment, Element, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let drawer = column![
        row![
            text("Hızlı Ayarlar").size(16).color(palette.text_primary),
            horizontal_space(),
            button(text("Kapat").size(11))
                .padding([4, 8])
                .style(theme::subtle_button(palette))
                .on_press(Message::ToggleQuickSettings),
        ]
        .align_y(Alignment::Center),
        text(format!("{} · {}", state.clock_time, state.clock_date))
            .size(12)
            .color(palette.text_secondary),
        button(text(format!("Tema: {}", state.config.theme.label())).size(13))
            .padding([10, 12])
            .width(Length::Fill)
            .style(theme::subtle_button(palette))
            .on_press(Message::ToggleTheme),
        button(text(format!("Raf: {}", state.config.shelf_edge.label())).size(13))
            .padding([10, 12])
            .width(Length::Fill)
            .style(theme::subtle_button(palette))
            .on_press(Message::ToggleShelfEdge),
        button(text("Verileri Yenile").size(13))
            .padding([10, 12])
            .width(Length::Fill)
            .style(theme::subtle_button(palette))
            .on_press(Message::RefreshSystem),
        vertical_space(),
        text("Oturum ve Güç").size(12).color(palette.text_muted),
        button(text("Ekranı Kilitle").size(13))
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::subtle_button(palette))
            .on_press(Message::RunPower(PowerAction::Lock)),
        button(text("Uyku").size(13))
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::subtle_button(palette))
            .on_press(Message::RunPower(PowerAction::Suspend)),
        button(text("Yeniden Başlat").size(13))
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::subtle_button(palette))
            .on_press(Message::RunPower(PowerAction::Reboot)),
        button(text("Bilgisayarı Kapat").size(13))
            .padding([8, 12])
            .width(Length::Fill)
            .style(theme::danger_button(palette))
            .on_press(Message::RunPower(PowerAction::PowerOff)),
    ]
    .spacing(10)
    .padding(16)
    .width(Length::Fixed(260.0))
    .height(Length::Fill);

    container(drawer)
        .width(Length::Fixed(260.0))
        .height(Length::Fill)
        .style(theme::panel_container(palette))
        .into()
}
