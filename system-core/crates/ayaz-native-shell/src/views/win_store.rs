use ayaz_sys::store::STORE_CATEGORIES;
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Font, Length};

use crate::assets;
use crate::state::{AyazShell, Message};
use crate::theme::{danger_btn, ghost_btn, input_style, primary_btn, surface_row, PaletteTokens};
use crate::views::{hairline_h, hairline_v};

pub fn view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let sidebar = column(
        std::iter::once(text("Kategoriler").size(11).color(t.text_muted).into())
            .chain(STORE_CATEGORIES.iter().map(|(id, label)| {
                let active = app.store_cat == *id;
                button(text(*label).size(12).color(t.text_primary))
                    .width(Length::Fill)
                    .padding([7, 10])
                    .style(ghost_btn(t, active))
                    .on_press(Message::StoreCategory((*id).to_string()))
                    .into()
            }))
            .collect::<Vec<Element<'a, Message>>>(),
    )
    .spacing(3)
    .padding(12)
    .width(Length::Fixed(186.0));

    let header = container(
        row![
            assets::store_icon_widget(&app.assets, 26.0),
            column![
                text("Ankora Yazılım Mağazası").size(14).color(t.text_primary),
                text("Debian 13 (Trixie) APT Paket Deposu").size(11).color(t.text_muted),
            ]
            .spacing(1),
            horizontal_space(),
            text_input("Paket ara...", &app.store_query)
                .on_input(Message::StoreQueryChanged)
                .padding([7, 10])
                .size(12)
                .width(Length::Fixed(220.0))
                .style(input_style(t)),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    )
    .padding([12, 16]);

    let mut cards: Vec<Element<'a, Message>> = Vec::new();
    for pair in app.store_items.chunks(2) {
        let mut r = row![].spacing(10).width(Length::Fill);
        for pkg in pair {
            let installed = app.installed_pkgs.contains(&pkg.pkg_name);
            let card = container(
                column![
                    row![
                        column![
                            text(&pkg.display_name).size(13).color(t.text_primary),
                            text(format!("{} · {}", pkg.category, pkg.source))
                                .size(10)
                                .font(Font::MONOSPACE)
                                .color(t.text_muted),
                        ]
                        .spacing(2),
                        horizontal_space(),
                        if installed {
                            button(text("Kaldır").size(11))
                                .padding([6, 12])
                                .style(danger_btn(t))
                                .on_press(Message::StoreAction("remove", pkg.pkg_name.clone()))
                        } else {
                            button(text("Kur").size(11))
                                .padding([6, 14])
                                .style(primary_btn(t))
                                .on_press(Message::StoreAction("install", pkg.pkg_name.clone()))
                        },
                    ]
                    .align_y(Alignment::Center),
                    text(&pkg.summary).size(11).color(t.text_secondary),
                    text(format!("Paket: {}", pkg.pkg_name))
                        .size(10)
                        .font(Font::MONOSPACE)
                        .color(t.text_muted),
                ]
                .spacing(6),
            )
            .width(Length::Fill)
            .padding(12)
            .style(move |_| surface_row(t));
            r = r.push(card);
        }
        if pair.len() == 1 {
            r = r.push(Space::new(Length::Fill, Length::Fixed(0.0)));
        }
        cards.push(r.into());
    }
    if cards.is_empty() {
        cards.push(
            text("Bu aramaya uygun paket bulunamadı.")
                .size(12)
                .color(t.text_muted)
                .into(),
        );
    }

    row![
        sidebar,
        hairline_v(t),
        column![
            header,
            hairline_h(t),
            scrollable(column(cards).spacing(10).padding(16)).height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
