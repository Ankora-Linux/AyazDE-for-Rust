mod doctor;
mod files;
mod launcher;
mod monitor;
mod settings;
mod shelf;
mod store;
mod terminal;

use ayaz_sys::config::ShelfPosition;
use iced::widget::{button, column, container, horizontal_space, row, scrollable, text};
use iced::{Alignment, Element, Font, Length};

use crate::icons::{self, ICO_POWER, ICO_SLIDERS, ICO_SUN};
use crate::state::{ActiveView, AyazShell, Message};
use crate::theme::{card_box, panel_box, quiet_btn, root_bg, PaletteTokens};

pub fn root_view(app: &AyazShell) -> Element<'_, Message> {
    let t = PaletteTokens::for_mode(app.config.theme);

    let header = top_bar(app, t);
    let body_content: Element<'_, Message> = match app.active_view {
        ActiveView::Launcher => launcher::view(app, t),
        ActiveView::Files => files::view(app, t),
        ActiveView::Settings => settings::view(app, t),
        ActiveView::Monitor => monitor::view(app, t),
        ActiveView::Store => store::view(app, t),
        ActiveView::Terminal => terminal::view(app, t),
        ActiveView::Doctor => doctor::view(app, t),
    };

    let main_pane = column![
        header,
        hairline_h(t),
        scrollable(
            container(body_content)
                .width(Length::Fill)
                .padding([20, 24])
        )
        .width(Length::Fill)
        .height(Length::Fill),
        hairline_h(t),
        status_bar(app, t),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    let center_area: Element<'_, Message> = if app.quick_settings_open {
        row![main_pane, hairline_v(t), quick_settings_panel(app, t)]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    } else {
        main_pane.into()
    };

    let composed: Element<'_, Message> = match app.config.shelf_position {
        ShelfPosition::Left => row![shelf::vertical(app, t), hairline_v(t), center_area]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        ShelfPosition::Bottom => column![center_area, hairline_h(t), shelf::horizontal(app, t)]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    };

    container(composed)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_theme| root_bg(t))
        .into()
}

fn top_bar(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let title = text(app.active_view.label())
        .size(18)
        .color(t.text_primary);
    let mode_tag = text(format!(
        "Debian 13 · {} · {:.1} MB RSS",
        app.telemetry.init_system, app.telemetry.self_rss_mb
    ))
    .size(12)
    .font(Font::MONOSPACE)
    .color(t.text_muted);

    let theme_btn = button(
        row![
            icons::icon(ICO_SUN, 16.0, t.text_secondary),
            text(match app.config.theme {
                ayaz_sys::config::ThemeMode::Dark => "Acik",
                ayaz_sys::config::ThemeMode::Light => "Koyu",
            })
            .size(12)
            .color(t.text_primary),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([6, 12])
    .style(quiet_btn(t, false))
    .on_press(Message::ToggleTheme);

    let qs_btn = button(
        row![
            icons::icon(ICO_SLIDERS, 16.0, t.text_secondary),
            text("Hizli ayarlar").size(12).color(t.text_primary),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding([6, 12])
    .style(quiet_btn(t, app.quick_settings_open))
    .on_press(Message::ToggleQuickSettings);

    container(
        row![title, mode_tag, horizontal_space(), theme_btn, qs_btn]
            .spacing(12)
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([12, 24])
    .style(move |_theme| panel_box(t))
    .into()
}

fn quick_settings_panel(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    use ayaz_sys::systemd::PowerAction;

    let content = column![
        row![
            text("Hizli ayarlar").size(15).color(t.text_primary),
            horizontal_space(),
            button(text("Kapat").size(12))
                .padding([4, 8])
                .style(quiet_btn(t, false))
                .on_press(Message::CloseOverlays),
        ]
        .align_y(Alignment::Center),
        hairline_h(t),
        button(text(match app.config.theme {
            ayaz_sys::config::ThemeMode::Dark => "Acik temaya gec",
            ayaz_sys::config::ThemeMode::Light => "Koyu temaya gec",
        })
        .size(13))
        .width(Length::Fill)
        .padding([8, 12])
        .style(quiet_btn(t, false))
        .on_press(Message::ToggleTheme),
        button(text(match app.config.shelf_position {
            ShelfPosition::Left => "Alt yatay cubuga gec",
            ShelfPosition::Bottom => "Sol dikey rafa gec",
        })
        .size(13))
        .width(Length::Fill)
        .padding([8, 12])
        .style(quiet_btn(t, false))
        .on_press(Message::ToggleShelfPosition),
        button(text(if app.config.night_light {
            "Gece isigini kapat"
        } else {
            "Gece isigini ac"
        })
        .size(13))
        .width(Length::Fill)
        .padding([8, 12])
        .style(quiet_btn(t, app.config.night_light))
        .on_press(Message::ToggleNightLight),
        button(text(if app.audio.muted {
            "Sesi ac"
        } else {
            "Sesi kapat"
        })
        .size(13))
        .width(Length::Fill)
        .padding([8, 12])
        .style(quiet_btn(t, app.audio.muted))
        .on_press(Message::ToggleMute),
        button(text("Bellek temizle").size(13))
            .width(Length::Fill)
            .padding([8, 12])
            .style(quiet_btn(t, false))
            .on_press(Message::TrimHeap),
        hairline_h(t),
        text("Oturum ve guc").size(12).color(t.text_muted),
        row![
            button(text("Kilitle").size(12))
                .width(Length::Fill)
                .padding([8, 8])
                .style(quiet_btn(t, false))
                .on_press(Message::PowerTrigger(PowerAction::Lock)),
            button(text("Cikis").size(12))
                .width(Length::Fill)
                .padding([8, 8])
                .style(quiet_btn(t, false))
                .on_press(Message::PowerTrigger(PowerAction::Logout)),
        ]
        .spacing(8),
        row![
            button(text("Uyku").size(12))
                .width(Length::Fill)
                .padding([8, 8])
                .style(quiet_btn(t, false))
                .on_press(Message::PowerTrigger(PowerAction::Suspend)),
            button(text("Yeniden").size(12))
                .width(Length::Fill)
                .padding([8, 8])
                .style(quiet_btn(t, false))
                .on_press(Message::PowerTrigger(PowerAction::Reboot)),
        ]
        .spacing(8),
        button(
            row![
                icons::icon(ICO_POWER, 14.0, t.danger),
                text("Sistemi kapat").size(12).color(t.danger),
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(quiet_btn(t, false))
        .on_press(Message::PowerTrigger(PowerAction::Poweroff)),
    ]
    .spacing(12)
    .padding(16)
    .width(Length::Fixed(264.0));

    container(content)
        .height(Length::Fill)
        .style(move |_theme| panel_box(t))
        .into()
}

fn status_bar(app: &AyazShell, t: PaletteTokens) -> Element<'_, Message> {
    let left = text(&app.status_line).size(12).color(t.text_secondary);
    let ram = text(format!(
        "Sistem RAM: {}/{} MB",
        app.telemetry.mem_used_mb, app.telemetry.mem_total_mb
    ))
    .size(12)
    .font(Font::MONOSPACE)
    .color(t.text_muted);

    container(
        row![left, horizontal_space(), ram]
            .spacing(12)
            .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([6, 24])
    .style(move |_theme| panel_box(t))
    .into()
}

pub fn section_card<'a>(
    title: &'static str,
    body: Element<'a, Message>,
    t: PaletteTokens,
) -> Element<'a, Message> {
    container(
        column![text(title).size(14).color(t.text_primary), body]
            .spacing(12)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(20)
    .style(move |_theme| card_box(t))
    .into()
}

pub fn hairline_h<'a>(t: PaletteTokens) -> Element<'a, Message> {
    container(horizontal_space())
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(t.border)),
            ..iced::widget::container::Style::default()
        })
        .into()
}

pub fn hairline_v<'a>(t: PaletteTokens) -> Element<'a, Message> {
    container(horizontal_space())
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(move |_theme| iced::widget::container::Style {
            background: Some(iced::Background::Color(t.border)),
            ..iced::widget::container::Style::default()
        })
        .into()
}
