use crate::state::{ActiveView, AyazShell, Message};
use crate::theme::{self, AyazPalette};
use ayaz_core::ShelfEdge;
use iced::widget::{button, column, container, horizontal_space, row, text, vertical_space};
use iced::{Alignment, Element, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let nav_items = [
        ("BS", "Başlat", ActiveView::Launcher),
        ("DS", "Dosya", ActiveView::Files),
        ("SM", "Sistem", ActiveView::Monitor),
        ("AY", "Ayar", ActiveView::Settings),
    ];

    let ram_badge = format!("{}M", state.telemetry.memory.used_mb);

    match state.config.shelf_edge {
        ShelfEdge::Left => {
            let mut col = column![]
                .spacing(8)
                .padding([12, 6])
                .align_x(Alignment::Center)
                .width(Length::Fixed(64.0))
                .height(Length::Fill);

            for (code, _label, target) in nav_items {
                let active = state.active_view == target;
                col = col.push(
                    button(
                        container(text(code).size(13))
                            .width(Length::Fill)
                            .height(Length::Fill)
                            .center_x(Length::Fill)
                            .center_y(Length::Fill),
                    )
                    .width(Length::Fixed(44.0))
                    .height(Length::Fixed(44.0))
                    .style(theme::shelf_button(palette, active))
                    .on_press(Message::SwitchView(target)),
                );
            }

            col = col.push(vertical_space());

            col = col.push(
                container(text(ram_badge).size(11).color(palette.text_secondary))
                    .padding([4, 6])
                    .style(theme::badge_container(palette.surface, palette.text_secondary)),
            );

            col = col.push(
                button(
                    column![
                        text(&state.clock_time).size(12),
                        text("Hızlı").size(10).color(palette.text_secondary),
                    ]
                    .align_x(Alignment::Center)
                    .spacing(2),
                )
                .width(Length::Fixed(52.0))
                .padding([6, 4])
                .style(theme::shelf_button(palette, state.quick_settings_open))
                .on_press(Message::ToggleQuickSettings),
            );

            container(col)
                .width(Length::Fixed(64.0))
                .height(Length::Fill)
                .style(theme::panel_container(palette))
                .into()
        }
        ShelfEdge::Bottom => {
            let mut bar = row![]
                .spacing(8)
                .padding([8, 16])
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .height(Length::Fixed(56.0));

            for (_code, label, target) in nav_items {
                let active = state.active_view == target;
                bar = bar.push(
                    button(text(label).size(13))
                        .padding([8, 14])
                        .style(theme::shelf_button(palette, active))
                        .on_press(Message::SwitchView(target)),
                );
            }

            bar = bar.push(horizontal_space());

            bar = bar.push(
                container(
                    text(format!("RAM: {} MB", state.telemetry.memory.used_mb))
                        .size(12)
                        .color(palette.text_secondary),
                )
                .padding([6, 10])
                .style(theme::badge_container(palette.surface, palette.text_secondary)),
            );

            bar = bar.push(
                button(
                    row![
                        text(&state.clock_time).size(13),
                        text(&state.clock_date).size(12).color(palette.text_secondary),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .padding([8, 12])
                .style(theme::shelf_button(palette, state.quick_settings_open))
                .on_press(Message::ToggleQuickSettings),
            );

            container(bar)
                .width(Length::Fill)
                .height(Length::Fixed(56.0))
                .style(theme::panel_container(palette))
                .into()
        }
    }
}
