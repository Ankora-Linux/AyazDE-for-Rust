mod overlays;
mod panels;
mod win_ai;
mod win_apps;
mod win_files;
mod win_settings;
mod win_store;
mod win_taskmgr;
mod win_terminal;
mod win_welcome;

use ayaz_sys::config::{FaceId, ThemeMode};
use iced::widget::{
    button, column, container, horizontal_space, image, row, stack, svg, text, Space,
};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Font, Length, Shadow};

use crate::assets::{self, AssetStore};
use crate::icons;
use crate::state::{AyazShell, DesktopWindow, Message, WindowId, WindowSnap};
use crate::theme::{
    card_box, desktop_icon_btn, ghost_btn, rgba_hex, widget_card_style, window_frame_style,
    window_header_style, PaletteTokens,
};

pub fn root_view(app: &AyazShell) -> Element<'_, Message> {
    let t = PaletteTokens::for_face_and_theme(app.config.face, app.config.theme);

    let wallpaper_layer = wallpaper_element(&app.assets, app.config.face, app.config.theme, &app.config.wallpaper);

    let mut layers: Vec<Element<'_, Message>> = vec![wallpaper_layer];

    if app.lock_screen_active {
        layers.push(overlays::lock_screen_overlay(app, t));
        if let Some(action) = app.confirm_power {
            layers.push(overlays::power_confirm_overlay(action, t));
        }
        return container(stack(layers))
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
    }

    // Gece ışığı sıcak katman veya parlaklık karartma katmanı
    if app.config.night_light || app.power.brightness_percent < 100 {
        let dim = (100u32.saturating_sub(app.power.brightness_percent) as f32 / 100.0) * 0.55;
        let overlay_color = if app.config.night_light {
            Color::from_rgba(0.95, 0.58, 0.22, (0.14 + dim * 0.5).min(0.42))
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, dim)
        };
        layers.push(
            container(Space::new(Length::Fill, Length::Fill))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(overlay_color)),
                    ..container::Style::default()
                })
                .into(),
        );
    }

    // Masaüstü çalışma alanı (simgeler + saat widget'ı + etkin uygulama penceresi)
    let (top_inset, bottom_inset) = workarea_insets(app.config.face, app.config.panel_position, app.config.taskbar_height);

    let workspace_layer = build_workspace(app, t, top_inset, bottom_inset);
    layers.push(workspace_layer);

    // Yüzlere özel panel ve dock katmanı
    layers.push(panels::chrome_layer(app, t));

    // Dinamik Ada (Klasik 4.7 veya etkinse üst ortada)
    if app.config.dynamic_island_enabled && app.config.face == FaceId::Legacy {
        layers.push(overlays::dynamic_island_layer(app, t));
    }

    // Katmanlı açılır menüler (Başlat, Hızlı Ayarlar, Takvim, AI Mini, Spotlight)
    if app.start_menu_open {
        layers.push(overlays::start_menu_overlay(app, t, top_inset, bottom_inset));
    }
    if app.quick_settings_open {
        layers.push(overlays::quick_settings_overlay(app, t, top_inset, bottom_inset));
    }
    if app.calendar_open {
        layers.push(overlays::calendar_overlay(app, t, top_inset, bottom_inset));
    }
    if app.ai_mini_open {
        layers.push(overlays::ai_mini_overlay(app, t, bottom_inset));
    }
    if app.spotlight_open {
        layers.push(overlays::spotlight_overlay(app, t));
    }
    if let Some(action) = app.confirm_power {
        layers.push(overlays::power_confirm_overlay(action, t));
    }

    container(stack(layers))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn workarea_insets(
    face: FaceId,
    pos: ayaz_sys::config::PanelPosition,
    tb_h: u16,
) -> (f32, f32) {
    let tb = f32::from(tb_h.clamp(36, 60));
    match face {
        FaceId::Arduvaz => match pos {
            ayaz_sys::config::PanelPosition::Top => (tb + 18.0, 12.0),
            ayaz_sys::config::PanelPosition::Bottom => (12.0, tb + 18.0),
        },
        FaceId::Bakir => (12.0, 62.0),
        FaceId::Bostan => (36.0, 76.0),
        FaceId::Civata => (50.0, 12.0),
        FaceId::Legacy => (42.0, tb + 8.0),
    }
}

fn wallpaper_element<'a>(
    assets: &AssetStore,
    face: FaceId,
    theme: ThemeMode,
    wallpaper_name: &str,
) -> Element<'a, Message> {
    if let Some(handle) = assets.wallpaper_handle(wallpaper_name) {
        image(handle.clone())
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::Cover)
            .into()
    } else {
        let bytes = assets::wallpaper_svg_for(face, theme);
        svg(svg::Handle::from_memory(bytes))
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::Cover)
            .into()
    }
}

fn build_workspace<'a>(
    app: &'a AyazShell,
    t: PaletteTokens,
    top_inset: f32,
    bottom_inset: f32,
) -> Element<'a, Message> {
    let desktop_icons = desktop_icons_column(app, t);

    let active_win_el: Element<'a, Message> = if let Some(win) = app.active_desktop_window() {
        window_frame(app, win, t)
    } else {
        Space::new(Length::Fill, Length::Fill).into()
    };

    let show_widget = app.config.desktop_widgets_enabled
        && matches!(app.config.face, FaceId::Arduvaz | FaceId::Legacy)
        && app.active_desktop_window().is_none();

    let right_col: Element<'a, Message> = if show_widget {
        column![desktop_clock_widget(app, t), Space::with_height(Length::Fill)]
            .align_x(Alignment::End)
            .into()
    } else {
        Space::with_width(0.0).into()
    };

    let body: Element<'a, Message> = if let Some(win) = app.active_desktop_window() {
        match win.snap {
            WindowSnap::Full => container(active_win_el)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            WindowSnap::Left => row![
                container(active_win_el)
                    .width(Length::FillPortion(1))
                    .height(Length::Fill),
                Space::new(Length::FillPortion(1), Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
            WindowSnap::Right => row![
                Space::new(Length::FillPortion(1), Length::Fill),
                container(active_win_el)
                    .width(Length::FillPortion(1))
                    .height(Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
            WindowSnap::Center => row![
                desktop_icons,
                Space::with_width(12.0),
                container(active_win_el)
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
            .into(),
        }
    } else {
        row![desktop_icons, horizontal_space(), right_col]
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    };

    container(body)
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(iced::Padding {
            top: top_inset,
            right: 16.0,
            bottom: bottom_inset,
            left: 14.0,
        })
        .into()
}

fn desktop_icons_column<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let mut items: Vec<Element<'a, Message>> = Vec::new();
    if app.live_session {
        items.push(desktop_shortcut_btn(
            assets::svg_raw(assets::SVG_INSTALLER, 34.0),
            "Sistemi Kur",
            Message::OpenWindow(WindowId::Installer),
            t,
        ));
    }
    items.push(desktop_shortcut_btn(
        assets::svg_raw(assets::SVG_FILES, 34.0),
        "Dosyalar",
        Message::OpenWindow(WindowId::Files),
        t,
    ));
    items.push(desktop_shortcut_btn(
        assets::svg_raw(assets::SVG_BRAVE, 34.0),
        "Brave Tarayıcı",
        Message::LaunchExternal("brave-browser".to_string()),
        t,
    ));
    items.push(desktop_shortcut_btn(
        assets::store_icon_widget(&app.assets, 34.0),
        "Mağaza",
        Message::OpenWindow(WindowId::Store),
        t,
    ));
    items.push(desktop_shortcut_btn(
        assets::svg_raw(assets::SVG_TERMINAL, 34.0),
        "Uçbirim",
        Message::OpenWindow(WindowId::Terminal),
        t,
    ));
    items.push(desktop_shortcut_btn(
        assets::svg_raw(assets::SVG_SETTINGS, 34.0),
        "Ayarlar",
        Message::OpenWindow(WindowId::Settings),
        t,
    ));
    for name in app.desktop_shortcuts.iter().take(2) {
        let p = app.xdg.desktop.join(name);
        items.push(
            button(
                column![
                    assets::svg_raw(assets::SVG_FOLDER, 30.0),
                    text(name.clone())
                        .size(10)
                        .color(t.desktop_text)
                        .align_x(Alignment::Center),
                ]
                .spacing(3)
                .align_x(Alignment::Center)
                .width(Length::Fixed(78.0)),
            )
            .padding([5, 4])
            .style(desktop_icon_btn(t))
            .on_press(Message::NavigateDir(p))
            .into(),
        );
    }

    column(items)
        .spacing(8)
        .width(Length::Fixed(98.0))
        .into()
}

fn desktop_shortcut_btn<'a>(
    ico: Element<'a, Message>,
    label: &'static str,
    on_press: Message,
    t: PaletteTokens,
) -> Element<'a, Message> {
    button(
            column![
                ico,
                text(label)
                    .size(11)
                    .color(t.desktop_text)
                    .width(Length::Fill)
                    .align_x(Alignment::Center),
            ]
            .spacing(4)
            .align_x(Alignment::Center)
            .width(Length::Fixed(84.0)),
    )
    .padding([6, 4])
    .style(desktop_icon_btn(t))
    .on_press(on_press)
    .into()
}

fn desktop_clock_widget<'a>(app: &'a AyazShell, t: PaletteTokens) -> Element<'a, Message> {
    let content = column![
        text(&app.clock.time_hm)
            .size(38)
            .font(Font::DEFAULT)
            .color(t.text_primary),
        text(&app.clock.date_full).size(12).color(t.text_secondary),
        Space::with_height(6.0),
        hairline_h(t),
        Space::with_height(4.0),
        row![
            text(format!("{} · {}", app.telemetry.init_system, app.telemetry.os_name))
                .size(11)
                .color(t.text_muted),
        ],
        row![
            text(format!(
                "RAM: {}/{} MB",
                app.telemetry.mem_used_mb, app.telemetry.mem_total_mb
            ))
            .size(11)
            .font(Font::MONOSPACE)
            .color(t.text_secondary),
            horizontal_space(),
            text(format!("RSS: {:.1} MB", app.telemetry.self_rss_mb))
                .size(11)
                .font(Font::MONOSPACE)
                .color(t.accent_text),
        ]
        .width(Length::Fill),
    ]
    .spacing(3)
    .width(Length::Fixed(248.0));

    container(content)
        .padding([14, 16])
        .style(move |_| widget_card_style(t))
        .into()
}

pub fn window_icon<'a>(
    assets: &AssetStore,
    id: WindowId,
    size: f32,
    t: PaletteTokens,
) -> Element<'a, Message> {
    match id {
        WindowId::Welcome | WindowId::Ai | WindowId::Doctor => assets::logo_widget(assets, size),
        WindowId::Files => assets::svg_raw(assets::SVG_FILES, size),
        WindowId::Store => assets::store_icon_widget(assets, size),
        WindowId::Terminal => assets::svg_raw(assets::SVG_TERMINAL, size),
        WindowId::Settings => assets::svg_raw(assets::SVG_SETTINGS, size),
        WindowId::TaskMgr => assets::svg_raw(assets::SVG_TASKMGR, size),
        WindowId::Notepad => assets::svg_raw(assets::SVG_NOTES, size),
        WindowId::Calc => icons::icon(icons::ICO_CALC, size, t.text_primary),
        WindowId::Updater => assets::svg_raw(assets::SVG_UPDATER, size),
        WindowId::Installer => assets::svg_raw(assets::SVG_INSTALLER, size),
        WindowId::Screenshot => assets::svg_raw(assets::SVG_SCREENSHOT, size),
        WindowId::PhoneConnect => assets::svg_raw(assets::SVG_PHONE, size),
        WindowId::WebAppStore => assets::svg_raw(assets::SVG_WEBAPP, size),
        WindowId::GamingHub => assets::svg_raw(assets::SVG_GAMING, size),
        WindowId::Flasher => icons::icon(icons::ICO_USB, size, t.text_primary),
        WindowId::Report => icons::icon(icons::ICO_FLAG, size, t.text_primary),
    }
}

fn window_frame<'a>(
    app: &'a AyazShell,
    win: &DesktopWindow,
    t: PaletteTokens,
) -> Element<'a, Message> {
    let id = win.id;
    let header = container(
        row![
            window_icon(&app.assets, id, 16.0, t),
            text(id.title()).size(13).color(t.text_primary),
            horizontal_space(),
            button(text("Sol").size(10).color(t.text_secondary))
                .padding([3, 6])
                .style(ghost_btn(t, win.snap == WindowSnap::Left))
                .on_press(Message::SnapWindow(id, WindowSnap::Left)),
            button(text("Sağ").size(10).color(t.text_secondary))
                .padding([3, 6])
                .style(ghost_btn(t, win.snap == WindowSnap::Right))
                .on_press(Message::SnapWindow(id, WindowSnap::Right)),
            button(icons::icon(icons::ICO_MINIMIZE, 12.0, t.text_primary))
                .padding([5, 7])
                .style(ghost_btn(t, false))
                .on_press(Message::MinimizeWindow(id)),
            button(icons::icon(icons::ICO_MAXIMIZE, 11.0, t.text_primary))
                .padding([5, 7])
                .style(ghost_btn(t, win.maximized))
                .on_press(Message::ToggleMaximize(id)),
            button(icons::icon(icons::ICO_CLOSE, 12.0, t.text_primary))
                .padding([5, 7])
                .style(move |_theme, status| button::Style {
                    background: Some(Background::Color(match status {
                        button::Status::Hovered | button::Status::Pressed => {
                            rgba_hex(0xdc, 0x26, 0x26, 0.88)
                        }
                        _ => Color::TRANSPARENT,
                    })),
                    text_color: if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                        Color::WHITE
                    } else {
                        t.text_primary
                    },
                    border: Border {
                        color: Color::TRANSPARENT,
                        width: 0.0,
                        radius: 6.0.into(),
                    },
                    shadow: Shadow::default(),
                })
                .on_press(Message::CloseWindow(id)),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .height(Length::Fixed(36.0))
    .padding([0, 10])
    .style(move |_| window_header_style(t));

    let inner: Element<'a, Message> = match id {
        WindowId::Welcome => win_welcome::view(app, t),
        WindowId::Files => win_files::view(app, t),
        WindowId::Store => win_store::view(app, t),
        WindowId::Terminal => win_terminal::view(app, t),
        WindowId::Ai => win_ai::view(app, t),
        WindowId::Settings => win_settings::view(app, t),
        WindowId::TaskMgr => win_taskmgr::view(app, t),
        _ => win_apps::view(app, id, t),
    };

    let (w, h) = match (win.snap, id) {
        (WindowSnap::Full | WindowSnap::Left | WindowSnap::Right, _) => (Length::Fill, Length::Fill),
        (WindowSnap::Center, WindowId::Calc) => (Length::Fixed(380.0), Length::Fixed(500.0)),
        (WindowSnap::Center, WindowId::Welcome) => (Length::Fixed(800.0), Length::Fixed(560.0)),
        (WindowSnap::Center, WindowId::Notepad) => (Length::Fixed(760.0), Length::Fixed(520.0)),
        (WindowSnap::Center, _) => (Length::Fill, Length::Fill),
    };

    let status_bar = container(
        row![
            text(&app.status_line).size(11).color(t.text_secondary),
            horizontal_space(),
            text(format!("RSS {:.1} MB", app.telemetry.self_rss_mb))
                .size(10)
                .font(Font::MONOSPACE)
                .color(t.text_secondary),
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .width(Length::Fill)
    .height(Length::Fixed(24.0))
    .padding([0, 12])
    .align_y(Alignment::Center)
    .style(move |_| container::Style {
        background: Some(Background::Color(t.surface)),
        ..container::Style::default()
    });

    container(
        column![
            header,
            hairline_h(t),
            container(inner)
                .width(Length::Fill)
                .height(Length::Fill),
            hairline_h(t),
            status_bar,
        ]
        .width(Length::Fill)
        .height(Length::Fill),
    )
    .width(w)
    .height(h)
    .max_width(if matches!(win.snap, WindowSnap::Center) { 1120.0 } else { f32::INFINITY })
    .max_height(if matches!(win.snap, WindowSnap::Center) { 620.0 } else { f32::INFINITY })
    .style(move |_| window_frame_style(t))
    .into()
}

pub fn section_card<'a>(
    title: &'static str,
    body: Element<'a, Message>,
    t: PaletteTokens,
) -> Element<'a, Message> {
    container(
        column![text(title).size(13).color(t.text_primary), body]
            .spacing(10)
            .width(Length::Fill),
    )
    .width(Length::Fill)
    .padding(14)
    .style(move |_| card_box(t))
    .into()
}

pub fn hairline_h<'a>(t: PaletteTokens) -> Element<'a, Message> {
    container(Space::new(Length::Fill, Length::Fixed(1.0)))
        .width(Length::Fill)
        .height(Length::Fixed(1.0))
        .style(move |_| container::Style {
            background: Some(Background::Color(if t.is_hard_border {
                rgba_hex(0x14, 0x17, 0x1f, 0.22)
            } else {
                t.border
            })),
            ..container::Style::default()
        })
        .into()
}

pub fn hairline_v<'a>(t: PaletteTokens) -> Element<'a, Message> {
    container(Space::new(Length::Fixed(1.0), Length::Fill))
        .width(Length::Fixed(1.0))
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(if t.is_hard_border {
                rgba_hex(0x14, 0x17, 0x1f, 0.22)
            } else {
                t.border
            })),
            ..container::Style::default()
        })
        .into()
}
