use iced::widget::{button, column, container, horizontal_space, row, text, text_input};
use iced::{Alignment, Element, Length};

use crate::icons::{self, ICO_REFRESH};
use crate::state::{AyazShell, Message};
use crate::theme::{input_style, primary_btn, quiet_btn, surface_row, PaletteTokens};

pub fn view(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let search = text_input("Uygulama ara", &app.launcher_query)
        .padding([10, 12])
        .size(13)
        .style(input_style(t))
        .on_input(Message::LauncherSearchChanged);

    let refresh = button(
        row![
            icons::icon(ICO_REFRESH, 14.0, t.text_secondary),
            text("Yenile").size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([10, 12])
    .style(quiet_btn(t, false))
    .on_press(Message::RefreshApps);

    let q = app.launcher_query.trim().to_lowercase();
    let filtered: Vec<_> = app
        .apps
        .iter()
        .filter(|a| {
            q.is_empty()
                || a.name.to_lowercase().contains(&q)
                || a.comment.to_lowercase().contains(&q)
                || a.id.to_lowercase().contains(&q)
        })
        .take(60)
        .collect();

    let mut list = column![].spacing(8);
    if app.apps.is_empty() {
        list = list.push(
            container(
                text("Bu ortamda /usr/share/applications altinda uygulama kaydi bulunamadi")
                    .size(13)
                    .color(t.text_muted),
            )
            .width(Length::Fill)
            .padding(16)
            .style(move |_theme| surface_row(t)),
        );
    } else if filtered.is_empty() {
        list = list.push(
            container(
                text("Aramayla eslesen uygulama yok")
                    .size(13)
                    .color(t.text_muted),
            )
            .width(Length::Fill)
            .padding(16)
            .style(move |_theme| surface_row(t)),
        );
    } else {
        for app_item in filtered {
            let desc = if app_item.comment.is_empty() {
                app_item.id.as_str()
            } else {
                app_item.comment.as_str()
            };
            let entry = container(
                row![
                    column![
                        text(&app_item.name).size(14).color(t.text_primary),
                        text(desc).size(12).color(t.text_secondary),
                    ]
                    .spacing(2),
                    horizontal_space(),
                    button(text("Ac").size(12))
                        .padding([6, 16])
                        .style(primary_btn(t))
                        .on_press(Message::LaunchDesktopApp(app_item.exec.clone())),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([12, 16])
            .style(move |_theme| surface_row(t));
            list = list.push(entry);
        }
    }

    column![row![search, refresh].spacing(12), list]
        .spacing(16)
        .width(Length::Fill)
        .into()
}
