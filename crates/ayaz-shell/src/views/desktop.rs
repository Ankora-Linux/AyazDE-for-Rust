use crate::assets;
use crate::icons;
use crate::state::{ActiveOverlay, AyazShell, Message};
use crate::theme::{self, AyazPalette};
use ayaz_core::FaceId;
use iced::widget::{
    button, column, container, horizontal_space, image, mouse_area, progress_bar, row, text,
    text_input, vertical_space,
};
use iced::{Alignment, ContentFit, Element, Font, Length, Padding};

pub fn view(state: &AyazShell, palette: AyazPalette) -> Element<'_, Message> {
    let is_civata = state.is_civata();
    let left_pad = if state.config.face == FaceId::Kiyi
        && state.config.shelf_edge == ayaz_core::ShelfEdge::Left
    {
        72.0
    } else {
        16.0
    };
    let top_pad = match state.config.face {
        FaceId::Bostan => 48.0,
        FaceId::Civata => 48.0,
        _ => 18.0,
    };
    let bottom_pad = match state.config.face {
        FaceId::Kiyi if state.config.shelf_edge == ayaz_core::ShelfEdge::Bottom => 64.0,
        FaceId::Arduvaz | FaceId::Bakir => 70.0,
        FaceId::Bostan => 76.0,
        FaceId::Legacy => 56.0,
        _ => 20.0,
    };

    // Left column desktop icons matching screenshot 21-43-25 / 22-49-19
    let desktop_icons: [(&'static str, &'static str, Element<'_, Message>); 4] = [
        ("trash", "Çöp Kutusu", assets::app_svg(assets::SVG_TRASH, 38.0).into()),
        ("files", "Dosyalar", assets::app_svg(assets::SVG_FILES, 38.0).into()),
        (
            "brave",
            "Brave Web Tarayıcı",
            assets::app_svg(assets::SVG_BRAVE, 38.0).into(),
        ),
        (
            "store",
            "Yazılım Mağazası",
            assets::store_img(&state.store_icon_handle, 38.0).into(),
        ),
    ];

    let show_widgets = state.visible_windows().is_empty();
    let mut icons_col = column![].spacing(10).width(Length::Fixed(92.0));
    if show_widgets {
        for (id, label, icon_el) in desktop_icons {
            let selected = state.selected_desktop_icon == Some(id);
            let btn = button(
                column![
                    icon_el,
                    text(label)
                        .size(11)
                        .align_x(iced::alignment::Horizontal::Center)
                        .color(palette.text_primary),
                ]
                .spacing(6)
                .align_x(Alignment::Center)
                .width(Length::Fill),
            )
            .width(Length::Fixed(86.0))
            .padding([8, 4])
            .style(theme::desktop_icon_button(palette, selected))
            .on_press(Message::SelectDesktopIcon(id));
            icons_col = icons_col.push(btn);
        }
    }

    // Right column desktop widgets matching screenshot 21-42-40 / 22-49-19 (236px width)
    let mut widgets_col = column![]
        .spacing(12)
        .width(Length::Fixed(236.0))
        .align_x(Alignment::End);

    if show_widgets && state.config.show_clock_widget {
        let clock_card = container(
            column![
                text(&state.clock_time)
                    .size(44)
                    .font(Font::DEFAULT)
                    .color(palette.text_primary),
                text(&state.clock_date_long)
                    .size(12)
                    .color(palette.text_secondary),
            ]
            .spacing(4),
        )
        .width(Length::Fixed(236.0))
        .padding([14, 16])
        .style(theme::desktop_widget_card(palette, is_civata));
        widgets_col = widgets_col.push(clock_card);
    }

    if show_widgets && state.config.show_weather_widget {
        let mut wx_col = column![
            row![
                text("--°").size(40).color(palette.text_primary),
                horizontal_space(),
                icons::icon(icons::ICO_CLOUD, 28.0, palette.text_secondary),
            ]
            .align_y(Alignment::Center),
            text(&state.config.weather_city)
                .size(13)
                .color(palette.text_primary),
            text("Çevrimdışı (yerel mod)")
                .size(11)
                .color(palette.text_muted),
            text("En yüksek -  En düşük -  Rüzgâr -")
                .size(10)
                .color(palette.text_secondary),
            container(text(""))
                .width(Length::Fill)
                .height(Length::Fixed(1.0))
                .style(theme::hairline_container(palette)),
            row![
                button(text("Şehir değiştir").size(11).color(palette.text_secondary))
                    .padding([2, 4])
                    .style(theme::ghost_button(palette))
                    .on_press(Message::ToggleWeatherEdit),
                horizontal_space(),
                button(icons::icon(icons::ICO_REFRESH, 13.0, palette.text_secondary))
                    .padding(4)
                    .style(theme::ghost_button(palette))
                    .on_press(Message::RefreshSystem),
            ]
            .align_y(Alignment::Center),
        ]
        .spacing(6);

        if state.weather_edit_open {
            wx_col = wx_col.push(
                row![
                    text_input("Şehir adı", &state.weather_city_draft)
                        .on_input(Message::WeatherCityDraftChanged)
                        .on_submit(Message::ApplyWeatherCity)
                        .padding([6, 8])
                        .size(12)
                        .style(theme::search_input(palette)),
                    button(text("Uygula").size(11))
                        .padding([6, 8])
                        .style(theme::primary_button(palette))
                        .on_press(Message::ApplyWeatherCity),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            );
        }

        let weather_card = container(wx_col)
            .width(Length::Fixed(236.0))
            .padding([14, 16])
            .style(theme::desktop_widget_card(palette, is_civata));
        widgets_col = widgets_col.push(weather_card);
    }

    if show_widgets && state.config.show_memory_widget {
        let used_pct = state.telemetry.memory.used_percent();
        let bar_color = if used_pct >= 85.0 {
            palette.danger
        } else if used_pct >= 65.0 {
            palette.warning
        } else {
            palette.accent
        };

        let mem_card = container(
            column![
                text("Bellek").size(11).color(palette.text_muted),
                progress_bar(0.0..=100.0, used_pct)
                    .height(Length::Fixed(6.0))
                    .style(theme::metric_bar(palette, bar_color)),
                row![
                    text(format!(
                        "{:.1} / {:.1} GB",
                        state.telemetry.memory.used_gb(),
                        state.telemetry.memory.total_gb()
                    ))
                    .size(11)
                    .font(Font::MONOSPACE)
                    .color(palette.text_secondary),
                    horizontal_space(),
                    text(format!("{} çekirdek", state.telemetry.cpu_cores))
                        .size(11)
                        .color(palette.text_secondary),
                ]
                .align_y(Alignment::Center),
                text(format!("Açık: {}", state.telemetry.uptime_formatted()))
                    .size(11)
                    .color(palette.text_muted),
            ]
            .spacing(8),
        )
        .width(Length::Fixed(236.0))
        .padding([14, 16])
        .style(theme::desktop_widget_card(palette, is_civata));
        widgets_col = widgets_col.push(mem_card);
    }

    let show_ai_bubble = state.config.face != FaceId::Kiyi;
    let mut right_col = column![widgets_col, vertical_space()].align_x(Alignment::End);
    if show_ai_bubble {
        let ai_btn = button(
            row![
                assets::logo_img(&state.logo_handle, 16.0),
                text("Ankora AI").size(12),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([6, 12])
        .style(theme::subtle_button(palette))
        .on_press(Message::ToggleOverlay(ActiveOverlay::AiMini));
        right_col = right_col.push(ai_btn);
    }

    let fg_layer = container(
        row![icons_col, horizontal_space(), right_col]
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .padding(Padding {
        top: top_pad,
        right: 16.0,
        bottom: bottom_pad,
        left: left_pad,
    })
    .width(Length::Fill)
    .height(Length::Fill);

    let bg_wallpaper = mouse_area(
        image(state.wallpaper_handle.clone())
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::Cover),
    )
    .on_press(Message::CloseOverlay)
    .on_right_press(Message::ToggleOverlay(ActiveOverlay::DesktopContextMenu));

    iced::widget::stack![bg_wallpaper, fg_layer].into()
}
