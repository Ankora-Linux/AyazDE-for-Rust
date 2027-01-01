use iced::widget::{button, column, container, horizontal_space, row, text, text_input};
use iced::{Alignment, Element, Font, Length};

use crate::state::{AyazShell, Message};
use crate::theme::{input_style, quiet_btn, surface_row, PaletteTokens};

const CATEGORIES: &[&str] = &[
    "Tumu",
    "Internet",
    "Ofis",
    "Medya",
    "Tasarim",
    "Gelistirme",
    "Egitim",
    "Sistem",
];

pub fn view(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let search = text_input("Paket ara", &app.store_query)
        .padding([10, 12])
        .size(13)
        .style(input_style(t))
        .on_input(Message::StoreSearchChanged);

    let mut cats = row![].spacing(8);
    for &c in CATEGORIES {
        let selected = app.store_category == c;
        cats = cats.push(
            button(text(c).size(12))
                .padding([6, 12])
                .style(quiet_btn(t, selected))
                .on_press(Message::StoreCategoryChanged(c.to_string())),
        );
    }

    let mut list = column![].spacing(8);
    if app.store_items.is_empty() {
        list = list.push(
            container(
                text("Secili filtreyle eslesen paket yok")
                    .size(13)
                    .color(t.text_muted),
            )
            .width(Length::Fill)
            .padding(16)
            .style(move |_theme| surface_row(t)),
        );
    } else {
        for it in &app.store_items {
            let installed = app.installed_pkgs.contains(&it.pkg_name);
            let status_text = if installed { "Kurulu" } else { "Kurulu degil" };
            let status_color = if installed { t.success } else { t.text_muted };
            list = list.push(
                container(
                    row![
                        column![
                            text(&it.display_name).size(14).color(t.text_primary),
                            text(&it.summary).size(12).color(t.text_secondary),
                        ]
                        .spacing(2),
                        horizontal_space(),
                        text(&it.pkg_name)
                            .size(12)
                            .font(Font::MONOSPACE)
                            .color(t.text_muted),
                        text(status_text).size(12).color(status_color),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([12, 16])
                .style(move |_theme| surface_row(t)),
            );
        }
    }

    let note = text("Kurulum ve kaldirma islemleri yonetici onayi (pkexec / apt-get) gerektirir")
        .size(12)
        .color(t.text_muted);

    column![search, cats, note, list]
        .spacing(12)
        .width(Length::Fill)
        .into()
}
