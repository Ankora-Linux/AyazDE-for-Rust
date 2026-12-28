use crate::icons;
use crate::state::{AyazShell, Message};
use crate::theme::{self, AyazPalette};
use ayaz_core::ThemeMode;
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text};
use iced::{Alignment, Element, Font, Length};

const BUDGET_PRESETS: [u64; 3] = [512, 650, 1024];

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let header = row![
        column![
            text("Ayarlar").size(24).color(palette.text_primary),
            text("Görünüm, Kıyı rafı konumu, bellek bütçesi ve bağlı ekranlar")
                .size(13)
                .color(palette.text_secondary),
        ]
        .spacing(4),
        horizontal_space(),
        button(
            row![
                icons::icon(icons::ICO_REFRESH, 14.0, palette.accent_text),
                text("Ekranları tara").size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([8, 14])
        .style(theme::primary_button(palette))
        .on_press(Message::RefreshSystem),
    ]
    .align_y(Alignment::Center);

    let theme_ico = match state.config.theme {
        ThemeMode::Dark => icons::ICO_SUN,
        ThemeMode::Light => icons::ICO_MOON,
    };
    let theme_btn_label = match state.config.theme {
        ThemeMode::Dark => "Açık temaya geç",
        ThemeMode::Light => "Koyu temaya geç",
    };

    let mut budget_row = row![].spacing(8);
    for preset in BUDGET_PRESETS {
        let active = state.config.ram_budget_mb == preset;
        let label = format!("{preset} MB");
        let content: Element<'_, Message> = if active {
            row![
                icons::icon(icons::ICO_CHECK, 13.0, palette.accent_text),
                text(label).size(12).font(Font::MONOSPACE),
            ]
            .spacing(4)
            .align_y(Alignment::Center)
            .into()
        } else {
            text(label).size(12).font(Font::MONOSPACE).into()
        };
        budget_row = budget_row.push(
            button(content)
                .padding([6, 12])
                .style(theme::nav_pill_button(palette, active))
                .on_press(Message::SetRamBudget(preset)),
        );
    }

    let appearance_card = container(
        column![
            text("Görünüm ve Kıyı rafı")
                .size(15)
                .color(palette.text_primary),
            setting_row(
                "Tema",
                state.config.theme.label(),
                button(
                    row![
                        icons::icon(theme_ico, 14.0, palette.accent_text),
                        text(theme_btn_label).size(12),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([8, 14])
                .style(theme::primary_button(palette))
                .on_press(Message::ToggleTheme)
                .into(),
                palette,
            ),
            setting_row(
                "Görev çubuğu konumu",
                state.config.shelf_edge.label(),
                button(
                    row![
                        icons::icon(icons::ICO_LAYOUT, 14.0, palette.text_primary),
                        text("Konumu değiştir").size(12),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([8, 14])
                .style(theme::subtle_button(palette))
                .on_press(Message::ToggleShelfEdge)
                .into(),
                palette,
            ),
            setting_row(
                "RAM uyarı eşiği",
                "Sistem izleyici ve raf göstergesi bu sınırı kullanır",
                budget_row.into(),
                palette,
            ),
        ]
        .spacing(12),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let mut mon_col = column![
        row![
            icons::icon(icons::ICO_MONITOR, 16.0, palette.accent),
            text(format!("Bağlı ekranlar ({})", state.monitors.len()))
                .size(15)
                .color(palette.text_primary),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(10);

    if state.monitors.is_empty() {
        mon_col = mon_col.push(
            text("xrandr çıkışı algılanmadı (yerel önizleme veya başsız ortam)")
                .size(12)
                .color(palette.text_muted),
        );
    } else {
        for mon in &state.monitors {
            let mut mode_row = row![].spacing(8);
            for mode in mon.modes.iter().take(4) {
                let active = *mode == mon.active_mode;
                mode_row = mode_row.push(
                    button(text(mode).size(11).font(Font::MONOSPACE))
                        .padding([6, 10])
                        .style(theme::nav_pill_button(palette, active))
                        .on_press(Message::SetMonitorMode(mon.name.clone(), mode.clone())),
                );
            }

            let title_str = if mon.primary {
                format!("{} (Birincil)", mon.name)
            } else {
                mon.name.clone()
            };

            let primary_btn: Element<'_, Message> = if mon.primary {
                row![
                    icons::icon(icons::ICO_CHECK, 14.0, palette.success),
                    text("Birincil").size(12).color(palette.success),
                ]
                .spacing(4)
                .align_y(Alignment::Center)
                .into()
            } else {
                button(text("Birincil yap").size(12))
                    .padding([6, 10])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::SetPrimaryMonitor(mon.name.clone()))
                    .into()
            };

            mon_col = mon_col.push(
                container(
                    column![
                        row![
                            text(title_str).size(14).color(palette.text_primary),
                            horizontal_space(),
                            primary_btn,
                        ]
                        .align_y(Alignment::Center),
                        mode_row,
                    ]
                    .spacing(8),
                )
                .padding(12)
                .width(Length::Fill)
                .style(theme::row_surface_container(palette)),
            );
        }
    }

    let monitors_card = container(mon_col)
        .padding(16)
        .width(Length::Fill)
        .style(theme::card_container(palette));

    let shortcuts_left = column![
        shortcut_row("Ctrl+1 / 2 / 3 / 4", "Ekranlar arası geçiş", palette),
        shortcut_row("Ctrl+K", "Başlatıcı aramasına odaklan", palette),
        shortcut_row("Ctrl+Q", "Hızlı ayarlar paneli", palette),
    ]
    .spacing(8)
    .width(Length::Fill);

    let shortcuts_right = column![
        shortcut_row("Ctrl+T", "Koyu ve açık tema değişimi", palette),
        shortcut_row("Ctrl+R", "Sistem ve ekranları yenile", palette),
        shortcut_row("Alt+Yukarı / Esc", "Üst dizin / Panel kapat", palette),
    ]
    .spacing(8)
    .width(Length::Fill);

    let shortcuts_body: Element<'_, Message> = if state.is_compact_layout() {
        column![shortcuts_left, shortcuts_right].spacing(8).into()
    } else {
        row![shortcuts_left, shortcuts_right].spacing(20).into()
    };

    let shortcuts_card = container(
        column![
            text("Klavye kısayolları")
                .size(15)
                .color(palette.text_primary),
            shortcuts_body,
        ]
        .spacing(12),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    let about_card = container(
        column![
            text("Sistem hakkında").size(15).color(palette.text_primary),
            text(format!("Dağıtım: {}", state.telemetry.os_name))
                .size(13)
                .color(palette.text_secondary),
            text(format!(
                "Çekirdek: {} · Başlatıcı: {}",
                state.telemetry.kernel_release, state.telemetry.init_system
            ))
            .size(13)
            .color(palette.text_secondary),
            text(format!(
                "Kabuk: AyazDE for Rust (iced 0.13 / tiny-skia, sıfır WebKitGTK) · RSS {:.1} MB",
                state.telemetry.self_rss_mb
            ))
            .size(13)
            .font(Font::MONOSPACE)
            .color(palette.text_secondary),
        ]
        .spacing(6),
    )
    .padding(16)
    .width(Length::Fill)
    .style(theme::card_container(palette));

    scrollable(
        column![
            header,
            appearance_card,
            monitors_card,
            shortcuts_card,
            about_card,
        ]
        .spacing(16)
        .width(Length::Fill),
    )
    .height(Length::Fill)
    .into()
}

fn setting_row<'a>(
    title: &'static str,
    subtitle: &'static str,
    control: Element<'a, Message>,
    palette: AyazPalette,
) -> Element<'a, Message> {
    row![
        column![
            text(title).size(13).color(palette.text_primary),
            text(subtitle).size(12).color(palette.text_secondary),
        ]
        .spacing(2)
        .width(Length::Fill),
        control,
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .into()
}

fn shortcut_row(
    keys: &'static str,
    action: &'static str,
    palette: AyazPalette,
) -> Element<'static, Message> {
    row![
        container(
            text(keys)
                .size(11)
                .font(Font::MONOSPACE)
                .color(palette.text_primary),
        )
        .padding([4, 8])
        .style(theme::keycap_container(palette)),
        text(action).size(12).color(palette.text_secondary),
    ]
    .spacing(10)
    .align_y(Alignment::Center)
    .into()
}
