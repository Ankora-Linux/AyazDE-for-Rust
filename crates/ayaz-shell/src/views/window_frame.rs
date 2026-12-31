use crate::assets;
use crate::icons;
use crate::state::{ActiveOverlay, AppWindow, AyazShell, Message, SnapZone, WindowId};
use crate::theme::{self, AyazPalette};
use ayaz_core::{FaceId, ShelfEdge};
use iced::widget::{button, container, horizontal_space, mouse_area, opaque, row, text, column};
use iced::{Alignment, Element, Length, Padding};

pub fn render_windows<'a>(
    state: &'a AyazShell,
    palette: AyazPalette,
) -> Vec<Element<'a, Message>> {
    let visible = state.visible_windows();
    let focused_id = visible.last().map(|w| w.id);
    visible
        .into_iter()
        .map(|win| window_layer(state, win, palette, focused_id == Some(win.id)))
        .collect()
}

fn workarea_padding(state: &AyazShell, maximized: bool) -> Padding {
    let left_base = if state.config.face == FaceId::Kiyi && state.config.shelf_edge == ShelfEdge::Left
    {
        56.0
    } else {
        0.0
    };
    let top_base = match state.config.face {
        FaceId::Bostan => 32.0,
        FaceId::Civata => 36.0,
        _ => 0.0,
    };
    let bottom_base = match state.config.face {
        FaceId::Kiyi if state.config.shelf_edge == ShelfEdge::Bottom => 52.0,
        FaceId::Arduvaz | FaceId::Bakir => 60.0,
        FaceId::Bostan => 68.0,
        FaceId::Legacy => 44.0,
        _ => 0.0,
    };
    let margin = if maximized { 0.0 } else { 18.0 };
    Padding {
        top: top_base + margin,
        right: margin,
        bottom: bottom_base + margin,
        left: left_base + margin,
    }
}

fn window_layer<'a>(
    state: &'a AyazShell,
    win: &'a AppWindow,
    palette: AyazPalette,
    focused: bool,
) -> Element<'a, Message> {
    let is_civata = state.is_civata();
    let maximized = win.snap == SnapZone::Maximized;
    let body = super::windows::render_window_body(state, win.id, palette);

    let icon_el: Element<'a, Message> = match win.id {
        WindowId::Store => assets::store_img(&state.store_icon_handle, 16.0).into(),
        WindowId::Ai | WindowId::Welcome => assets::logo_img(&state.logo_handle, 16.0).into(),
        other => match other.icon_bytes() {
            Some(bytes) => assets::app_svg(bytes, 16.0).into(),
            None => assets::app_svg(assets::SVG_APPS, 16.0).into(),
        },
    };

    let titlebar = container(
        row![
            icon_el,
            text(win.title).size(12).color(palette.text_primary),
            horizontal_space(),
            button(icons::icon(icons::ICO_SNAP, 13.0, palette.text_secondary))
                .padding([4, 7])
                .style(theme::ghost_button(palette))
                .on_press(Message::ToggleOverlay(ActiveOverlay::SnapMenu(win.id))),
            button(icons::icon(
                icons::ICO_MINIMIZE,
                13.0,
                palette.text_secondary
            ))
            .padding([4, 7])
            .style(theme::ghost_button(palette))
            .on_press(Message::MinimizeWindow(win.id)),
            button(icons::icon(
                icons::ICO_MAXIMIZE,
                12.0,
                palette.text_secondary
            ))
            .padding([4, 7])
            .style(theme::ghost_button(palette))
            .on_press(Message::ToggleMaximizeWindow(win.id)),
            button(icons::icon(icons::ICO_CLOSE, 13.0, palette.text_primary))
                .padding([4, 7])
                .style(theme::danger_button(palette))
                .on_press(Message::CloseWindow(win.id)),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .padding([0, 10]),
    )
    .width(Length::Fill)
    .height(Length::Fixed(34.0))
    .style(theme::window_titlebar(palette, is_civata, maximized));

    let pad = workarea_padding(state, maximized);
    let has_widgets = state.config.show_clock_widget
        || state.config.show_weather_widget
        || state.config.show_memory_widget;
    let center_pad = if state.window_width >= 1180.0 {
        let left_icons = if state.config.face == FaceId::Kiyi
            && state.config.shelf_edge == ShelfEdge::Left
        {
            168.0
        } else {
            112.0
        };
        let right_widgets = if has_widgets { 258.0 } else { 18.0 };
        Padding {
            top: pad.top,
            right: right_widgets,
            bottom: pad.bottom,
            left: left_icons,
        }
    } else {
        pad
    };

    let win_w: Length = match win.snap {
        SnapZone::Maximized | SnapZone::LeftHalf | SnapZone::RightHalf => Length::Fill,
        SnapZone::Center => {
            let avail_w = (state.window_width - center_pad.left - center_pad.right).max(320.0);
            let preferred: f32 = match win.id {
                WindowId::Calculator => 340.0,
                WindowId::Welcome => 820.0,
                WindowId::Settings => 848.0,
                WindowId::Files => 836.0,
                WindowId::TaskMgr => 860.0,
                WindowId::Store => 840.0,
                _ => 760.0,
            };
            Length::Fixed(preferred.min(avail_w))
        }
    };

    let win_h: Length = match win.snap {
        SnapZone::Maximized | SnapZone::LeftHalf | SnapZone::RightHalf => Length::Fill,
        SnapZone::Center => {
            let preferred: f32 = match win.id {
                WindowId::Calculator => 440.0,
                WindowId::Welcome => 560.0,
                WindowId::Settings => 600.0,
                WindowId::Files => 540.0,
                WindowId::TaskMgr => 560.0,
                _ => 520.0,
            };
            Length::Fixed(preferred.min((state.window_height - 100.0).max(300.0)))
        }
    };

    let frame = opaque(
        mouse_area(
            container(
                column![
                    titlebar,
                    container(text(""))
                        .width(Length::Fill)
                        .height(Length::Fixed(1.0))
                        .style(theme::hairline_container(palette)),
                    container(body)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .clip(true),
                ]
                .width(Length::Fill)
                .height(Length::Fill),
            )
            .width(win_w)
            .height(win_h)
            .style(theme::window_frame(palette, is_civata, focused, maximized)),
        )
        .on_press(Message::FocusWindow(win.id)),
    );

    match win.snap {
        SnapZone::Maximized => container(frame)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(pad)
            .into(),
        SnapZone::LeftHalf => container(
            row![
                container(frame).width(Length::FillPortion(1)).height(Length::Fill),
                horizontal_space().width(Length::FillPortion(1)),
            ]
            .spacing(8)
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(pad)
        .into(),
        SnapZone::RightHalf => container(
            row![
                horizontal_space().width(Length::FillPortion(1)),
                container(frame).width(Length::FillPortion(1)).height(Length::Fill),
            ]
            .spacing(8)
            .width(Length::Fill)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(pad)
        .into(),
        SnapZone::Center => container(frame)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(center_pad)
            .into(),
    }
}
