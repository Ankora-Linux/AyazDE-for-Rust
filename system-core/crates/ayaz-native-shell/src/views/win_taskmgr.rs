use iced::widget::{button, column, container, horizontal_space, row, scrollable, text};
use iced::{Alignment, Element, Font, Length};

use crate::state::{AyazShell, Message};
use crate::theme::{danger_btn, primary_btn, quiet_btn, surface_row, PaletteTokens};

pub fn view<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let summary = row![
        stat_card("Sistem RAM", &format!("{}/{} MB", app.telemetry.mem_used_mb, app.telemetry.mem_total_mb), t),
        stat_card("Kabuk RSS", &format!("{:.1} MB", app.telemetry.self_rss_mb), t),
        stat_card("ZRAM Takas", &format!("{} MB", app.telemetry.zram_used_mb), t),
        stat_card("Hedef Bütçe", &format!("<= {} MB", app.config.ram_budget_mb), t),
    ]
    .spacing(10);

    let tabs = row![
        button(text("Süreçler").size(12))
            .padding([6, 14])
            .style(quiet_btn(t, app.taskmgr_tab == 0))
            .on_press(Message::TaskMgrTab(0)),
        button(text("systemd Servisleri").size(12))
            .padding([6, 14])
            .style(quiet_btn(t, app.taskmgr_tab == 1))
            .on_press(Message::TaskMgrTab(1)),
        button(text("Sistem Doktoru").size(12))
            .padding([6, 14])
            .style(quiet_btn(t, app.taskmgr_tab == 2))
            .on_press(Message::TaskMgrTab(2)),
        horizontal_space(),
        text(format!("X11: {}", app.native_windows.len()))
            .size(11)
            .font(Font::MONOSPACE)
            .color(t.text_muted),
        button(text("Bellek Temizle").size(12))
            .padding([6, 12])
            .style(primary_btn(t))
            .on_press(Message::TrimHeap),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let list: Element<'a, Message> = match app.taskmgr_tab {
        0 => column(
            app.processes
                .iter()
                .map(|p| {
                    container(
                        row![
                            text(p.pid.to_string())
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(t.text_muted)
                                .width(Length::Fixed(64.0)),
                            text(&p.name).size(12).color(t.text_primary),
                            horizontal_space(),
                            text(format!("{:.1} MB", p.rss_kb as f32 / 1024.0))
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(t.text_secondary),
                            button(text("Sonlandır").size(10))
                                .padding([3, 8])
                                .style(danger_btn(t))
                                .on_press(Message::KillPid(p.pid)),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .padding([6, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(5)
        .into(),
        1 => column(
            app.services
                .iter()
                .map(|s| {
                    let st_color = if s.active_state == "active" {
                        t.success
                    } else {
                        t.text_muted
                    };
                    container(
                        row![
                            text(&s.unit).size(12).font(Font::MONOSPACE).color(t.text_primary),
                            horizontal_space(),
                            text(format!("{} ({})", s.active_state, s.sub_state))
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(st_color),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(5)
        .into(),
        _ => column(
            app.doctor
                .checks
                .iter()
                .map(|c| {
                    container(
                        row![
                            text(if c.ok { "TAMAM" } else { "UYARI" })
                                .size(10)
                                .font(Font::MONOSPACE)
                                .color(if c.ok { t.success } else { t.danger })
                                .width(Length::Fixed(52.0)),
                            column![
                                text(&c.name).size(12).color(t.text_primary),
                                text(&c.detail).size(11).color(t.text_secondary),
                            ]
                            .spacing(1),
                        ]
                        .spacing(10)
                        .align_y(Alignment::Center),
                    )
                    .padding([7, 10])
                    .width(Length::Fill)
                    .style(move |_| surface_row(t))
                    .into()
                })
                .collect::<Vec<_>>(),
        )
        .spacing(5)
        .into(),
    };

    column![
        summary,
        tabs,
        scrollable(list).height(Length::Fill),
    ]
    .spacing(12)
    .padding(16)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn stat_card<'a>(label: &'static str, value: &str, t: PaletteTokens) -> Element<'a, Message> {
    container(
        column![
            text(label).size(11).color(t.text_muted),
            text(value.to_string())
                .size(16)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
        ]
        .spacing(4),
    )
    .width(Length::Fill)
    .padding(12)
    .style(move |_| surface_row(t))
    .into()
}
