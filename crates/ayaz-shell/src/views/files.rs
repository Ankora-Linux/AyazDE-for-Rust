use crate::icons;
use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use ayaz_core::FileManager;
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text, text_input};
use iced::{Alignment, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let eye_icon = if state.config.show_hidden_files {
        icons::ICO_EYE_OFF
    } else {
        icons::ICO_EYE
    };
    let eye_label = if state.config.show_hidden_files {
        "Gizlileri sakla"
    } else {
        "Gizlileri göster"
    };

    let toolbar = row![
        text("Dosyalar").size(24).color(palette.text_primary),
        horizontal_space(),
        button(
            row![
                icons::icon(icons::ICO_ARROW_UP, 14.0, palette.text_primary),
                text("Üst dizin").size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .style(theme::subtle_button(palette))
        .on_press(Message::NavigateParent),
        button(
            row![
                icons::icon(icons::ICO_HOME, 14.0, palette.text_primary),
                text("Ev").size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .style(theme::subtle_button(palette))
        .on_press(Message::NavigateHome),
        button(
            row![
                icons::icon(eye_icon, 14.0, palette.text_primary),
                text(eye_label).size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .style(theme::subtle_button(palette))
        .on_press(Message::ToggleHiddenFiles),
        button(
            row![
                icons::icon(icons::ICO_REFRESH, 14.0, palette.accent_text),
                text("Yenile").size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .style(theme::primary_button(palette))
        .on_press(Message::RefreshFiles),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let crumbs = FileManager::breadcrumbs(&state.current_dir);
    let mut crumb_row = row![].spacing(4).align_y(Alignment::Center);
    for (idx, (label, path)) in crumbs.into_iter().enumerate() {
        if idx > 1 {
            crumb_row = crumb_row.push(text("/").size(12).color(palette.text_muted));
        }
        let is_current = path == state.current_dir;
        crumb_row = crumb_row.push(
            button(text(label).size(12).font(Font::MONOSPACE))
                .padding([4, 8])
                .style(theme::shelf_button(palette, is_current))
                .on_press(Message::NavigateDir(path)),
        );
    }

    let path_bar = container(
        scrollable(crumb_row).direction(scrollable::Direction::Horizontal(
            scrollable::Scrollbar::new().width(0).scroller_width(0),
        )),
    )
    .padding([6, 8])
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let mut places_col = column![text("Konumlar").size(12).color(palette.text_muted)].spacing(4);
    for place in &state.user_places {
        let selected = state.current_dir == place.path;
        let ico_bytes = if place.label == "Ev" {
            icons::ICO_HOME
        } else {
            icons::ICO_FOLDER
        };
        let ico_color = if selected {
            palette.accent
        } else {
            palette.text_secondary
        };
        places_col = places_col.push(
            button(
                row![
                    icons::icon(ico_bytes, 16.0, ico_color),
                    text(place.label).size(13),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::shelf_button(palette, selected))
            .on_press(Message::NavigateDir(place.path.clone())),
        );
    }

    let mut drives_col = column![
        row![
            icons::icon(icons::ICO_USB, 14.0, palette.text_muted),
            text("Çıkarılabilir diskler").size(12).color(palette.text_muted),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    ]
    .spacing(8);

    if state.drives.is_empty() {
        drives_col = drives_col.push(
            container(
                text("Bağlı USB veya SD kart yok")
                    .size(12)
                    .color(palette.text_muted),
            )
            .padding(12)
            .width(Length::Fill)
            .style(theme::row_surface_container(palette)),
        );
    } else {
        for drive in &state.drives {
            let action_btn = if let Some(mp) = &drive.mountpoint {
                row![
                    button(text("Aç").size(11))
                        .padding([4, 10])
                        .style(theme::primary_button(palette))
                        .on_press(Message::NavigateDir(mp.into())),
                    button(text("Çıkar").size(11))
                        .padding([4, 10])
                        .style(theme::subtle_button(palette))
                        .on_press(Message::UnmountDrive(drive.name.clone())),
                ]
                .spacing(6)
            } else {
                row![button(text("Bağla").size(11))
                    .padding([4, 10])
                    .style(theme::primary_button(palette))
                    .on_press(Message::MountDrive(drive.name.clone()))]
            };

            drives_col = drives_col.push(
                container(
                    column![
                        text(&drive.label).size(13).color(palette.text_primary),
                        text(format!(
                            "/dev/{} · {} · {}",
                            drive.name, drive.size, drive.transport
                        ))
                        .size(11)
                        .font(Font::MONOSPACE)
                        .color(palette.text_secondary),
                        action_btn,
                    ]
                    .spacing(6),
                )
                .padding(10)
                .width(Length::Fill)
                .style(theme::row_surface_container(palette)),
            );
        }
    }

    let sidebar_width = if state.is_compact_layout() {
        Length::Fill
    } else {
        Length::Fixed(236.0)
    };
    let sidebar = container(column![places_col, drives_col].spacing(20))
        .padding(16)
        .width(sidebar_width)
        .style(theme::card_container(palette));

    let mut filter_row = row![
        text_input("Klasörde filtrele", &state.file_filter)
            .on_input(Message::FileFilterChanged)
            .padding([8, 12])
            .size(13)
            .style(theme::search_input(palette)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    if !state.file_filter.is_empty() {
        filter_row = filter_row.push(
            button(text("Temizle").size(12))
                .padding([8, 12])
                .style(theme::subtle_button(palette))
                .on_press(Message::ClearFileFilter),
        );
    }

    let filtered_entries = state.filtered_files();
    let mut list_col = column![]
        .spacing(4)
        .padding(Padding {
            top: 0.0,
            right: 12.0,
            bottom: 0.0,
            left: 0.0,
        })
        .width(Length::Fill);

    if state.files.is_empty() {
        list_col = list_col.push(
            container(text("Bu klasör boş").size(13).color(palette.text_muted))
                .padding(20)
                .width(Length::Fill)
                .style(theme::card_container(palette)),
        );
    } else if filtered_entries.is_empty() {
        list_col = list_col.push(
            container(
                column![
                    text("Filtreyle eşleşen öğe bulunamadı")
                        .size(13)
                        .color(palette.text_primary),
                    button(text("Filtreyi temizle").size(12))
                        .padding([6, 12])
                        .style(theme::primary_button(palette))
                        .on_press(Message::ClearFileFilter),
                ]
                .spacing(10),
            )
            .padding(20)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else {
        for entry in filtered_entries.into_iter().take(200) {
            let (ico_bytes, ico_color) = if entry.is_dir {
                (icons::ICO_FOLDER, palette.accent)
            } else {
                (icons::ICO_FILE, palette.text_muted)
            };
            let action = if entry.is_dir {
                Message::NavigateDir(entry.path.clone())
            } else {
                Message::OpenFile(entry.path.clone())
            };

            list_col = list_col.push(
                button(
                    row![
                        icons::icon(ico_bytes, 16.0, ico_color),
                        text(&entry.name)
                            .size(13)
                            .color(palette.text_primary)
                            .width(Length::Fill),
                        text(entry.size_label())
                            .size(12)
                            .font(Font::MONOSPACE)
                            .color(palette.text_secondary),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .padding([8, 12])
                .width(Length::Fill)
                .style(theme::subtle_button(palette))
                .on_press(action),
            );
        }
    }

    let main_pane = column![filter_row, scrollable(list_col).height(Length::Fill)]
        .spacing(12)
        .width(Length::Fill)
        .height(Length::Fill);

    let body: Element<'_, Message> = if state.is_compact_layout() {
        column![sidebar, main_pane]
            .spacing(12)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        row![sidebar, main_pane]
            .spacing(16)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };

    column![toolbar, path_bar, body]
        .spacing(12)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}
