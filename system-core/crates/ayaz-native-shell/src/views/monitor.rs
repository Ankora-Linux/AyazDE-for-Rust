use iced::widget::{button, column, container, horizontal_space, row, text};
use iced::{Alignment, Element, Font, Length};

use crate::icons::{self, ICO_REFRESH};
use crate::state::{AyazShell, Message};
use crate::theme::{card_box, primary_btn, quiet_btn, surface_row, PaletteTokens};
use crate::views::section_card;

pub fn view(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let tel = &app.telemetry;

    let stats = row![
        stat_card(
            "Kabuk RSS",
            format!("{:.1} MB", tel.self_rss_mb),
            "WebView yok",
            t,
        ),
        stat_card(
            "Sistem RAM",
            format!("{}/{} MB", tel.mem_used_mb, tel.mem_total_mb),
            "Kullanilan / Toplam",
            t,
        ),
        stat_card(
            "Takas / ZRAM",
            format!("{}/{} MB", tel.swap_used_mb, tel.swap_total_mb),
            "Sikistirilmis alan",
            t,
        ),
        stat_card(
            "Islemci yuku",
            format!("{:.2}", tel.load_avg_1m),
            "1 dakikalik yuk",
            t,
        ),
    ]
    .spacing(12)
    .width(Length::Fill);

    let actions = row![
        button(text("Bellegi temizle (malloc_trim)").size(12))
            .padding([8, 16])
            .style(primary_btn(t))
            .on_press(Message::TrimHeap),
        button(
            row![
                icons::icon(ICO_REFRESH, 14.0, t.text_primary),
                text("Yenile").size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 14])
        .style(quiet_btn(t, false))
        .on_press(Message::RefreshSystem),
        horizontal_space(),
        text(&app.last_trim_note)
            .size(12)
            .font(Font::MONOSPACE)
            .color(t.text_muted),
    ]
    .spacing(10)
    .align_y(Alignment::Center);

    let mut svc_list = column![].spacing(6);
    for svc in &app.services {
        let color = if svc.active_state == "active" {
            t.success
        } else {
            t.text_muted
        };
        svc_list = svc_list.push(
            container(
                row![
                    text(&svc.unit)
                        .size(13)
                        .font(Font::MONOSPACE)
                        .color(t.text_primary),
                    horizontal_space(),
                    text(format!("{} ({})", svc.active_state, svc.sub_state))
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(color),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 12])
            .style(move |_theme| surface_row(t)),
        );
    }

    let mut win_list = column![].spacing(6);
    if app.windows.is_empty() {
        win_list = win_list.push(
            text("Su anda baska acik X11 penceresi algilanmadi")
                .size(13)
                .color(t.text_muted),
        );
    } else {
        for w in &app.windows {
            win_list = win_list.push(
                container(
                    row![
                        text(&w.id)
                            .size(12)
                            .font(Font::MONOSPACE)
                            .color(t.text_muted),
                        text(&w.title).size(13).color(t.text_primary),
                        horizontal_space(),
                        button(text("Odakla").size(12))
                            .padding([4, 12])
                            .style(quiet_btn(t, false))
                            .on_press(Message::ActivateWindow(w.id.clone())),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([8, 12])
                .style(move |_theme| surface_row(t)),
            );
        }
    }

    column![
        stats,
        actions,
        section_card("Cekirdek systemd servisleri", svc_list.into(), t),
        section_card("Acik X11 pencereleri", win_list.into(), t),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}

fn stat_card<'a>(
    label: &'static str,
    value: String,
    meta: &'static str,
    t: PaletteTokens,
) -> Element<'a, Message> {
    container(
        column![
            text(label).size(12).color(t.text_secondary),
            text(value)
                .size(22)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
            text(meta).size(11).color(t.text_muted),
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .padding(16)
    .style(move |_theme| card_box(t))
    .into()
}
