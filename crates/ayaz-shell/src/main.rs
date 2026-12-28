mod state;
mod theme;
mod views;

use ayaz_core::ShelfEdge;
use iced::widget::{button, column, container, horizontal_space, row, text};
use iced::{Element, Length, Subscription, Task, Theme};
use state::{ActiveView, AyazShell, Message};
use std::time::Duration;
use theme::AyazPalette;

fn main() -> iced::Result {
    if std::env::args().any(|a| a == "--smoke-test") {
        run_smoke_test();
        return Ok(());
    }

    iced::application(title, update, view)
        .subscription(subscription)
        .theme(app_theme)
        .window_size((1280.0, 760.0))
        .run_with(|| (AyazShell::init(), Task::none()))
}

fn run_smoke_test() {
    let shell = AyazShell::init();
    let self_rss = read_self_rss_kb()
        .map(|kb| format!("{:.1} MB", kb as f64 / 1024.0))
        .unwrap_or_else(|| "n/a".to_string());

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
    println!("  Shell RSS  : {self_rss}");
}

fn read_self_rss_kb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest.split_whitespace().next()?.parse::<u64>().ok();
        }
    }
    None
}

fn title(state: &AyazShell) -> String {
    let section = match state.active_view {
        ActiveView::Launcher => "Başlatıcı",
        ActiveView::Files => "Dosyalar",
        ActiveView::Monitor => "Sistem ve RAM",
        ActiveView::Settings => "Ayarlar",
    };
    format!("AyazDE · {section}")
}

fn update(state: &mut AyazShell, message: Message) -> Task<Message> {
    state.handle(message);
    Task::none()
}

fn subscription(_state: &AyazShell) -> Subscription<Message> {
    iced::time::every(Duration::from_secs(2)).map(|_| Message::Tick)
}

fn app_theme(state: &AyazShell) -> Theme {
    AyazPalette::iced_theme(state.config.theme)
}

fn view(state: &AyazShell) -> Element<'_, Message> {
    let palette = AyazPalette::from_mode(state.config.theme);

    let main_body = match state.active_view {
        ActiveView::Launcher => views::launcher::view(state, palette),
        ActiveView::Files => views::files::view(state, palette),
        ActiveView::Monitor => views::monitor::view(state, palette),
        ActiveView::Settings => views::settings::view(state, palette),
    };

    let mut content_col = column![].spacing(12).width(Length::Fill).height(Length::Fill);

    if let Some(notice) = &state.status_notice {
        let banner = container(
            row![
                text(notice).size(13).color(palette.text_primary),
                horizontal_space(),
                button(text("Kapat").size(12))
                    .padding([4, 10])
                    .style(theme::subtle_button(palette))
                    .on_press(Message::DismissNotice),
            ]
            .align_y(iced::Alignment::Center),
        )
        .padding([8, 12])
        .width(Length::Fill)
        .style(theme::card_container(palette));
        content_col = content_col.push(banner);
    }

    content_col = content_col.push(main_body);

    let workspace_area: Element<'_, Message> = if state.quick_settings_open {
        row![
            container(content_col)
                .padding(20)
                .width(Length::Fill)
                .height(Length::Fill),
            views::quick_settings::view(state, palette),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    } else {
        container(content_col)
            .padding(20)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };

    let shelf = views::shelf::view(state, palette);

    let shell_layout: Element<'_, Message> = match state.config.shelf_edge {
        ShelfEdge::Left => row![shelf, workspace_area]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        ShelfEdge::Bottom => column![workspace_area, shelf]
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
