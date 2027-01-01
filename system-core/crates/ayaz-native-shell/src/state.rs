use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ayaz_sys::ai::{
    check_ollama_local, query_ollama_local, run_system_doctor, DoctorReport, OllamaStatus,
};
use ayaz_sys::apps::{
    launch_app_detached, launcher_norm, scan_desktop_shortcuts, scan_xdg_applications, DesktopApp,
    MenuCategory,
};
use ayaz_sys::audio::{read_audio_state, set_volume_percent, toggle_mute, AudioState};
use ayaz_sys::config::{
    load_config, save_config_atomic, FaceId, PanelPosition, PowerProfile, ShellConfig,
    TaskbarAlign, ThemeMode,
};
use ayaz_sys::display::{list_displays, DisplayOutput};
use ayaz_sys::ecosystem::{
    add_webapp, apply_keyboard_layout, apply_language, apply_timezone, current_username,
    gaming_hub_status, list_system_users, list_webapps, phone_connect_status, remove_webapp,
    take_screenshot_file, GamingHubStatus, PhoneConnectStatus, SystemUserInfo, WebAppEntry,
};
use ayaz_sys::files::{
    create_directory, empty_trash, list_directory, list_trash, move_to_trash, open_path_or_uri,
    quick_look_text, restore_trash_item, spotlight_search, xdg_user_dirs, FileEntry, TrashEntry,
    XdgDirs,
};
use ayaz_sys::installer::{
    is_live_session, launch_calamares_installer, list_system_snapshots, list_usb_flash_targets,
    scan_hardware_devices, FlashTarget, HardwareDevice, SnapshotEntry,
};
use ayaz_sys::memory::trim_process_heap;
use ayaz_sys::network::{
    read_bluetooth_state, read_clipboard_text, read_mpris_status, read_network_state,
    scan_wifi_networks, send_mpris_command, set_bluetooth_enabled, set_wifi_enabled,
    BluetoothState, MediaStatus, NetworkState, SystemNotification, WifiNetwork,
};
use ayaz_sys::power::{
    apply_night_light, read_power_status, set_brightness_percent, set_power_profile, PowerStatus,
};
use ayaz_sys::security::{hash_lock_pin, verify_lock_pin};
use ayaz_sys::storage::{
    eject_device, list_storage_devices, mount_device, unmount_device, BlockDevice,
};
use ayaz_sys::store::{filter_catalog, installed_packages_set, run_pkg_action, StoreCatalogItem};
use ayaz_sys::systemd::{
    execute_power_action, list_core_services, read_region_settings, PowerAction, RegionSettings,
    ServiceEntry,
};
use ayaz_sys::telemetry::{
    collect_telemetry, kill_process, list_processes, ProcessEntry, SystemTelemetry,
};
use ayaz_sys::terminal::run_command_in_dir;
use ayaz_sys::updater::{check_updates, UpdateSummary};
use ayaz_sys::wm::{
    list_x11_windows, set_workspace as wm_set_workspace, show_desktop as wm_show_desktop,
    NativeWindow,
};
use iced::keyboard::{key::Named, Key, Modifiers};
use iced::widget::text_editor;
use iced::{Subscription, Task, Theme};

use crate::assets::AssetStore;
use crate::theme::build_theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WindowId {
    Welcome,
    Files,
    Store,
    Terminal,
    Ai,
    Settings,
    TaskMgr,
    Notepad,
    Calc,
    Updater,
    Installer,
    Screenshot,
    PhoneConnect,
    WebAppStore,
    GamingHub,
    Flasher,
    Report,
    Doctor,
}

impl WindowId {
    pub const ALL: [Self; 18] = [
        Self::Welcome,
        Self::Files,
        Self::Store,
        Self::Terminal,
        Self::Ai,
        Self::Settings,
        Self::TaskMgr,
        Self::Notepad,
        Self::Calc,
        Self::Updater,
        Self::Installer,
        Self::Screenshot,
        Self::PhoneConnect,
        Self::WebAppStore,
        Self::GamingHub,
        Self::Flasher,
        Self::Report,
        Self::Doctor,
    ];

    pub fn from_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "welcome" | "karsilayici" => Some(Self::Welcome),
            "files" | "dosyalar" => Some(Self::Files),
            "store" | "magaza" => Some(Self::Store),
            "terminal" | "ucbirim" => Some(Self::Terminal),
            "ai" | "asistan" => Some(Self::Ai),
            "settings" | "ayarlar" => Some(Self::Settings),
            "taskmgr" | "monitor" | "izleyici" => Some(Self::TaskMgr),
            "notepad" | "not" => Some(Self::Notepad),
            "calc" | "hesap" => Some(Self::Calc),
            "updater" | "guncelleyici" => Some(Self::Updater),
            "installer" | "kurulum" => Some(Self::Installer),
            "screenshot" | "ekran" => Some(Self::Screenshot),
            "phone" | "phone-connect" => Some(Self::PhoneConnect),
            "webapp" | "webapp-store" => Some(Self::WebAppStore),
            "gaming" | "gaming-hub" => Some(Self::GamingHub),
            "flasher" | "usb" => Some(Self::Flasher),
            "report" | "rapor" => Some(Self::Report),
            "doctor" | "tanilama" => Some(Self::Doctor),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Welcome => "Ankora Karşılayıcı",
            Self::Files => "Dosyalar",
            Self::Store => "Yazılım Mağazası",
            Self::Terminal => "Ayaz Uçbirim",
            Self::Ai => "Ankora AI Asistan",
            Self::Settings => "Sistem Ayarları",
            Self::TaskMgr => "Görev Yöneticisi ve Servisler",
            Self::Notepad => "Not Defteri",
            Self::Calc => "Hesap Makinesi",
            Self::Updater => "Ayaz Güncelleyici",
            Self::Installer => "Sistemi Diske Kur",
            Self::Screenshot => "Ekran Alıntısı",
            Self::PhoneConnect => "Telefon Bağlantısı",
            Self::WebAppStore => "Web Mağazası",
            Self::GamingHub => "Oyun ve Windows Merkezi",
            Self::Flasher => "USB ve ISO Yazıcı",
            Self::Report => "Ankora Report",
            Self::Doctor => "Sistem Doktoru",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowSnap {
    Center,
    Left,
    Right,
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DesktopWindow {
    pub id: WindowId,
    pub workspace: u8,
    pub minimized: bool,
    pub maximized: bool,
    pub snap: WindowSnap,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsPane {
    #[default]
    Appearance,
    Display,
    Panel,
    Audio,
    Network,
    Bluetooth,
    Power,
    Storage,
    Lock,
    Shortcuts,
    Region,
    Recovery,
    Users,
    About,
}

impl SettingsPane {
    pub const ALL: [Self; 14] = [
        Self::Appearance,
        Self::Display,
        Self::Panel,
        Self::Audio,
        Self::Network,
        Self::Bluetooth,
        Self::Power,
        Self::Storage,
        Self::Lock,
        Self::Shortcuts,
        Self::Region,
        Self::Recovery,
        Self::Users,
        Self::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Appearance => "Görünüm ve Yüzler",
            Self::Display => "Ekranlar",
            Self::Panel => "Görev Çubuğu ve Panel",
            Self::Audio => "Ses",
            Self::Network => "Ağ ve Wi-Fi",
            Self::Bluetooth => "Bluetooth",
            Self::Power => "Güç ve Pil",
            Self::Storage => "Depolama",
            Self::Lock => "Kilit ve Güvenlik",
            Self::Shortcuts => "Kısayollar",
            Self::Region => "Bölge, Dil ve Saat",
            Self::Recovery => "Yedekleme ve Kurtarma",
            Self::Users => "Kullanıcılar",
            Self::About => "Hakkında",
        }
    }
}

#[derive(Debug, Clone)]
pub struct StartupOptions {
    pub desktop_mode: bool,
    pub initial_window: Option<WindowId>,
    pub face_override: Option<FaceId>,
    pub theme_override: Option<ThemeMode>,
    pub open_start: bool,
    pub open_qs: bool,
    pub open_calendar: bool,
    pub open_lock: bool,
    pub open_spotlight: bool,
    pub open_island: bool,
    pub assets_dir: Option<PathBuf>,
    pub window_width: f32,
    pub window_height: f32,
    pub exit_after_ms: Option<u64>,
}

impl Default for StartupOptions {
    fn default() -> Self {
        Self {
            desktop_mode: true,
            initial_window: None,
            face_override: None,
            theme_override: None,
            open_start: false,
            open_qs: false,
            open_calendar: false,
            open_lock: false,
            open_spotlight: false,
            open_island: false,
            assets_dir: None,
            window_width: 1280.0,
            window_height: 720.0,
            exit_after_ms: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClockInfo {
    pub time_hm: String,
    pub date_short: String,
    pub date_full: String,
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

#[derive(Debug, Clone)]
pub struct StaticMenuApp {
    pub id: &'static str,
    pub name: &'static str,
    pub desc: &'static str,
    pub window: Option<WindowId>,
    pub exec: Option<&'static str>,
    pub cats: &'static [MenuCategory],
    pub favorite: bool,
}

pub fn static_menu_apps() -> Vec<StaticMenuApp> {
    vec![
        StaticMenuApp {
            id: "files",
            name: "Dosyalar",
            desc: "Dosya Gezgini",
            window: Some(WindowId::Files),
            exec: None,
            cats: &[MenuCategory::System],
            favorite: true,
        },
        StaticMenuApp {
            id: "store",
            name: "Mağaza",
            desc: "Paket Deposu",
            window: Some(WindowId::Store),
            exec: None,
            cats: &[MenuCategory::System],
            favorite: true,
        },
        StaticMenuApp {
            id: "terminal",
            name: "Terminal",
            desc: "Komut Satırı",
            window: Some(WindowId::Terminal),
            exec: None,
            cats: &[MenuCategory::Dev, MenuCategory::System],
            favorite: true,
        },
        StaticMenuApp {
            id: "brave",
            name: "Brave Tarayıcı",
            desc: "Web Tarayıcısı",
            window: None,
            exec: Some("brave-browser"),
            cats: &[MenuCategory::Internet],
            favorite: true,
        },
        StaticMenuApp {
            id: "ai",
            name: "AI Asistan",
            desc: "Yerel Ollama",
            window: Some(WindowId::Ai),
            exec: None,
            cats: &[MenuCategory::System, MenuCategory::Settings],
            favorite: true,
        },
        StaticMenuApp {
            id: "taskmgr",
            name: "Görev Yöneticisi",
            desc: "Süreç ve RAM",
            window: Some(WindowId::TaskMgr),
            exec: None,
            cats: &[MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "notepad",
            name: "Not Defteri",
            desc: "Metin ve Kod",
            window: Some(WindowId::Notepad),
            exec: None,
            cats: &[MenuCategory::Office, MenuCategory::Dev],
            favorite: true,
        },
        StaticMenuApp {
            id: "calc",
            name: "Hesap Makinesi",
            desc: "İşlem Aracı",
            window: Some(WindowId::Calc),
            exec: None,
            cats: &[MenuCategory::Office, MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "settings",
            name: "Ayarlar",
            desc: "Ekran ve Sistem",
            window: Some(WindowId::Settings),
            exec: None,
            cats: &[MenuCategory::Settings, MenuCategory::System],
            favorite: true,
        },
        StaticMenuApp {
            id: "updater",
            name: "Güncelleyici",
            desc: "Sistem Yamaları",
            window: Some(WindowId::Updater),
            exec: None,
            cats: &[MenuCategory::System, MenuCategory::Settings],
            favorite: false,
        },
        StaticMenuApp {
            id: "welcome",
            name: "Karşılayıcı",
            desc: "Başlangıç",
            window: Some(WindowId::Welcome),
            exec: None,
            cats: &[MenuCategory::System, MenuCategory::Settings],
            favorite: false,
        },
        StaticMenuApp {
            id: "installer",
            name: "Kurulum",
            desc: "Disk Yükleyici",
            window: Some(WindowId::Installer),
            exec: None,
            cats: &[MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "screenshot",
            name: "Ekran Alıntısı",
            desc: "Görüntü Yakala",
            window: Some(WindowId::Screenshot),
            exec: None,
            cats: &[MenuCategory::Media, MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "phone",
            name: "Telefon Bağlantısı",
            desc: "KDE Connect",
            window: Some(WindowId::PhoneConnect),
            exec: None,
            cats: &[MenuCategory::Internet, MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "webapp",
            name: "Web Mağazası",
            desc: "WebApp Siteleri",
            window: Some(WindowId::WebAppStore),
            exec: None,
            cats: &[MenuCategory::Internet, MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "gaming",
            name: "Oyun Merkezi",
            desc: "Proton ve Wine",
            window: Some(WindowId::GamingHub),
            exec: None,
            cats: &[MenuCategory::Games, MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "flasher",
            name: "USB ve ISO Yazıcı",
            desc: "Kalıp Yazıcı",
            window: Some(WindowId::Flasher),
            exec: None,
            cats: &[MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "doctor",
            name: "Sistem Doktoru",
            desc: "Tanılama ve Onarım",
            window: Some(WindowId::Doctor),
            exec: None,
            cats: &[MenuCategory::System],
            favorite: false,
        },
        StaticMenuApp {
            id: "report",
            name: "Ankora Report",
            desc: "Geri Bildirim",
            window: Some(WindowId::Report),
            exec: None,
            cats: &[MenuCategory::System, MenuCategory::Internet],
            favorite: false,
        },
    ]
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    ExitNow,
    RefreshAll,
    OpenWindow(WindowId),
    CloseWindow(WindowId),
    MinimizeWindow(WindowId),
    ToggleMaximize(WindowId),
    SnapWindow(WindowId, WindowSnap),
    ShowDesktop,
    CycleWorkspace,
    SetWorkspace(u8),
    SelectFace(FaceId),
    ToggleTheme,
    SetThemeMode(ThemeMode),
    TogglePanelPosition,
    ToggleTaskbarAlign,
    SetTaskbarHeight(u16),
    SetCornerRadius(u16),
    SetRamBudget(u32),
    ToggleDynamicIsland,
    ToggleIslandExpanded,
    ToggleDnd,
    ToggleNightLight,
    ToggleBatterySaver,
    SetPowerProfile(PowerProfile),
    ToggleStartMenu,
    SelectStartCat(MenuCategory),
    StartQueryChanged(String),
    ToggleQuickSettings,
    ToggleCalendar,
    CalPrevMonth,
    CalNextMonth,
    ToggleSpotlight,
    SpotlightQueryChanged(String),
    ToggleAiMini,
    AiMiniInputChanged(String),
    AiMiniSend(String),
    CloseOverlays,
    ClearNotifications,
    VolumeChanged(u32),
    ToggleMute,
    BrightnessChanged(u32),
    ToggleWifi,
    ScanWifi,
    ToggleBluetooth,
    MprisCommand(&'static str),
    TrimHeap,
    LaunchExternal(String),
    SetSettingsPane(SettingsPane),
    WelcomeStep(u8),
    FinishWelcome,
    // Dosyalar
    NavigateDir(PathBuf),
    NavigateUp,
    ToggleHiddenFiles,
    NewFolderNameChanged(String),
    CreateNewFolder,
    TrashPath(PathBuf),
    PreviewFile(PathBuf),
    ClosePreview,
    OpenExternalPath(String),
    RefreshTrash,
    RestoreTrash(usize),
    EmptyTrash,
    MountDrive(String),
    UnmountDrive(String),
    EjectDrive(String),
    // Mağaza
    StoreCategory(String),
    StoreQueryChanged(String),
    StoreAction(&'static str, String),
    // Görev Yöneticisi
    TaskMgrTab(u8),
    KillPid(u32),
    // Terminal
    TerminalInputChanged(String),
    TerminalSubmit,
    TerminalQuick(String),
    TerminalClear,
    // AI
    AiInputChanged(String),
    AiSend,
    AiQuickPrompt(String),
    AiCheckOllama,
    // Not Defteri
    NotepadAction(text_editor::Action),
    NotepadClear,
    // Hesap Makinesi
    CalcKey(char),
    CalcClear,
    CalcBackspace,
    CalcEval,
    // Ekosistem & Araçlar
    TakeScreenshot,
    CheckUpdates,
    LaunchCalamares,
    WebAppNameChanged(String),
    WebAppUrlChanged(String),
    WebAppAdd,
    WebAppRemove(String),
    ApplyKeyboard(&'static str),
    ApplyTimezone(&'static str),
    ApplyLanguage(&'static str),
    LockScreen,
    LockInputChanged(String),
    ToggleLockShowPass,
    LockSubmit,
    NewPinChanged(String),
    SaveLockPin,
    ReportTextChanged(String),
    ReportCopyNote,
    PowerRequest(PowerAction),
    PowerConfirm,
    PowerCancel,
    NoOp,
}

pub struct AyazShell {
    pub desktop_mode: bool,
    pub persist_config: bool,
    pub assets: AssetStore,
    pub config: ShellConfig,
    pub username: String,
    pub live_session: bool,
    pub clock: ClockInfo,
    pub cal_year: i32,
    pub cal_month: u32,
    pub status_line: String,
    // Sistem verisi
    pub telemetry: SystemTelemetry,
    pub audio: AudioState,
    pub power: PowerStatus,
    pub network: NetworkState,
    pub wifi_list: Vec<WifiNetwork>,
    pub bluetooth: BluetoothState,
    pub media: Option<MediaStatus>,
    pub services: Vec<ServiceEntry>,
    pub processes: Vec<ProcessEntry>,
    pub displays: Vec<DisplayOutput>,
    pub drives: Vec<BlockDevice>,
    pub native_windows: Vec<NativeWindow>,
    pub installed_apps: Vec<DesktopApp>,
    pub desktop_shortcuts: Vec<String>,
    pub doctor: DoctorReport,
    pub ollama: OllamaStatus,
    pub update_summary: UpdateSummary,
    pub phone: PhoneConnectStatus,
    pub gaming: GamingHubStatus,
    pub webapps: Vec<WebAppEntry>,
    pub flash_targets: Vec<FlashTarget>,
    pub snapshots: Vec<SnapshotEntry>,
    pub hardware: Vec<HardwareDevice>,
    pub users: Vec<SystemUserInfo>,
    pub region: RegionSettings,
    pub installed_pkgs: HashSet<String>,
    pub notifications: Vec<SystemNotification>,
    pub clipboard_preview: String,
    // Pencere yöneticisi durumu
    pub open_windows: Vec<DesktopWindow>,
    pub active_window: Option<WindowId>,
    // Açılır menü ve katmanlar
    pub start_menu_open: bool,
    pub start_cat: MenuCategory,
    pub start_query: String,
    pub quick_settings_open: bool,
    pub calendar_open: bool,
    pub spotlight_open: bool,
    pub spotlight_query: String,
    pub ai_mini_open: bool,
    pub ai_mini_input: String,
    pub ai_mini_log: Vec<(String, String)>,
    pub dynamic_island_expanded: bool,
    pub lock_screen_active: bool,
    pub lock_input: String,
    pub lock_show_pass: bool,
    pub lock_error: String,
    pub confirm_power: Option<PowerAction>,
    // Uygulama içi durumlar
    pub settings_pane: SettingsPane,
    pub welcome_step: u8,
    pub new_pin_input: String,
    pub xdg: XdgDirs,
    pub current_dir: PathBuf,
    pub dir_entries: Vec<FileEntry>,
    pub new_folder_name: String,
    pub preview_title: String,
    pub preview_body: Option<String>,
    pub show_trash: bool,
    pub trash_entries: Vec<TrashEntry>,
    pub store_cat: String,
    pub store_query: String,
    pub store_items: Vec<StoreCatalogItem>,
    pub taskmgr_tab: u8,
    pub terminal_cwd: PathBuf,
    pub terminal_input: String,
    pub terminal_lines: Vec<String>,
    pub ai_input: String,
    pub ai_messages: Vec<(String, String)>,
    pub notepad_content: text_editor::Content,
    pub calc_expr: String,
    pub calc_result: String,
    pub calc_history: Vec<String>,
    pub screenshot_last_path: String,
    pub webapp_name_input: String,
    pub webapp_url_input: String,
    pub report_text: String,
    tick_count: u64,
}

impl AyazShell {
    pub fn new(opts: StartupOptions) -> (Self, Task<Message>) {
        let mut config = load_config();
        if let Some(face) = opts.face_override {
            config.apply_face(face);
        }
        if let Some(theme) = opts.theme_override {
            config.set_theme_mode(theme);
        }
        let mut assets = AssetStore::new(opts.assets_dir.as_deref());
        assets.ensure_wallpaper(&config.wallpaper);

        let xdg = xdg_user_dirs();
        let current_dir = xdg.home.clone();
        let dir_entries = list_directory(&current_dir, config.show_hidden_files).unwrap_or_default();
        let telemetry = collect_telemetry();
        let clock = current_clock_info();
        let ollama = check_ollama_local(&config.ollama_host, telemetry.mem_total_mb);
        let doctor = run_system_doctor();
        let audio = read_audio_state();
        let power = read_power_status();
        let network = read_network_state();
        let bluetooth = read_bluetooth_state();
        let media = read_mpris_status();
        let services = list_core_services();
        let processes = list_processes(24);
        let displays = list_displays();
        let drives = list_storage_devices();
        let native_windows = list_x11_windows();
        let installed_apps = scan_xdg_applications();
        let desktop_shortcuts = scan_desktop_shortcuts();
        let update_summary = check_updates();
        let phone = phone_connect_status();
        let gaming = gaming_hub_status();
        let webapps = list_webapps();
        let flash_targets = list_usb_flash_targets();
        let snapshots = list_system_snapshots();
        let hardware = scan_hardware_devices();
        let users = list_system_users();
        let region = read_region_settings();
        let installed_pkgs = installed_packages_set();
        let clipboard_preview = read_clipboard_text();

        let mut open_windows = Vec::new();
        let mut active_window = None;
        if let Some(win_id) = opts.initial_window {
            open_windows.push(DesktopWindow {
                id: win_id,
                workspace: config.active_workspace,
                minimized: false,
                maximized: false,
                snap: WindowSnap::Center,
            });
            active_window = Some(win_id);
        }

        let notifications = vec![
            SystemNotification {
                title: "Sistem Hazır".to_string(),
                body: format!(
                    "Oturum başlatıldı ({}, {:.1} MB RSS).",
                    telemetry.init_system, telemetry.self_rss_mb
                ),
                timestamp: clock.time_hm.clone(),
            },
            SystemNotification {
                title: "Ankora AI".to_string(),
                body: if ollama.reachable {
                    format!("Yerel Ollama bağlı ({} model).", ollama.models.len())
                } else {
                    "Yerel Ollama çevrimdışı; gerektiğinde başlatılabilir.".to_string()
                },
                timestamp: clock.time_hm.clone(),
            },
        ];

        let shell = Self {
            desktop_mode: opts.desktop_mode,
            persist_config: opts.face_override.is_none() && opts.theme_override.is_none(),
            assets,
            username: current_username(),
            live_session: is_live_session(),
            cal_year: clock.year,
            cal_month: clock.month,
            clock,
            status_line: "Hazır".to_string(),
            telemetry,
            audio,
            power,
            network,
            wifi_list: Vec::new(),
            bluetooth,
            media,
            services,
            processes,
            displays,
            drives,
            native_windows,
            installed_apps,
            desktop_shortcuts,
            doctor,
            ollama,
            update_summary,
            phone,
            gaming,
            webapps,
            flash_targets,
            snapshots,
            hardware,
            users,
            region,
            installed_pkgs,
            notifications,
            clipboard_preview,
            open_windows,
            active_window,
            start_menu_open: opts.open_start,
            start_cat: MenuCategory::Favorites,
            start_query: String::new(),
            quick_settings_open: opts.open_qs,
            calendar_open: opts.open_calendar,
            spotlight_open: opts.open_spotlight,
            spotlight_query: String::new(),
            ai_mini_open: false,
            ai_mini_input: String::new(),
            ai_mini_log: vec![(
                "Ankora AI".to_string(),
                "Merhaba. Sistem durumu, ayarlar veya uçbirim komutlarında yardımcı olabilirim."
                    .to_string(),
            )],
            dynamic_island_expanded: opts.open_island,
            lock_screen_active: opts.open_lock,
            lock_input: String::new(),
            lock_show_pass: false,
            lock_error: String::new(),
            confirm_power: None,
            settings_pane: SettingsPane::Appearance,
            welcome_step: 1,
            new_pin_input: String::new(),
            terminal_cwd: current_dir.clone(),
            current_dir,
            xdg,
            dir_entries,
            new_folder_name: String::new(),
            preview_title: String::new(),
            preview_body: None,
            show_trash: false,
            trash_entries: list_trash(),
            store_cat: "featured".to_string(),
            store_query: String::new(),
            store_items: filter_catalog("", "featured"),
            taskmgr_tab: 0,
            terminal_input: String::new(),
            terminal_lines: vec![
                "Ayaz Uçbirim (saf Rust, kabuk yorumlayıcısı olmadan doğrudan yürütme)".to_string(),
                "Örnek komutlar: uname -a, ls, free -m, df -h, uptime".to_string(),
            ],
            ai_input: String::new(),
            ai_messages: vec![(
                "Ankora AI".to_string(),
                "Yerel Ollama (127.0.0.1:11434) bağlantısı denetlenir; dış ağa veri gönderilmez."
                    .to_string(),
            )],
            notepad_content: text_editor::Content::with_text(
                "Ankora Linux 5.2 · AyazDE (saf Rust)\nNotlarınızı buraya yazabilirsiniz.\n",
            ),
            calc_expr: String::new(),
            calc_result: "0".to_string(),
            calc_history: Vec::new(),
            screenshot_last_path: String::new(),
            webapp_name_input: String::new(),
            webapp_url_input: String::new(),
            report_text: String::new(),
            tick_count: 0,
            config,
        };

        let task = if let Some(ms) = opts.exit_after_ms {
            Task::perform(
                async move {
                    tokio::time::sleep(Duration::from_millis(ms)).await;
                },
                |_| Message::ExitNow,
            )
        } else {
            Task::none()
        };
        (shell, task)
    }

    pub fn title(&self) -> String {
        if self.desktop_mode {
            "AyazDE Masaüstü".to_string()
        } else if let Some(win) = self.active_window {
            format!("Ayaz · {}", win.title())
        } else {
            "AyazDE · Ankora Linux".to_string()
        }
    }

    pub fn theme(&self) -> Theme {
        build_theme(self.config.face, self.config.theme)
    }

    pub fn view(&self) -> iced::Element<'_, Message> {
        crate::views::root_view(self)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let timer = iced::time::every(Duration::from_secs(2)).map(|_| Message::Tick);
        let keys = iced::keyboard::on_key_press(|key, modifiers| {
            map_shortcut(key, modifiers)
        });
        Subscription::batch([timer, keys])
    }

    pub fn active_desktop_window(&self) -> Option<&DesktopWindow> {
        let id = self.active_window?;
        self.open_windows
            .iter()
            .find(|w| w.id == id && !w.minimized && w.workspace == self.config.active_workspace)
    }

    pub fn close_overlays(&mut self) {
        self.start_menu_open = false;
        self.quick_settings_open = false;
        self.calendar_open = false;
        self.spotlight_open = false;
        self.ai_mini_open = false;
        self.dynamic_island_expanded = false;
        self.confirm_power = None;
    }

    pub fn open_window(&mut self, id: WindowId) {
        self.close_overlays();
        if let Some(win) = self.open_windows.iter_mut().find(|w| w.id == id) {
            win.minimized = false;
            win.workspace = self.config.active_workspace;
        } else {
            self.open_windows.push(DesktopWindow {
                id,
                workspace: self.config.active_workspace,
                minimized: false,
                maximized: false,
                snap: WindowSnap::Center,
            });
        }
        self.active_window = Some(id);
        match id {
            WindowId::Files => self.reload_dir(),
            WindowId::Store => {
                self.installed_pkgs = installed_packages_set();
                self.store_items = filter_catalog(&self.store_query, &self.store_cat);
            }
            WindowId::TaskMgr => {
                self.processes = list_processes(24);
                self.services = list_core_services();
            }
            WindowId::Doctor => self.doctor = run_system_doctor(),
            WindowId::Updater => self.update_summary = check_updates(),
            WindowId::PhoneConnect => self.phone = phone_connect_status(),
            WindowId::GamingHub => self.gaming = gaming_hub_status(),
            WindowId::WebAppStore => self.webapps = list_webapps(),
            WindowId::Flasher => self.flash_targets = list_usb_flash_targets(),
            WindowId::Settings => {
                self.displays = list_displays();
                self.drives = list_storage_devices();
                self.snapshots = list_system_snapshots();
                self.hardware = scan_hardware_devices();
                self.users = list_system_users();
            }
            _ => {}
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Tick => {
                self.tick_count = self.tick_count.wrapping_add(1);
                self.clock = current_clock_info();
                self.telemetry = collect_telemetry();
                if self.tick_count % 3 == 0 {
                    self.power = read_power_status();
                    self.media = read_mpris_status();
                    self.network = read_network_state();
                }
                if self.tick_count % 5 == 0 {
                    self.native_windows = list_x11_windows();
                    if self.active_window == Some(WindowId::TaskMgr) {
                        self.processes = list_processes(24);
                    }
                }
            }
            Message::ExitNow => {
                return iced::exit();
            }
            Message::RefreshAll => {
                self.telemetry = collect_telemetry();
                self.power = read_power_status();
                self.network = read_network_state();
                self.bluetooth = read_bluetooth_state();
                self.audio = read_audio_state();
                self.services = list_core_services();
                self.processes = list_processes(24);
                self.displays = list_displays();
                self.drives = list_storage_devices();
                self.installed_apps = scan_xdg_applications();
                self.reload_dir();
                self.status_line = "Sistem verileri yenilendi".to_string();
            }
            Message::OpenWindow(id) => {
                self.open_window(id);
                self.status_line = format!("{} açıldı", id.title());
            }
            Message::CloseWindow(id) => {
                self.open_windows.retain(|w| w.id != id);
                if self.active_window == Some(id) {
                    self.active_window = self
                        .open_windows
                        .iter()
                        .rev()
                        .find(|w| !w.minimized && w.workspace == self.config.active_workspace)
                        .map(|w| w.id);
                }
            }
            Message::MinimizeWindow(id) => {
                if let Some(win) = self.open_windows.iter_mut().find(|w| w.id == id) {
                    win.minimized = true;
                }
                if self.active_window == Some(id) {
                    self.active_window = self
                        .open_windows
                        .iter()
                        .rev()
                        .find(|w| !w.minimized && w.workspace == self.config.active_workspace)
                        .map(|w| w.id);
                }
            }
            Message::ToggleMaximize(id) => {
                if let Some(win) = self.open_windows.iter_mut().find(|w| w.id == id) {
                    win.maximized = !win.maximized;
                    win.snap = if win.maximized {
                        WindowSnap::Full
                    } else {
                        WindowSnap::Center
                    };
                }
            }
            Message::SnapWindow(id, snap) => {
                if let Some(win) = self.open_windows.iter_mut().find(|w| w.id == id) {
                    win.snap = snap;
                    win.maximized = snap == WindowSnap::Full;
                }
            }
            Message::ShowDesktop => {
                let any_visible = self
                    .open_windows
                    .iter()
                    .any(|w| !w.minimized && w.workspace == self.config.active_workspace);
                for win in &mut self.open_windows {
                    if win.workspace == self.config.active_workspace {
                        win.minimized = any_visible;
                    }
                }
                if any_visible {
                    self.active_window = None;
                } else {
                    self.active_window = self
                        .open_windows
                        .iter()
                        .rev()
                        .find(|w| w.workspace == self.config.active_workspace)
                        .map(|w| w.id);
                }
                let _ = wm_show_desktop(any_visible);
            }
            Message::CycleWorkspace => {
                let next = if self.config.active_workspace >= 4 {
                    1
                } else {
                    self.config.active_workspace + 1
                };
                self.set_workspace(next);
            }
            Message::SetWorkspace(ws) => self.set_workspace(ws),
            Message::SelectFace(face) => {
                self.config.apply_face(face);
                self.assets.ensure_wallpaper(&self.config.wallpaper);
                self.save_cfg();
                self.status_line = format!("Arayüz yüzü değiştirildi: {}", face.label());
            }
            Message::ToggleTheme => {
                let next = match self.config.theme {
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                };
                self.config.set_theme_mode(next);
                self.assets.ensure_wallpaper(&self.config.wallpaper);
                self.save_cfg();
            }
            Message::SetThemeMode(mode) => {
                self.config.set_theme_mode(mode);
                self.assets.ensure_wallpaper(&self.config.wallpaper);
                self.save_cfg();
            }
            Message::TogglePanelPosition => {
                self.config.panel_position = match self.config.panel_position {
                    PanelPosition::Bottom => PanelPosition::Top,
                    PanelPosition::Top => PanelPosition::Bottom,
                };
                self.save_cfg();
            }
            Message::ToggleTaskbarAlign => {
                self.config.taskbar_align = match self.config.taskbar_align {
                    TaskbarAlign::Center => TaskbarAlign::Left,
                    TaskbarAlign::Left => TaskbarAlign::Center,
                };
                self.save_cfg();
            }
            Message::SetTaskbarHeight(h) => {
                self.config.taskbar_height = h.clamp(36, 60);
                self.save_cfg();
            }
            Message::SetCornerRadius(r) => {
                self.config.corner_radius = r.clamp(6, 14);
                self.save_cfg();
            }
            Message::SetRamBudget(mb) => {
                self.config.ram_budget_mb = mb.clamp(256, 2048);
                self.save_cfg();
            }
            Message::ToggleDynamicIsland => {
                self.config.dynamic_island_enabled = !self.config.dynamic_island_enabled;
                if !self.config.dynamic_island_enabled {
                    self.dynamic_island_expanded = false;
                }
                self.save_cfg();
            }
            Message::ToggleIslandExpanded => {
                self.dynamic_island_expanded = !self.dynamic_island_expanded;
            }
            Message::ToggleDnd => {
                self.config.dnd_mode = !self.config.dnd_mode;
                self.save_cfg();
            }
            Message::ToggleNightLight => {
                self.config.night_light = !self.config.night_light;
                let _ = apply_night_light(self.config.night_light, self.config.night_light_temp);
                self.save_cfg();
            }
            Message::ToggleBatterySaver => {
                self.config.battery_saver = !self.config.battery_saver;
                let profile = if self.config.battery_saver {
                    PowerProfile::PowerSaver
                } else {
                    PowerProfile::Balanced
                };
                self.config.power_profile = profile;
                let _ = set_power_profile(profile);
                self.save_cfg();
            }
            Message::SetPowerProfile(p) => {
                self.config.power_profile = p;
                self.config.battery_saver = p == PowerProfile::PowerSaver;
                let _ = set_power_profile(p);
                self.save_cfg();
            }
            Message::ToggleStartMenu => {
                let next = !self.start_menu_open;
                self.close_overlays();
                self.start_menu_open = next;
            }
            Message::SelectStartCat(cat) => {
                self.start_cat = cat;
            }
            Message::StartQueryChanged(q) => {
                self.start_query = q;
            }
            Message::ToggleQuickSettings => {
                let next = !self.quick_settings_open;
                self.close_overlays();
                self.quick_settings_open = next;
            }
            Message::ToggleCalendar => {
                let next = !self.calendar_open;
                self.close_overlays();
                self.calendar_open = next;
            }
            Message::CalPrevMonth => {
                if self.cal_month == 1 {
                    self.cal_month = 12;
                    self.cal_year -= 1;
                } else {
                    self.cal_month -= 1;
                }
            }
            Message::CalNextMonth => {
                if self.cal_month == 12 {
                    self.cal_month = 1;
                    self.cal_year += 1;
                } else {
                    self.cal_month += 1;
                }
            }
            Message::ToggleSpotlight => {
                let next = !self.spotlight_open;
                self.close_overlays();
                self.spotlight_open = next;
            }
            Message::SpotlightQueryChanged(q) => {
                self.spotlight_query = q;
            }
            Message::ToggleAiMini => {
                let next = !self.ai_mini_open;
                self.close_overlays();
                self.ai_mini_open = next;
            }
            Message::AiMiniInputChanged(v) => {
                self.ai_mini_input = v;
            }
            Message::AiMiniSend(prompt) => {
                let clean = prompt.trim().to_string();
                if !clean.is_empty() {
                    self.ai_mini_log.push(("Siz".to_string(), clean.clone()));
                    let reply = self.reply_local_ai(&clean);
                    self.ai_mini_log.push(("Ankora AI".to_string(), reply));
                    self.ai_mini_input.clear();
                }
            }
            Message::CloseOverlays => {
                if self.preview_body.is_some() {
                    self.preview_body = None;
                } else {
                    self.close_overlays();
                }
            }
            Message::ClearNotifications => {
                self.notifications.clear();
            }
            Message::VolumeChanged(v) => {
                self.audio.volume_percent = v.min(100);
                let _ = set_volume_percent(self.audio.volume_percent);
            }
            Message::ToggleMute => {
                self.audio.muted = !self.audio.muted;
                let _ = toggle_mute();
            }
            Message::BrightnessChanged(v) => {
                self.power.brightness_percent = v.clamp(20, 100);
                let _ = set_brightness_percent(self.power.brightness_percent);
            }
            Message::ToggleWifi => {
                let next = !self.network.wifi_enabled;
                let _ = set_wifi_enabled(next);
                self.network = read_network_state();
            }
            Message::ScanWifi => {
                self.wifi_list = scan_wifi_networks();
            }
            Message::ToggleBluetooth => {
                let next = !self.bluetooth.powered;
                let _ = set_bluetooth_enabled(next);
                self.bluetooth = read_bluetooth_state();
            }
            Message::MprisCommand(cmd) => {
                let _ = send_mpris_command(cmd);
                self.media = read_mpris_status();
            }
            Message::TrimHeap => {
                let trimmed = trim_process_heap();
                self.telemetry = collect_telemetry();
                self.status_line = if trimmed {
                    format!("Bellek boşaltıldı (RSS: {:.1} MB)", self.telemetry.self_rss_mb)
                } else {
                    format!("Bellek ölçümü yenilendi (RSS: {:.1} MB)", self.telemetry.self_rss_mb)
                };
            }
            Message::LaunchExternal(exec) => {
                self.close_overlays();
                match launch_app_detached(&exec) {
                    Ok(()) => self.status_line = format!("Başlatıldı: {exec}"),
                    Err(e) => self.status_line = format!("Başlatılamadı: {e}"),
                }
            }
            Message::SetSettingsPane(pane) => {
                self.settings_pane = pane;
            }
            Message::WelcomeStep(step) => {
                self.welcome_step = step.clamp(1, 5);
            }
            Message::FinishWelcome => {
                self.config.first_run_completed = true;
                self.save_cfg();
                self.open_windows.retain(|w| w.id != WindowId::Welcome);
                self.active_window = None;
                self.status_line = "Karşılayıcı tamamlandı".to_string();
            }
            Message::NavigateDir(path) => {
                self.show_trash = false;
                self.current_dir = path;
                self.reload_dir();
            }
            Message::NavigateUp => {
                self.show_trash = false;
                if let Some(parent) = self.current_dir.parent() {
                    self.current_dir = parent.to_path_buf();
                    self.reload_dir();
                }
            }
            Message::ToggleHiddenFiles => {
                self.config.show_hidden_files = !self.config.show_hidden_files;
                self.save_cfg();
                self.reload_dir();
            }
            Message::NewFolderNameChanged(name) => {
                self.new_folder_name = name;
            }
            Message::CreateNewFolder => {
                match create_directory(&self.current_dir, &self.new_folder_name) {
                    Ok(_) => {
                        self.new_folder_name.clear();
                        self.reload_dir();
                        self.status_line = "Klasör oluşturuldu".to_string();
                    }
                    Err(e) => self.status_line = format!("Hata: {e}"),
                }
            }
            Message::TrashPath(path) => match move_to_trash(&path) {
                Ok(_) => {
                    self.reload_dir();
                    self.trash_entries = list_trash();
                    self.status_line = "Çöp kutusuna taşındı".to_string();
                }
                Err(e) => self.status_line = format!("Taşınamadı: {e}"),
            },
            Message::PreviewFile(path) => {
                self.preview_title = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Önizleme")
                    .to_string();
                match quick_look_text(&path) {
                    Ok(body) => self.preview_body = Some(body),
                    Err(e) => self.preview_body = Some(format!("Önizleme açılamadı: {e}")),
                }
            }
            Message::ClosePreview => {
                self.preview_body = None;
            }
            Message::OpenExternalPath(target) => {
                if let Err(e) = open_path_or_uri(&target) {
                    self.status_line = format!("Açılamadı: {e}");
                }
            }
            Message::RefreshTrash => {
                self.show_trash = true;
                self.trash_entries = list_trash();
            }
            Message::RestoreTrash(idx) => {
                if let Some(entry) = self.trash_entries.get(idx).cloned() {
                    match restore_trash_item(&entry) {
                        Ok(()) => {
                            self.trash_entries = list_trash();
                            self.status_line = "Dosya geri yüklendi".to_string();
                        }
                        Err(e) => self.status_line = format!("Geri yüklenemedi: {e}"),
                    }
                }
            }
            Message::EmptyTrash => match empty_trash() {
                Ok(n) => {
                    self.trash_entries.clear();
                    self.status_line = format!("Çöp kutusu boşaltıldı ({n} öğe)");
                }
                Err(e) => self.status_line = format!("Boşaltılamadı: {e}"),
            },
            Message::MountDrive(dev) => {
                match mount_device(&dev) {
                    Ok(()) => self.status_line = format!("{dev} bağlandı"),
                    Err(e) => self.status_line = format!("Bağlanamadı: {e}"),
                }
                self.drives = list_storage_devices();
            }
            Message::UnmountDrive(dev) => {
                match unmount_device(&dev) {
                    Ok(()) => self.status_line = format!("{dev} ayrıldı"),
                    Err(e) => self.status_line = format!("Ayrılamadı: {e}"),
                }
                self.drives = list_storage_devices();
            }
            Message::EjectDrive(dev) => {
                match eject_device(&dev) {
                    Ok(()) => self.status_line = format!("{dev} güvenle çıkarıldı"),
                    Err(e) => self.status_line = format!("Çıkarılamadı: {e}"),
                }
                self.drives = list_storage_devices();
            }
            Message::StoreCategory(cat) => {
                self.store_cat = cat;
                self.store_items = filter_catalog(&self.store_query, &self.store_cat);
            }
            Message::StoreQueryChanged(q) => {
                self.store_query = q;
                self.store_items = filter_catalog(&self.store_query, &self.store_cat);
            }
            Message::StoreAction(action, pkg) => {
                match run_pkg_action(action, &pkg) {
                    Ok(msg) => self.status_line = msg,
                    Err(e) => self.status_line = format!("Paket işlemi hatası: {e}"),
                }
                self.installed_pkgs = installed_packages_set();
            }
            Message::TaskMgrTab(tab) => {
                self.taskmgr_tab = tab;
            }
            Message::KillPid(pid) => match kill_process(pid) {
                Ok(()) => {
                    self.processes = list_processes(24);
                    self.status_line = format!("Süreç ({pid}) sonlandırıldı");
                }
                Err(e) => self.status_line = format!("{e}"),
            },
            Message::TerminalInputChanged(v) => {
                self.terminal_input = v;
            }
            Message::TerminalSubmit => {
                let cmd = std::mem::take(&mut self.terminal_input);
                self.exec_terminal(&cmd);
            }
            Message::TerminalQuick(cmd) => {
                self.exec_terminal(&cmd);
            }
            Message::TerminalClear => {
                self.terminal_lines.clear();
            }
            Message::AiInputChanged(v) => {
                self.ai_input = v;
            }
            Message::AiSend => {
                let prompt = std::mem::take(&mut self.ai_input);
                if !prompt.trim().is_empty() {
                    self.ai_messages.push(("Siz".to_string(), prompt.clone()));
                    let reply = self.reply_local_ai(&prompt);
                    self.ai_messages.push(("Ankora AI".to_string(), reply));
                }
            }
            Message::AiQuickPrompt(prompt) => {
                self.ai_messages.push(("Siz".to_string(), prompt.clone()));
                let reply = self.reply_local_ai(&prompt);
                self.ai_messages.push(("Ankora AI".to_string(), reply));
            }
            Message::AiCheckOllama => {
                self.ollama =
                    check_ollama_local(&self.config.ollama_host, self.telemetry.mem_total_mb);
                self.status_line = self.ollama.note.clone();
            }
            Message::NotepadAction(action) => {
                self.notepad_content.perform(action);
            }
            Message::NotepadClear => {
                self.notepad_content = text_editor::Content::new();
            }
            Message::CalcKey(ch) => {
                if self.calc_expr.len() < 48 {
                    self.calc_expr.push(ch);
                }
            }
            Message::CalcClear => {
                self.calc_expr.clear();
                self.calc_result = "0".to_string();
            }
            Message::CalcBackspace => {
                self.calc_expr.pop();
            }
            Message::CalcEval => self.eval_calc(),
            Message::TakeScreenshot => match take_screenshot_file() {
                Ok(path) => {
                    self.screenshot_last_path = path.to_string_lossy().to_string();
                    self.status_line = format!("Ekran görüntüsü kaydedildi: {}", self.screenshot_last_path);
                }
                Err(e) => self.status_line = format!("{e}"),
            },
            Message::CheckUpdates => {
                self.update_summary = check_updates();
                self.status_line = self.update_summary.note.clone();
            }
            Message::LaunchCalamares => match launch_calamares_installer() {
                Ok(()) => self.status_line = "Calamares kurulum sihirbazı başlatıldı".to_string(),
                Err(e) => self.status_line = format!("{e}"),
            },
            Message::WebAppNameChanged(v) => self.webapp_name_input = v,
            Message::WebAppUrlChanged(v) => self.webapp_url_input = v,
            Message::WebAppAdd => {
                match add_webapp(&self.webapp_name_input, &self.webapp_url_input) {
                    Ok(_) => {
                        self.webapp_name_input.clear();
                        self.webapp_url_input.clear();
                        self.webapps = list_webapps();
                        self.status_line = "Web uygulaması eklendi".to_string();
                    }
                    Err(e) => self.status_line = format!("{e}"),
                }
            }
            Message::WebAppRemove(id) => {
                let _ = remove_webapp(&id);
                self.webapps = list_webapps();
            }
            Message::ApplyKeyboard(layout) => match apply_keyboard_layout(layout) {
                Ok(()) => {
                    self.config.keyboard_layout = layout.to_string();
                    self.region.keyboard = layout.to_string();
                    self.save_cfg();
                    self.status_line = format!("Klavye düzeni uygulandı: {layout}");
                }
                Err(e) => self.status_line = format!("{e}"),
            },
            Message::ApplyTimezone(tz) => match apply_timezone(tz) {
                Ok(()) => {
                    self.config.timezone = tz.to_string();
                    self.region.timezone = tz.to_string();
                    self.save_cfg();
                }
                Err(e) => self.status_line = format!("{e}"),
            },
            Message::ApplyLanguage(lang) => match apply_language(lang) {
                Ok(()) => {
                    self.config.language = lang.to_string();
                    self.region.language = lang.to_string();
                    self.save_cfg();
                }
                Err(e) => self.status_line = format!("{e}"),
            },
            Message::LockScreen => {
                self.close_overlays();
                self.lock_screen_active = true;
                self.lock_input.clear();
                self.lock_error.clear();
            }
            Message::LockInputChanged(v) => {
                self.lock_input = v;
                self.lock_error.clear();
            }
            Message::ToggleLockShowPass => {
                self.lock_show_pass = !self.lock_show_pass;
            }
            Message::LockSubmit => {
                if self.config.lock_pin_hash.is_empty()
                    || verify_lock_pin(
                        &self.lock_input,
                        &self.config.lock_pin_salt,
                        &self.config.lock_pin_hash,
                    )
                {
                    self.lock_screen_active = false;
                    self.lock_input.clear();
                    self.lock_error.clear();
                } else {
                    self.lock_error = "PIN eşleşmedi".to_string();
                }
            }
            Message::NewPinChanged(v) => {
                self.new_pin_input = v;
            }
            Message::SaveLockPin => {
                let pin = self.new_pin_input.trim();
                if pin.len() < 4 {
                    self.status_line = "PIN en az 4 karakter olmalı".to_string();
                } else {
                    let salt = format!("ankora-{}", self.username);
                    self.config.lock_pin_salt = salt.clone();
                    self.config.lock_pin_hash = hash_lock_pin(pin, &salt);
                    self.new_pin_input.clear();
                    self.save_cfg();
                    self.status_line = "Kilit ekranı PIN kaydı güncellendi".to_string();
                }
            }
            Message::ReportTextChanged(v) => self.report_text = v,
            Message::ReportCopyNote => {
                self.status_line =
                    "Geri bildirim taslağı hazır; paylaşım için github.com/Ankora-Linux/Ankora/issues"
                        .to_string();
            }
            Message::PowerRequest(action) => {
                match action {
                    PowerAction::Lock => {
                        self.close_overlays();
                        self.lock_screen_active = true;
                    }
                    PowerAction::Reboot | PowerAction::Poweroff => {
                        self.confirm_power = Some(action);
                    }
                    other => {
                        match execute_power_action(other) {
                            Ok(msg) => self.status_line = msg,
                            Err(e) => self.status_line = format!("{e}"),
                        }
                    }
                }
            }
            Message::PowerConfirm => {
                if let Some(action) = self.confirm_power.take() {
                    match execute_power_action(action) {
                        Ok(msg) => self.status_line = msg,
                        Err(e) => self.status_line = format!("{e}"),
                    }
                }
            }
            Message::PowerCancel => {
                self.confirm_power = None;
            }
            Message::NoOp => {}
        }
        Task::none()
    }

    pub fn filtered_spotlight(&self) -> Vec<(String, String, Message)> {
        let q = launcher_norm(&self.spotlight_query);
        let mut hits = Vec::new();
        for app in static_menu_apps() {
            if q.is_empty()
                || launcher_norm(app.name).contains(&q)
                || launcher_norm(app.desc).contains(&q)
            {
                let msg = if let Some(win) = app.window {
                    Message::OpenWindow(win)
                } else {
                    Message::LaunchExternal(app.exec.unwrap_or("").to_string())
                };
                hits.push((app.name.to_string(), app.desc.to_string(), msg));
            }
        }
        for pane in SettingsPane::ALL {
            if !q.is_empty() && launcher_norm(pane.label()).contains(&q) {
                hits.push((
                    pane.label().to_string(),
                    "Sistem Ayarları".to_string(),
                    Message::OpenWindow(WindowId::Settings),
                ));
            }
        }
        if q.len() >= 2 {
            for f in spotlight_search(&self.xdg.home, &self.spotlight_query)
                .into_iter()
                .take(8)
            {
                hits.push((
                    f.name,
                    f.path.to_string_lossy().to_string(),
                    Message::OpenExternalPath(f.path.to_string_lossy().to_string()),
                ));
            }
        }
        hits.truncate(12);
        hits
    }

    fn set_workspace(&mut self, ws: u8) {
        self.config.active_workspace = ws.clamp(1, 4);
        self.active_window = self
            .open_windows
            .iter()
            .rev()
            .find(|w| !w.minimized && w.workspace == self.config.active_workspace)
            .map(|w| w.id);
        let _ = wm_set_workspace(self.config.active_workspace);
        self.save_cfg();
    }

    fn reload_dir(&mut self) {
        self.dir_entries =
            list_directory(&self.current_dir, self.config.show_hidden_files).unwrap_or_default();
    }

    fn save_cfg(&self) {
        if self.persist_config {
            let _ = save_config_atomic(&self.config);
        }
    }

    fn exec_terminal(&mut self, raw: &str) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        self.terminal_lines.push(format!("$ {trimmed}"));
        match run_command_in_dir(&self.terminal_cwd, trimmed) {
            Ok(out) => {
                self.terminal_cwd = out.next_cwd;
                for line in out.stdout.lines().take(60) {
                    self.terminal_lines.push(line.to_string());
                }
                for line in out.stderr.lines().take(30) {
                    self.terminal_lines.push(format!("hata: {line}"));
                }
            }
            Err(e) => self.terminal_lines.push(format!("hata: {e}")),
        }
        if self.terminal_lines.len() > 200 {
            let drain = self.terminal_lines.len() - 200;
            self.terminal_lines.drain(0..drain);
        }
    }

    fn reply_local_ai(&mut self, prompt: &str) -> String {
        if self.ollama.reachable {
            match query_ollama_local(&self.config.ollama_host, &self.config.ollama_model, prompt) {
                Ok(ans) => return ans,
                Err(e) => {
                    return format!("Yerel Ollama yanıt veremedi: {e}");
                }
            }
        }
        let low = prompt.to_lowercase();
        if low.contains("sistem") || low.contains("ram") || low.contains("bellek") {
            format!(
                "Sistem: {} ({}) | RAM: {}/{} MB | Kabuk RSS: {:.1} MB | Çekirdek: {}",
                self.telemetry.os_name,
                self.telemetry.init_system,
                self.telemetry.mem_used_mb,
                self.telemetry.mem_total_mb,
                self.telemetry.self_rss_mb,
                self.telemetry.kernel_version
            )
        } else if low.contains("doktor") || low.contains("sorun") {
            let ok_count = self.doctor.checks.iter().filter(|c| c.ok).count();
            format!(
                "Sistem Doktoru: {}/{} denetim başarılı. Ayrıntı için Sistem Doktoru penceresini açabilirsiniz.",
                ok_count,
                self.doctor.checks.len()
            )
        } else {
            format!(
                "Yerel Ollama ({}) şu an kapalı. Kurulumdan sonra 'ollama pull {}' ile çevrimdışı sohbet edebilirsiniz.",
                self.config.ollama_host, self.ollama.recommended_model
            )
        }
    }

    pub fn eval_calc(&mut self) {
        let expr = self.calc_expr.trim();
        if expr.is_empty() {
            return;
        }
        match eval_arithmetic(expr) {
            Ok(val) => {
                let formatted = if val.fract().abs() < 1e-9 {
                    format!("{val:.0}")
                } else {
                    format!("{val:.6}")
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                };
                self.calc_history.insert(0, format!("{expr} = {formatted}"));
                self.calc_history.truncate(8);
                self.calc_result = formatted;
                self.calc_expr = self.calc_result.clone();
            }
            Err(msg) => {
                self.calc_result = msg.to_string();
            }
        }
    }
}

fn map_shortcut(key: Key, modifiers: Modifiers) -> Option<Message> {
    if key == Key::Named(Named::Escape) {
        return Some(Message::CloseOverlays);
    }
    if key == Key::Named(Named::F5) {
        return Some(Message::RefreshAll);
    }
    if modifiers.control() && key == Key::Named(Named::Space) {
        return Some(Message::ToggleStartMenu);
    }
    if modifiers.alt() && key == Key::Named(Named::Space) {
        return Some(Message::ToggleSpotlight);
    }
    if let Key::Character(ref s) = key {
        let ch = s.to_ascii_lowercase();
        if modifiers.control() {
            return match ch.as_str() {
                "q" => Some(Message::ToggleQuickSettings),
                "t" => Some(Message::ToggleTheme),
                "l" => Some(Message::LockScreen),
                "1" => Some(Message::SetWorkspace(1)),
                "2" => Some(Message::SetWorkspace(2)),
                "3" => Some(Message::SetWorkspace(3)),
                "4" => Some(Message::SetWorkspace(4)),
                _ => None,
            };
        }
        if modifiers.alt() {
            return match ch.as_str() {
                "1" => Some(Message::OpenWindow(WindowId::Files)),
                "2" => Some(Message::OpenWindow(WindowId::Store)),
                "3" => Some(Message::OpenWindow(WindowId::Terminal)),
                "4" => Some(Message::OpenWindow(WindowId::Ai)),
                "5" => Some(Message::OpenWindow(WindowId::TaskMgr)),
                "6" => Some(Message::OpenWindow(WindowId::Settings)),
                "7" => Some(Message::OpenWindow(WindowId::Doctor)),
                _ => None,
            };
        }
    }
    None
}

pub fn eval_arithmetic(input: &str) -> Result<f64, &'static str> {
    let bytes: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    if bytes.is_empty() {
        return Err("0");
    }
    let mut pos = 0usize;
    let val = parse_expr(&bytes, &mut pos)?;
    if pos != bytes.len() || !val.is_finite() {
        return Err("Geçersiz ifade");
    }
    Ok(val)
}

fn parse_expr(chars: &[char], pos: &mut usize) -> Result<f64, &'static str> {
    let mut left = parse_term(chars, pos)?;
    while *pos < chars.len() {
        match chars[*pos] {
            '+' => {
                *pos += 1;
                left += parse_term(chars, pos)?;
            }
            '-' => {
                *pos += 1;
                left -= parse_term(chars, pos)?;
            }
            _ => break,
        }
    }
    Ok(left)
}

fn parse_term(chars: &[char], pos: &mut usize) -> Result<f64, &'static str> {
    let mut left = parse_factor(chars, pos)?;
    while *pos < chars.len() {
        match chars[*pos] {
            '*' | 'x' | 'X' => {
                *pos += 1;
                left *= parse_factor(chars, pos)?;
            }
            '/' => {
                *pos += 1;
                let rhs = parse_factor(chars, pos)?;
                if rhs.abs() < 1e-12 {
                    return Err("Sıfıra bölünemez");
                }
                left /= rhs;
            }
            _ => break,
        }
    }
    Ok(left)
}

fn parse_factor(chars: &[char], pos: &mut usize) -> Result<f64, &'static str> {
    if *pos >= chars.len() {
        return Err("Eksik sayı");
    }
    if chars[*pos] == '-' {
        *pos += 1;
        return Ok(-parse_factor(chars, pos)?);
    }
    if chars[*pos] == '+' {
        *pos += 1;
        return parse_factor(chars, pos);
    }
    let start = *pos;
    while *pos < chars.len() && (chars[*pos].is_ascii_digit() || chars[*pos] == '.') {
        *pos += 1;
    }
    if start == *pos {
        return Err("Geçersiz karakter");
    }
    let num_str: String = chars[start..*pos].iter().collect();
    let mut val = num_str.parse::<f64>().map_err(|_| "Sayı hatası")?;
    if *pos < chars.len() && chars[*pos] == '%' {
        *pos += 1;
        val /= 100.0;
    }
    Ok(val)
}

pub fn current_clock_info() -> ClockInfo {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    // Europe/Istanbul sabit UTC+3
    let local_secs = secs + 3 * 3600;
    let days = local_secs.div_euclid(86_400);
    let secs_of_day = local_secs.rem_euclid(86_400);
    let hour = secs_of_day / 3600;
    let minute = (secs_of_day % 3600) / 60;
    let (year, month, day) = civil_from_days(days);
    let wday_idx = ((days + 4).rem_euclid(7)) as usize;
    let weekday_tr = [
        "Pazar",
        "Pazartesi",
        "Salı",
        "Çarşamba",
        "Perşembe",
        "Cuma",
        "Cumartesi",
    ][wday_idx];
    let month_tr = month_name_tr(month);
    let month_short = match month {
        1 => "Oca",
        2 => "Şub",
        3 => "Mar",
        4 => "Nis",
        5 => "May",
        6 => "Haz",
        7 => "Tem",
        8 => "Ağu",
        9 => "Eyl",
        10 => "Eki",
        11 => "Kas",
        _ => "Ara",
    };
    let wday_short = match wday_idx {
        0 => "Paz",
        1 => "Pzt",
        2 => "Sal",
        3 => "Çar",
        4 => "Per",
        5 => "Cum",
        _ => "Cmt",
    };
    ClockInfo {
        time_hm: format!("{hour:02}:{minute:02}"),
        date_short: format!("{wday_short}, {day} {month_short}"),
        date_full: format!("{day} {month_tr} {year}, {weekday_tr}"),
        year,
        month,
        day,
    }
}

pub fn month_name_tr(month: u32) -> &'static str {
    match month {
        1 => "Ocak",
        2 => "Şubat",
        3 => "Mart",
        4 => "Nisan",
        5 => "Mayıs",
        6 => "Haziran",
        7 => "Temmuz",
        8 => "Ağustos",
        9 => "Eylül",
        10 => "Ekim",
        11 => "Kasım",
        _ => "Aralık",
    }
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

pub fn first_weekday_mon0(year: i32, month: u32) -> usize {
    let days = days_from_civil(year, month, 1);
    let sun0 = ((days + 4).rem_euclid(7)) as usize;
    (sun0 + 6) % 7
}

fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y + if m <= 2 { 1 } else { 0 };
    (year as i32, m as u32, d as u32)
}

fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = i64::from(y) - if m <= 2 { 1 } else { 0 };
    let era = y.div_euclid(400);
    let yoe = (y - era * 400) as u64;
    let m = u64::from(m);
    let d = u64::from(d);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe as i64 - 719_468
}

pub fn run_smoke_test() -> Result<String, String> {
    let (mut app, _) = AyazShell::new(StartupOptions::default());
    app.persist_config = false;

    for face in FaceId::ALL {
        let _ = app.update(Message::SelectFace(face));
        if app.config.face != face {
            return Err(format!("Yüz geçişi başarısız: {face:?}"));
        }
    }
    let _ = app.update(Message::SelectFace(FaceId::Arduvaz));
    let _ = app.update(Message::ToggleTheme);
    let _ = app.update(Message::ToggleTheme);

    let _ = app.update(Message::ToggleStartMenu);
    if !app.start_menu_open {
        return Err("Başlat menüsü açılmadı".to_string());
    }
    for cat in MenuCategory::ALL {
        let _ = app.update(Message::SelectStartCat(cat));
    }
    let _ = app.update(Message::ToggleQuickSettings);
    if !app.quick_settings_open || app.start_menu_open {
        return Err("Hızlı ayarlar geçişi hatalı".to_string());
    }
    let _ = app.update(Message::ToggleCalendar);
    let prev_m = app.cal_month;
    let _ = app.update(Message::CalPrevMonth);
    if app.cal_month == prev_m {
        return Err("Takvim ay geçişi başarısız".to_string());
    }
    let _ = app.update(Message::ToggleIslandExpanded);
    if !app.dynamic_island_expanded {
        return Err("Dinamik ada genişlemedi".to_string());
    }
    let _ = app.update(Message::CloseOverlays);

    for win in WindowId::ALL {
        let _ = app.update(Message::OpenWindow(win));
        if app.active_window != Some(win) {
            return Err(format!("Pencere açılamadı: {win:?}"));
        }
        let _ = app.update(Message::CloseWindow(win));
    }

    let _ = app.update(Message::CalcClear);
    for ch in ['1', '2', '+', '3', '0'] {
        let _ = app.update(Message::CalcKey(ch));
    }
    let _ = app.update(Message::CalcEval);
    if app.calc_result != "42" {
        return Err(format!("Hesap makinesi hatası: beklenen 42, çıkan {}", app.calc_result));
    }

    let _ = app.update(Message::NewPinChanged("2468".to_string()));
    let _ = app.update(Message::SaveLockPin);
    let _ = app.update(Message::LockScreen);
    let _ = app.update(Message::LockInputChanged("0000".to_string()));
    let _ = app.update(Message::LockSubmit);
    if !app.lock_screen_active {
        return Err("Yanlış PIN ile kilit açıldı".to_string());
    }
    let _ = app.update(Message::LockInputChanged("2468".to_string()));
    let _ = app.update(Message::LockSubmit);
    if app.lock_screen_active {
        return Err("Doğru PIN ile kilit açılamadı".to_string());
    }

    Ok(format!(
        "SMOKE_OK faces={} windows={} menu_cats={} settings_panes={} calc=42 pin_lock=ok doctor_checks={}",
        FaceId::ALL.len(),
        WindowId::ALL.len(),
        MenuCategory::ALL.len(),
        SettingsPane::ALL.len(),
        app.doctor.checks.len()
    ))
}
