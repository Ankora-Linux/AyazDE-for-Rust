use crate::assets::ALL_APP_SVGS;
use crate::icons::ALL_ICONS;
use crate::state::{
    eval_simple_expr, ActiveOverlay, AyazShell, Message, NoticeTone, ServiceFilter, SnapZone,
    StartCategory, WindowId, COMPACT_WIDTH_THRESHOLD,
};
use crate::theme::{contrast_ratio, AyazPalette};
use ayaz_core::{FaceId, FileEntry, PowerAction, ServiceInfo, ShelfEdge, ThemePreset};
use iced::Size;
use std::path::PathBuf;

#[test]
fn wcag_aa_contrast_all_8_theme_presets_pass() {
    for preset in ThemePreset::ALL {
        let p = AyazPalette::from_preset(preset);
        for (bg_name, bg) in [("bg", p.bg), ("panel", p.panel), ("surface", p.surface)] {
            for (fg_name, fg) in [
                ("text_primary", p.text_primary),
                ("text_secondary", p.text_secondary),
                ("text_muted", p.text_muted),
                ("success", p.success),
                ("warning", p.warning),
                ("danger", p.danger),
            ] {
                let ratio = contrast_ratio(fg, bg);
                assert!(
                    ratio >= 4.5,
                    "{preset:?} {fg_name} on {bg_name} failed WCAG AA: {ratio:.2}"
                );
            }
        }
        assert!(
            contrast_ratio(p.accent_text, p.accent) >= 4.5,
            "{preset:?} accent_text on accent failed WCAG AA"
        );
        assert!(
            contrast_ratio(p.accent_text, p.accent_hover) >= 4.5,
            "{preset:?} accent_text on accent_hover failed WCAG AA"
        );
        assert!(
            contrast_ratio(p.accent_text, p.danger_fill) >= 4.5,
            "{preset:?} accent_text on danger_fill failed WCAG AA"
        );
    }
}

#[test]
fn all_6_faces_sync_theme_and_wallpaper() {
    let mut shell = AyazShell::init();
    for face in FaceId::ALL {
        let _ = shell.handle(Message::SetFace(face));
        assert_eq!(shell.config.face, face);
        let expected_preset = ThemePreset::default_for_face(face);
        assert_eq!(shell.config.theme_preset, expected_preset);
        assert_eq!(shell.config.wallpaper, expected_preset.default_wallpaper());
    }
}

#[test]
fn multi_window_lifecycle_and_workspaces_work() {
    let mut shell = AyazShell::init();
    let _ = shell.handle(Message::OpenWindow(WindowId::Files));
    let _ = shell.handle(Message::OpenWindow(WindowId::Settings));
    assert_eq!(shell.open_windows.len(), 2);
    assert_eq!(shell.focused_window_id(), Some(WindowId::Settings));

    let _ = shell.handle(Message::FocusWindow(WindowId::Files));
    assert_eq!(shell.focused_window_id(), Some(WindowId::Files));

    let _ = shell.handle(Message::SnapWindow(WindowId::Files, SnapZone::LeftHalf));
    let win = shell
        .open_windows
        .iter()
        .find(|w| w.id == WindowId::Files)
        .unwrap();
    assert_eq!(win.snap, SnapZone::LeftHalf);

    let _ = shell.handle(Message::MinimizeWindow(WindowId::Files));
    assert_eq!(shell.focused_window_id(), Some(WindowId::Settings));

    let _ = shell.handle(Message::SwitchWorkspace(2));
    assert!(shell.visible_windows().is_empty());

    let _ = shell.handle(Message::SwitchWorkspace(1));
    assert_eq!(shell.visible_windows().len(), 1);

    let _ = shell.handle(Message::CloseWindow(WindowId::Settings));
    assert!(!shell.is_window_open(WindowId::Settings));
}

#[test]
fn escape_priority_chain_and_power_confirm_work() {
    let mut shell = AyazShell::init();
    shell.status_notice = Some((NoticeTone::Info, "Hazır".to_string()));
    shell.active_overlay = ActiveOverlay::StartMenu;
    shell.pending_power_confirm = Some(PowerAction::PowerOff);

    let _ = shell.handle(Message::KeyboardEscape);
    assert_eq!(shell.pending_power_confirm, None);
    assert_eq!(shell.active_overlay, ActiveOverlay::StartMenu);

    let _ = shell.handle(Message::KeyboardEscape);
    assert_eq!(shell.active_overlay, ActiveOverlay::None);
    assert!(shell.status_notice.is_some());

    let _ = shell.handle(Message::KeyboardEscape);
    assert!(shell.status_notice.is_none());

    let _ = shell.handle(Message::RequestPower(PowerAction::Reboot));
    assert_eq!(shell.pending_power_confirm, Some(PowerAction::Reboot));
    let _ = shell.handle(Message::CancelPower);
    assert_eq!(shell.pending_power_confirm, None);
}

#[test]
fn overlays_filters_calculator_and_lock_work() {
    let mut shell = AyazShell::init();
    shell.files = vec![
        FileEntry {
            name: "rapor.pdf".to_string(),
            path: PathBuf::from("/tmp/rapor.pdf"),
            is_dir: false,
            size_bytes: 1024,
        },
        FileEntry {
            name: "notlar.txt".to_string(),
            path: PathBuf::from("/tmp/notlar.txt"),
            is_dir: false,
            size_bytes: 64,
        },
    ];
    shell.services = vec![
        ServiceInfo {
            unit: "NetworkManager.service".to_string(),
            active_state: "active".to_string(),
            sub_state: "running".to_string(),
            description: "Network".to_string(),
        },
        ServiceInfo {
            unit: "demo-fail.service".to_string(),
            active_state: "failed".to_string(),
            sub_state: "failed".to_string(),
            description: "Demo".to_string(),
        },
    ];

    let _ = shell.handle(Message::SelectStartCategory(StartCategory::Dev));
    assert!(!shell.filtered_builtin_apps().is_empty());

    let _ = shell.handle(Message::StartSearchChanged("zzz-none".to_string()));
    assert!(shell.filtered_builtin_apps().is_empty());

    let _ = shell.handle(Message::FileFilterChanged("rapor".to_string()));
    assert_eq!(shell.filtered_files().len(), 1);

    let _ = shell.handle(Message::SelectServiceStateFilter(ServiceFilter::Failed));
    assert_eq!(shell.filtered_services().len(), 1);

    let _ = shell.handle(Message::ToggleNightLight);
    assert!(shell.config.night_light);
    let _ = shell.handle(Message::ToggleDynamicIsland);
    assert!(shell.config.dynamic_island);
    let _ = shell.handle(Message::SetShelfEdge(ShelfEdge::Bottom));
    assert_eq!(shell.config.shelf_edge, ShelfEdge::Bottom);

    let _ = shell.handle(Message::SetWelcomeStep(3));
    assert_eq!(shell.welcome_step, 3);

    let _ = shell.handle(Message::LockSession);
    assert!(shell.locked);
    let _ = shell.handle(Message::UnlockSession);
    assert!(!shell.locked);

    assert_eq!(eval_simple_expr("12 + 30"), Some(42.0));
    assert_eq!(eval_simple_expr("10 / 0"), None);

    let _ = shell.handle(Message::CalcPress("9".to_string()));
    let _ = shell.handle(Message::CalcPress("*".to_string()));
    let _ = shell.handle(Message::CalcPress("6".to_string()));
    let _ = shell.handle(Message::CalcPress("=".to_string()));
    assert_eq!(shell.calc_display, "54");

    let _ = shell.handle(Message::ClearNotifications);
    assert!(shell.notifications.is_empty());
    assert_eq!(shell.unread_notifs, 0);

    let old_month = shell.calendar_month;
    let _ = shell.handle(Message::CalendarNextMonth);
    assert_ne!(shell.calendar_month, old_month);
}

#[test]
fn responsive_breakpoint_detection() {
    let mut shell = AyazShell::init();
    assert!(!shell.is_compact_layout());

    let _ = shell.handle(Message::WindowResized(Size::new(800.0, 600.0)));
    assert!(shell.is_compact_layout());

    let _ = shell.handle(Message::WindowResized(Size::new(
        COMPACT_WIDTH_THRESHOLD,
        720.0,
    )));
    assert!(!shell.is_compact_layout());
}

#[test]
fn all_svg_icons_and_linux_assets_are_safe() {
    for (name, raw) in ALL_ICONS {
        let svg = std::str::from_utf8(raw).expect("valid utf-8 svg");
        assert!(svg.starts_with("<svg"), "{name} must start with <svg");
        assert!(
            svg.contains("viewBox=\"0 0 24 24\""),
            "{name} missing 24x24 viewBox"
        );
        assert!(
            svg.contains("stroke-width=\"1.8\""),
            "{name} missing 1.8 stroke width"
        );
        let lower = svg.to_ascii_lowercase();
        assert!(!lower.contains("<script"), "{name} must not contain script");
        assert!(
            !lower.contains("javascript:"),
            "{name} must not contain javascript:"
        );
    }

    for (name, raw) in ALL_APP_SVGS {
        let svg = std::str::from_utf8(raw).expect("valid utf-8 linux svg");
        let lower = svg.to_ascii_lowercase();
        assert!(lower.contains("<svg"), "{name} must contain <svg");
        assert!(!lower.contains("<script"), "{name} must not contain script");
        assert!(
            !lower.contains("javascript:"),
            "{name} must not contain javascript:"
        );
    }
}
