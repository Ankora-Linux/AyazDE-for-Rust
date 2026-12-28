use ayaz_sys::files::xdg_user_dirs;
use iced::widget::{button, column, container, horizontal_space, row, text, text_input};
use iced::{Alignment, Element, Font, Length};

use crate::icons::{self, ICO_FILE, ICO_FOLDER, ICO_REFRESH, ICO_UP};
use crate::state::{AyazShell, Message};
use crate::theme::{input_style, primary_btn, quiet_btn, surface_row, PaletteTokens};
use crate::views::section_card;

pub fn view(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let xdg = xdg_user_dirs();
    let places = [
        ("Ev", xdg.home),
        ("Masaustu", xdg.desktop),
        ("Belgeler", xdg.documents),
        ("Indirilenler", xdg.downloads),
        ("Resimler", xdg.pictures),
    ];

    let mut sidebar = column![text("Konumlar").size(12).color(t.text_muted)].spacing(6);
    for (label, path) in places {
        let selected = app.current_dir == path;
        sidebar = sidebar.push(
            button(text(label).size(13))
                .width(Length::Fill)
                .padding([8, 12])
                .style(quiet_btn(t, selected))
                .on_press(Message::FilesOpenDir(path)),
        );
    }

    let mut drive_col = column![].spacing(8);
    if app.drives.is_empty() {
        drive_col = drive_col.push(
            text("Bagli veya algilanan disk bulunamadi")
                .size(12)
                .color(t.text_muted),
        );
    } else {
        for d in &app.drives {
            let title = if d.label.is_empty() {
                d.dev_path.clone()
            } else {
                format!("{} ({})", d.label, d.size)
            };
            let action = if d.mountpoint.is_some() && d.removable {
                button(text("Cikar").size(12))
                    .padding([4, 10])
                    .style(quiet_btn(t, false))
                    .on_press(Message::FilesEjectDevice(d.dev_path.clone()))
            } else if d.mountpoint.is_none() {
                button(text("Bagla").size(12))
                    .padding([4, 10])
                    .style(quiet_btn(t, false))
                    .on_press(Message::FilesMountDevice(d.dev_path.clone()))
            } else {
                button(text("Bagli").size(12))
                    .padding([4, 10])
                    .style(quiet_btn(t, false))
            };
            drive_col = drive_col.push(
                container(
                    row![
                        column![
                            text(title).size(12).color(t.text_primary),
                            text(&d.drive_kind)
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(t.text_muted),
                        ]
                        .spacing(2),
                        horizontal_space(),
                        action,
                    ]
                    .align_y(Alignment::Center),
                )
                .padding([8, 10])
                .style(move |_theme| surface_row(t)),
            );
        }
    }

    let nav_bar = row![
        button(icons::icon(ICO_UP, 14.0, t.text_primary))
            .padding([8, 10])
            .style(quiet_btn(t, false))
            .on_press(Message::FilesGoUp),
        text(app.current_dir.to_string_lossy().to_string())
            .size(12)
            .font(Font::MONOSPACE)
            .color(t.text_secondary),
        horizontal_space(),
        button(text(if app.config.show_hidden_files {
            "Gizli acik"
        } else {
            "Gizli kapali"
        })
        .size(12))
        .padding([8, 10])
        .style(quiet_btn(t, app.config.show_hidden_files))
        .on_press(Message::FilesToggleHidden),
        button(icons::icon(ICO_REFRESH, 14.0, t.text_primary))
            .padding([8, 10])
            .style(quiet_btn(t, false))
            .on_press(Message::RefreshFilesAndDrives),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let mk_folder = row![
        text_input("Yeni klasor adi", &app.new_folder_name)
            .padding([8, 12])
            .size(13)
            .style(input_style(t))
            .on_input(Message::FilesNewFolderNameChanged),
        button(text("Olustur").size(12))
            .padding([8, 16])
            .style(primary_btn(t))
            .on_press(Message::FilesCreateFolder),
    ]
    .spacing(8);

    let mut entries_col = column![].spacing(6);
    if let Some(err) = &app.files_error {
        entries_col = entries_col.push(
            container(text(err).size(13).color(t.danger))
                .width(Length::Fill)
                .padding(12)
                .style(move |_theme| surface_row(t)),
        );
    }
    if app.dir_entries.is_empty() && app.files_error.is_none() {
        entries_col = entries_col.push(
            container(text("Bu klasor bos").size(13).color(t.text_muted))
                .width(Length::Fill)
                .padding(16)
                .style(move |_theme| surface_row(t)),
        );
    } else {
        for item in app.dir_entries.iter().take(80) {
            let ico = if item.is_dir { ICO_FOLDER } else { ICO_FILE };
            let meta = if item.is_dir {
                "Klasor".to_string()
            } else {
                format!("{} bayt", item.size_bytes)
            };
            entries_col = entries_col.push(
                button(
                    row![
                        icons::icon(ico, 16.0, t.text_secondary),
                        text(&item.name).size(13).color(t.text_primary),
                        horizontal_space(),
                        text(meta)
                            .size(12)
                            .font(Font::MONOSPACE)
                            .color(t.text_muted),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(quiet_btn(t, false))
                .on_press(Message::FilesOpenEntry(item.path.clone())),
            );
        }
    }

    let left_col = column![sidebar, section_card("Diskler ve USB", drive_col.into(), t)]
        .spacing(16)
        .width(Length::Fixed(240.0));

    let right_col = column![nav_bar, mk_folder, entries_col]
        .spacing(12)
        .width(Length::Fill);

    row![left_col, right_col]
        .spacing(20)
        .width(Length::Fill)
        .into()
}
