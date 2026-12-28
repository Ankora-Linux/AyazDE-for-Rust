use crate::icons;
use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use ayaz_core::{PowerAction, ThemeMode};
use iced::widget::{button, column, container, horizontal_space, row, text, vertical_space};
use iced::{Alignment, Element, Font, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let theme_ico = match state.config.theme {
        ThemeMode::Dark => icons::ICO_SUN,
        ThemeMode::Light => icons::ICO_MOON,
    };

    let mut drawer = column![
        row![
            text("Hızlı Ayarlar").size(16).color(palette.text_primary),
            horizontal_space(),
            button(
                row![
                    icons::icon(icons::ICO_CLOSE, 13.0, palette.text_secondary),
                    text("Esc").size(11).font(Font::MONOSPACE),
                ]
                .spacing(4)
                .align_y(Alignment::Center),
            )
            .padding([4, 8])
            .style(theme::subtle_button(palette))
            .on_press(Message::ToggleQuickSettings),
        ]
        .align_y(Alignment::Center),
        text(format!("{} · {}", state.clock_time, state.clock_date))
            .size(12)
            .font(Font::MONOSPACE)
            .color(palette.text_secondary),
        button(
            row![
                icons::icon(theme_ico, 15.0, palette.text_primary),
                text(format!("Tema: {}", state.config.theme.label())).size(13),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([10, 12])
        .width(Length::Fill)
        .style(theme::subtle_button(palette))
        .on_press(Message::ToggleTheme),
        button(
            row![
                icons::icon(icons::ICO_LAYOUT, 15.0, palette.text_primary),
                text(format!("Raf: {}", state.config.shelf_edge.label())).size(13),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([10, 12])
        .width(Length::Fill)
        .style(theme::subtle_button(palette))
        .on_press(Message::ToggleShelfEdge),
        button(
            row![
                icons::icon(icons::ICO_REFRESH, 15.0, palette.text_primary),
                text("Verileri yenile").size(13),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([10, 12])
        .width(Length::Fill)
        .style(theme::subtle_button(palette))
        .on_press(Message::RefreshSystem),
        vertical_space(),
    ]
    .spacing(10)
    .padding(16)
    .width(Length::Fixed(264.0))
    .height(Length::Fill);

    if let Some(pending) = state.pending_power_confirm {
        let prompt = match pending {
            PowerAction::Reboot => "Yeniden başlatmayı onayla",
            PowerAction::PowerOff => "Bilgisayarı kapatmayı onayla",
            _ => "Güç işlemini onayla",
        };
        let confirm_box = container(
            column![
                row![
                    icons::icon(icons::ICO_ALERT, 16.0, palette.danger),
                    text(prompt).size(13).color(palette.text_primary),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                text("Açık uygulamalar kaydedilmemişse kapanabilir")
                    .size(12)
                    .color(palette.text_secondary),
                row![
                    button(text("Onayla").size(12))
                        .padding([8, 12])
                        .width(Length::Fill)
                        .style(theme::danger_confirm_button(palette))
                        .on_press(Message::ConfirmPower),
                    button(text("Vazgeç").size(12))
                        .padding([8, 12])
                        .width(Length::Fill)
                        .style(theme::subtle_button(palette))
                        .on_press(Message::CancelPower),
                ]
                .spacing(8),
            ]
            .spacing(10),
        )
        .padding(12)
        .width(Length::Fill)
        .style(theme::confirm_container(palette));
        drawer = drawer.push(confirm_box);
    }

    drawer = drawer.push(text("Oturum ve güç").size(12).color(palette.text_muted));
    drawer = drawer.push(
        button(
            row![
                icons::icon(icons::ICO_LOCK, 15.0, palette.text_primary),
                text("Ekranı kilitle").size(13),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .style(theme::subtle_button(palette))
        .on_press(Message::RequestPower(PowerAction::Lock)),
    );
    drawer = drawer.push(
        button(
            row![
                icons::icon(icons::ICO_SLEEP, 15.0, palette.text_primary),
                text("Uyku").size(13),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .style(theme::subtle_button(palette))
        .on_press(Message::RequestPower(PowerAction::Suspend)),
    );
    drawer = drawer.push(
        button(
            row![
                icons::icon(icons::ICO_REBOOT, 15.0, palette.text_primary),
                text("Yeniden başlat").size(13),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .style(theme::subtle_button(palette))
        .on_press(Message::RequestPower(PowerAction::Reboot)),
    );
    drawer = drawer.push(
        button(
            row![
                icons::icon(icons::ICO_POWER, 15.0, palette.danger),
                text("Bilgisayarı kapat").size(13),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .style(theme::danger_button(palette))
        .on_press(Message::RequestPower(PowerAction::PowerOff)),
    );

    container(drawer)
        .width(Length::Fixed(264.0))
        .height(Length::Fill)
        .style(theme::panel_container(palette))
        .into()
}
