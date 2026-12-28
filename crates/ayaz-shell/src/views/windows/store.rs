use crate::assets;
use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let cats = ["Tümü", "İnternet", "Ofis", "Medya", "Geliştirme", "Sistem"];
    let mut cat_row = row![].spacing(6);
    for cat in cats {
        cat_row = cat_row.push(
            button(text(cat).size(12))
                .padding([6, 12])
                .style(theme::nav_pill_button(
                    palette,
                    state.store_category == cat,
                ))
                .on_press(Message::SelectStoreCategory(cat.to_string())),
        );
    }

    let items = state.filtered_store_items();
    let mut list = column![].spacing(8);
    if items.is_empty() {
        list = list.push(
            text("Aramaya uyan paket bulunamadı")
                .size(12)
                .color(palette.text_secondary),
        );
    } else {
        let mut iter = items.into_iter();
        while let Some(left) = iter.next() {
            let right_el: Element<'_, Message> = match iter.next() {
                Some(r) => store_card(palette, r),
                None => horizontal_space().width(Length::FillPortion(1)).into(),
            };
            list = list.push(row![store_card(palette, left), right_el].spacing(10));
        }
    }

    column![
        row![
            assets::store_img(&state.store_icon_handle, 30.0),
            column![
                text("Ankora Yazılım Mağazası")
                    .size(16)
                    .color(palette.text_primary),
                text("Gerçek dpkg-query paket durumu (uydurma puan veya indirme sayısı yok)")
                    .size(11)
                    .color(palette.text_secondary),
            ]
            .spacing(2),
            horizontal_space(),
            text_input("Paket ara", &state.store_query)
                .on_input(Message::StoreQueryChanged)
                .padding([6, 10])
                .size(12)
                .width(Length::Fixed(220.0))
                .style(theme::search_input(palette)),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        cat_row,
        scrollable(container(list).padding(Padding {
            top: 0.0,
            right: 8.0,
            bottom: 0.0,
            left: 0.0,
        }))
        .height(Length::Fill),
    ]
    .spacing(12)
    .padding(16)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn store_card<'a>(
    palette: AyazPalette,
    item: &'a ayaz_core::StoreCatalogItem,
) -> Element<'a, Message> {
    let status_badge = if item.installed {
        container(text("Kurulu").size(10).color(palette.success))
            .padding([3, 8])
            .style(theme::outlined_badge(palette, 6.0))
    } else {
        container(text("Depoda").size(10).color(palette.text_secondary))
            .padding([3, 8])
            .style(theme::outlined_badge(palette, 6.0))
    };

    container(
        row![
            column![
                text(&item.title).size(13).color(palette.text_primary),
                text(&item.package)
                    .size(10)
                    .font(Font::MONOSPACE)
                    .color(palette.text_muted),
                text(&item.description)
                    .size(11)
                    .color(palette.text_secondary),
            ]
            .spacing(3),
            horizontal_space(),
            status_badge,
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .width(Length::FillPortion(1))
    .padding(12)
    .style(theme::card_container(palette))
    .into()
}
