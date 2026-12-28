use std::collections::BTreeSet;
use std::path::PathBuf;
use std::time::Duration;

use ayaz_sys::ai::{check_ollama_local, run_system_doctor, DoctorReport, OllamaStatus};
use ayaz_sys::apps::{launch_app_detached, scan_xdg_applications, DesktopApp};
use ayaz_sys::audio::{read_audio_state, set_volume_percent, toggle_mute, AudioState};
use ayaz_sys::config::{load_config, save_config_atomic, ShelfPosition, ShellConfig, ThemeMode};
use ayaz_sys::display::{
    apply_night_light, list_displays, read_backlight_percent, set_backlight_percent, DisplayOutput,
};
use ayaz_sys::files::{create_directory, list_directory, open_path_or_uri, xdg_user_dirs, FileEntry};
use ayaz_sys::memory::trim_process_heap;
use ayaz_sys::storage::{eject_device, list_storage_devices, mount_device, BlockDevice};
use ayaz_sys::store::{filter_catalog, is_package_installed, StoreCatalogItem};
use ayaz_sys::systemd::{
    execute_power_action, list_core_services, read_region_settings, PowerAction, RegionSettings,
    ServiceEntry,
};
use ayaz_sys::telemetry::{collect_telemetry, SystemTelemetry};
use ayaz_sys::terminal::run_command_in_dir;
use ayaz_sys::wm::{activate_window, list_x11_windows, NativeWindow};
use iced::keyboard::{self, key::Named, Key, Modifiers};
use iced::time;
use iced::{Element, Subscription, Task, Theme};

use crate::theme::build_theme;
use crate::views;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Launcher,
    Files,
    Settings,
    Monitor,
    Store,
    Terminal,
    Doctor,
}

impl ActiveView {
    pub fn from_arg(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "launcher" | "apps" => Some(Self::Launcher),
            "files" => Some(Self::Files),
            "settings" => Some(Self::Settings),
            "monitor" | "taskmgr" => Some(Self::Monitor),
            "store" => Some(Self::Store),
            "terminal" => Some(Self::Terminal),
            "doctor" | "ai" => Some(Self::Doctor),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Launcher => "Uygulamalar",
            Self::Files => "Dosyalar",
            Self::Settings => "Ayarlar",
            Self::Monitor => "Sistem Izleyici",
            Self::Store => "Magaza",
            Self::Terminal => "Terminal",
            Self::Doctor => "Tanilama",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct StartupOptions {
    pub initial_view: Option<ActiveView>,
    pub exit_after_ms: Option<u64>,
}

#[derive(Debug, Clone)]
pub enum Message {
    SwitchView(ActiveView),
    ToggleQuickSettings,
    CloseOverlays,
    ToggleTheme,
    ToggleShelfPosition,
    LauncherSearchChanged(String),
    LaunchDesktopApp(String),
    RefreshApps,
    FilesOpenDir(PathBuf),
    FilesGoUp,
    FilesToggleHidden,
    FilesNewFolderNameChanged(String),
    FilesCreateFolder,
    FilesOpenEntry(PathBuf),
    FilesMountDevice(String),
    FilesEjectDevice(String),
    RefreshFilesAndDrives,
    ToggleNightLight,
    SetBrightness(u32),
    SetVolume(u32),
    ToggleMute,
    PowerTrigger(PowerAction),
    RefreshSystem,
    TrimHeap,
    ActivateWindow(String),
    StoreSearchChanged(String),
    StoreCategoryChanged(String),
    TerminalInputChanged(String),
    TerminalRun,
    TerminalClear,
    RunDoctor,
    RefreshOllama,
    Tick,
    AutoExit,
    KeyEvent(Key, Modifiers),
}

pub struct AyazShell {
    pub config: ShellConfig,
    pub active_view: ActiveView,
    pub quick_settings_open: bool,
    pub status_line: String,

    pub launcher_query: String,
    pub apps: Vec<DesktopApp>,

    pub current_dir: PathBuf,
    pub dir_entries: Vec<FileEntry>,
    pub files_error: Option<String>,
    pub new_folder_name: String,
    pub drives: Vec<BlockDevice>,

    pub telemetry: SystemTelemetry,
    pub services: Vec<ServiceEntry>,
    pub displays: Vec<DisplayOutput>,
    pub windows: Vec<NativeWindow>,
    pub region: RegionSettings,
    pub audio: AudioState,
    pub brightness: u32,
    pub last_trim_note: String,

    pub store_query: String,
    pub store_category: String,
    pub store_items: Vec<StoreCatalogItem>,
    pub installed_pkgs: BTreeSet<String>,

    pub terminal_cwd: PathBuf,
    pub terminal_input: String,
    pub terminal_lines: Vec<String>,

    pub doctor_report: DoctorReport,
    pub ollama: OllamaStatus,
}

impl AyazShell {
    pub fn new(opts: StartupOptions) -> (Self, Task<Message>) {
        let config = load_config();
        let xdg = xdg_user_dirs();
        let start_dir = xdg.home.clone();
        let (dir_entries, files_error) = match list_directory(&start_dir, config.show_hidden_files)
        {
            Ok(list) => (list, None),
            Err(err) => (Vec::new(), Some(err.to_string())),
        };
        let apps = scan_xdg_applications();
        let drives = list_storage_devices();
        let telemetry = collect_telemetry();
        let services = list_core_services();
        let displays = list_displays();
        let windows = list_x11_windows();
        let region = read_region_settings();
        let audio = read_audio_state();
        let brightness = read_backlight_percent().unwrap_or(80);
        let store_items = filter_catalog("", "Tumu");
        let installed_pkgs = collect_installed_store_pkgs(&store_items);
        let doctor_report = run_system_doctor();
        let ollama = OllamaStatus {
            reachable: false,
            models: Vec::new(),
            note: "Henuz sorgulanmadi".to_string(),
        };

        let shell = Self {
            config,
            active_view: opts.initial_view.unwrap_or(ActiveView::Monitor),
            quick_settings_open: false,
            status_line: "Hazir".to_string(),
            launcher_query: String::new(),
            apps,
            current_dir: start_dir.clone(),
            dir_entries,
            files_error,
            new_folder_name: String::new(),
            drives,
            telemetry,
            services,
            displays,
            windows,
            region,
            audio,
            brightness,
            last_trim_note: "Henuz bellek temizligi yapilmadi".to_string(),
            store_query: String::new(),
            store_category: "Tumu".to_string(),
            store_items,
            installed_pkgs,
            terminal_cwd: start_dir,
            terminal_input: String::new(),
            terminal_lines: vec![
                "AyazDE yerel kabuk terminali (WebView yok)".to_string(),
                "Ornek komutlar: uname -a, ls, free -m, pwd".to_string(),
            ],
            doctor_report,
            ollama,
        };

        let task = if let Some(ms) = opts.exit_after_ms {
            Task::perform(
                async move {
                    tokio::time::sleep(Duration::from_millis(ms)).await;
                },
                |()| Message::AutoExit,
            )
        } else {
            Task::none()
        };

        (shell, task)
    }

    pub fn title(&self) -> String {
        format!("Ayaz · Ankora Rust ({})", self.active_view.label())
    }

    pub fn theme(&self) -> Theme {
        build_theme(self.config.theme)
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let tick = time::every(Duration::from_secs(5)).map(|_| Message::Tick);
        let keys = keyboard::on_key_press(|key, mods| Some(Message::KeyEvent(key, mods)));
        Subscription::batch([tick, keys])
    }

    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::SwitchView(view) => {
                self.active_view = view;
                self.quick_settings_open = false;
                self.status_line = view.label().to_string();
                if view == ActiveView::Monitor {
                    self.refresh_system();
                } else if view == ActiveView::Files {
                    self.reload_dir();
                    self.drives = list_storage_devices();
                } else if view == ActiveView::Store {
                    self.installed_pkgs = collect_installed_store_pkgs(&self.store_items);
                }
                Task::none()
            }
            Message::ToggleQuickSettings => {
                self.quick_settings_open = !self.quick_settings_open;
                Task::none()
            }
            Message::CloseOverlays => {
                self.quick_settings_open = false;
                if self.active_view == ActiveView::Launcher && !self.launcher_query.is_empty() {
                    self.launcher_query.clear();
                }
                Task::none()
            }
            Message::ToggleTheme => {
                self.config.theme = match self.config.theme {
                    ThemeMode::Dark => ThemeMode::Light,
                    ThemeMode::Light => ThemeMode::Dark,
                };
                self.persist_config();
                self.status_line = match self.config.theme {
                    ThemeMode::Dark => "Koyu tema secildi".to_string(),
                    ThemeMode::Light => "Acik tema secildi".to_string(),
                };
                Task::none()
            }
            Message::ToggleShelfPosition => {
                self.config.shelf_position = match self.config.shelf_position {
                    ShelfPosition::Left => ShelfPosition::Bottom,
                    ShelfPosition::Bottom => ShelfPosition::Left,
                };
                self.persist_config();
                self.status_line = match self.config.shelf_position {
                    ShelfPosition::Left => "Sol dikey raf secildi".to_string(),
                    ShelfPosition::Bottom => "Alt yatay gorev cubugu secildi".to_string(),
                };
                Task::none()
            }
            Message::LauncherSearchChanged(q) => {
                self.launcher_query = q;
                Task::none()
            }
            Message::LaunchDesktopApp(exec) => {
                match launch_app_detached(&exec) {
                    Ok(()) => self.status_line = "Uygulama baslatildi".to_string(),
                    Err(err) => self.status_line = err.to_string(),
                }
                Task::none()
            }
            Message::RefreshApps => {
                self.apps = scan_xdg_applications();
                self.status_line = format!("{} uygulama tarandi", self.apps.len());
                Task::none()
            }
            Message::FilesOpenDir(path) => {
                self.current_dir = path;
                self.reload_dir();
                Task::none()
            }
            Message::FilesGoUp => {
                if let Some(parent) = self.current_dir.parent() {
                    self.current_dir = parent.to_path_buf();
                    self.reload_dir();
                }
                Task::none()
            }
            Message::FilesToggleHidden => {
                self.config.show_hidden_files = !self.config.show_hidden_files;
                self.persist_config();
                self.reload_dir();
                Task::none()
            }
            Message::FilesNewFolderNameChanged(name) => {
                self.new_folder_name = name;
                Task::none()
            }
            Message::FilesCreateFolder => {
                let name = self.new_folder_name.clone();
                match create_directory(&self.current_dir, &name) {
                    Ok(created) => {
                        self.new_folder_name.clear();
                        self.status_line = format!("Klasor olusturuldu: {}", created.display());
                        self.reload_dir();
                    }
                    Err(err) => {
                        self.files_error = Some(err.to_string());
                        self.status_line = err.to_string();
                    }
                }
                Task::none()
            }
            Message::FilesOpenEntry(path) => {
                if path.is_dir() {
                    self.current_dir = path;
                    self.reload_dir();
                } else {
                    let s = path.to_string_lossy().to_string();
                    match open_path_or_uri(&s) {
                        Ok(()) => self.status_line = "Dosya acildi".to_string(),
                        Err(err) => self.status_line = err.to_string(),
                    }
                }
                Task::none()
            }
            Message::FilesMountDevice(dev) => {
                match mount_device(&dev) {
                    Ok(()) => self.status_line = format!("{dev} baglandi"),
                    Err(err) => self.status_line = err.to_string(),
                }
                self.drives = list_storage_devices();
                Task::none()
            }
            Message::FilesEjectDevice(dev) => {
                match eject_device(&dev) {
                    Ok(()) => self.status_line = format!("{dev} guvenle cikarildi"),
                    Err(err) => self.status_line = err.to_string(),
                }
                self.drives = list_storage_devices();
                Task::none()
            }
            Message::RefreshFilesAndDrives => {
                self.reload_dir();
                self.drives = list_storage_devices();
                self.status_line = "Dosya ve disk listesi yenilendi".to_string();
                Task::none()
            }
            Message::ToggleNightLight => {
                self.config.night_light = !self.config.night_light;
                self.persist_config();
                match apply_night_light(self.config.night_light, self.config.night_light_temp) {
                    Ok(()) => {
                        self.status_line = if self.config.night_light {
                            "Gece isigi acildi".to_string()
                        } else {
                            "Gece isigi kapatildi".to_string()
                        };
                    }
                    Err(err) => self.status_line = err.to_string(),
                }
                Task::none()
            }
            Message::SetBrightness(pct) => {
                self.brightness = pct.clamp(5, 100);
                match set_backlight_percent(self.brightness) {
                    Ok(()) => self.status_line = format!("Parlaklik: %{}", self.brightness),
                    Err(err) => self.status_line = err.to_string(),
                }
                Task::none()
            }
            Message::SetVolume(pct) => {
                let target = pct.min(100);
                self.audio.volume_percent = target;
                match set_volume_percent(target) {
                    Ok(()) => self.status_line = format!("Ses: %{target}"),
                    Err(err) => self.status_line = err.to_string(),
                }
                Task::none()
            }
            Message::ToggleMute => {
                match toggle_mute() {
                    Ok(()) => {
                        self.audio = read_audio_state();
                        self.status_line = if self.audio.muted {
                            "Ses kapatildi".to_string()
                        } else {
                            "Ses acildi".to_string()
                        };
                    }
                    Err(err) => self.status_line = err.to_string(),
                }
                Task::none()
            }
            Message::PowerTrigger(action) => {
                match execute_power_action(action) {
                    Ok(ok) => self.status_line = ok,
                    Err(err) => self.status_line = err.to_string(),
                }
                Task::none()
            }
            Message::RefreshSystem => {
                self.refresh_system();
                self.status_line = "Sistem bilgileri yenilendi".to_string();
                Task::none()
            }
            Message::TrimHeap => {
                let ok = trim_process_heap();
                self.telemetry = collect_telemetry();
                self.last_trim_note = format!(
                    "malloc_trim={ok} | RSS: {:.1} MB",
                    self.telemetry.self_rss_mb
                );
                self.status_line = self.last_trim_note.clone();
                Task::none()
            }
            Message::ActivateWindow(id) => {
                match activate_window(&id) {
                    Ok(()) => self.status_line = "Pencere one getirildi".to_string(),
                    Err(err) => self.status_line = err.to_string(),
                }
                Task::none()
            }
            Message::StoreSearchChanged(q) => {
                self.store_query = q;
                self.store_items = filter_catalog(&self.store_query, &self.store_category);
                self.installed_pkgs = collect_installed_store_pkgs(&self.store_items);
                Task::none()
            }
            Message::StoreCategoryChanged(cat) => {
                self.store_category = cat;
                self.store_items = filter_catalog(&self.store_query, &self.store_category);
                self.installed_pkgs = collect_installed_store_pkgs(&self.store_items);
                Task::none()
            }
            Message::TerminalInputChanged(val) => {
                self.terminal_input = val;
                Task::none()
            }
            Message::TerminalRun => {
                let cmd = self.terminal_input.trim().to_string();
                if !cmd.is_empty() {
                    self.terminal_lines.push(format!("$ {cmd}"));
                    match run_command_in_dir(&self.terminal_cwd, &cmd) {
                        Ok(out) => {
                            self.terminal_cwd = out.next_cwd;
                            for line in out.stdout.lines().take(60) {
                                self.terminal_lines.push(line.to_string());
                            }
                            for line in out.stderr.lines().take(20) {
                                self.terminal_lines.push(format!("[hata] {line}"));
                            }
                            if out.truncated {
                                self.terminal_lines
                                    .push("Cikti 128 KB sinirinda kesildi".to_string());
                            }
                            self.status_line = format!("Cikis kodu: {}", out.exit_code);
                        }
                        Err(err) => {
                            self.terminal_lines.push(format!("[hata] {err}"));
                            self.status_line = err.to_string();
                        }
                    }
                    if self.terminal_lines.len() > 240 {
                        let drop_n = self.terminal_lines.len() - 240;
                        self.terminal_lines.drain(0..drop_n);
                    }
                    self.terminal_input.clear();
                }
                Task::none()
            }
            Message::TerminalClear => {
                self.terminal_lines.clear();
                self.status_line = "Terminal temizlendi".to_string();
                Task::none()
            }
            Message::RunDoctor => {
                self.doctor_report = run_system_doctor();
                self.status_line = format!("{} denetim tamamlandi", self.doctor_report.checks.len());
                Task::none()
            }
            Message::RefreshOllama => {
                self.ollama = check_ollama_local();
                self.status_line = self.ollama.note.clone();
                Task::none()
            }
            Message::Tick => {
                self.telemetry = collect_telemetry();
                if self.active_view == ActiveView::Monitor {
                    self.windows = list_x11_windows();
                }
                Task::none()
            }
            Message::AutoExit => iced::exit(),
            Message::KeyEvent(key, mods) => self.handle_key(key, mods),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        views::root_view(self)
    }

    fn handle_key(&mut self, key: Key, mods: Modifiers) -> Task<Message> {
        if key == Key::Named(Named::Escape) {
            return self.update(Message::CloseOverlays);
        }
        if key == Key::Named(Named::F5) {
            return self.update(Message::RefreshSystem);
        }
        if mods.control() {
            if let Key::Character(ref ch) = key {
                if ch.eq_ignore_ascii_case("t") {
                    return self.update(Message::ToggleTheme);
                }
            }
        }
        if mods.alt() {
            if let Key::Character(ref ch) = key {
                let target = match ch.as_str() {
                    "1" => Some(ActiveView::Launcher),
                    "2" => Some(ActiveView::Files),
                    "3" => Some(ActiveView::Settings),
                    "4" => Some(ActiveView::Monitor),
                    "5" => Some(ActiveView::Store),
                    "6" => Some(ActiveView::Terminal),
                    "7" => Some(ActiveView::Doctor),
                    _ => None,
                };
                if let Some(view) = target {
                    return self.update(Message::SwitchView(view));
                }
            }
        }
        Task::none()
    }

    fn refresh_system(&mut self) {
        self.telemetry = collect_telemetry();
        self.services = list_core_services();
        self.displays = list_displays();
        self.windows = list_x11_windows();
        self.region = read_region_settings();
        self.audio = read_audio_state();
        self.brightness = read_backlight_percent().unwrap_or(self.brightness);
    }

    fn reload_dir(&mut self) {
        match list_directory(&self.current_dir, self.config.show_hidden_files) {
            Ok(list) => {
                self.dir_entries = list;
                self.files_error = None;
            }
            Err(err) => {
                self.dir_entries.clear();
                self.files_error = Some(err.to_string());
            }
        }
    }

    fn persist_config(&mut self) {
        if let Err(err) = save_config_atomic(&self.config) {
            self.status_line = format!("Ayar kaydedilemedi: {err}");
        }
    }
}

fn collect_installed_store_pkgs(items: &[StoreCatalogItem]) -> BTreeSet<String> {
    items
        .iter()
        .filter(|it| is_package_installed(&it.pkg_name))
        .map(|it| it.pkg_name.clone())
        .collect()
}

pub fn run_smoke_test() -> Result<String, String> {
    let (mut app, _) = AyazShell::new(StartupOptions::default());

    let views = [
        ActiveView::Launcher,
        ActiveView::Files,
        ActiveView::Settings,
        ActiveView::Monitor,
        ActiveView::Store,
        ActiveView::Terminal,
        ActiveView::Doctor,
    ];
    for v in views {
        let _ = app.update(Message::SwitchView(v));
        if app.active_view != v {
            return Err(format!("Gorunum degismedi: {:?}", v));
        }
    }

    let prev_theme = app.config.theme;
    let _ = app.update(Message::ToggleTheme);
    if app.config.theme == prev_theme {
        return Err("Tema gecisi calismadi".to_string());
    }
    let _ = app.update(Message::ToggleTheme);

    let prev_pos = app.config.shelf_position;
    let _ = app.update(Message::ToggleShelfPosition);
    if app.config.shelf_position == prev_pos {
        return Err("Raf konumu gecisi calismadi".to_string());
    }
    let _ = app.update(Message::ToggleShelfPosition);

    let _ = app.update(Message::ToggleQuickSettings);
    if !app.quick_settings_open {
        return Err("Hizli ayarlar acilmadi".to_string());
    }
    let _ = app.update(Message::KeyEvent(Key::Named(Named::Escape), Modifiers::empty()));
    if app.quick_settings_open {
        return Err("Escape ile hizli ayarlar kapanmadi".to_string());
    }

    let _ = app.update(Message::StoreCategoryChanged("Egitim".to_string()));
    if app.store_items.is_empty() {
        return Err("Egitim kategorisi bos dondu".to_string());
    }
    let _ = app.update(Message::StoreSearchChanged("scratch".to_string()));
    if app.store_items.len() != 1 {
        return Err("Magaza aramasi beklenen sonucu vermedi".to_string());
    }

    let _ = app.update(Message::TrimHeap);
    let _ = app.update(Message::RunDoctor);
    if app.doctor_report.checks.is_empty() {
        return Err("Tanilama bos dondu".to_string());
    }

    let _ = app.update(Message::TerminalInputChanged("uname -s".to_string()));
    let _ = app.update(Message::TerminalRun);
    if app.terminal_lines.len() < 3 {
        return Err("Terminal komutu cikti uretmedi".to_string());
    }
    let _ = app.update(Message::TerminalClear);
    if !app.terminal_lines.is_empty() {
        return Err("Terminal temizleme calismadi".to_string());
    }

    Ok(format!(
        "SMOKE_OK views=7 theme_toggle=ok shelf_toggle=ok quick_settings_esc=ok store_filter=ok doctor_checks={} rss_mb={:.1}",
        app.doctor_report.checks.len(),
        app.telemetry.self_rss_mb
    ))
}
