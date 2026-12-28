use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text};
use iced::{Alignment, Element, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let toolbar = row![
        text("Dosyalar").size(22).color(palette.text_primary),
        horizontal_space(),
        button(text("Üst Dizin").size(12))
            .padding([6, 12])
            .style(theme::subtle_button(palette))
            .on_press(Message::NavigateParent),
        button(text("Ev").size(12))
            .padding([6, 12])
            .style(theme::subtle_button(palette))
            .on_press(Message::NavigateHome),
        button(
            text(if state.config.show_hidden_files {
                "Gizlileri Sakla"
            } else {
                "Gizlileri Göster"
            })
            .size(12),
        )
        .padding([6, 12])
        .style(theme::subtle_button(palette))
        .on_press(Message::ToggleHiddenFiles),
        button(text("Yenile").size(12))
            .padding([6, 12])
            .style(theme::primary_button(palette))
            .on_press(Message::RefreshFiles),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let path_bar = container(
        text(state.current_dir.display().to_string())
            .size(13)
            .color(palette.text_secondary),
    )
    .padding([8, 12])
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let mut drives_col = column![
        text("Çıkarılabilir Diskler (USB / SD)")
            .size(13)
            .color(palette.text_secondary),
    ]
    .spacing(8);

    if state.drives.is_empty() {
        drives_col = drives_col.push(
            container(
                text("Bağlı USB veya çıkarılabilir disk yok.")
                    .size(12)
                    .color(palette.text_muted),
            )
            .padding([10, 12])
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else {
        for drive in &state.drives {
            let action_btn = if let Some(mp) = &drive.mountpoint {
                row![
                    button(text("Aç").size(12))
                        .padding([4, 10])
                        .style(theme::primary_button(palette))
                        .on_press(Message::NavigateDir(mp.into())),
                    button(text("Çıkar").size(12))
                        .padding([4, 10])
                        .style(theme::subtle_button(palette))
                        .on_press(Message::UnmountDrive(drive.name.clone())),
                ]
                .spacing(6)
            } else {
                row![button(text("Bağla").size(12))
                    .padding([4, 10])
                    .style(theme::primary_button(palette))
                    .on_press(Message::MountDrive(drive.name.clone()))]
            };

            drives_col = drives_col.push(
                container(
                    row![
                        column![
                            text(&drive.label).size(13).color(palette.text_primary),
                            text(format!(
                                "/dev/{} · {} · {} ({})",
                                drive.name, drive.size, drive.fstype, drive.transport
                            ))
                            .size(11)
                            .color(palette.text_secondary),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        action_btn,
                    ]
                    .align_y(Alignment::Center)
                    .spacing(8),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(theme::card_container(palette)),
            );
        }
    }

    let mut list_col = column![].spacing(6).width(Length::Fill);
    if state.files.is_empty() {
        list_col = list_col.push(
            container(text("Bu klasör boş.").size(13).color(palette.text_muted))
                .padding(16)
                .width(Length::Fill)
                .style(theme::card_container(palette)),
        );
    } else {
        for entry in state.files.iter().take(200) {
            let tag = if entry.is_dir { "[D]" } else { "[F]" };
            let action = if entry.is_dir {
                Message::NavigateDir(entry.path.clone())
            } else {
                Message::OpenFile(entry.path.clone())
            };

            list_col = list_col.push(
                button(
                    row![
                        text(tag).size(12).color(if entry.is_dir {
                            palette.accent
                        } else {
                            palette.text_muted
                        }),
                        text(&entry.name)
                            .size(13)
                            .color(palette.text_primary)
                            .width(Length::Fill),
                        text(entry.size_label())
                            .size(12)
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

    column![
        toolbar,
        path_bar,
        drives_col,
        scrollable(list_col).height(Length::Fill),
    ]
    .spacing(12)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
