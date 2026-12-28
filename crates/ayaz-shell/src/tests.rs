use crate::icons::ALL_ICONS;
use crate::state::{
    ActiveView, AyazShell, Message, NoticeTone, ServiceFilter, COMPACT_WIDTH_THRESHOLD,
};
use crate::theme::{contrast_ratio, AyazPalette};
use ayaz_core::{FileEntry, PowerAction, ServiceInfo, ShelfEdge, ThemeMode};
use iced::Size;
use std::path::PathBuf;

#[test]
fn wcag_aa_contrast_dark_and_light_all_pass() {
    for mode in [ThemeMode::Dark, ThemeMode::Light] {
        let p = AyazPalette::from_mode(mode);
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
                    "{mode:?} {fg_name} on {bg_name} failed WCAG AA: {ratio:.2}"
                );
            }
        }
        assert!(
            contrast_ratio(p.accent_text, p.accent) >= 4.5,
            "{mode:?} accent_text on accent failed WCAG AA"
        );
        assert!(
            contrast_ratio(p.accent_text, p.accent_hover) >= 4.5,
            "{mode:?} accent_text on accent_hover failed WCAG AA"
        );
        assert!(
            contrast_ratio(p.accent_text, p.danger_fill) >= 4.5,
            "{mode:?} accent_text on danger_fill failed WCAG AA"
        );
    }
}

#[test]
fn escape_priority_chain_works() {
    let mut shell = AyazShell::init();
    shell.search_query = "term".to_string();
    shell.status_notice = Some((NoticeTone::Info, "Hazır".to_string()));
    shell.quick_settings_open = true;
    shell.pending_power_confirm = Some(PowerAction::PowerOff);

    let _ = shell.handle(Message::KeyboardEscape);
    assert_eq!(shell.pending_power_confirm, None);
    assert!(shell.quick_settings_open);

    let _ = shell.handle(Message::KeyboardEscape);
    assert!(!shell.quick_settings_open);
    assert!(shell.status_notice.is_some());

    let _ = shell.handle(Message::KeyboardEscape);
    assert!(shell.status_notice.is_none());
    assert_eq!(shell.search_query, "term");

    let _ = shell.handle(Message::KeyboardEscape);
    assert!(shell.search_query.is_empty());
}

#[test]
fn power_confirmation_guards_destructive_actions() {
    let mut shell = AyazShell::init();
    let _ = shell.handle(Message::RequestPower(PowerAction::PowerOff));
    assert_eq!(shell.pending_power_confirm, Some(PowerAction::PowerOff));
    assert!(shell.quick_settings_open);

    let _ = shell.handle(Message::CancelPower);
    assert_eq!(shell.pending_power_confirm, None);

    let _ = shell.handle(Message::RequestPower(PowerAction::Reboot));
    assert_eq!(shell.pending_power_confirm, Some(PowerAction::Reboot));
}

#[test]
fn view_switching_and_search_filtering() {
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

    let _ = shell.handle(Message::SearchChanged("zzz-none".to_string()));
    assert!(shell.filtered_apps().is_empty());

    let _ = shell.handle(Message::SelectCategory("Sistem".to_string()));
    let _ = shell.handle(Message::ClearSearch);
    assert!(shell.search_query.is_empty());
    assert_eq!(shell.selected_category, "Tümü");

    let _ = shell.handle(Message::FileFilterChanged("rapor".to_string()));
    assert_eq!(shell.filtered_files().len(), 1);
    let _ = shell.handle(Message::ClearFileFilter);
    assert_eq!(shell.filtered_files().len(), 2);

    let _ = shell.handle(Message::SelectServiceStateFilter(ServiceFilter::Failed));
    assert_eq!(shell.filtered_services().len(), 1);
    let _ = shell.handle(Message::ServiceFilterChanged("network".to_string()));
    assert!(shell.filtered_services().is_empty());

    let _ = shell.handle(Message::SwitchView(ActiveView::Settings));
    assert_eq!(shell.active_view, ActiveView::Settings);
}

#[test]
fn theme_shelf_and_budget_toggles() {
    let mut shell = AyazShell::init();
    let initial_theme = shell.config.theme;
    let initial_shelf = shell.config.shelf_edge;

    let _ = shell.handle(Message::ToggleTheme);
    assert_ne!(shell.config.theme, initial_theme);
    assert_eq!(shell.config.theme.toggle(), initial_theme);

    let _ = shell.handle(Message::ToggleShelfEdge);
    assert_ne!(shell.config.shelf_edge, initial_shelf);
    assert_eq!(shell.config.shelf_edge.toggle(), initial_shelf);

    let _ = shell.handle(Message::SetRamBudget(512));
    assert_eq!(shell.config.ram_budget_mb, 512);
    let _ = shell.handle(Message::SetRamBudget(99999));
    assert_eq!(shell.config.ram_budget_mb, 2048);

    // Restore default shelf expectation.
    shell.config.shelf_edge = ShelfEdge::Left;
    assert_eq!(shell.config.shelf_edge, ShelfEdge::Left);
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
fn all_svg_icons_are_valid_monochrome_1_8_stroke() {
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
}
