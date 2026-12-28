use iced::widget::{button, column, container, horizontal_space, row, text, vertical_space};
use iced::{Alignment, Element, Font, Length};

use crate::icons::{
    self, ICO_ACTIVITY, ICO_FOLDER, ICO_GRID, ICO_PACKAGE, ICO_SETTINGS, ICO_SHIELD, ICO_TERMINAL,
};
use crate::state::{ActiveView, AyazShell, Message};
use crate::theme::{active_indicator, panel_box, shelf_btn, PaletteTokens};

const NAV_ITEMS: &[(ActiveView, &[u8])] = &[
    (ActiveView::Launcher, ICO_GRID),
    (ActiveView::Files, ICO_FOLDER),
    (ActiveView::Settings, ICO_SETTINGS),
    (ActiveView::Monitor, ICO_ACTIVITY),
    (ActiveView::Store, ICO_PACKAGE),
    (ActiveView::Terminal, ICO_TERMINAL),
    (ActiveView::Doctor, ICO_SHIELD),
];

pub fn vertical(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let mut items = column![]
        .spacing(4)
        .align_x(Alignment::Center)
        .width(Length::Fill);

    for &(view, svg_bytes) in NAV_ITEMS {
        let active = app.active_view == view;
        let bar_color = if active {
            active_indicator()
        } else {
            iced::widget::container::Style::default()
        };
        let indicator = container(horizontal_space())
            .width(Length::Fixed(3.0))
            .height(Length::Fixed(20.0))
            .style(move |_theme| bar_color);
        let btn = button(icons::icon(
            svg_bytes,
            18.0,
            if active {
                t.text_primary
            } else {
                t.text_secondary
            },
        ))
        .width(Length::Fixed(40.0))
        .height(Length::Fixed(40.0))
        .padding(10)
        .style(shelf_btn(t, active))
        .on_press(Message::SwitchView(view));

        items = items.push(
            row![indicator, btn]
                .spacing(4)
                .align_y(Alignment::Center),
        );
    }

    let badge = if let Some(bat) = app.telemetry.battery_percent {
        format!("{bat}%")
    } else {
        "AC".to_string()
    };

    let foot = column![
        text(format!("{:.0}", app.telemetry.self_rss_mb))
            .size(11)
            .font(Font::MONOSPACE)
            .color(t.text_primary),
        text("MB").size(10).color(t.text_muted),
        text(badge)
            .size(10)
            .font(Font::MONOSPACE)
            .color(t.text_secondary),
    ]
    .spacing(2)
    .align_x(Alignment::Center);

    container(
        column![items, vertical_space(), foot]
            .padding([10, 4])
            .align_x(Alignment::Center)
            .height(Length::Fill),
    )
    .width(Length::Fixed(56.0))
    .height(Length::Fill)
    .style(move |_theme| panel_box(t))
    .into()
}

pub fn horizontal(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let mut items = row![].spacing(8).align_y(Alignment::Center);
    for &(view, svg_bytes) in NAV_ITEMS {
        let active = app.active_view == view;
        let btn = button(
            row![
                icons::icon(
                    svg_bytes,
                    16.0,
                    if active {
                        t.text_primary
                    } else {
                        t.text_secondary
                    }
                ),
                text(view.label()).size(12).color(if active {
                    t.text_primary
                } else {
                    t.text_secondary
                }),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .style(shelf_btn(t, active))
        .on_press(Message::SwitchView(view));
        items = items.push(btn);
    }

    let right = text(format!(
        "RSS {:.1} MB",
        app.telemetry.self_rss_mb
    ))
    .size(12)
    .font(Font::MONOSPACE)
    .color(t.text_muted);

    container(
        row![items, horizontal_space(), right]
            .padding([8, 16])
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(52.0))
    .style(move |_theme| panel_box(t))
    .into()
}
