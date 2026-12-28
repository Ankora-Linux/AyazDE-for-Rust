use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, text_input};
use iced::{Alignment, Element, Length};

const CATEGORIES: [&str; 7] = [
    "Tümü",
    "Sistem",
    "İnternet",
    "Geliştirme",
    "Ofis",
    "Medya",
    "Araçlar",
];

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let header = row![
        column![
            text("AyazDE Başlatıcı").size(22).color(palette.text_primary),
            text(format!(
                "{} · {} uygulama hazır",
                state.telemetry.os_name,
                state.apps.len()
            ))
            .size(13)
            .color(palette.text_secondary),
        ]
        .spacing(4),
        horizontal_space(),
        container(
            text("Saf Rust · WebKit Yok")
                .size(12)
                .color(palette.text_secondary)
        )
        .padding([6, 12])
        .style(theme::badge_container(palette.surface, palette.text_secondary)),
    ]
    .align_y(Alignment::Center);

    let search = text_input("Uygulama ara...", &state.search_query)
        .on_input(Message::SearchChanged)
        .padding([10, 14])
        .size(14)
        .style(theme::search_input(palette));

    let mut cat_row = row![].spacing(8);
    for cat in CATEGORIES {
        let selected = state.selected_category == cat;
        cat_row = cat_row.push(
            button(text(cat).size(12))
                .padding([6, 12])
                .style(theme::shelf_button(palette, selected))
                .on_press(Message::SelectCategory(cat.to_string())),
        );
    }

    let filtered = state.filtered_apps();
    let mut app_list = column![].spacing(8).width(Length::Fill);

    if filtered.is_empty() {
        app_list = app_list.push(
            container(
                text("Arama ölçütüne uyan uygulama bulunamadı.")
                    .size(14)
                    .color(palette.text_secondary),
            )
            .padding(20)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else {
        for (idx, app) in filtered.into_iter().take(60) {
            let subtitle = if app.comment.is_empty() {
                app.category.clone()
            } else {
                format!("{} · {}", app.category, app.comment)
            };

            let item = container(
                row![
                    column![
                        text(&app.name).size(15).color(palette.text_primary),
                        text(subtitle).size(12).color(palette.text_secondary),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    button(text("Aç").size(13))
                        .padding([6, 16])
                        .style(theme::primary_button(palette))
                        .on_press(Message::LaunchApp(idx)),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .padding([12, 16])
            .width(Length::Fill)
            .style(theme::card_container(palette));

            app_list = app_list.push(item);
        }
    }

    column![
        header,
        search,
        cat_row,
        scrollable(app_list).height(Length::Fill),
    ]
    .spacing(16)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
