use crate::icons;
use crate::state::{AyazShell, Message, ServiceFilter, TaskMgrTab};
use crate::theme::{self, AyazPalette};
use iced::widget::{
    button, column, container, horizontal_space, progress_bar, row, scrollable, text, text_input,
};
use iced::{Alignment, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let mem = &state.telemetry.memory;
    let mem_pct = mem.used_percent();
    let over_budget = mem.used_mb > state.config.ram_budget_mb;
    let ram_color = if over_budget {
        palette.warning
    } else {
        palette.accent
    };

    let stats_row = row![
        stat_card(
            palette,
            "Kabuk RSS",
            format!("{:.1} MB", state.telemetry.self_rss_mb),
            "Saf Rust, WebKit yok".to_string(),
            palette.success,
        ),
        stat_card(
            palette,
            "Sistem RAM",
            format!("{}/{} MB", mem.used_mb, mem.total_mb),
            format!("Hedef <= {} MB", state.config.ram_budget_mb),
            if over_budget {
                palette.warning
            } else {
                palette.success
            },
        ),
        stat_card(
            palette,
            "İşlemci",
            format!("{:.1}%", state.telemetry.cpu_percent),
            format!("{} süreç", state.telemetry.process_count),
            palette.text_secondary,
        ),
        stat_card(
            palette,
            "Kök disk",
            format!(
                "{:.1}/{:.1} GB",
                state.telemetry.disk_used_gb, state.telemetry.disk_total_gb
            ),
            format!("Çalışma: {}", state.telemetry.uptime_formatted()),
            palette.text_secondary,
        ),
    ]
    .spacing(10);

    let ram_box = container(
        column![
            row![
                icons::icon(icons::ICO_RAM, 15.0, palette.accent),
                text("Bellek ve ZRAM").size(13).color(palette.text_primary),
                horizontal_space(),
                text(format!("%{mem_pct:.1}"))
                    .size(12)
                    .font(Font::MONOSPACE)
                    .color(ram_color),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            progress_bar(0.0..=100.0, mem_pct)
                .height(Length::Fixed(8.0))
                .style(theme::metric_bar(palette, ram_color)),
            row![
                text(format!("Kullanılabilir: {} MB", mem.available_mb))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(palette.text_secondary),
                horizontal_space(),
                text(format!("Takas: {} / {} MB", mem.swap_used_mb, mem.swap_total_mb))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(palette.text_secondary),
            ],
        ]
        .spacing(8),
    )
    .padding(14)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let tabs = row![
        button(text(format!("Süreçler ({})", state.processes.len())).size(12))
            .padding([6, 12])
            .style(theme::nav_pill_button(
                palette,
                state.taskmgr_tab == TaskMgrTab::Processes
            ))
            .on_press(Message::SetTaskMgrTab(TaskMgrTab::Processes)),
        button(text(format!("systemd servisleri ({})", state.services.len())).size(12))
            .padding([6, 12])
            .style(theme::nav_pill_button(
                palette,
                state.taskmgr_tab == TaskMgrTab::Services
            ))
            .on_press(Message::SetTaskMgrTab(TaskMgrTab::Services)),
        horizontal_space(),
        button(
            row![
                icons::icon(icons::ICO_REFRESH, 14.0, palette.accent_text),
                text("Yenile").size(12).color(palette.accent_text),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(theme::primary_button(palette))
        .on_press(Message::RefreshSystem),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let list_body: Element<'_, Message> = match state.taskmgr_tab {
        TaskMgrTab::Processes => {
            let mut col = column![].spacing(6);
            if state.processes.is_empty() {
                col = col.push(
                    text("Bu oturumda /proc süreç listesi okunamadı.")
                        .size(12)
                        .color(palette.text_secondary),
                );
            } else {
                for proc_item in &state.processes {
                    col = col.push(
                        container(
                            row![
                                text(&proc_item.name).size(12).font(Font::MONOSPACE),
                                text(format!("PID {}", proc_item.pid))
                                    .size(11)
                                    .font(Font::MONOSPACE)
                                    .color(palette.text_muted),
                                horizontal_space(),
                                text(format!("{:.1} MB", proc_item.rss_mb))
                                    .size(12)
                                    .font(Font::MONOSPACE)
                                    .color(palette.text_primary),
                            ]
                            .spacing(10)
                            .align_y(Alignment::Center),
                        )
                        .padding([8, 12])
                        .width(Length::Fill)
                        .style(theme::row_surface_container(palette)),
                    );
                }
            }
            scrollable(container(col).padding(Padding {
                top: 0.0,
                right: 8.0,
                bottom: 0.0,
                left: 0.0,
            }))
            .height(Length::Fill)
            .into()
        }
        TaskMgrTab::Services => {
            let filter_bar = row![
                text_input("Servis ara", &state.service_filter)
                    .on_input(Message::ServiceFilterChanged)
                    .padding([6, 10])
                    .size(12)
                    .style(theme::search_input(palette)),
                button(text("Tümü").size(11))
                    .padding([6, 10])
                    .style(theme::nav_pill_button(
                        palette,
                        state.service_state_filter == ServiceFilter::All
                    ))
                    .on_press(Message::SelectServiceStateFilter(ServiceFilter::All)),
                button(text("Etkin").size(11))
                    .padding([6, 10])
                    .style(theme::nav_pill_button(
                        palette,
                        state.service_state_filter == ServiceFilter::Active
                    ))
                    .on_press(Message::SelectServiceStateFilter(ServiceFilter::Active)),
                button(text("Hatalı").size(11))
                    .padding([6, 10])
                    .style(theme::nav_pill_button(
                        palette,
                        state.service_state_filter == ServiceFilter::Failed
                    ))
                    .on_press(Message::SelectServiceStateFilter(ServiceFilter::Failed)),
            ]
            .spacing(6);

            let mut col = column![].spacing(6);
            for svc in state.filtered_services() {
                let c = if svc.active_state == "failed" {
                    palette.danger
                } else {
                    palette.success
                };
                col = col.push(
                    container(
                        row![
                            column![
                                text(&svc.unit).size(12).font(Font::MONOSPACE),
                                text(&svc.description)
                                    .size(10)
                                    .color(palette.text_secondary),
                            ]
                            .spacing(2),
                            horizontal_space(),
                            text(format!("{} ({})", svc.active_state, svc.sub_state))
                                .size(11)
                                .font(Font::MONOSPACE)
                                .color(c),
                        ]
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 12])
                    .width(Length::Fill)
                    .style(theme::row_surface_container(palette)),
                );
            }
            column![
                filter_bar,
                scrollable(container(col).padding(Padding {
                    top: 0.0,
                    right: 8.0,
                    bottom: 0.0,
                    left: 0.0,
                }))
                .height(Length::Fill),
            ]
            .spacing(8)
            .height(Length::Fill)
            .into()
        }
    };

    column![
        text(format!(
            "{} · Çekirdek {} · Başlatıcı: {}",
            state.telemetry.hostname, state.telemetry.kernel_release, state.telemetry.init_system
        ))
        .size(11)
        .color(palette.text_secondary),
        stats_row,
        ram_box,
        tabs,
        list_body,
    ]
    .spacing(12)
    .padding(16)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn stat_card<'a>(
    palette: AyazPalette,
    label: &'a str,
    value: String,
    meta: String,
    meta_color: iced::Color,
) -> Element<'a, Message> {
    container(
        column![
            text(label).size(11).color(palette.text_muted),
            text(value)
                .size(18)
                .font(Font::MONOSPACE)
                .color(palette.text_primary),
            text(meta).size(10).color(meta_color),
        ]
        .spacing(4),
    )
    .width(Length::FillPortion(1))
    .padding(12)
    .style(theme::card_container(palette))
    .into()
}
