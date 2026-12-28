use crate::icons;
use crate::state::{AyazShell, Message, ServiceFilter};
use crate::theme::{self, AyazPalette};
use iced::widget::{
    button, column, container, horizontal_space, progress_bar, row, scrollable, text, text_input,
};
use iced::{Alignment, Color, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let t = &state.telemetry;
    let ram_pct = t.memory.used_percent();
    let ram_ok = t.memory.used_mb <= state.config.ram_budget_mb;
    let ram_accent = if ram_ok {
        palette.success
    } else {
        palette.warning
    };

    let header = row![
        column![
            text("Sistem ve Bellek").size(24).color(palette.text_primary),
            text(format!(
                "{} · Çekirdek {} · Başlatıcı: {}",
                t.hostname, t.kernel_release, t.init_system
            ))
            .size(13)
            .color(palette.text_secondary),
        ]
        .spacing(4),
        horizontal_space(),
        button(
            row![
                icons::icon(icons::ICO_REFRESH, 14.0, palette.accent_text),
                text("Yenile").size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 14])
        .style(theme::primary_button(palette))
        .on_press(Message::RefreshSystem),
    ]
    .align_y(Alignment::Center);

    let c_rss = stat_card(
        "Kabuk RSS",
        format!("{:.1} MB", t.self_rss_mb),
        "Saf Rust · WebKit yok".to_string(),
        palette.text_secondary,
        palette,
    );
    let c_ram = stat_card(
        "Sistem RAM",
        format!("{}/{} MB", t.memory.used_mb, t.memory.total_mb),
        format!("Hedef <= {} MB", state.config.ram_budget_mb),
        ram_accent,
        palette,
    );
    let c_cpu = stat_card(
        "İşlemci",
        format!("{:.1}%", t.cpu_percent),
        format!("{} süreç", t.process_count),
        palette.text_secondary,
        palette,
    );
    let c_disk = stat_card(
        "Kök disk",
        format!("{:.1}/{:.1} GB", t.disk_used_gb, t.disk_total_gb),
        format!("Çalışma: {}", t.uptime_formatted()),
        palette.text_secondary,
        palette,
    );

    let stats_block: Element<'_, Message> = if state.is_compact_layout() {
        column![
            row![c_rss, c_ram].spacing(12),
            row![c_cpu, c_disk].spacing(12),
        ]
        .spacing(12)
        .into()
    } else {
        row![c_rss, c_ram, c_cpu, c_disk].spacing(12).into()
    };

    let bar_color = if ram_ok {
        palette.accent
    } else {
        palette.warning
    };

    let ram_detail = container(
        column![
            row![
                icons::icon(icons::ICO_RAM, 16.0, palette.accent),
                text("Bellek ve ZRAM").size(15).color(palette.text_primary),
                horizontal_space(),
                text(format!("%{ram_pct:.1}"))
                    .size(13)
                    .font(Font::MONOSPACE)
                    .color(ram_accent),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
            progress_bar(0.0..=100.0, ram_pct)
                .height(Length::Fixed(8.0))
                .style(theme::metric_bar(palette, bar_color)),
            row![
                text(format!("Kullanılabilir: {} MB", t.memory.available_mb))
                    .size(12)
                    .font(Font::MONOSPACE)
                    .color(palette.text_secondary),
                horizontal_space(),
                text(format!(
                    "Takas (ZRAM): {} / {} MB",
                    t.memory.swap_used_mb, t.memory.swap_total_mb
                ))
                .size(12)
                .font(Font::MONOSPACE)
                .color(palette.text_secondary),
            ],
        ]
        .spacing(10),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let filtered_svcs = state.filtered_services();
    let svc_toolbar = row![
        text(format!("systemd servisleri ({})", filtered_svcs.len()))
            .size(15)
            .color(palette.text_primary),
        horizontal_space(),
        state_filter_btn("Tümü", ServiceFilter::All, state.service_state_filter, palette),
        state_filter_btn(
            "Etkin",
            ServiceFilter::Active,
            state.service_state_filter,
            palette,
        ),
        state_filter_btn(
            "Hatalı",
            ServiceFilter::Failed,
            state.service_state_filter,
            palette,
        ),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let svc_search = text_input("Servis ara", &state.service_filter)
        .on_input(Message::ServiceFilterChanged)
        .padding([8, 12])
        .size(13)
        .style(theme::search_input(palette));

    let mut svc_col = column![]
        .spacing(6)
        .padding(Padding {
            top: 0.0,
            right: 12.0,
            bottom: 0.0,
            left: 0.0,
        })
        .width(Length::Fill);
    if state.services.is_empty() {
        svc_col = svc_col.push(
            container(
                text("Bu ortamda etkin systemd servis listesi okunamadı")
                    .size(13)
                    .color(palette.text_muted),
            )
            .padding(16)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else if filtered_svcs.is_empty() {
        svc_col = svc_col.push(
            container(
                text("Filtreyle eşleşen servis bulunamadı")
                    .size(13)
                    .color(palette.text_muted),
            )
            .padding(16)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else {
        for svc in filtered_svcs {
            let state_color = if svc.active_state == "active" {
                palette.success
            } else {
                palette.danger
            };
            svc_col = svc_col.push(
                container(
                    row![
                        column![
                            text(&svc.unit)
                                .size(13)
                                .font(Font::MONOSPACE)
                                .color(palette.text_primary),
                            text(&svc.description)
                                .size(12)
                                .color(palette.text_secondary),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        text(format!("{} ({})", svc.active_state, svc.sub_state))
                            .size(12)
                            .font(Font::MONOSPACE)
                            .color(state_color),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(theme::row_surface_container(palette)),
            );
        }
    }

    column![
        header,
        stats_block,
        ram_detail,
        svc_toolbar,
        svc_search,
        scrollable(svc_col).height(Length::Fill),
    ]
    .spacing(12)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn stat_card(
    label: &'static str,
    value: String,
    meta: String,
    meta_color: Color,
    palette: AyazPalette,
) -> Element<'static, Message> {
    container(
        column![
            text(label).size(12).color(palette.text_muted),
            text(value)
                .size(20)
                .font(Font::MONOSPACE)
                .color(palette.text_primary),
            text(meta).size(12).color(meta_color),
        ]
        .spacing(4),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette))
    .into()
}

fn state_filter_btn(
    label: &'static str,
    target: ServiceFilter,
    current: ServiceFilter,
    palette: AyazPalette,
) -> Element<'static, Message> {
    button(text(label).size(12))
        .padding([6, 12])
        .style(theme::nav_pill_button(palette, current == target))
        .on_press(Message::SelectServiceStateFilter(target))
        .into()
}
