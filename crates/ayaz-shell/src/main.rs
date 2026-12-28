mod icons;
mod state;
mod theme;
mod views;

#[cfg(test)]
mod tests;

use ayaz_core::{ShelfEdge, ThemeMode};
use iced::keyboard::{self, key::Named, Key, Modifiers};
use iced::widget::{button, column, container, horizontal_space, row, text};
use iced::window;
use iced::{Alignment, Element, Length, Subscription, Task, Theme};
use state::{ActiveView, AyazShell, Message, NoticeTone, StartupOptions};
use std::time::Duration;
use theme::AyazPalette;

fn main() -> iced::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "--smoke-test") {
        run_smoke_test();
        return Ok(());
    }

    let opts = parse_cli_options(&args);
    iced::application(title, update, view)
        .subscription(subscription)
        .theme(app_theme)
        .window_size((1280.0, 760.0))
        .run_with(move || (AyazShell::init_with_options(opts), Task::none()))
}

fn parse_cli_options(args: &[String]) -> StartupOptions {
    let mut opts = StartupOptions::default();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--view" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_view = ActiveView::from_cli(val);
                    i += 1;
                }
            }
            "--theme" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_theme = match val.to_ascii_lowercase().as_str() {
                        "dark" => Some(ThemeMode::Dark),
                        "light" => Some(ThemeMode::Light),
                        _ => None,
                    };
                    i += 1;
                }
            }
            "--shelf" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_shelf = match val.to_ascii_lowercase().as_str() {
                        "left" => Some(ShelfEdge::Left),
                        "bottom" => Some(ShelfEdge::Bottom),
                        _ => None,
                    };
                    i += 1;
                }
            }
            "--quick-settings" => {
                opts.open_quick_settings = true;
            }
            "--exit-after-ms" => {
                if let Some(val) = args.get(i + 1) {
                    if let Ok(ms) = val.parse::<u64>() {
                        opts.exit_after_ms = Some(ms.clamp(500, 30_000));
                    }
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    opts
}

fn run_smoke_test() {
    let shell = AyazShell::init_with_options(StartupOptions::default());
    println!("AyazDE-for-Rust duman testi basarili.");
    println!("  OS         : {}", shell.telemetry.os_name);
    println!("  Init       : {}", shell.telemetry.init_system);
    println!("  Apps       : {}", shell.apps.len());
    println!("  Drives     : {}", shell.drives.len());
    println!("  Monitors   : {}", shell.monitors.len());
    println!("  Services   : {}", shell.services.len());
    println!(
        "  System RAM : {} / {} MB",
        shell.telemetry.memory.used_mb, shell.telemetry.memory.total_mb
    );
    println!("  Shell RSS  : {:.1} MB", shell.telemetry.self_rss_mb);
}

fn title(state: &AyazShell) -> String {
    let section = match state.active_view {
        ActiveView::Launcher => "Başlatıcı",
        ActiveView::Files => "Dosyalar",
        ActiveView::Monitor => "Sistem ve Bellek",
        ActiveView::Settings => "Ayarlar",
    };
    format!("AyazDE · {section}")
}

fn update(state: &mut AyazShell, message: Message) -> Task<Message> {
    state.handle(message)
}

fn handle_key_press(key: Key, modifiers: Modifiers) -> Option<Message> {
    if matches!(key, Key::Named(Named::Escape)) {
        return Some(Message::KeyboardEscape);
    }

    if modifiers.alt() && matches!(key, Key::Named(Named::ArrowUp)) {
        return Some(Message::NavigateParent);
    }

    if modifiers.control() {
        if let Key::Character(ref ch) = key {
            return match ch.as_str().to_ascii_lowercase().as_str() {
                "1" => Some(Message::SwitchView(ActiveView::Launcher)),
                "2" => Some(Message::SwitchView(ActiveView::Files)),
                "3" => Some(Message::SwitchView(ActiveView::Monitor)),
                "4" => Some(Message::SwitchView(ActiveView::Settings)),
                "k" => Some(Message::FocusSearch),
                "q" => Some(Message::ToggleQuickSettings),
                "t" => Some(Message::ToggleTheme),
                "r" => Some(Message::RefreshSystem),
                _ => None,
            };
        }
    }

    None
}

fn subscription(state: &AyazShell) -> Subscription<Message> {
    let mut subs = vec![
        iced::time::every(Duration::from_secs(2)).map(|_| Message::Tick),
        keyboard::on_key_press(handle_key_press),
        window::resize_events().map(|(_id, size)| Message::WindowResized(size)),
    ];

    if let Some(ms) = state.exit_after_ms {
        subs.push(iced::time::every(Duration::from_millis(ms)).map(|_| Message::AutoExit));
    }

    Subscription::batch(subs)
}

fn app_theme(state: &AyazShell) -> Theme {
    AyazPalette::iced_theme(state.config.theme)
}

fn v_hairline(palette: AyazPalette) -> Element<'static, Message> {
    container(text(""))
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(theme::hairline_container(palette))
        .into()
}

fn h_hairline(palette: AyazPalette) -> Element<'static, Message> {
    container(text(""))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(theme::hairline_container(palette))
        .into()
}

fn view(state: &AyazShell) -> Element<'_, Message> {
    let palette = AyazPalette::from_mode(state.config.theme);

    let main_body = match state.active_view {
        ActiveView::Launcher => views::launcher::view(state, palette),
        ActiveView::Files => views::files::view(state, palette),
        ActiveView::Monitor => views::monitor::view(state, palette),
        ActiveView::Settings => views::settings::view(state, palette),
    };

    let mut content_col = column![]
        .spacing(16)
        .width(Length::Fill)
        .height(Length::Fill);

    if let Some((tone, notice)) = &state.status_notice {
        let (ico_bytes, ico_color) = match tone {
            NoticeTone::Info => (icons::ICO_CHECK, palette.success),
            NoticeTone::Error => (icons::ICO_ALERT, palette.danger),
        };
        let banner = container(
            row![
                icons::icon(ico_bytes, 16.0, ico_color),
                text(notice).size(13).color(palette.text_primary),
                horizontal_space(),
                button(
                    row![
                        icons::icon(icons::ICO_CLOSE, 14.0, palette.text_secondary),
                        text("Kapat").size(12),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .padding([4, 10])
                .style(theme::subtle_button(palette))
                .on_press(Message::DismissNotice),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .style(theme::card_container(palette));
        content_col = content_col.push(banner);
    }

    content_col = content_col.push(main_body);

    let pad = if state.is_compact_layout() { 16 } else { 24 };
    let workspace_inner = container(content_col)
        .padding(pad)
        .width(Length::Fill)
        .height(Length::Fill);

    let workspace_area: Element<'_, Message> = if state.quick_settings_open {
        row![
            workspace_inner,
            v_hairline(palette),
            views::quick_settings::view(state, palette),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        workspace_inner.into()
    };

    let shelf = views::shelf::view(state, palette);

    let shell_layout: Element<'_, Message> = match state.config.shelf_edge {
        ShelfEdge::Left => row![shelf, v_hairline(palette), workspace_area]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        ShelfEdge::Bottom => column![workspace_area, h_hairline(palette), shelf]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
    };

    container(shell_layout)
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::root_container(palette))
        .into()
}
