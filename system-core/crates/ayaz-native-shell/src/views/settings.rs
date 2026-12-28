use ayaz_sys::config::{ShelfPosition, ThemeMode};
use ayaz_sys::systemd::PowerAction;
use iced::widget::{button, column, horizontal_space, row, text};
use iced::{Alignment, Element, Font, Length};

use crate::state::{AyazShell, Message};
use crate::theme::{primary_btn, quiet_btn, PaletteTokens};
use crate::views::section_card;

pub fn view(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let appearance = column![
        setting_row(
            "Tema",
            match app.config.theme {
                ThemeMode::Dark => "Koyu (DESIGN.md)",
                ThemeMode::Light => "Acik (DESIGN.md)",
            },
            button(text("Degistir").size(12))
                .padding([6, 14])
                .style(primary_btn(t))
                .on_press(Message::ToggleTheme)
                .into(),
            t,
        ),
        setting_row(
            "Raf konumu",
            match app.config.shelf_position {
                ShelfPosition::Left => "Sol dikey raf (56 px)",
                ShelfPosition::Bottom => "Alt yatay gorev cubugu (52 px)",
            },
            button(text("Konum degistir").size(12))
                .padding([6, 14])
                .style(quiet_btn(t, false))
                .on_press(Message::ToggleShelfPosition)
                .into(),
            t,
        ),
        setting_row(
            "Gece isigi",
            if app.config.night_light {
                "Acik"
            } else {
                "Kapali"
            },
            button(text(if app.config.night_light {
                "Kapat"
            } else {
                "Ac"
            })
            .size(12))
            .padding([6, 14])
            .style(quiet_btn(t, app.config.night_light))
            .on_press(Message::ToggleNightLight)
            .into(),
            t,
        ),
    ]
    .spacing(12);

    let controls = column![
        row![
            text(format!("Parlaklik: %{}", app.brightness))
                .size(13)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
            horizontal_space(),
            preset_btn(25, app.brightness == 25, Message::SetBrightness(25), t),
            preset_btn(50, app.brightness == 50, Message::SetBrightness(50), t),
            preset_btn(75, app.brightness == 75, Message::SetBrightness(75), t),
            preset_btn(100, app.brightness == 100, Message::SetBrightness(100), t),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        row![
            text(format!("Ses: %{}", app.audio.volume_percent))
                .size(13)
                .font(Font::MONOSPACE)
                .color(t.text_primary),
            horizontal_space(),
            preset_btn(0, app.audio.volume_percent == 0, Message::SetVolume(0), t),
            preset_btn(40, app.audio.volume_percent == 40, Message::SetVolume(40), t),
            preset_btn(70, app.audio.volume_percent == 70, Message::SetVolume(70), t),
            preset_btn(100, app.audio.volume_percent == 100, Message::SetVolume(100), t),
            button(text(if app.audio.muted {
                "Sesi ac"
            } else {
                "Sessiz"
            })
            .size(12))
            .padding([6, 12])
            .style(quiet_btn(t, app.audio.muted))
            .on_press(Message::ToggleMute),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(12);

    let mut displays_col = column![].spacing(8);
    if app.displays.is_empty() {
        displays_col = displays_col.push(
            text("xrandr cikti listesi bu ortamda alinamadi")
                .size(13)
                .color(t.text_muted),
        );
    } else {
        for d in &app.displays {
            let state = if d.connected { "Bagli" } else { "Bagli degil" };
            let mode = d.current_mode.as_deref().unwrap_or("-");
            let primary = if d.primary { " · Birincil" } else { "" };
            displays_col = displays_col.push(
                row![
                    text(&d.name)
                        .size(13)
                        .font(Font::MONOSPACE)
                        .color(t.text_primary),
                    text(format!("{state}{primary}"))
                        .size(12)
                        .color(t.text_secondary),
                    horizontal_space(),
                    text(mode)
                        .size(12)
                        .font(Font::MONOSPACE)
                        .color(t.text_muted),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            );
        }
    }

    let region = column![
        kv_line("Saat dilimi", &app.region.timezone, t),
        kv_line("Klavye duzeni", &app.region.keyboard, t),
        kv_line("Sistem dili", &app.region.language, t),
    ]
    .spacing(8);

    let power = row![
        button(text("Oturumu kilitle").size(12))
            .padding([8, 12])
            .style(quiet_btn(t, false))
            .on_press(Message::PowerTrigger(PowerAction::Lock)),
        button(text("Oturumdan cik").size(12))
            .padding([8, 12])
            .style(quiet_btn(t, false))
            .on_press(Message::PowerTrigger(PowerAction::Logout)),
        button(text("Uykuya al").size(12))
            .padding([8, 12])
            .style(quiet_btn(t, false))
            .on_press(Message::PowerTrigger(PowerAction::Suspend)),
        button(text("Yeniden baslat").size(12))
            .padding([8, 12])
            .style(quiet_btn(t, false))
            .on_press(Message::PowerTrigger(PowerAction::Reboot)),
    ]
    .spacing(8);

    column![
        section_card("Gorunum ve kabuk", appearance.into(), t),
        section_card("Parlaklik ve ses", controls.into(), t),
        section_card("Ekranlar", displays_col.into(), t),
        section_card("Bolge ve dil", region.into(), t),
        section_card("Oturum ve guc", power.into(), t),
    ]
    .spacing(16)
    .width(Length::Fill)
    .into()
}

fn setting_row<'a>(
    title: &'static str,
    subtitle: &'static str,
    control: Element<'a, Message>,
    t: PaletteTokens,
) -> Element<'a, Message> {
    row![
        column![
            text(title).size(13).color(t.text_primary),
            text(subtitle).size(12).color(t.text_secondary),
        ]
        .spacing(2),
        horizontal_space(),
        control,
    ]
    .align_y(Alignment::Center)
    .into()
}

fn preset_btn<'a>(
    val: u32,
    selected: bool,
    msg: Message,
    t: PaletteTokens,
) -> Element<'a, Message> {
    button(text(format!("%{val}")).size(12).font(Font::MONOSPACE))
        .padding([6, 10])
        .style(quiet_btn(t, selected))
        .on_press(msg)
        .into()
}

fn kv_line<'a>(k: &'static str, v: &'a str, t: PaletteTokens) -> Element<'a, Message> {
    row![
        text(k).size(13).color(t.text_secondary),
        horizontal_space(),
        text(v).size(13).font(Font::MONOSPACE).color(t.text_primary),
    ]
    .into()
}
