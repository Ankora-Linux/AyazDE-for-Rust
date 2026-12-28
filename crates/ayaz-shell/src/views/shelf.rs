use crate::icons;
use crate::state::{ActiveView, AyazShell, Message};
use crate::theme::{self, AyazPalette};
use ayaz_core::ShelfEdge;
use iced::widget::{
    button, column, container, horizontal_space, row, text, tooltip, vertical_space,
};
use iced::{Alignment, Color, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let nav_items: [(&'static [u8], &'static str, &'static str, ActiveView); 4] = [
        (icons::ICO_LAUNCHER, "Başlatıcı", "Ctrl+1", ActiveView::Launcher),
        (icons::ICO_FOLDER, "Dosyalar", "Ctrl+2", ActiveView::Files),
        (icons::ICO_ACTIVITY, "Sistem ve Bellek", "Ctrl+3", ActiveView::Monitor),
        (icons::ICO_SETTINGS, "Ayarlar", "Ctrl+4", ActiveView::Settings),
    ];

    let ram_over_budget = state.telemetry.memory.used_mb > state.config.ram_budget_mb;
    let ram_color = if ram_over_budget {
        palette.warning
    } else {
        palette.text_secondary
    };

    match state.config.shelf_edge {
        ShelfEdge::Left => {
            let mut col = column![]
                .spacing(8)
                .padding(Padding {
                    top: 12.0,
                    right: 0.0,
                    bottom: 12.0,
                    left: 0.0,
                })
                .align_x(Alignment::Center)
                .width(Length::Fixed(56.0))
                .height(Length::Fill);

            for (ico_bytes, label, shortcut, target) in nav_items {
                let active = state.active_view == target;
                let ico_color = if active {
                    palette.text_primary
                } else {
                    palette.text_secondary
                };
                let bar_color = if active {
                    palette.accent
                } else {
                    Color::TRANSPARENT
                };

                let btn = button(
                    container(icons::icon(ico_bytes, 18.0, ico_color))
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .center_x(Length::Fill)
                        .center_y(Length::Fill),
                )
                .width(Length::Fixed(40.0))
                .height(Length::Fixed(40.0))
                .padding(0)
                .style(theme::shelf_button(palette, active))
                .on_press(Message::SwitchView(target));

                // Signature detail: 3px accent edge marker on active rail item.
                let rail_slot = row![
                    container(text(""))
                        .width(Length::Fixed(3.0))
                        .height(Length::Fixed(20.0))
                        .style(theme::accent_indicator(bar_color)),
                    horizontal_space().width(Length::Fixed(5.0)),
                    btn,
                ]
                .align_y(Alignment::Center)
                .width(Length::Fixed(56.0));

                let tip = tooltip(
                    rail_slot,
                    container(
                        text(format!("{label} ({shortcut})"))
                            .size(12)
                            .color(palette.text_primary),
                    )
                    .padding([6, 10])
                    .style(theme::tooltip_container(palette)),
                    tooltip::Position::Right,
                )
                .gap(8.0);

                col = col.push(tip);
            }

            col = col.push(vertical_space());

            let ram_btn = button(
                container(
                    text(format!("{}M", state.telemetry.memory.used_mb))
                        .size(10)
                        .font(Font::MONOSPACE)
                        .color(ram_color),
                )
                .width(Length::Fill)
                .center_x(Length::Fill),
            )
            .width(Length::Fixed(48.0))
            .padding([4, 2])
            .style(theme::shelf_button(
                palette,
                state.active_view == ActiveView::Monitor,
            ))
            .on_press(Message::SwitchView(ActiveView::Monitor));

            let ram_tip = tooltip(
                container(ram_btn)
                    .width(Length::Fixed(56.0))
                    .center_x(Length::Fill),
                container(
                    text(format!(
                        "Sistem RAM: {} / {} MB",
                        state.telemetry.memory.used_mb, state.telemetry.memory.total_mb
                    ))
                    .size(12)
                    .color(palette.text_primary),
                )
                .padding([6, 10])
                .style(theme::tooltip_container(palette)),
                tooltip::Position::Right,
            )
            .gap(8.0);

            col = col.push(ram_tip);

            let (hh, mm) = state
                .clock_time
                .split_once(':')
                .unwrap_or((state.clock_time.as_str(), ""));

            let quick_btn = button(
                column![
                    text(hh).size(11).font(Font::MONOSPACE),
                    text(mm)
                        .size(11)
                        .font(Font::MONOSPACE)
                        .color(palette.text_secondary),
                    icons::icon(
                        icons::ICO_SLIDERS,
                        14.0,
                        if state.quick_settings_open {
                            palette.accent
                        } else {
                            palette.text_muted
                        },
                    ),
                ]
                .width(Length::Fill)
                .align_x(Alignment::Center)
                .spacing(2),
            )
            .width(Length::Fixed(44.0))
            .padding([6, 2])
            .style(theme::shelf_button(palette, state.quick_settings_open))
            .on_press(Message::ToggleQuickSettings);

            let quick_tip = tooltip(
                container(quick_btn)
                    .width(Length::Fixed(56.0))
                    .center_x(Length::Fill),
                container(
                    text(format!("Hızlı Ayarlar (Ctrl+Q) · {}", state.clock_date))
                        .size(12)
                        .color(palette.text_primary),
                )
                .padding([6, 10])
                .style(theme::tooltip_container(palette)),
                tooltip::Position::Right,
            )
            .gap(8.0);

            col = col.push(quick_tip);

            container(col)
                .width(Length::Fixed(56.0))
                .height(Length::Fill)
                .style(theme::panel_container(palette))
                .into()
        }
        ShelfEdge::Bottom => {
            let mut bar = row![]
                .spacing(8)
                .padding([0, 16])
                .align_y(Alignment::Center)
                .width(Length::Fill)
                .height(Length::Fixed(52.0));

            for (ico_bytes, label, _shortcut, target) in nav_items {
                let active = state.active_view == target;
                let ico_color = if active {
                    palette.text_primary
                } else {
                    palette.text_secondary
                };
                let bar_color = if active {
                    palette.accent
                } else {
                    Color::TRANSPARENT
                };

                let item = column![
                    button(
                        row![
                            icons::icon(ico_bytes, 16.0, ico_color),
                            text(label).size(13),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 12])
                    .style(theme::shelf_button(palette, active))
                    .on_press(Message::SwitchView(target)),
                    container(text(""))
                        .width(Length::Fixed(24.0))
                        .height(Length::Fixed(3.0))
                        .style(theme::accent_indicator(bar_color)),
                ]
                .align_x(Alignment::Center)
                .spacing(2);

                bar = bar.push(item);
            }

            bar = bar.push(horizontal_space());

            bar = bar.push(
                button(
                    text(format!("RAM {} MB", state.telemetry.memory.used_mb))
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(ram_color),
                )
                .padding([6, 10])
                .style(theme::shelf_button(
                    palette,
                    state.active_view == ActiveView::Monitor,
                ))
                .on_press(Message::SwitchView(ActiveView::Monitor)),
            );

            bar = bar.push(
                button(
                    row![
                        icons::icon(
                            icons::ICO_SLIDERS,
                            15.0,
                            if state.quick_settings_open {
                                palette.accent
                            } else {
                                palette.text_secondary
                            },
                        ),
                        text(&state.clock_time).size(12).font(Font::MONOSPACE),
                        text(&state.clock_date)
                            .size(12)
                            .font(Font::MONOSPACE)
                            .color(palette.text_secondary),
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
                .height(Length::Fixed(52.0))
                .style(theme::panel_container(palette))
                .into()
        }
    }
}
