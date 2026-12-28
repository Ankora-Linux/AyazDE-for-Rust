use crate::icons;
use crate::state::{launcher_search_id, AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, text_input};
use iced::{Alignment, Element, Font, Length, Padding};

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
            text("Başlatıcı").size(24).color(palette.text_primary),
            text(format!(
                "{} · {} uygulama",
                state.telemetry.os_name,
                state.apps.len()
            ))
            .size(13)
            .color(palette.text_secondary),
        ]
        .spacing(4),
        horizontal_space(),
        container(
            text("Ctrl+K ara · Enter aç")
                .size(11)
                .font(Font::MONOSPACE)
                .color(palette.text_secondary),
        )
        .padding([6, 10])
        .style(theme::keycap_container(palette)),
    ]
    .align_y(Alignment::Center);

    let mut search_bar = row![
        icons::icon(icons::ICO_SEARCH, 16.0, palette.text_muted),
        text_input("Uygulama ara", &state.search_query)
            .id(launcher_search_id())
            .on_input(Message::SearchChanged)
            .on_submit(Message::LaunchFirstFilteredApp)
            .padding([10, 12])
            .size(14)
            .style(theme::search_input(palette)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if !state.search_query.is_empty() || state.selected_category != "Tümü" {
        search_bar = search_bar.push(
            button(text("Temizle").size(12))
                .padding([8, 12])
                .style(theme::subtle_button(palette))
                .on_press(Message::ClearSearch),
        );
    }

    let mut cat_row = row![].spacing(8);
    for cat in CATEGORIES {
        let selected = state.selected_category == cat;
        cat_row = cat_row.push(
            button(text(cat).size(12))
                .padding([6, 12])
                .style(theme::nav_pill_button(palette, selected))
                .on_press(Message::SelectCategory(cat.to_string())),
        );
    }

    let filtered = state.filtered_apps();
    let mut app_list = column![]
        .spacing(12)
        .padding(Padding {
            top: 0.0,
            right: 12.0,
            bottom: 0.0,
            left: 0.0,
        })
        .width(Length::Fill);

    if filtered.is_empty() {
        app_list = app_list.push(
            container(
                column![
                    text("Arama ölçütüne uyan uygulama bulunamadı")
                        .size(14)
                        .color(palette.text_primary),
                    text("Farklı bir sözcük deneyin veya filtreyi temizleyin")
                        .size(12)
                        .color(palette.text_secondary),
                    button(text("Aramayı temizle").size(12))
                        .padding([8, 14])
                        .style(theme::primary_button(palette))
                        .on_press(Message::ClearSearch),
                ]
                .spacing(12)
                .align_x(Alignment::Start),
            )
            .padding(20)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else {
        let items: Vec<_> = filtered.into_iter().take(60).collect();
        if state.is_compact_layout() {
            for (idx, app) in items {
                app_list = app_list.push(app_card(idx, app, palette));
            }
        } else {
            let mut i = 0;
            while i < items.len() {
                let (idx_a, app_a) = items[i];
                let card_a = app_card(idx_a, app_a, palette);
                let grid_row = if i + 1 < items.len() {
                    let (idx_b, app_b) = items[i + 1];
                    row![card_a, app_card(idx_b, app_b, palette)].spacing(12)
                } else {
                    row![card_a, horizontal_space().width(Length::Fill)].spacing(12)
                };
                app_list = app_list.push(grid_row);
                i += 2;
            }
        }
    }

    column![
        header,
        search_bar,
        scrollable(cat_row).direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new().width(0).scroller_width(0),
        )),
        scrollable(app_list).height(Length::Fill),
    ]
    .spacing(16)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn app_card<'a>(
    idx: usize,
    app: &'a ayaz_core::AppEntry,
    palette: AyazPalette,
) -> Element<'a, Message> {
    let subtitle = if app.comment.is_empty() {
        app.category.clone()
    } else {
        format!("{} · {}", app.category, app.comment)
    };

    container(
        row![
            column![
                text(&app.name).size(15).color(palette.text_primary),
                text(subtitle).size(12).color(palette.text_secondary),
            ]
            .spacing(4)
            .width(Length::Fill),
            button(text("Aç").size(12))
                .padding([8, 16])
                .style(theme::primary_button(palette))
                .on_press(Message::LaunchApp(idx)),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette))
    .into()
}
