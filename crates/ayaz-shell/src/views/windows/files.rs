use crate::assets;
use crate::icons;
use crate::state::{AyazShell, Message, WindowId};
use crate::theme::{self, AyazPalette};
use ayaz_core::FileManager;
use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    // 1. Classic top menubar matching screenshot 21-43-25
    let menubar = row![
        button(text("Dosya").size(12))
            .padding([4, 8])
            .style(theme::ghost_button(palette))
            .on_press(Message::ToggleNewFolder),
        button(text("Görünüm").size(12))
            .padding([4, 8])
            .style(theme::ghost_button(palette))
            .on_press(Message::ToggleFilesViewMode),
        button(text("Gizliler").size(12))
            .padding([4, 8])
            .style(theme::ghost_button(palette))
            .on_press(Message::ToggleHiddenFiles),
        button(text("Yenile").size(12))
            .padding([4, 8])
            .style(theme::ghost_button(palette))
            .on_press(Message::RefreshFiles),
        horizontal_space(),
        text_input("Klasörde filtrele", &state.file_filter)
            .on_input(Message::FileFilterChanged)
            .padding([4, 8])
            .size(11)
            .width(Length::Fixed(180.0))
            .style(theme::search_input(palette)),
    ]
    .spacing(4)
    .align_y(Alignment::Center)
    .padding([6, 12]);

    // 2. Navigation toolbar with breadcrumb + blue "+ Yeni Klasör" + ">_" terminal button
    let crumbs = FileManager::breadcrumbs(&state.current_dir);
    let mut crumb_row = row![
        icons::icon(icons::ICO_FOLDER, 14.0, palette.text_secondary),
    ]
    .spacing(2)
    .align_y(Alignment::Center);

    for (idx, (label, path)) in crumbs.into_iter().enumerate() {
        if idx > 1 {
            crumb_row = crumb_row.push(text("/").size(11).color(palette.text_muted));
        }
        crumb_row = crumb_row.push(
            button(text(label).size(12).font(Font::MONOSPACE))
                .padding([3, 6])
                .style(theme::ghost_button(palette))
                .on_press(Message::NavigateDir(path)),
        );
    }

    let toolbar = row![
        button(icons::icon(icons::ICO_ARROW_UP, 15.0, palette.text_primary))
            .padding([6, 8])
            .style(theme::subtle_button(palette))
            .on_press(Message::NavigateParent),
        button(icons::icon(icons::ICO_REFRESH, 14.0, palette.text_primary))
            .padding([6, 8])
            .style(theme::subtle_button(palette))
            .on_press(Message::RefreshFiles),
        container(crumb_row)
            .padding([2, 8])
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        button(
            row![
                icons::icon(icons::ICO_PLUS, 14.0, palette.accent_text),
                text("Yeni Klasör").size(12).color(palette.accent_text),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(theme::primary_button(palette))
        .on_press(Message::ToggleNewFolder),
        button(icons::icon(
            if state.files_grid_mode {
                icons::ICO_LIST
            } else {
                icons::ICO_GRID
            },
            14.0,
            palette.text_primary,
        ))
        .padding([6, 8])
        .style(theme::subtle_button(palette))
        .on_press(Message::ToggleFilesViewMode),
        button(icons::icon(
            icons::ICO_TERMINAL,
            14.0,
            palette.text_primary,
        ))
        .padding([6, 8])
        .style(theme::subtle_button(palette))
        .on_press(Message::OpenWindow(WindowId::Terminal)),
    ]
    .spacing(6)
    .align_y(Alignment::Center)
    .padding([6, 12]);

    // 3. Sidebar: Hızlı Erişim & Sürücüler / USB
    let mut sidebar = column![
        text("Hızlı Erişim").size(11).color(palette.text_muted),
    ]
    .spacing(4)
    .width(Length::Fixed(186.0));

    for place in &state.user_places {
        let active = state.current_dir == place.path;
        let ico = match place.label {
            "Ana Dizin" => icons::ICO_HOME,
            "Çöp Kutusu" => icons::ICO_TRASH,
            _ => icons::ICO_FOLDER,
        };
        sidebar = sidebar.push(
            button(
                row![
                    icons::icon(
                        ico,
                        14.0,
                        if active {
                            palette.accent
                        } else {
                            palette.text_secondary
                        }
                    ),
                    text(place.label).size(12),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([6, 10])
            .style(theme::start_cat_button(palette, active))
            .on_press(Message::NavigateDir(place.path.clone())),
        );
    }

    sidebar = sidebar.push(container(text("")).height(Length::Fixed(10.0)));
    sidebar = sidebar.push(text("Sürücüler ve USB").size(11).color(palette.text_muted));
    if state.drives.is_empty() {
        sidebar = sidebar.push(
            text("Bağlı USB veya SD kart yok")
                .size(11)
                .color(palette.text_secondary),
        );
    } else {
        for drive in &state.drives {
            let action = if drive.mountpoint.is_some() {
                button(text("Çıkar").size(10))
                    .padding([3, 7])
                    .style(theme::danger_button(palette))
                    .on_press(Message::UnmountDrive(drive.name.clone()))
            } else {
                button(text("Bağla").size(10))
                    .padding([3, 7])
                    .style(theme::primary_button(palette))
                    .on_press(Message::MountDrive(drive.name.clone()))
            };
            sidebar = sidebar.push(
                container(
                    row![
                        icons::icon(icons::ICO_USB, 14.0, palette.text_secondary),
                        column![
                            text(&drive.label).size(11).color(palette.text_primary),
                            text(&drive.size).size(10).color(palette.text_muted),
                        ]
                        .spacing(1),
                        horizontal_space(),
                        action,
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([6, 8])
                .style(theme::card_container(palette)),
            );
        }
    }

    // 4. Optional inline New Folder bar
    let mut main_col = column![].spacing(10).width(Length::Fill);
    if state.new_folder_open {
        main_col = main_col.push(
            container(
                row![
                    text_input("Yeni klasör adı", &state.new_folder_name)
                        .on_input(Message::NewFolderNameChanged)
                        .on_submit(Message::CreateNewFolder)
                        .padding([6, 10])
                        .size(12)
                        .style(theme::search_input(palette)),
                    button(text("Oluştur").size(12))
                        .padding([6, 12])
                        .style(theme::primary_button(palette))
                        .on_press(Message::CreateNewFolder),
                    button(text("İptal").size(12))
                        .padding([6, 10])
                        .style(theme::subtle_button(palette))
                        .on_press(Message::ToggleNewFolder),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding([8, 10])
            .style(theme::card_container(palette)),
        );
    }

    // 5. Files grid (5 columns) or list view
    let entries = state.filtered_files();
    let count = entries.len();

    let content_el: Element<'_, Message> = if entries.is_empty() {
        container(
            column![
                assets::app_svg(assets::SVG_FOLDER, 40.0),
                text("Bu klasörde gösterilecek öğe yok")
                    .size(13)
                    .color(palette.text_secondary),
            ]
            .spacing(8)
            .align_x(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .center_y(Length::Fill)
        .into()
    } else if state.files_grid_mode {
        let mut tiles: Vec<Element<'_, Message>> = Vec::new();
        for entry in entries {
            let selected = state.selected_file.as_ref() == Some(&entry.path);
            let icon_el: Element<'_, Message> = if entry.is_dir {
                assets::app_svg(assets::SVG_FOLDER, 36.0).into()
            } else {
                icons::icon(icons::ICO_FILE, 30.0, palette.text_secondary).into()
            };
            let msg = if entry.is_dir {
                Message::NavigateDir(entry.path.clone())
            } else {
                Message::OpenFile(entry.path.clone())
            };
            tiles.push(
                button(
                    column![
                        icon_el,
                        text(&entry.name)
                            .size(11)
                            .align_x(iced::alignment::Horizontal::Center)
                            .color(palette.text_primary),
                        text(entry.size_label())
                            .size(10)
                            .color(palette.text_muted),
                    ]
                    .spacing(4)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
                )
                .width(Length::FillPortion(1))
                .padding([10, 6])
                .style(if selected {
                    theme::choice_card_button(palette, true, state.is_civata())
                } else {
                    theme::ghost_button(palette)
                })
                .on_press(msg)
                .into(),
            );
        }

        let cols = if state.is_compact_layout() { 3 } else { 5 };
        let mut grid = column![].spacing(8).width(Length::Fill);
        let mut iter = tiles.into_iter();
        loop {
            let mut r = row![].spacing(8).width(Length::Fill);
            let mut any = false;
            for _ in 0..cols {
                if let Some(el) = iter.next() {
                    r = r.push(el);
                    any = true;
                } else {
                    r = r.push(horizontal_space().width(Length::FillPortion(1)));
                }
            }
            if !any {
                break;
            }
            grid = grid.push(r);
        }
        scrollable(container(grid).padding(Padding {
            top: 4.0,
            right: 8.0,
            bottom: 4.0,
            left: 4.0,
        }))
        .height(Length::Fill)
        .into()
    } else {
        let mut list = column![].spacing(4).width(Length::Fill);
        for entry in entries {
            let icon_el: Element<'_, Message> = if entry.is_dir {
                assets::app_svg(assets::SVG_FOLDER, 18.0).into()
            } else {
                icons::icon(icons::ICO_FILE, 16.0, palette.text_secondary).into()
            };
            let msg = if entry.is_dir {
                Message::NavigateDir(entry.path.clone())
            } else {
                Message::OpenFile(entry.path.clone())
            };
            list = list.push(
                button(
                    row![
                        icon_el,
                        text(&entry.name).size(12).color(palette.text_primary),
                        horizontal_space(),
                        text(entry.size_label())
                            .size(11)
                            .font(Font::MONOSPACE)
                            .color(palette.text_muted),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([7, 10])
                .style(theme::shelf_button(palette, false))
                .on_press(msg),
            );
        }
        scrollable(list).height(Length::Fill).into()
    };

    main_col = main_col.push(content_el);

    let status_bar = container(
        row![
            text(format!("{count} öğe"))
                .size(11)
                .font(Font::MONOSPACE)
                .color(palette.text_secondary),
            horizontal_space(),
            text(
                state
                    .selected_file
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .and_then(|n| n.to_str())
                    .unwrap_or("Seçili öğe yok")
            )
            .size(11)
            .color(palette.text_muted),
        ]
        .align_y(Alignment::Center),
    )
    .padding([5, 12])
    .width(Length::Fill)
    .style(theme::panel_container(palette));

    column![
        menubar,
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fixed(1.0))
            .style(theme::hairline_container(palette)),
        toolbar,
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fixed(1.0))
            .style(theme::hairline_container(palette)),
        row![
            container(scrollable(sidebar))
                .width(Length::Fixed(198.0))
                .height(Length::Fill)
                .padding(10)
                .style(theme::root_container(palette)),
            container(text(""))
                .width(Length::Fixed(1.0))
                .height(Length::Fill)
                .style(theme::hairline_container(palette)),
            container(main_col)
                .width(Length::Fill)
                .height(Length::Fill)
                .padding(12),
        ]
        .height(Length::Fill),
        container(text(""))
            .width(Length::Fill)
            .height(Length::Fixed(1.0))
            .style(theme::hairline_container(palette)),
        status_bar,
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
