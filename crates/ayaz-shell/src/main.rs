mod assets;
mod icons;
mod state;
mod theme;
mod views;

#[cfg(test)]
mod tests;

use ayaz_core::{FaceId, ShelfEdge, ThemePreset};
use iced::keyboard::{self, key::Named, Key, Modifiers};
use iced::widget::{button, column, container, horizontal_space, row, stack, text};
use iced::window;
use iced::{Alignment, Element, Length, Padding, Subscription, Task, Theme};
use state::{ActiveOverlay, AyazShell, Message, NoticeTone, SettingsPane, StartupOptions, WindowId};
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
            "--face" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_face = FaceId::from_cli(val);
                    i += 1;
                }
            }
            "--theme" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_theme = ThemePreset::from_cli(val);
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
            "--open" | "--view" => {
                if let Some(val) = args.get(i + 1) {
                    if val.eq_ignore_ascii_case("launcher") {
                        opts.initial_overlay = Some(ActiveOverlay::StartMenu);
                    } else {
                        opts.initial_window = WindowId::from_cli(val);
                    }
                    i += 1;
                }
            }
            "--settings-pane" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_settings_pane = SettingsPane::from_cli(val);
                    i += 1;
                }
            }
            "--overlay" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_overlay = ActiveOverlay::from_cli(val);
                    i += 1;
                }
            }
            "--quick-settings" => {
                opts.initial_overlay = Some(ActiveOverlay::QuickSettings);
            }
            "--lock" => {
                opts.initial_lock = true;
            }
            "--dynamic-island" => {
                opts.initial_dynamic_island = Some(true);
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
    println!("  Face       : {}", shell.config.face.label());
    println!("  Theme      : {}", shell.config.theme_preset.label());
    println!("  Apps       : {}", shell.apps.len());
    println!("  Store      : {}", shell.store_items.len());
    println!("  Drives     : {}", shell.drives.len());
    println!("  Monitors   : {}", shell.monitors.len());
    println!("  Services   : {}", shell.services.len());
    println!("  Processes  : {}", shell.processes.len());
    println!(
        "  System RAM : {} / {} MB",
        shell.telemetry.memory.used_mb, shell.telemetry.memory.total_mb
    );
    println!("  Shell RSS  : {:.1} MB", shell.telemetry.self_rss_mb);
}

fn title(state: &AyazShell) -> String {
    match state.focused_window_id() {
        Some(win) => format!("AyazDE · {}", win.title()),
        None => format!("AyazDE · {}", state.config.face.label()),
    }
}

fn update(state: &mut AyazShell, message: Message) -> Task<Message> {
    state.handle(message)
}

fn handle_key_press(key: Key, modifiers: Modifiers) -> Option<Message> {
    if matches!(key, Key::Named(Named::Escape)) {
        return Some(Message::KeyboardEscape);
    }

    if matches!(key, Key::Named(Named::Space)) && modifiers.control() {
        return Some(Message::ToggleOverlay(ActiveOverlay::StartMenu));
    }

    if matches!(key, Key::Named(Named::Space)) && modifiers.alt() {
        return Some(Message::ToggleOverlay(ActiveOverlay::CommandPalette));
    }

    if matches!(key, Key::Named(Named::Tab)) && modifiers.alt() {
        return Some(Message::ToggleOverlay(ActiveOverlay::WindowSwitcher));
    }

    if modifiers.alt() && matches!(key, Key::Named(Named::ArrowUp)) {
        return Some(Message::NavigateParent);
    }

    if modifiers.control() {
        if let Key::Character(ref ch) = key {
            return match ch.as_str().to_ascii_lowercase().as_str() {
                "1" => Some(Message::SwitchWorkspace(1)),
                "2" => Some(Message::SwitchWorkspace(2)),
                "3" => Some(Message::SwitchWorkspace(3)),
                "4" => Some(Message::SwitchWorkspace(4)),
                "k" => Some(Message::ToggleOverlay(ActiveOverlay::CommandPalette)),
                "q" => Some(Message::ToggleOverlay(ActiveOverlay::QuickSettings)),
                "t" => Some(Message::ToggleTheme),
                "l" => Some(Message::LockSession),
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
    AyazPalette::iced_theme(state.config.theme_preset)
}

fn view(state: &AyazShell) -> Element<'_, Message> {
    let palette = AyazPalette::from_preset(state.config.theme_preset);
    let mut layers: Vec<Element<'_, Message>> = Vec::new();

    // 1. Desktop wallpaper + icons + 3 widgets + AI bubble
    layers.push(views::desktop::view(state, palette));

    // 2. Floating multi-window stack
    for win_el in views::window_frame::render_windows(state, palette) {
        layers.push(win_el);
    }

    // 3. Active Face chrome (Kıyı / Arduvaz / Bakır / Bostan / Cıvata / Klasik) + Dynamic Island
    layers.push(views::chrome::view(state, palette));

    // 4. Active Overlay popover (Start / QS / Notifs / Calendar / Command / Switcher / Snap / Context)
    if let Some(ov) = views::overlays::view(state, palette) {
        layers.push(ov);
    }

    // 5. Status toast banner
    if let Some((tone, notice)) = &state.status_notice {
        let (ico_bytes, ico_color) = match tone {
            NoticeTone::Info => (icons::ICO_CHECK, palette.success),
            NoticeTone::Error => (icons::ICO_ALERT, palette.danger),
        };
        let toast = container(
            row![
                icons::icon(ico_bytes, 15.0, ico_color),
                text(notice).size(12).color(palette.text_primary),
                horizontal_space().width(Length::Fixed(8.0)),
                button(icons::icon(icons::ICO_CLOSE, 13.0, palette.text_secondary))
                    .padding(3)
                    .style(theme::ghost_button(palette))
                    .on_press(Message::DismissNotice),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .padding([8, 12])
        .style(theme::flyout_card(palette, state.is_civata(), 10.0));

        layers.push(
            column![
                container(toast)
                    .width(Length::Fill)
                    .center_x(Length::Fill)
                    .padding(Padding {
                        top: 44.0,
                        right: 16.0,
                        bottom: 0.0,
                        left: 16.0,
                    }),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        );
    }

    // 6. Optional night light tint
    if state.config.night_light {
        layers.push(
            container(text(""))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(theme::night_light_tint())
                .into(),
        );
    }

    // 7. Lock screen
    if state.locked {
        layers.push(views::overlays::lock_screen_view(state, palette));
    }

    container(stack(layers))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(theme::root_container(palette))
        .into()
}
