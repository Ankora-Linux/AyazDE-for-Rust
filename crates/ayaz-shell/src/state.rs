use crate::assets;
use ayaz_core::{
    clamp_ram_budget, AppEntry, AppLauncher, AudioController, AyazConfig, BatteryStatus,
    BluetoothStatus, BrightnessController, DisplayManager, DriveInfo, FaceId, FileEntry,
    FileManager, KeyboardLayout, MonitorInfo, NetworkStatus, OllamaStatus, PackageStore,
    PowerAction, ProcessInfo, SafeTerminal, ServiceInfo, ShelfEdge, StoreCatalogItem,
    SystemController, SystemTelemetry, TelemetryCollector, ThemePreset, UserPlace, WallpaperId,
};
use chrono::{Datelike, Local};
use iced::widget::{image, text_editor, text_input};
use iced::{Size, Task};
use std::path::PathBuf;

pub const COMPACT_WIDTH_THRESHOLD: f32 = 960.0;

pub fn start_search_id() -> text_input::Id {
    text_input::Id::new("ayaz-start-search")
}

pub fn command_search_id() -> text_input::Id {
    text_input::Id::new("ayaz-command-search")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowId {
    Files,
    Settings,
    Welcome,
    TaskMgr,
    Store,
    Terminal,
    Notepad,
    Calculator,
    Ai,
    Updater,
    GamingHub,
    WebAppStore,
    PhoneConnect,
    Guide,
}

impl WindowId {
    pub fn from_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "files" | "dosyalar" => Some(Self::Files),
            "settings" | "ayarlar" => Some(Self::Settings),
            "welcome" | "karsilayici" => Some(Self::Welcome),
            "taskmgr" | "monitor" | "system" | "gorev" => Some(Self::TaskMgr),
            "store" | "magaza" => Some(Self::Store),
            "terminal" | "ucbirim" => Some(Self::Terminal),
            "notepad" | "not" => Some(Self::Notepad),
            "calc" | "calculator" | "hesap" => Some(Self::Calculator),
            "ai" | "asistan" => Some(Self::Ai),
            "updater" | "guncelle" => Some(Self::Updater),
            "gaming" | "oyun" => Some(Self::GamingHub),
            "webapp" | "web" => Some(Self::WebAppStore),
            "phone" | "telefon" => Some(Self::PhoneConnect),
            "guide" | "rehber" => Some(Self::Guide),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Files => "Dosyalar",
            Self::Settings => "Sistem Ayarları",
            Self::Welcome => "Ankora Karşılayıcı",
            Self::TaskMgr => "Görev Yöneticisi",
            Self::Store => "Yazılım Mağazası",
            Self::Terminal => "Ayaz Uçbirim",
            Self::Notepad => "Not Defteri",
            Self::Calculator => "Hesap Makinesi",
            Self::Ai => "Ankora AI",
            Self::Updater => "Sistem Güncelleyici",
            Self::GamingHub => "Oyun Merkezi",
            Self::WebAppStore => "Web Mağazası",
            Self::PhoneConnect => "Telefon Bağlantısı",
            Self::Guide => "Sistem Rehberi",
        }
    }

    pub fn icon_bytes(self) -> Option<&'static [u8]> {
        match self {
            Self::Files => Some(assets::SVG_FILES),
            Self::Settings => Some(assets::SVG_SETTINGS),
            Self::Welcome => None,
            Self::TaskMgr => Some(assets::SVG_TASKMGR),
            Self::Store => None,
            Self::Terminal => Some(assets::SVG_TERMINAL),
            Self::Notepad => Some(assets::SVG_NOTES),
            Self::Calculator => Some(assets::SVG_APPS),
            Self::Ai => None,
            Self::Updater => Some(assets::SVG_UPDATER),
            Self::GamingHub => Some(assets::SVG_GAMING_HUB),
            Self::WebAppStore => Some(assets::SVG_WEBAPP_STORE),
            Self::PhoneConnect => Some(assets::SVG_PHONE_CONNECT),
            Self::Guide => Some(assets::SVG_FOLDER),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapZone {
    Center,
    LeftHalf,
    RightHalf,
    Maximized,
}

#[derive(Debug, Clone)]
pub struct AppWindow {
    pub id: WindowId,
    pub title: &'static str,
    pub minimized: bool,
    pub snap: SnapZone,
    pub workspace: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveOverlay {
    None,
    StartMenu,
    QuickSettings,
    NotificationCenter,
    Calendar,
    CommandPalette,
    WindowSwitcher,
    AiMini,
    SnapMenu(WindowId),
    DesktopContextMenu,
}

impl ActiveOverlay {
    pub fn from_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "start" | "launcher" | "menu" => Some(Self::StartMenu),
            "quick-settings" | "qs" => Some(Self::QuickSettings),
            "notifications" | "notif" => Some(Self::NotificationCenter),
            "calendar" | "cal" => Some(Self::Calendar),
            "command" | "cmd" => Some(Self::CommandPalette),
            "ai-mini" | "ai" => Some(Self::AiMini),
            "switcher" => Some(Self::WindowSwitcher),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsPane {
    Appearance,
    Display,
    PanelClock,
    AudioNotif,
    Network,
    Bluetooth,
    PowerKiosk,
    Storage,
    Hardware,
    Services,
    About,
    LockSecurity,
    Shortcuts,
    RegionLang,
    Recovery,
    Users,
}

impl SettingsPane {
    pub const ALL: [(Self, &'static str); 16] = [
        (Self::Appearance, "Görünüm ve Tema"),
        (Self::Display, "Ekran ve Görüntü"),
        (Self::PanelClock, "Alt Panel ve Saat"),
        (Self::AudioNotif, "Ses ve Bildirimler"),
        (Self::Network, "Ağ ve İnternet"),
        (Self::Bluetooth, "Bluetooth"),
        (Self::PowerKiosk, "Güç ve Kiosk"),
        (Self::Storage, "Depolama ve Disk"),
        (Self::Hardware, "Donanım ve Sürücü"),
        (Self::Services, "Geliştirici ve Servisler"),
        (Self::About, "Sistem ve Dağıtım"),
        (Self::LockSecurity, "Kilit Ekranı ve Güvenlik"),
        (Self::Shortcuts, "Klavye Kısayolları"),
        (Self::RegionLang, "Bölge ve Dil"),
        (Self::Recovery, "Kurtarma ve Yedek"),
        (Self::Users, "Kullanıcı Hesapları"),
    ];

    pub fn from_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "appearance" | "theme" | "gorunum" => Some(Self::Appearance),
            "display" | "ekran" => Some(Self::Display),
            "panel" | "clock" => Some(Self::PanelClock),
            "audio" | "ses" => Some(Self::AudioNotif),
            "network" | "ag" => Some(Self::Network),
            "bluetooth" | "bt" => Some(Self::Bluetooth),
            "power" | "guc" => Some(Self::PowerKiosk),
            "storage" | "disk" => Some(Self::Storage),
            "hardware" | "donanim" => Some(Self::Hardware),
            "services" | "servis" => Some(Self::Services),
            "about" | "hakkinda" => Some(Self::About),
            "lock" | "guvenlik" => Some(Self::LockSecurity),
            "shortcuts" | "kisayol" => Some(Self::Shortcuts),
            "region" | "dil" => Some(Self::RegionLang),
            "recovery" | "yedek" => Some(Self::Recovery),
            "users" | "kullanici" => Some(Self::Users),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartCategory {
    Favorites,
    All,
    Internet,
    Office,
    Media,
    Dev,
    Games,
    System,
    Settings,
}

impl StartCategory {
    pub const ALL: [(Self, &'static str); 9] = [
        (Self::Favorites, "Sık Kullanılanlar"),
        (Self::All, "Tüm Uygulamalar"),
        (Self::Internet, "İnternet"),
        (Self::Office, "Ofis"),
        (Self::Media, "Çoklu Ortam"),
        (Self::Dev, "Geliştirme"),
        (Self::Games, "Oyun"),
        (Self::System, "Sistem"),
        (Self::Settings, "Ayarlar"),
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinLauncherItem {
    pub id: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub category: StartCategory,
    pub favorite: bool,
    pub window: WindowId,
}

pub const BUILTIN_APPS: [BuiltinLauncherItem; 13] = [
    BuiltinLauncherItem {
        id: "files",
        title: "Dosyalar",
        subtitle: "Dosya Gezgini",
        category: StartCategory::System,
        favorite: true,
        window: WindowId::Files,
    },
    BuiltinLauncherItem {
        id: "store",
        title: "Mağaza",
        subtitle: "Paket Deposu",
        category: StartCategory::System,
        favorite: true,
        window: WindowId::Store,
    },
    BuiltinLauncherItem {
        id: "terminal",
        title: "Terminal",
        subtitle: "Güvenli Konsol",
        category: StartCategory::Dev,
        favorite: true,
        window: WindowId::Terminal,
    },
    BuiltinLauncherItem {
        id: "ai",
        title: "AI Asistan",
        subtitle: "Yerel Ollama Yardımcı",
        category: StartCategory::Dev,
        favorite: true,
        window: WindowId::Ai,
    },
    BuiltinLauncherItem {
        id: "notepad",
        title: "Not Defteri",
        subtitle: "Metin ve Kod",
        category: StartCategory::Office,
        favorite: true,
        window: WindowId::Notepad,
    },
    BuiltinLauncherItem {
        id: "settings",
        title: "Ayarlar",
        subtitle: "Ekran ve Sistem",
        category: StartCategory::Settings,
        favorite: true,
        window: WindowId::Settings,
    },
    BuiltinLauncherItem {
        id: "taskmgr",
        title: "Görev Yöneticisi",
        subtitle: "RAM ve Süreçler",
        category: StartCategory::System,
        favorite: true,
        window: WindowId::TaskMgr,
    },
    BuiltinLauncherItem {
        id: "welcome",
        title: "Karşılayıcı",
        subtitle: "İlk Kurulum Rehberi",
        category: StartCategory::Settings,
        favorite: true,
        window: WindowId::Welcome,
    },
    BuiltinLauncherItem {
        id: "phone",
        title: "Telefon Bağlantısı",
        subtitle: "KDE Connect Köprüsü",
        category: StartCategory::Internet,
        favorite: true,
        window: WindowId::PhoneConnect,
    },
    BuiltinLauncherItem {
        id: "webapp",
        title: "Web Mağazası",
        subtitle: "WebApp ve Siteler",
        category: StartCategory::Internet,
        favorite: true,
        window: WindowId::WebAppStore,
    },
    BuiltinLauncherItem {
        id: "gaming",
        title: "Oyun Merkezi",
        subtitle: "Proton ve Wine",
        category: StartCategory::Games,
        favorite: true,
        window: WindowId::GamingHub,
    },
    BuiltinLauncherItem {
        id: "calc",
        title: "Hesap Makinesi",
        subtitle: "Temel İşlemler",
        category: StartCategory::Office,
        favorite: true,
        window: WindowId::Calculator,
    },
    BuiltinLauncherItem {
        id: "updater",
        title: "Güncelleyici",
        subtitle: "Sistem Paketleri",
        category: StartCategory::System,
        favorite: true,
        window: WindowId::Updater,
    },
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceFilter {
    All,
    Active,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskMgrTab {
    Processes,
    Services,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeTone {
    Info,
    Error,
}

#[derive(Debug, Clone)]
pub struct NotificationItem {
    pub title: String,
    pub body: String,
    pub time: String,
}

#[derive(Debug, Clone, Default)]
pub struct StartupOptions {
    pub initial_face: Option<FaceId>,
    pub initial_theme: Option<ThemePreset>,
    pub initial_shelf: Option<ShelfEdge>,
    pub initial_window: Option<WindowId>,
    pub initial_settings_pane: Option<SettingsPane>,
    pub initial_overlay: Option<ActiveOverlay>,
    pub initial_lock: bool,
    pub initial_dynamic_island: Option<bool>,
    pub exit_after_ms: Option<u64>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    WindowResized(Size),
    KeyboardEscape,
    AutoExit,
    DismissNotice,

    // Workspace & Window Manager
    SwitchWorkspace(u8),
    OpenWindow(WindowId),
    ToggleWindowFromDock(WindowId),
    FocusWindow(WindowId),
    MinimizeWindow(WindowId),
    ToggleMaximizeWindow(WindowId),
    SnapWindow(WindowId, SnapZone),
    CloseWindow(WindowId),
    ShowDesktop,

    // Overlays
    ToggleOverlay(ActiveOverlay),
    CloseOverlay,
    SelectDesktopIcon(&'static str),
    ToggleDynamicIslandExpanded,

    // Face, Theme, Wallpaper & Shell Prefs
    SetFace(FaceId),
    SetThemePreset(ThemePreset),
    ToggleTheme,
    ToggleShelfEdge,
    SetShelfEdge(ShelfEdge),
    SetWallpaper(WallpaperId),
    SetKeyboardLayout(KeyboardLayout),
    SetRamBudget(u64),
    ToggleClockWidget,
    ToggleWeatherWidget,
    ToggleMemoryWidget,
    ToggleDynamicIsland,
    ToggleNightLight,
    ToggleFocusMode,
    ToggleBatterySaver,
    ToggleEcoRamMode,
    ToggleHideWelcome,
    SetVolume(u8),
    ToggleMute,
    SetBrightness(u8),
    RefreshSystem,

    // Weather
    ToggleWeatherEdit,
    WeatherCityDraftChanged(String),
    ApplyWeatherCity,

    // Start Menu & Command Palette
    SelectStartCategory(StartCategory),
    StartSearchChanged(String),
    LaunchFirstStartResult,
    LaunchExternalApp(usize),
    CommandQueryChanged(String),
    ExecuteFirstCommand,

    // Notifications & Calendar
    ClearNotifications,
    CalendarPrevMonth,
    CalendarNextMonth,

    // Lock Screen
    LockSession,
    LockPasswordChanged(String),
    UnlockSession,

    // Files
    NavigateDir(PathBuf),
    NavigateParent,
    OpenFile(PathBuf),
    FileFilterChanged(String),
    ToggleHiddenFiles,
    ToggleFilesViewMode,
    ToggleNewFolder,
    NewFolderNameChanged(String),
    CreateNewFolder,
    RefreshFiles,
    MountDrive(String),
    UnmountDrive(String),

    // Settings & Display
    SelectSettingsPane(SettingsPane),
    SettingsFilterChanged(String),
    SelectMonitor(String),
    SetPrimaryMonitor(String),
    SetMonitorMode(String, String),
    ConfirmDisplayChange,
    RevertDisplayChange,
    ServiceFilterChanged(String),
    SelectServiceStateFilter(ServiceFilter),

    // Welcome Wizard
    SetWelcomeStep(u8),

    // Task Manager
    SetTaskMgrTab(TaskMgrTab),

    // Store
    SelectStoreCategory(String),
    StoreQueryChanged(String),

    // Terminal
    TerminalInputChanged(String),
    RunTerminalCommand,
    RunTerminalQuick(String),
    OpenExternalTerminal,

    // Notepad
    NotepadAction(text_editor::Action),
    SaveNotepad,

    // Calculator
    CalcPress(String),

    // AI Assistant
    AiInputChanged(String),
    AiSendPrompt,
    RecheckOllama,

    // Power
    RequestPower(PowerAction),
    ConfirmPower,
    CancelPower,
}

pub struct AyazShell {
    pub config: AyazConfig,
    pub active_workspace: u8,
    pub open_windows: Vec<AppWindow>,
    pub active_overlay: ActiveOverlay,
    pub locked: bool,
    pub lock_password: String,
    pub selected_desktop_icon: Option<&'static str>,
    pub notifications: Vec<NotificationItem>,
    pub unread_notifs: usize,
    pub calendar_year: i32,
    pub calendar_month: u32,
    pub weather_edit_open: bool,
    pub weather_city_draft: String,
    pub dynamic_island_expanded: bool,

    pub start_category: StartCategory,
    pub start_search: String,
    pub cmd_query: String,
    pub apps: Vec<AppEntry>,

    pub user_places: Vec<UserPlace>,
    pub current_dir: PathBuf,
    pub files: Vec<FileEntry>,
    pub file_filter: String,
    pub selected_file: Option<PathBuf>,
    pub files_grid_mode: bool,
    pub new_folder_open: bool,
    pub new_folder_name: String,
    pub drives: Vec<DriveInfo>,

    pub settings_pane: SettingsPane,
    pub settings_filter: String,
    pub monitors: Vec<MonitorInfo>,
    pub selected_monitor: Option<String>,
    pub pending_display_revert: Option<(String, String, u8)>,
    pub services: Vec<ServiceInfo>,
    pub service_filter: String,
    pub service_state_filter: ServiceFilter,
    pub battery: BatteryStatus,
    pub network: NetworkStatus,
    pub bluetooth: BluetoothStatus,

    pub welcome_step: u8,
    pub taskmgr_tab: TaskMgrTab,
    pub processes: Vec<ProcessInfo>,
    pub store_category: String,
    pub store_query: String,
    pub store_items: Vec<StoreCatalogItem>,

    pub terminal_input: String,
    pub terminal_lines: Vec<String>,

    pub notepad_content: text_editor::Content,
    pub notepad_filename: String,
    pub notepad_dirty: bool,

    pub calc_display: String,
    pub calc_expr: String,
    pub calc_history: Vec<String>,

    pub ollama_online: bool,
    pub ai_input: String,
    pub ai_messages: Vec<(bool, String)>,

    pub telemetry: SystemTelemetry,
    pub clock_time: String,
    pub clock_date_long: String,
    pub clock_date_short: String,
    pub clock_day_num: u32,

    pub status_notice: Option<(NoticeTone, String)>,
    pub pending_power_confirm: Option<PowerAction>,
    pub window_width: f32,
    pub window_height: f32,
    pub exit_after_ms: Option<u64>,

    pub logo_handle: image::Handle,
    pub store_icon_handle: image::Handle,
    pub wallpaper_handle: image::Handle,

    persist_config: bool,
    collector: TelemetryCollector,
}

impl AyazShell {
    #[cfg(test)]
    pub fn init() -> Self {
        let mut shell = Self::init_with_options(StartupOptions::default());
        shell.persist_config = false;
        shell
    }

    pub fn init_with_options(opts: StartupOptions) -> Self {
        let mut config = AyazConfig::load();
        if let Some(face) = opts.initial_face {
            config.face = face;
            if opts.initial_theme.is_none() {
                let preset = ThemePreset::default_for_face(face);
                config.theme_preset = preset;
                config.wallpaper = preset.default_wallpaper();
            }
        }
        if let Some(preset) = opts.initial_theme {
            config.theme_preset = preset;
            config.wallpaper = preset.default_wallpaper();
        }
        if let Some(edge) = opts.initial_shelf {
            config.shelf_edge = edge;
        }
        if let Some(di) = opts.initial_dynamic_island {
            config.dynamic_island = di;
        }
        config.normalize();

        let mut collector = TelemetryCollector::new();
        let telemetry = collector.collect_full();
        let apps = AppLauncher::discover();
        let user_places = FileManager::quick_places();
        let current_dir = FileManager::home_dir();
        let files =
            FileManager::list_directory(&current_dir, config.show_hidden_files).unwrap_or_default();
        let drives = FileManager::list_removable_drives();
        let monitors = DisplayManager::list_monitors();
        let selected_monitor = monitors.first().map(|m| m.name.clone());
        let services = SystemController::list_systemd_services(48);
        let processes = TelemetryCollector::top_processes(30);
        let store_items = PackageStore::catalog_with_status();
        let battery = BatteryStatus::read();
        let network = NetworkStatus::read();
        let bluetooth = BluetoothStatus::read();
        let ollama_online = OllamaStatus::check_local();

        let now = Local::now();
        let (clock_time, clock_date_long, clock_date_short, clock_day_num) =
            format_clock_bundle(&now);

        let wallpaper_handle = assets::wallpaper_handle(config.wallpaper);
        let logo_handle = assets::logo_handle();
        let store_icon_handle = assets::store_icon_handle();

        let mut open_windows = Vec::new();
        if let Some(win_id) = opts.initial_window {
            open_windows.push(AppWindow {
                id: win_id,
                title: win_id.title(),
                minimized: false,
                snap: SnapZone::Center,
                workspace: 1,
            });
        }

        let weather_city_draft = config.weather_city.clone();
        let notepad_content = text_editor::Content::with_text(
            "Ankora Linux 5.2 Spark - AyazDE Saf Rust Not Defteri\n\nKaydetmek için araç çubuğundaki Kaydet düğmesini kullanabilirsiniz.\n",
        );

        let terminal_lines = vec![
            "AyazDE Güvenli Uçbirim (kabuk yorumlayıcısı yok, doğrudan yürütme)".to_string(),
            "Komut listesi için 'help' yazın.".to_string(),
        ];

        Self {
            config,
            active_workspace: 1,
            open_windows,
            active_overlay: opts.initial_overlay.unwrap_or(ActiveOverlay::None),
            locked: opts.initial_lock,
            lock_password: String::new(),
            selected_desktop_icon: None,
            notifications: Vec::new(),
            unread_notifs: 0,
            calendar_year: now.year(),
            calendar_month: now.month(),
            weather_edit_open: false,
            weather_city_draft,
            dynamic_island_expanded: false,
            start_category: StartCategory::Favorites,
            start_search: String::new(),
            cmd_query: String::new(),
            apps,
            user_places,
            current_dir,
            files,
            file_filter: String::new(),
            selected_file: None,
            files_grid_mode: true,
            new_folder_open: false,
            new_folder_name: String::new(),
            drives,
            settings_pane: opts.initial_settings_pane.unwrap_or(SettingsPane::Appearance),
            settings_filter: String::new(),
            monitors,
            selected_monitor,
            pending_display_revert: None,
            services,
            service_filter: String::new(),
            service_state_filter: ServiceFilter::All,
            battery,
            network,
            bluetooth,
            welcome_step: 1,
            taskmgr_tab: TaskMgrTab::Processes,
            processes,
            store_category: "Tümü".to_string(),
            store_query: String::new(),
            store_items,
            terminal_input: String::new(),
            terminal_lines,
            notepad_content,
            notepad_filename: "notlar.txt".to_string(),
            notepad_dirty: false,
            calc_display: "0".to_string(),
            calc_expr: String::new(),
            calc_history: Vec::new(),
            ollama_online,
            ai_input: String::new(),
            ai_messages: vec![(
                false,
                if ollama_online {
                    "Yerel Ollama hizmeti (127.0.0.1:11434) çevrimiçi. Sorunuzu yazabilirsiniz."
                        .to_string()
                } else {
                    "Yerel Ollama hizmeti kapalı (127.0.0.1:11434). Harici veri gönderilmez."
                        .to_string()
                },
            )],
            telemetry,
            clock_time,
            clock_date_long,
            clock_date_short,
            clock_day_num,
            status_notice: None,
            pending_power_confirm: None,
            window_width: 1280.0,
            window_height: 760.0,
            exit_after_ms: opts.exit_after_ms,
            logo_handle,
            store_icon_handle,
            wallpaper_handle,
            persist_config: true,
            collector,
        }
    }

    pub fn is_civata(&self) -> bool {
        self.config.face == FaceId::Civata || self.config.theme_preset == ThemePreset::Civata
    }

    pub fn is_compact_layout(&self) -> bool {
        self.window_width < COMPACT_WIDTH_THRESHOLD
    }

    pub fn visible_windows(&self) -> Vec<&AppWindow> {
        self.open_windows
            .iter()
            .filter(|w| !w.minimized && w.workspace == self.active_workspace)
            .collect()
    }

    pub fn focused_window_id(&self) -> Option<WindowId> {
        self.visible_windows().last().map(|w| w.id)
    }

    pub fn is_window_open(&self, id: WindowId) -> bool {
        self.open_windows.iter().any(|w| w.id == id)
    }

    pub fn filtered_builtin_apps(&self) -> Vec<&'static BuiltinLauncherItem> {
        let q = self.start_search.trim().to_lowercase();
        BUILTIN_APPS
            .iter()
            .filter(|item| {
                let cat_ok = if !q.is_empty() {
                    true
                } else {
                    match self.start_category {
                        StartCategory::Favorites => item.favorite,
                        StartCategory::All => true,
                        other => item.category == other,
                    }
                };
                let q_ok = q.is_empty()
                    || item.title.to_lowercase().contains(&q)
                    || item.subtitle.to_lowercase().contains(&q);
                cat_ok && q_ok
            })
            .collect()
    }

    pub fn filtered_external_apps(&self) -> Vec<(usize, &AppEntry)> {
        let q = self.start_search.trim().to_lowercase();
        self.apps
            .iter()
            .enumerate()
            .filter(|(_, app)| {
                let cat_ok = if !q.is_empty() {
                    true
                } else {
                    match self.start_category {
                        StartCategory::Favorites => false,
                        StartCategory::All => true,
                        StartCategory::Internet => app.category == "İnternet",
                        StartCategory::Office => app.category == "Ofis",
                        StartCategory::Media => app.category == "Medya",
                        StartCategory::Dev => app.category == "Geliştirme",
                        StartCategory::Games => app.category == "Oyun",
                        StartCategory::System => app.category == "Sistem" || app.category == "Araçlar",
                        StartCategory::Settings => app.category == "Ayarlar",
                    }
                };
                let q_ok = q.is_empty()
                    || app.name.to_lowercase().contains(&q)
                    || app.comment.to_lowercase().contains(&q);
                cat_ok && q_ok
            })
            .collect()
    }

    pub fn filtered_files(&self) -> Vec<&FileEntry> {
        let q = self.file_filter.trim().to_lowercase();
        self.files
            .iter()
            .filter(|entry| q.is_empty() || entry.name.to_lowercase().contains(&q))
            .collect()
    }

    pub fn filtered_services(&self) -> Vec<&ServiceInfo> {
        let q = self.service_filter.trim().to_lowercase();
        self.services
            .iter()
            .filter(|svc| {
                let state_ok = match self.service_state_filter {
                    ServiceFilter::All => true,
                    ServiceFilter::Active => svc.active_state == "active",
                    ServiceFilter::Failed => svc.active_state == "failed",
                };
                let q_ok = q.is_empty()
                    || svc.unit.to_lowercase().contains(&q)
                    || svc.description.to_lowercase().contains(&q);
                state_ok && q_ok
            })
            .collect()
    }

    pub fn filtered_store_items(&self) -> Vec<&StoreCatalogItem> {
        let q = self.store_query.trim().to_lowercase();
        self.store_items
            .iter()
            .filter(|item| {
                let cat_ok =
                    self.store_category == "Tümü" || item.category == self.store_category;
                let q_ok = q.is_empty()
                    || item.title.to_lowercase().contains(&q)
                    || item.package.to_lowercase().contains(&q)
                    || item.description.to_lowercase().contains(&q);
                cat_ok && q_ok
            })
            .collect()
    }

    pub fn handle(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Tick => {
                self.telemetry = self.collector.collect();
                let now = Local::now();
                let (t, dl, ds, dn) = format_clock_bundle(&now);
                self.clock_time = t;
                self.clock_date_long = dl;
                self.clock_date_short = ds;
                self.clock_day_num = dn;

                if let Some((out, prev_mode, secs)) = self.pending_display_revert.clone() {
                    if secs <= 2 {
                        let _ = DisplayManager::set_mode(&out, &prev_mode);
                        self.monitors = DisplayManager::list_monitors();
                        self.pending_display_revert = None;
                        self.set_notice(
                            NoticeTone::Info,
                            format!("{out} önceki çözünürlüğe ({prev_mode}) döndürüldü"),
                        );
                    } else {
                        self.pending_display_revert = Some((out, prev_mode, secs - 2));
                    }
                }
                Task::none()
            }
            Message::WindowResized(size) => {
                self.window_width = size.width;
                self.window_height = size.height;
                Task::none()
            }
            Message::KeyboardEscape => {
                if self.pending_power_confirm.is_some() {
                    self.pending_power_confirm = None;
                } else if self.active_overlay != ActiveOverlay::None {
                    self.active_overlay = ActiveOverlay::None;
                } else if self.new_folder_open {
                    self.new_folder_open = false;
                } else if self.weather_edit_open {
                    self.weather_edit_open = false;
                } else if self.status_notice.is_some() {
                    self.status_notice = None;
                }
                Task::none()
            }
            Message::AutoExit => iced::exit(),
            Message::DismissNotice => {
                self.status_notice = None;
                Task::none()
            }

            Message::SwitchWorkspace(ws) => {
                self.active_workspace = ws.clamp(1, 4);
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }
            Message::OpenWindow(id) => {
                self.open_or_focus_window(id);
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }
            Message::ToggleWindowFromDock(id) => {
                if let Some(pos) = self.open_windows.iter().position(|w| w.id == id) {
                    let is_top_visible = !self.open_windows[pos].minimized
                        && self.open_windows[pos].workspace == self.active_workspace
                        && self.focused_window_id() == Some(id);
                    if is_top_visible {
                        self.open_windows[pos].minimized = true;
                    } else {
                        let mut win = self.open_windows.remove(pos);
                        win.minimized = false;
                        win.workspace = self.active_workspace;
                        self.open_windows.push(win);
                    }
                } else {
                    self.open_or_focus_window(id);
                }
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }
            Message::FocusWindow(id) => {
                if let Some(pos) = self.open_windows.iter().position(|w| w.id == id) {
                    let mut win = self.open_windows.remove(pos);
                    win.minimized = false;
                    self.open_windows.push(win);
                }
                Task::none()
            }
            Message::MinimizeWindow(id) => {
                if let Some(win) = self.open_windows.iter_mut().find(|w| w.id == id) {
                    win.minimized = true;
                }
                Task::none()
            }
            Message::ToggleMaximizeWindow(id) => {
                if let Some(win) = self.open_windows.iter_mut().find(|w| w.id == id) {
                    win.snap = if win.snap == SnapZone::Maximized {
                        SnapZone::Center
                    } else {
                        SnapZone::Maximized
                    };
                }
                Task::none()
            }
            Message::SnapWindow(id, zone) => {
                if let Some(win) = self.open_windows.iter_mut().find(|w| w.id == id) {
                    win.snap = zone;
                    win.minimized = false;
                }
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }
            Message::CloseWindow(id) => {
                self.open_windows.retain(|w| w.id != id);
                if matches!(self.active_overlay, ActiveOverlay::SnapMenu(w) if w == id) {
                    self.active_overlay = ActiveOverlay::None;
                }
                Task::none()
            }
            Message::ShowDesktop => {
                let any_visible = self
                    .open_windows
                    .iter()
                    .any(|w| w.workspace == self.active_workspace && !w.minimized);
                for win in &mut self.open_windows {
                    if win.workspace == self.active_workspace {
                        win.minimized = any_visible;
                    }
                }
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }

            Message::ToggleOverlay(ov) => {
                if self.active_overlay == ov {
                    self.active_overlay = ActiveOverlay::None;
                    self.pending_power_confirm = None;
                    return Task::none();
                }
                self.active_overlay = ov;
                self.pending_power_confirm = None;
                if ov == ActiveOverlay::NotificationCenter {
                    self.unread_notifs = 0;
                }
                match ov {
                    ActiveOverlay::StartMenu => text_input::focus(start_search_id()),
                    ActiveOverlay::CommandPalette => text_input::focus(command_search_id()),
                    _ => Task::none(),
                }
            }
            Message::CloseOverlay => {
                self.active_overlay = ActiveOverlay::None;
                self.pending_power_confirm = None;
                Task::none()
            }
            Message::SelectDesktopIcon(icon_id) => {
                if self.selected_desktop_icon == Some(icon_id) {
                    match icon_id {
                        "trash" => {
                            let trash = FileManager::trash_dir();
                            if trash.is_dir() {
                                self.navigate_to(trash);
                            }
                            self.open_or_focus_window(WindowId::Files);
                        }
                        "files" => self.open_or_focus_window(WindowId::Files),
                        "brave" => self.launch_brave_or_browser(),
                        "store" => self.open_or_focus_window(WindowId::Store),
                        _ => {}
                    }
                    self.selected_desktop_icon = None;
                } else {
                    self.selected_desktop_icon = Some(icon_id);
                }
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }
            Message::ToggleDynamicIslandExpanded => {
                self.dynamic_island_expanded = !self.dynamic_island_expanded;
                Task::none()
            }

            Message::SetFace(face) => {
                self.config.face = face;
                let preset = ThemePreset::default_for_face(face);
                self.config.theme_preset = preset;
                self.config.theme = preset.to_mode();
                self.config.wallpaper = preset.default_wallpaper();
                self.wallpaper_handle = assets::wallpaper_handle(self.config.wallpaper);
                self.save_config();
                Task::none()
            }
            Message::SetThemePreset(preset) => {
                self.config.theme_preset = preset;
                self.config.theme = preset.to_mode();
                self.config.wallpaper = preset.default_wallpaper();
                self.wallpaper_handle = assets::wallpaper_handle(self.config.wallpaper);
                self.save_config();
                Task::none()
            }
            Message::ToggleTheme => {
                let next = self.config.theme_preset.toggle_light_dark();
                self.config.theme_preset = next;
                self.config.theme = next.to_mode();
                self.config.wallpaper = next.default_wallpaper();
                self.wallpaper_handle = assets::wallpaper_handle(self.config.wallpaper);
                self.save_config();
                Task::none()
            }
            Message::ToggleShelfEdge => {
                self.config.shelf_edge = self.config.shelf_edge.toggle();
                self.save_config();
                Task::none()
            }
            Message::SetShelfEdge(edge) => {
                self.config.shelf_edge = edge;
                self.save_config();
                Task::none()
            }
            Message::SetWallpaper(wp) => {
                self.config.wallpaper = wp;
                self.wallpaper_handle = assets::wallpaper_handle(wp);
                self.save_config();
                Task::none()
            }
            Message::SetKeyboardLayout(layout) => {
                self.config.keyboard_layout = layout;
                self.save_config();
                self.set_notice(
                    NoticeTone::Info,
                    format!("Klavye düzeni {} olarak seçildi", layout.label()),
                );
                Task::none()
            }
            Message::SetRamBudget(mb) => {
                self.config.ram_budget_mb = clamp_ram_budget(mb);
                self.save_config();
                self.set_notice(
                    NoticeTone::Info,
                    format!(
                        "Bellek bütçesi {} MB olarak ayarlandı",
                        self.config.ram_budget_mb
                    ),
                );
                Task::none()
            }
            Message::ToggleClockWidget => {
                self.config.show_clock_widget = !self.config.show_clock_widget;
                self.save_config();
                Task::none()
            }
            Message::ToggleWeatherWidget => {
                self.config.show_weather_widget = !self.config.show_weather_widget;
                self.save_config();
                Task::none()
            }
            Message::ToggleMemoryWidget => {
                self.config.show_memory_widget = !self.config.show_memory_widget;
                self.save_config();
                Task::none()
            }
            Message::ToggleDynamicIsland => {
                self.config.dynamic_island = !self.config.dynamic_island;
                self.dynamic_island_expanded = false;
                self.save_config();
                Task::none()
            }
            Message::ToggleNightLight => {
                self.config.night_light = !self.config.night_light;
                self.save_config();
                Task::none()
            }
            Message::ToggleFocusMode => {
                self.config.focus_mode = !self.config.focus_mode;
                self.save_config();
                Task::none()
            }
            Message::ToggleBatterySaver => {
                self.config.battery_saver = !self.config.battery_saver;
                self.save_config();
                Task::none()
            }
            Message::ToggleEcoRamMode => {
                self.config.eco_ram_mode = !self.config.eco_ram_mode;
                self.save_config();
                Task::none()
            }
            Message::ToggleHideWelcome => {
                self.config.hide_welcome = !self.config.hide_welcome;
                self.save_config();
                Task::none()
            }
            Message::SetVolume(pct) => {
                self.config.volume_percent = pct.min(100);
                self.config.volume_muted = pct == 0;
                let _ = AudioController::set_volume(self.config.volume_percent);
                self.save_config();
                Task::none()
            }
            Message::ToggleMute => {
                self.config.volume_muted = !self.config.volume_muted;
                let _ = AudioController::toggle_mute(self.config.volume_muted);
                self.save_config();
                Task::none()
            }
            Message::SetBrightness(pct) => {
                self.config.brightness_percent = pct.clamp(20, 100);
                let _ = BrightnessController::set(self.config.brightness_percent);
                self.save_config();
                Task::none()
            }
            Message::RefreshSystem => {
                self.reload_system();
                self.set_notice(NoticeTone::Info, "Sistem ve donanım verileri yenilendi");
                Task::none()
            }

            Message::ToggleWeatherEdit => {
                self.weather_edit_open = !self.weather_edit_open;
                self.weather_city_draft = self.config.weather_city.clone();
                Task::none()
            }
            Message::WeatherCityDraftChanged(val) => {
                self.weather_city_draft = val;
                Task::none()
            }
            Message::ApplyWeatherCity => {
                let clean = self.weather_city_draft.trim();
                if !clean.is_empty() {
                    self.config.weather_city = clean.to_string();
                    self.save_config();
                }
                self.weather_edit_open = false;
                Task::none()
            }

            Message::SelectStartCategory(cat) => {
                self.start_category = cat;
                Task::none()
            }
            Message::StartSearchChanged(q) => {
                self.start_search = q;
                Task::none()
            }
            Message::LaunchFirstStartResult => {
                if let Some(item) = self.filtered_builtin_apps().into_iter().next() {
                    self.open_or_focus_window(item.window);
                    self.active_overlay = ActiveOverlay::None;
                } else if let Some((idx, _)) = self.filtered_external_apps().into_iter().next() {
                    self.launch_external_app(idx);
                    self.active_overlay = ActiveOverlay::None;
                } else {
                    self.set_notice(NoticeTone::Error, "Eşleşen uygulama bulunamadı");
                }
                Task::none()
            }
            Message::LaunchExternalApp(idx) => {
                self.launch_external_app(idx);
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }
            Message::CommandQueryChanged(q) => {
                self.cmd_query = q;
                Task::none()
            }
            Message::ExecuteFirstCommand => {
                let q = self.cmd_query.trim().to_lowercase();
                if let Some(item) = BUILTIN_APPS.iter().find(|b| {
                    q.is_empty()
                        || b.title.to_lowercase().contains(&q)
                        || b.subtitle.to_lowercase().contains(&q)
                }) {
                    self.open_or_focus_window(item.window);
                } else if let Some((idx, _)) = self
                    .apps
                    .iter()
                    .enumerate()
                    .find(|(_, a)| a.name.to_lowercase().contains(&q))
                {
                    self.launch_external_app(idx);
                }
                self.cmd_query.clear();
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }

            Message::ClearNotifications => {
                self.notifications.clear();
                self.unread_notifs = 0;
                Task::none()
            }
            Message::CalendarPrevMonth => {
                if self.calendar_month <= 1 {
                    self.calendar_month = 12;
                    self.calendar_year -= 1;
                } else {
                    self.calendar_month -= 1;
                }
                Task::none()
            }
            Message::CalendarNextMonth => {
                if self.calendar_month >= 12 {
                    self.calendar_month = 1;
                    self.calendar_year += 1;
                } else {
                    self.calendar_month += 1;
                }
                Task::none()
            }

            Message::LockSession => {
                self.locked = true;
                self.lock_password.clear();
                self.active_overlay = ActiveOverlay::None;
                Task::none()
            }
            Message::LockPasswordChanged(val) => {
                self.lock_password = val;
                Task::none()
            }
            Message::UnlockSession => {
                self.locked = false;
                self.lock_password.clear();
                Task::none()
            }

            Message::NavigateDir(path) => {
                self.navigate_to(path);
                Task::none()
            }
            Message::NavigateParent => {
                if let Some(parent) = self.current_dir.parent().map(PathBuf::from) {
                    self.navigate_to(parent);
                }
                Task::none()
            }
            Message::OpenFile(path) => {
                match FileManager::open_path(&path) {
                    Ok(ok) => self.set_notice(NoticeTone::Info, ok),
                    Err(err) => self.set_notice(NoticeTone::Error, err),
                }
                Task::none()
            }
            Message::FileFilterChanged(q) => {
                self.file_filter = q;
                Task::none()
            }
            Message::ToggleHiddenFiles => {
                self.config.show_hidden_files = !self.config.show_hidden_files;
                self.save_config();
                self.reload_files();
                Task::none()
            }
            Message::ToggleFilesViewMode => {
                self.files_grid_mode = !self.files_grid_mode;
                Task::none()
            }
            Message::ToggleNewFolder => {
                self.new_folder_open = !self.new_folder_open;
                self.new_folder_name.clear();
                Task::none()
            }
            Message::NewFolderNameChanged(name) => {
                self.new_folder_name = name;
                Task::none()
            }
            Message::CreateNewFolder => {
                match FileManager::create_directory(&self.current_dir, &self.new_folder_name) {
                    Ok(created) => {
                        self.new_folder_open = false;
                        self.new_folder_name.clear();
                        self.reload_files();
                        self.set_notice(
                            NoticeTone::Info,
                            format!("Klasör oluşturuldu: {}", created.display()),
                        );
                    }
                    Err(err) => self.set_notice(NoticeTone::Error, err),
                }
                Task::none()
            }
            Message::RefreshFiles => {
                self.reload_files();
                self.set_notice(NoticeTone::Info, "Dosya ve disk listesi yenilendi");
                Task::none()
            }
            Message::MountDrive(dev) => {
                match FileManager::mount_drive(&dev) {
                    Ok(ok) => self.set_notice(NoticeTone::Info, ok),
                    Err(err) => self.set_notice(NoticeTone::Error, err),
                }
                self.drives = FileManager::list_removable_drives();
                Task::none()
            }
            Message::UnmountDrive(dev) => {
                match FileManager::unmount_drive(&dev) {
                    Ok(ok) => self.set_notice(NoticeTone::Info, ok),
                    Err(err) => self.set_notice(NoticeTone::Error, err),
                }
                self.drives = FileManager::list_removable_drives();
                Task::none()
            }

            Message::SelectSettingsPane(pane) => {
                self.settings_pane = pane;
                if pane == SettingsPane::Display {
                    self.monitors = DisplayManager::list_monitors();
                } else if pane == SettingsPane::Services {
                    self.services = SystemController::list_systemd_services(48);
                }
                Task::none()
            }
            Message::SettingsFilterChanged(q) => {
                self.settings_filter = q;
                Task::none()
            }
            Message::SelectMonitor(name) => {
                self.selected_monitor = Some(name);
                Task::none()
            }
            Message::SetPrimaryMonitor(out) => {
                match DisplayManager::set_primary(&out) {
                    Ok(ok) => self.set_notice(NoticeTone::Info, ok),
                    Err(err) => self.set_notice(NoticeTone::Error, err),
                }
                self.monitors = DisplayManager::list_monitors();
                Task::none()
            }
            Message::SetMonitorMode(out, mode) => {
                let prev = self
                    .monitors
                    .iter()
                    .find(|m| m.name == out)
                    .map(|m| m.active_mode.clone())
                    .filter(|s| !s.is_empty());
                match DisplayManager::set_mode(&out, &mode) {
                    Ok(ok) => {
                        if let Some(prev_mode) = prev {
                            if prev_mode != mode {
                                self.pending_display_revert = Some((out, prev_mode, 15));
                            }
                        }
                        self.set_notice(NoticeTone::Info, ok);
                    }
                    Err(err) => self.set_notice(NoticeTone::Error, err),
                }
                self.monitors = DisplayManager::list_monitors();
                Task::none()
            }
            Message::ConfirmDisplayChange => {
                self.pending_display_revert = None;
                self.set_notice(NoticeTone::Info, "Ekran modu korundu");
                Task::none()
            }
            Message::RevertDisplayChange => {
                if let Some((out, prev_mode, _)) = self.pending_display_revert.take() {
                    match DisplayManager::set_mode(&out, &prev_mode) {
                        Ok(ok) => self.set_notice(NoticeTone::Info, ok),
                        Err(err) => self.set_notice(NoticeTone::Error, err),
                    }
                    self.monitors = DisplayManager::list_monitors();
                }
                Task::none()
            }
            Message::ServiceFilterChanged(q) => {
                self.service_filter = q;
                Task::none()
            }
            Message::SelectServiceStateFilter(filter) => {
                self.service_state_filter = filter;
                Task::none()
            }

            Message::SetWelcomeStep(step) => {
                self.welcome_step = step.clamp(1, 5);
                Task::none()
            }
            Message::SetTaskMgrTab(tab) => {
                self.taskmgr_tab = tab;
                self.processes = TelemetryCollector::top_processes(30);
                self.services = SystemController::list_systemd_services(48);
                Task::none()
            }
            Message::SelectStoreCategory(cat) => {
                self.store_category = cat;
                Task::none()
            }
            Message::StoreQueryChanged(q) => {
                self.store_query = q;
                Task::none()
            }

            Message::TerminalInputChanged(val) => {
                self.terminal_input = val;
                Task::none()
            }
            Message::RunTerminalCommand => {
                let cmd = std::mem::take(&mut self.terminal_input);
                self.exec_terminal(cmd);
                Task::none()
            }
            Message::RunTerminalQuick(cmd) => {
                self.exec_terminal(cmd);
                Task::none()
            }
            Message::OpenExternalTerminal => {
                if let Some(bin) = AppLauncher::resolve_terminal_binary() {
                    let _ = std::process::Command::new(bin)
                        .stdin(std::process::Stdio::null())
                        .stdout(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null())
                        .spawn();
                    self.set_notice(NoticeTone::Info, format!("{bin} başlatıldı"));
                } else {
                    self.set_notice(NoticeTone::Error, "Harici uçbirim bulunamadı");
                }
                Task::none()
            }

            Message::NotepadAction(action) => {
                let is_edit = matches!(action, text_editor::Action::Edit(_));
                self.notepad_content.perform(action);
                if is_edit {
                    self.notepad_dirty = true;
                }
                Task::none()
            }
            Message::SaveNotepad => {
                let target = FileManager::home_dir().join(&self.notepad_filename);
                match FileManager::write_text_file_atomic(&target, &self.notepad_content.text()) {
                    Ok(ok) => {
                        self.notepad_dirty = false;
                        self.set_notice(NoticeTone::Info, ok);
                    }
                    Err(err) => self.set_notice(NoticeTone::Error, err),
                }
                Task::none()
            }

            Message::CalcPress(tok) => {
                self.handle_calc(&tok);
                Task::none()
            }

            Message::AiInputChanged(val) => {
                self.ai_input = val;
                Task::none()
            }
            Message::AiSendPrompt => {
                let prompt = std::mem::take(&mut self.ai_input);
                let clean = prompt.trim();
                if !clean.is_empty() {
                    self.ai_messages.push((true, clean.to_string()));
                    let reply = if self.ollama_online {
                        "Yerel Ollama hizmeti açık (127.0.0.1:11434). Doğrudan HTTP sorgusu için ollama istemcisini kullanabilirsiniz.".to_string()
                    } else {
                        "Ollama hizmeti şu an kapalı. Kurulum ve başlatma için Sistem > Uçbirim üzerinden 'systemctl --user start ollama' komutunu çalıştırın.".to_string()
                    };
                    self.ai_messages.push((false, reply));
                }
                Task::none()
            }
            Message::RecheckOllama => {
                self.ollama_online = OllamaStatus::check_local();
                self.set_notice(
                    NoticeTone::Info,
                    if self.ollama_online {
                        "Yerel Ollama çevrimiçi"
                    } else {
                        "Yerel Ollama kapalı"
                    },
                );
                Task::none()
            }

            Message::RequestPower(action) => match action {
                PowerAction::Reboot | PowerAction::PowerOff => {
                    self.pending_power_confirm = Some(action);
                    Task::none()
                }
                PowerAction::Lock => {
                    self.locked = true;
                    self.lock_password.clear();
                    self.active_overlay = ActiveOverlay::None;
                    Task::none()
                }
                PowerAction::Suspend => {
                    self.pending_power_confirm = None;
                    self.execute_power(action);
                    Task::none()
                }
            },
            Message::ConfirmPower => {
                if let Some(action) = self.pending_power_confirm.take() {
                    self.execute_power(action);
                }
                Task::none()
            }
            Message::CancelPower => {
                self.pending_power_confirm = None;
                Task::none()
            }
        }
    }

    pub fn open_or_focus_window(&mut self, id: WindowId) {
        if let Some(pos) = self.open_windows.iter().position(|w| w.id == id) {
            let mut win = self.open_windows.remove(pos);
            win.minimized = false;
            win.workspace = self.active_workspace;
            self.open_windows.push(win);
        } else {
            self.open_windows.push(AppWindow {
                id,
                title: id.title(),
                minimized: false,
                snap: SnapZone::Center,
                workspace: self.active_workspace,
            });
        }
        if id == WindowId::Files {
            self.reload_files();
        } else if id == WindowId::TaskMgr || id == WindowId::Settings {
            self.reload_system();
        }
    }

    fn exec_terminal(&mut self, raw: String) {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return;
        }
        self.terminal_lines.push(format!("$ {trimmed}"));
        match SafeTerminal::run(trimmed) {
            Ok(None) => self.terminal_lines.clear(),
            Ok(Some(out)) => {
                for line in out.lines() {
                    self.terminal_lines.push(line.to_string());
                }
            }
            Err(err) => self.terminal_lines.push(format!("Hata: {err}")),
        }
        if self.terminal_lines.len() > 160 {
            let drain = self.terminal_lines.len() - 160;
            self.terminal_lines.drain(0..drain);
        }
    }

    fn handle_calc(&mut self, tok: &str) {
        match tok {
            "C" => {
                self.calc_display = "0".to_string();
                self.calc_expr.clear();
            }
            "BS" => {
                if self.calc_display.len() > 1 {
                    self.calc_display.pop();
                } else {
                    self.calc_display = "0".to_string();
                }
            }
            "=" => {
                let expr = format!("{}{}", self.calc_expr, self.calc_display);
                if let Some(val) = eval_simple_expr(&expr) {
                    let formatted = if (val - val.round()).abs() < 1e-9 {
                        (val.round() as i64).to_string()
                    } else {
                        format!("{val:.6}")
                            .trim_end_matches('0')
                            .trim_end_matches('.')
                            .to_string()
                    };
                    self.calc_history.push(format!("{expr} = {formatted}"));
                    if self.calc_history.len() > 8 {
                        self.calc_history.remove(0);
                    }
                    self.calc_display = formatted;
                    self.calc_expr.clear();
                }
            }
            "+" | "-" | "*" | "/" => {
                self.calc_expr = format!("{} {} ", self.calc_display, tok);
                self.calc_display = "0".to_string();
            }
            "." => {
                if !self.calc_display.contains('.') {
                    self.calc_display.push('.');
                }
            }
            digit => {
                if self.calc_display == "0" {
                    self.calc_display = digit.to_string();
                } else if self.calc_display.len() < 16 {
                    self.calc_display.push_str(digit);
                }
            }
        }
    }

    fn launch_brave_or_browser(&mut self) {
        let matched = self.apps.iter().position(|a| {
            let l = a.name.to_lowercase();
            l.contains("brave") || l.contains("firefox") || l.contains("chrome")
        });
        if let Some(idx) = matched {
            self.launch_external_app(idx);
        } else {
            self.set_notice(NoticeTone::Info, "Sistemde kurulu web tarayıcısı bulunamadı");
        }
    }

    fn save_config(&self) {
        if self.persist_config {
            let _ = self.config.save();
        }
    }

    fn set_notice(&mut self, tone: NoticeTone, text: impl Into<String>) {
        let msg = text.into();
        if !self.config.focus_mode {
            self.notifications.insert(
                0,
                NotificationItem {
                    title: if tone == NoticeTone::Error {
                        "Uyarı".to_string()
                    } else {
                        "Bilgi".to_string()
                    },
                    body: msg.clone(),
                    time: self.clock_time.clone(),
                },
            );
            if self.notifications.len() > 12 {
                self.notifications.truncate(12);
            }
            self.unread_notifs = self.unread_notifs.saturating_add(1);
        }
        self.status_notice = Some((tone, msg));
    }

    fn launch_external_app(&mut self, idx: usize) {
        if let Some(app) = self.apps.get(idx) {
            match AppLauncher::launch(app) {
                Ok(ok) => self.set_notice(NoticeTone::Info, ok),
                Err(err) => self.set_notice(NoticeTone::Error, err),
            }
        }
    }

    fn navigate_to(&mut self, path: PathBuf) {
        match FileManager::list_directory(&path, self.config.show_hidden_files) {
            Ok(entries) => {
                self.current_dir = path;
                self.files = entries;
                self.file_filter.clear();
                self.selected_file = None;
            }
            Err(err) => self.set_notice(NoticeTone::Error, err),
        }
    }

    fn execute_power(&mut self, action: PowerAction) {
        match SystemController::run_power_action(action) {
            Ok(ok) => self.set_notice(NoticeTone::Info, ok),
            Err(err) => self.set_notice(NoticeTone::Error, err),
        }
    }

    fn reload_files(&mut self) {
        self.files = FileManager::list_directory(&self.current_dir, self.config.show_hidden_files)
            .unwrap_or_default();
        self.drives = FileManager::list_removable_drives();
    }

    fn reload_system(&mut self) {
        self.telemetry = self.collector.collect_full();
        self.monitors = DisplayManager::list_monitors();
        self.services = SystemController::list_systemd_services(48);
        self.processes = TelemetryCollector::top_processes(30);
        self.battery = BatteryStatus::read();
        self.network = NetworkStatus::read();
        self.bluetooth = BluetoothStatus::read();
        self.ollama_online = OllamaStatus::check_local();
    }
}

pub fn eval_simple_expr(expr: &str) -> Option<f64> {
    let parts: Vec<&str> = expr.split_whitespace().collect();
    if parts.len() == 1 {
        return parts[0].parse::<f64>().ok();
    }
    if parts.len() == 3 {
        let a = parts[0].parse::<f64>().ok()?;
        let op = parts[1];
        let b = parts[2].parse::<f64>().ok()?;
        return match op {
            "+" => Some(a + b),
            "-" => Some(a - b),
            "*" => Some(a * b),
            "/" if b != 0.0 => Some(a / b),
            _ => None,
        };
    }
    None
}

pub fn turkish_month_name(month: u32) -> &'static str {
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
        12 => "Aralık",
        _ => "",
    }
}

pub fn turkish_month_short(month: u32) -> &'static str {
    match month {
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
        12 => "Ara",
        _ => "",
    }
}

pub fn turkish_weekday_name(num_from_sunday: u32) -> &'static str {
    match num_from_sunday {
        0 => "Pazar",
        1 => "Pazartesi",
        2 => "Salı",
        3 => "Çarşamba",
        4 => "Perşembe",
        5 => "Cuma",
        6 => "Cumartesi",
        _ => "",
    }
}

fn format_clock_bundle(now: &chrono::DateTime<Local>) -> (String, String, String, u32) {
    let time_str = now.format("%H:%M").to_string();
    let day = now.day();
    let m_long = turkish_month_name(now.month());
    let m_short = turkish_month_short(now.month());
    let w_day = turkish_weekday_name(now.weekday().num_days_from_sunday());
    let date_long = format!("{day} {m_long} {w_day}");
    let date_short = format!("{day} {m_short}  {time_str}");
    (time_str, date_long, date_short, day)
}
