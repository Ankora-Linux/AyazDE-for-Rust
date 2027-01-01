use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};

use ayaz_sys::ai::{recommended_model_for_ram_mb, run_system_doctor};
use ayaz_sys::apps::{launcher_norm, parse_desktop_file, strip_exec_field_codes};
use ayaz_sys::config::{
    load_config_from, save_config_atomic_to, FaceId, PanelPosition, ShelfPosition, ShellConfig,
    ThemeMode,
};
use ayaz_sys::display::parse_xrandr_output;
use ayaz_sys::ecosystem::parse_passwd_users;
use ayaz_sys::files::{create_directory, list_directory, quick_look_text, spotlight_search};
use ayaz_sys::memory::{parse_proc_status_rss, read_self_rss_kb};
use ayaz_sys::network::parse_nmcli_wifi_list;
use ayaz_sys::security::{
    ensure_private_dir_at, hash_lock_pin, is_core_protected_package, sanitize_desktop_exec,
    validate_block_device, validate_http_url, validate_keyboard, validate_kill_pid,
    validate_language, validate_loopback_url, validate_network_uri, validate_package_name,
    validate_timezone, validate_unit_name, validate_username, validate_x11_window_id,
    verify_lock_pin,
};
use ayaz_sys::storage::{classify_drive_kind, parse_lsblk_json};
use ayaz_sys::store::{build_pkg_action_args, filter_catalog};
use ayaz_sys::systemd::parse_systemctl_show;
use ayaz_sys::telemetry::parse_meminfo;
use ayaz_sys::updater::parse_apt_upgradable;
use ayaz_sys::wm::{compute_strut_partial, face_margins, parse_wmctrl_lx, ShelfEdge};

fn temp_dir(label: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let path = std::env::temp_dir().join(format!("ayaz_sys_test_{label}_{nanos}"));
    fs::create_dir_all(&path).expect("create temp test dir");
    path
}

#[test]
fn package_name_validation() {
    assert!(validate_package_name("firefox-esr").is_ok());
    assert!(validate_package_name("libgtk-3-0").is_ok());
    assert!(validate_package_name("g++").is_ok());
    assert!(validate_package_name("").is_err());
    assert!(validate_package_name("-rf").is_err());
    assert!(validate_package_name("vlc;id").is_err());
    assert!(validate_package_name("VLC").is_err());
    assert!(validate_package_name("../etc/passwd").is_err());
}

#[test]
fn unit_name_validation() {
    assert!(validate_unit_name("NetworkManager.service").is_ok());
    assert!(validate_unit_name("getty@tty1.service").is_ok());
    assert!(validate_unit_name("cups.socket").is_ok());
    assert!(validate_unit_name("../evil.service").is_err());
    assert!(validate_unit_name("foo/bar.service").is_err());
    assert!(validate_unit_name("bad;cmd").is_err());
}

#[test]
fn block_device_validation() {
    assert!(validate_block_device("/dev/sda1").is_ok());
    assert!(validate_block_device("/dev/nvme0n1p2").is_ok());
    assert!(validate_block_device("/dev/mmcblk0p1").is_ok());
    assert!(validate_block_device("/dev/vda").is_ok());
    assert!(validate_block_device("/dev/sda;id").is_err());
    assert!(validate_block_device("/dev/../etc/shadow").is_err());
    assert!(validate_block_device("/tmp/fake").is_err());
    assert!(validate_block_device("/dev/loop0").is_err());
}

#[test]
fn network_and_http_url_validation() {
    assert!(validate_network_uri("smb://server/share").is_ok());
    assert!(validate_network_uri("sftp://user@host/dir").is_ok());
    assert!(validate_network_uri("ftp://files.example.org/pub").is_ok());
    assert!(validate_network_uri("http://example.com").is_err());
    assert!(validate_network_uri("smb:///empty").is_err());
    assert!(validate_network_uri("smb://host;rm").is_err());
    assert!(validate_network_uri("sftp://host $(id)").is_err());
    assert!(validate_http_url("https://ankora-linux.org").is_ok());
    assert!(validate_http_url("javascript:alert(1)").is_err());
    assert!(validate_http_url("http://evil.local;id").is_err());
}

#[test]
fn loopback_ssrf_and_pid_guards() {
    assert_eq!(
        validate_loopback_url("http://127.0.0.1:11434").unwrap(),
        ("127.0.0.1".to_string(), 11434)
    );
    assert_eq!(
        validate_loopback_url("http://localhost:11434/api/tags").unwrap(),
        ("localhost".to_string(), 11434)
    );
    assert!(validate_loopback_url("http://[::1]:11434").is_ok());
    assert!(validate_loopback_url("http://169.254.169.254/latest").is_err());
    assert!(validate_loopback_url("http://example.com:11434").is_err());
    assert!(validate_loopback_url("http://user@127.0.0.1:11434").is_err());

    assert!(validate_kill_pid(0).is_err());
    assert!(validate_kill_pid(1).is_err());
    assert!(validate_kill_pid(std::process::id()).is_err());
    assert!(validate_kill_pid(std::process::id() + 5000).is_ok());
}

#[test]
fn username_and_exec_sanitization() {
    assert!(validate_username("ankora").is_ok());
    assert!(validate_username("ogrenci_1").is_ok());
    assert!(validate_username("Root").is_err());
    assert!(validate_username("a;id").is_err());
    assert!(sanitize_desktop_exec("brave-browser %U").is_ok());
    assert!(sanitize_desktop_exec("foo; rm -rf /").is_err());
    assert!(sanitize_desktop_exec("foo | cat /etc/shadow").is_err());
    assert!(sanitize_desktop_exec("foo\nbar").is_err());
}

#[test]
fn x11_id_and_locale_validation() {
    assert!(validate_x11_window_id("0x01e00004").is_ok());
    assert!(validate_x11_window_id("0xXYZ").is_err());
    assert!(validate_x11_window_id("1234").is_err());
    assert!(validate_timezone("Europe/Istanbul").is_ok());
    assert!(validate_timezone("../UTC").is_err());
    assert!(validate_keyboard("tr_f").is_ok());
    assert!(validate_keyboard("invalid").is_err());
    assert!(validate_language("tr_TR.UTF-8").is_ok());
    assert!(validate_language("xx_XX.UTF-8").is_err());
}

#[test]
fn protected_packages_blocked_from_removal() {
    assert!(is_core_protected_package("systemd"));
    assert!(is_core_protected_package("systemd-sysv"));
    assert!(is_core_protected_package("ayaz-de-native"));
    assert!(build_pkg_action_args("remove", "systemd").is_err());
    assert!(build_pkg_action_args("remove", "systemd-sysv").is_err());
    assert!(build_pkg_action_args("install", "vlc").is_ok());
    assert!(build_pkg_action_args("remove", "vlc").is_ok());
}

#[test]
fn pin_hash_and_constant_time_verify() {
    let h = hash_lock_pin("1234", "ankora-salt");
    assert!(verify_lock_pin("1234", "ankora-salt", &h));
    assert!(!verify_lock_pin("1235", "ankora-salt", &h));
    assert!(!verify_lock_pin("1234", "wrong-salt", &h));
    assert!(!verify_lock_pin("1234", "ankora-salt", "short"));
}

#[test]
fn runtime_dir_rejects_symlink_and_sets_private_dir() {
    let root = temp_dir("runtime");
    let target = root.join("priv");
    let created = ensure_private_dir_at(&target).expect("create private dir");
    assert_eq!(created, target);

    #[cfg(unix)]
    {
        let link = root.join("link_dir");
        std::os::unix::fs::symlink(&target, &link).expect("create symlink");
        assert!(ensure_private_dir_at(&link).is_err());
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn parsers_handle_real_linux_outputs() {
    let (total, avail, stotal, sfree) = parse_meminfo(
        "MemTotal:       4096000 kB\nMemAvailable:   3500000 kB\nSwapTotal:      2048000 kB\nSwapFree:       2000000 kB\n",
    );
    assert_eq!((total, avail, stotal, sfree), (4096000, 3500000, 2048000, 2000000));

    let (rss, hwm) = parse_proc_status_rss("Name:\tayaz\nVmHWM:\t40960 kB\nVmRSS:\t24576 kB\n");
    assert_eq!((rss, hwm), (24576, 40960));

    let svc = parse_systemctl_show(
        "ankora-zram.service",
        "LoadState=loaded\nActiveState=active\nSubState=exited\nDescription=Ankora ZRAM\n",
    );
    assert_eq!(svc.active_state, "active");
    assert_eq!(svc.sub_state, "exited");

    let displays = parse_xrandr_output(
        "eDP-1 connected primary 1920x1080+0+0\n   1920x1080     60.00*+\n   1280x720      60.00\nHDMI-1 disconnected\n",
    );
    assert_eq!(displays.len(), 2);
    assert!(displays[0].primary);
    assert_eq!(displays[0].current_mode.as_deref(), Some("1920x1080"));
    assert_eq!(displays[0].position.as_deref(), Some("0+0"));
    assert!(!displays[1].connected);

    let blk = parse_lsblk_json(
        r#"{"blockdevices":[{"name":"sda","size":"32G","rm":true,"rota":false,"tran":"usb","children":[{"name":"sda1","label":"USB","fstype":"exfat","size":"32G","mountpoint":"/media/usb","rm":true,"rota":false,"tran":"usb"}]}]}"#,
    )
    .expect("lsblk json");
    assert_eq!(blk.len(), 2);
    assert_eq!(blk[1].drive_kind, "usb");
    assert_eq!(classify_drive_kind("nvme0n1", "nvme", false, false), "nvme");
    assert_eq!(classify_drive_kind("mmcblk0", "", true, false), "sdcard");

    let wins = parse_wmctrl_lx("0x02a00003  0 ayaz.Ayaz host Ayaz · Ankora Rust\n");
    assert_eq!(wins.len(), 1);
    assert_eq!(wins[0].id, "0x02a00003");

    let wifi = parse_nmcli_wifi_list("yes:82:WPA2:OkulAg\nno:45::Misafir\n");
    assert_eq!(wifi.len(), 2);
    assert!(wifi[0].active);
    assert_eq!(wifi[1].security, "Açık");

    let ups = parse_apt_upgradable(
        "Listing...\nfirefox-esr/trixie 128.6.0esr-1 amd64 [upgradable from: 128.5.0esr-1]\n",
    );
    assert_eq!(ups.len(), 1);
    assert_eq!(ups[0].name, "firefox-esr");
    assert_eq!(ups[0].current_version, "128.5.0esr-1");

    let users = parse_passwd_users("root:x:0:0::/root:/bin/bash\nankora:x:1000:1000::/home/ankora:/bin/bash\nnobody:x:65534:65534::/:/usr/sbin/nologin\n");
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].username, "ankora");
}

#[test]
fn desktop_file_norm_and_exec_stripping() {
    let raw = "[Desktop Entry]\nType=Application\nName=Files\nName[tr]=Dosyalar\nExec=env FOO=1 thunar %U\nIcon=system-file-manager\nCategories=System;Utility;\n";
    let app = parse_desktop_file("thunar", raw).expect("parse desktop");
    assert_eq!(app.name, "Dosyalar");
    assert_eq!(strip_exec_field_codes(&app.exec), vec!["env", "FOO=1", "thunar"]);
    assert_eq!(launcher_norm("Yazılım Mağazası"), "yazilimmagazasi");
    assert_eq!(launcher_norm("Wi-Fi Ağları"), "wifiaglari");

    let hidden = "[Desktop Entry]\nType=Application\nName=Hidden\nExec=foo\nNoDisplay=true\n";
    assert!(parse_desktop_file("hidden", hidden).is_none());
}

#[test]
fn face_sync_and_margins() {
    let mut cfg = ShellConfig::default();
    cfg.apply_face(FaceId::Bostan);
    assert_eq!(cfg.theme, ThemeMode::Light);
    assert_eq!(cfg.wallpaper, "wallpaper-bostan.jpg");
    assert_eq!(cfg.accent_hex, "#3b7230");

    cfg.apply_face(FaceId::Civata);
    assert_eq!(cfg.wallpaper, "wallpaper-civata.jpg");
    assert_eq!(cfg.accent_hex, "#1d4ed8");

    cfg.apply_face(FaceId::Bakir);
    assert_eq!(cfg.theme, ThemeMode::Dark);
    assert_eq!(cfg.accent_hex, "#d88c5a");

    let b = face_margins(FaceId::Bostan, false, 46);
    assert_eq!((b.top, b.bottom), (28, 76));
    let c = face_margins(FaceId::Civata, false, 46);
    assert_eq!((c.top, c.bottom), (48, 8));

    let left = compute_strut_partial(ShelfEdge::Left, 56, 1280, 720);
    assert_eq!(left.0[0], 56);
    assert_eq!(left.0[5], 720);
    let bottom = compute_strut_partial(ShelfEdge::Bottom, 52, 1280, 720);
    assert_eq!(bottom.0[3], 52);
    assert_eq!(bottom.0[11], 1280);
}

#[test]
fn config_atomic_roundtrip_and_files_ops() {
    let root = temp_dir("cfg_files");
    let cfg_path = root.join("shell.json");
    let cfg = ShellConfig {
        face: FaceId::Civata,
        theme: ThemeMode::Light,
        panel_position: PanelPosition::Top,
        shelf_position: ShelfPosition::Bottom,
        night_light: true,
        night_light_temp: 3900,
        show_hidden_files: true,
        ram_budget_mb: 9999,
        pinned_apps: vec!["vlc".to_string()],
        ..ShellConfig::default()
    };
    save_config_atomic_to(&cfg_path, &cfg).expect("save config");
    let loaded = load_config_from(&cfg_path);
    assert_eq!(loaded.face, FaceId::Civata);
    assert_eq!(loaded.ram_budget_mb, 2048);
    assert!(loaded.night_light);

    assert!(create_directory(&root, "Belgeler").is_ok());
    assert!(create_directory(&root, "../escape").is_err());
    let note = root.join("not.txt");
    fs::write(&note, "Merhaba Ankora").unwrap();
    assert_eq!(quick_look_text(&note).unwrap(), "Merhaba Ankora");
    let bin = root.join("blob.bin");
    fs::write(&bin, [0u8, 1u8, 2u8]).unwrap();
    assert!(quick_look_text(&bin).is_err());

    let hits = spotlight_search(&root, "not");
    assert_eq!(hits.len(), 1);
    let listed = list_directory(&root, true).expect("list dir");
    assert!(listed.iter().any(|e| e.name == "Belgeler" && e.is_dir));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn catalog_filtering_ai_model_and_doctor_smoke() {
    assert!(!filter_catalog("", "all").is_empty());
    let edu = filter_catalog("scratch", "school");
    assert_eq!(edu.len(), 1);
    assert_eq!(edu[0].pkg_name, "scratch");
    assert_eq!(recommended_model_for_ram_mb(4096), "qwen2.5:1.5b");
    assert_eq!(recommended_model_for_ram_mb(8192), "qwen2.5:3b");
    assert_eq!(recommended_model_for_ram_mb(16384), "qwen2.5:7b");

    let report = run_system_doctor();
    assert!(report.checks.len() >= 5);
    let _ = read_self_rss_kb();
}
