use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use iced::widget::{button, column, container, horizontal_space, progress_bar, row, scrollable, text};
use iced::{Alignment, Element, Length};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let t = &state.telemetry;
    let ram_pct = t.memory.used_percent();
    let ram_ok = t.memory.used_mb <= state.config.ram_budget_mb;
    let ram_bar_color = if ram_ok {
        palette.accent
    } else {
        palette.warning
    };

    let header = row![
        column![
            text("Sistem ve Bellek İzleyici")
                .size(22)
                .color(palette.text_primary),
            text(format!(
                "{} · Çekirdek {} · Başlatıcı: {}",
                t.hostname, t.kernel_release, t.init_system
            ))
            .size(13)
            .color(palette.text_secondary),
        ]
        .spacing(4),
        horizontal_space(),
        button(text("Yenile").size(12))
            .padding([6, 14])
            .style(theme::primary_button(palette))
            .on_press(Message::RefreshSystem),
    ]
    .align_y(Alignment::Center);

    let ram_card = container(
        column![
            row![
                text("Bellek (RAM)").size(14).color(palette.text_primary),
                horizontal_space(),
                text(format!(
                    "{} / {} MB (Hedef <= {} MB)",
                    t.memory.used_mb, t.memory.total_mb, state.config.ram_budget_mb
                ))
                .size(12)
                .color(if ram_ok {
                    palette.success
                } else {
                    palette.warning
                }),
            ],
            progress_bar(0.0..=100.0, ram_pct)
                .height(Length::Fixed(8.0))
                .style(theme::metric_bar(palette, ram_bar_color)),
            text(format!(
                "Kullanılabilir: {} MB · Takas (ZRAM): {} / {} MB",
                t.memory.available_mb, t.memory.swap_used_mb, t.memory.swap_total_mb
            ))
            .size(12)
            .color(palette.text_secondary),
        ]
        .spacing(8),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let cpu_card = container(
        column![
            row![
                text("İşlemci ve Süreçler")
                    .size(14)
                    .color(palette.text_primary),
                horizontal_space(),
                text(format!("{:.1}%", t.cpu_percent))
                    .size(13)
                    .color(palette.text_primary),
            ],
            progress_bar(0.0..=100.0, t.cpu_percent)
                .height(Length::Fixed(8.0))
                .style(theme::metric_bar(palette, palette.accent)),
            text(format!(
                "Süreç: {} · Çalışma süresi: {} · Kök disk: {:.1} / {:.1} GB",
                t.process_count,
                t.uptime_formatted(),
                t.disk_used_gb,
                t.disk_total_gb
            ))
            .size(12)
            .color(palette.text_secondary),
        ]
        .spacing(8),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let mut svc_col = column![].spacing(6).width(Length::Fill);
    if state.services.is_empty() {
        svc_col = svc_col.push(
            container(
                text("Bu ortamda etkin systemd servis listesi okunamadı.")
                    .size(13)
                    .color(palette.text_muted),
            )
            .padding(14)
            .width(Length::Fill)
            .style(theme::card_container(palette)),
        );
    } else {
        for svc in &state.services {
            let state_color = if svc.active_state == "active" {
                palette.success
            } else {
                palette.danger
            };
            svc_col = svc_col.push(
                container(
                    row![
                        column![
                            text(&svc.unit).size(13).color(palette.text_primary),
                            text(&svc.description)
                                .size(11)
                                .color(palette.text_secondary),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        text(format!("{} ({})", svc.active_state, svc.sub_state))
                            .size(12)
                            .color(state_color),
                    ]
                    .align_y(Alignment::Center),
                )
                .padding([10, 12])
                .width(Length::Fill)
                .style(theme::card_container(palette)),
            );
        }
    }

    column![
        header,
        row![ram_card, cpu_card].spacing(12),
        text(format!("systemd Servisleri ({})", state.services.len()))
            .size(14)
            .color(palette.text_secondary),
        scrollable(svc_col).height(Length::Fill),
    ]
    .spacing(14)
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}
