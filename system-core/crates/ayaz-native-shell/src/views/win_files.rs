use iced::widget::{
    button, column, container, horizontal_space, row, scrollable, text, text_input, Space,
};
use iced::{Alignment, Element, Font, Length};

use crate::assets;
use crate::icons;
use crate::state::{AyazShell, Message};
use crate::theme::{danger_btn, ghost_btn, input_style, primary_btn, quiet_btn, surface_row, PaletteTokens};
use crate::views::{hairline_h, hairline_v};

pub fn view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let sidebar = column![
        text("Konumlar").size(11).color(t.text_muted),
        side_item("Ev Dizini", Message::NavigateDir(app.xdg.home.clone()), !app.show_trash && app.current_dir == app.xdg.home, t),
        side_item("Masaüstü", Message::NavigateDir(app.xdg.desktop.clone()), !app.show_trash && app.current_dir == app.xdg.desktop, t),
        side_item("Belgeler", Message::NavigateDir(app.xdg.documents.clone()), !app.show_trash && app.current_dir == app.xdg.documents, t),
        side_item("İndirilenler", Message::NavigateDir(app.xdg.downloads.clone()), !app.show_trash && app.current_dir == app.xdg.downloads, t),
        side_item("Resimler", Message::NavigateDir(app.xdg.pictures.clone()), !app.show_trash && app.current_dir == app.xdg.pictures, t),
        side_item("Müzik", Message::NavigateDir(app.xdg.music.clone()), !app.show_trash && app.current_dir == app.xdg.music, t),
        side_item("Videolar", Message::NavigateDir(app.xdg.videos.clone()), !app.show_trash && app.current_dir == app.xdg.videos, t),
        side_item("Çöp Kutusu", Message::RefreshTrash, app.show_trash, t),
        Space::with_height(8.0),
        hairline_h(t),
        Space::with_height(6.0),
        text("Depolama").size(11).color(t.text_muted),
        column(
            app.drives
                .iter()
                .take(6)
                .map(|d| {
                    let is_mounted = d.mountpoint.is_some();
                    let label = if d.label.is_empty() {
                        format!("{} ({})", d.name, d.size)
                    } else {
                        format!("{} ({})", d.label, d.size)
                    };
                    container(
                        column![
                            text(label).size(11).color(t.text_primary),
                            row![
                                if is_mounted {
                                    button(text("Ayır").size(10))
                                        .padding([2, 6])
                                        .style(quiet_btn(t, false))
                                        .on_press(Message::UnmountDrive(d.dev_path.clone()))
                                } else {
                                    button(text("Bağla").size(10))
                                        .padding([2, 6])
                                        .style(primary_btn(t))
                                        .on_press(Message::MountDrive(d.dev_path.clone()))
                                },
                                button(text("Çıkar").size(10))
                                    .padding([2, 6])
                                    .style(quiet_btn(t, false))
                                    .on_press(Message::EjectDrive(d.dev_path.clone())),
                            ]
                            .spacing(4),
                        ]
                        .spacing(4),
                    )
                    .padding([6, 8])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(6),
    ]
    .spacing(4)
    .padding(12)
    .width(Length::Fixed(196.0));

    let toolbar = container(
        row![
            button(text("Üst").size(12))
                .padding([6, 10])
                .style(quiet_btn(t, false))
                .on_press(Message::NavigateUp),
            container(
                text(if app.show_trash {
                    "Çöp Kutusu".to_string()
                } else {
                    app.current_dir.to_string_lossy().to_string()
                })
                .size(12)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
            )
            .padding([6, 10])
            .width(Length::Fill)
            .style(move |_| surface_row(t)),
            text_input("Yeni klasör...", &app.new_folder_name)
                .on_input(Message::NewFolderNameChanged)
                .on_submit(Message::CreateNewFolder)
                .padding([6, 8])
                .size(12)
                .width(Length::Fixed(130.0))
                .style(input_style(t)),
            button(text("Oluştur").size(12))
                .padding([6, 10])
                .style(primary_btn(t))
                .on_press(Message::CreateNewFolder),
            button(text(if app.config.show_hidden_files { "Gizli: Açık" } else { "Gizli: Kapalı" }).size(11))
                .padding([6, 10])
                .style(quiet_btn(t, app.config.show_hidden_files))
                .on_press(Message::ToggleHiddenFiles),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([10, 12]);

    let body: Element<'a, Message> = if let Some(ref preview) = app.preview_body {
        column![
            row![
                text(format!("Önizleme: {}", app.preview_title)).size(13).color(t.text_primary),
                horizontal_space(),
                button(text("Kapat").size(11))
                    .padding([4, 10])
                    .style(quiet_btn(t, false))
                    .on_press(Message::ClosePreview),
            ]
            .align_y(Alignment::Center),
            scrollable(
                container(text(preview).size(12).font(Font::MONOSPACE).color(t.text_primary))
                    .padding(12)
                    .width(Length::Fill)
                    .style(move |_| surface_row(t)),
            )
            .height(Length::Fill),
        ]
        .spacing(8)
        .padding(12)
        .into()
    } else if app.show_trash {
        let mut rows_col: Vec<Element<'a, Message>> = vec![row![
            text(format!("Çöp Kutusunda {} öğe", app.trash_entries.len())).size(12).color(t.text_secondary),
            horizontal_space(),
            button(text("Çöpü Boşalt").size(11))
                .padding([5, 10])
                .style(danger_btn(t))
                .on_press(Message::EmptyTrash),
        ]
        .align_y(Alignment::Center)
        .into()];

        if app.trash_entries.is_empty() {
            rows_col.push(text("Çöp kutusu boş.").size(12).color(t.text_muted).into());
        } else {
            for (idx, item) in app.trash_entries.iter().enumerate() {
                rows_col.push(
                    container(
                        row![
                            assets::svg_raw(assets::SVG_TRASH, 16.0),
                            text(&item.name).size(12).color(t.text_primary),
                            horizontal_space(),
                            button(text("Geri Yükle").size(11))
                                .padding([4, 8])
                                .style(primary_btn(t))
                                .on_press(Message::RestoreTrash(idx)),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into(),
                );
            }
        }
        scrollable(column(rows_col).spacing(6).padding(12)).height(Length::Fill).into()
    } else if app.dir_entries.is_empty() {
        container(text("Bu klasör boş.").size(13).color(t.text_muted))
            .padding(24)
            .into()
    } else {
        let list = column(
            app.dir_entries
                .iter()
                .map(|e| {
                    let size_txt = if e.is_dir {
                        "Klasör".to_string()
                    } else if e.size_bytes >= 1024 * 1024 {
                        format!("{:.1} MB", e.size_bytes as f64 / (1024.0 * 1024.0))
                    } else {
                        format!("{} KB", e.size_bytes.div_ceil(1024))
                    };
                    let ico: Element<'a, Message> = if e.is_dir {
                        assets::svg_raw(assets::SVG_FOLDER, 18.0)
                    } else {
                        icons::icon(icons::ICO_DOC, 16.0, t.text_secondary)
                    };
                    let open_msg = if e.is_dir {
                        Message::NavigateDir(e.path.clone())
                    } else {
                        Message::PreviewFile(e.path.clone())
                    };
                    container(
                        row![
                            ico,
                            button(text(&e.name).size(12).color(t.text_primary))
                                .padding([2, 4])
                                .style(ghost_btn(t, false))
                                .on_press(open_msg),
                            horizontal_space(),
                            text(size_txt).size(11).font(Font::MONOSPACE).color(t.text_muted),
                            button(icons::icon(icons::ICO_TRASH, 13.0, t.danger))
                                .padding([4, 6])
                                .style(ghost_btn(t, false))
                                .on_press(Message::TrashPath(e.path.clone())),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([5, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(4)
        .padding(12);
        scrollable(list).height(Length::Fill).into()
    };

    row![
        scrollable(sidebar).height(Length::Fill),
        hairline_v(t),
        column![toolbar, hairline_h(t), body]
            .width(Length::Fill)
            .height(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn side_item<'a>(
    label: &'static str,
    msg: Message,
    active: bool,
    t: PaletteTokens,
) -> Element<'a, Message> {
    button(text(label).size(12).color(t.text_primary))
        .width(Length::Fill)
        .padding([6, 10])
        .style(ghost_btn(t, active))
        .on_press(msg)
        .into()
}
