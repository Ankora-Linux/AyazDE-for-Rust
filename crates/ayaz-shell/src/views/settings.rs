use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text};
use iced::{Alignment, Element, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let header = row![
        column![
            text("AyazDE Ayarları").size(22).color(palette.text_primary),
            text("Görünüm, raf konumu ve bağlı ekran yönetimi")
                .size(13)
                .color(palette.text_secondary),
        ]
        .spacing(4),
        horizontal_space(),
        button(text("Ekranları Tara").size(12))
            .padding([6, 14])
            .style(theme::primary_button(palette))
            .on_press(Message::RefreshSystem),
    ]
    .align_y(Alignment::Center);

    let appearance_card = container(
        column![
            text("Görünüm ve Kıyı Rafı")
                .size(15)
                .color(palette.text_primary),
            row![
                column![
                    text("Tema").size(13).color(palette.text_primary),
                    text(state.config.theme.label())
                        .size(12)
                        .color(palette.text_secondary),
                ]
                .spacing(2),
                horizontal_space(),
                button(text("Temayı Değiştir").size(12))
                    .padding([8, 14])
                    .style(theme::primary_button(palette))
                    .on_press(Message::ToggleTheme),
            ]
            .align_y(Alignment::Center),
            row![
                column![
                    text("Görev Çubuğu Konumu")
                        .size(13)
                        .color(palette.text_primary),
                    text(state.config.shelf_edge.label())
                        .size(12)
                        .color(palette.text_secondary),
                ]
                .spacing(2),
                horizontal_space(),
                button(text("Konumu Değiştir").size(12))
                    .padding([8, 14])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::ToggleShelfEdge),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(12),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let mut mon_col = column![
        text(format!("Bağlı Ekranlar ({})", state.monitors.len()))
            .size(15)
            .color(palette.text_primary),
    ]
    .spacing(10);

    if state.monitors.is_empty() {
        mon_col = mon_col.push(
            text("xrandr çıkışı algılanmadı (yerel önizleme veya headless ortam).")
                .size(12)
                .color(palette.text_muted),
        );
    } else {
        for mon in &state.monitors {
            let mut mode_row = row![].spacing(6);
            for mode in mon.modes.iter().take(4) {
                let active = *mode == mon.active_mode;
                mode_row = mode_row.push(
                    button(text(mode).size(11))
                        .padding([4, 8])
                        .style(theme::shelf_button(palette, active))
                        .on_press(Message::SetMonitorMode(mon.name.clone(), mode.clone())),
                );
            }

            mon_col = mon_col.push(
                container(
                    column![
                        row![
                            text(if mon.primary {
                                format!("{} (Birincil)", mon.name)
                            } else {
                                mon.name.clone()
                            })
                            .size(14)
                            .color(palette.text_primary),
                            horizontal_space(),
                            button(text("Birincil Yap").size(12))
                                .padding([4, 10])
                                .style(theme::subtle_button(palette))
                                .on_press(Message::SetPrimaryMonitor(mon.name.clone())),
                        ]
                        .align_y(Alignment::Center),
                        mode_row,
                    ]
                    .spacing(8),
                )
                .padding(12)
                .width(Length::Fill)
                .style(theme::panel_container(palette)),
            );
        }
    }

    let monitors_card = container(mon_col)
        .padding(16)
        .width(Length::Fill)
        .style(theme::card_container(palette));

    let about_card = container(
        column![
            text("Sistem Hakkında").size(15).color(palette.text_primary),
            text(format!("Dağıtım: {}", state.telemetry.os_name))
                .size(13)
                .color(palette.text_secondary),
            text(format!("Başlatıcı: {}", state.telemetry.init_system))
                .size(13)
                .color(palette.text_secondary),
            text("Kabuk: AyazDE for Rust (iced 0.13 / tiny-skia, sıfır WebKitGTK)")
                .size(13)
                .color(palette.text_secondary),
        ]
        .spacing(6),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    scrollable(
        column![header, appearance_card, monitors_card, about_card]
            .spacing(16)
            .width(Length::Fill),
    )
    .height(Length::Fill)
    .into()
}
