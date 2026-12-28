use ayaz_core::{
    clamp_ram_budget, AppEntry, AppLauncher, AyazConfig, DisplayManager, DriveInfo, FileEntry,
    FileManager, MonitorInfo, PowerAction, ServiceInfo, ShelfEdge, SystemController,
    SystemTelemetry, TelemetryCollector, ThemeMode, UserPlace,
};
use chrono::Local;
use iced::widget::text_input;
use iced::{Size, Task};
use std::path::PathBuf;

pub const COMPACT_WIDTH_THRESHOLD: f32 = 920.0;

pub fn launcher_search_id() -> text_input::Id {
    text_input::Id::new("ayaz-launcher-search")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Launcher,
    Files,
    Monitor,
    Settings,
}

impl ActiveView {
    pub fn from_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "launcher" | "apps" => Some(Self::Launcher),
            "files" => Some(Self::Files),
            "monitor" | "system" => Some(Self::Monitor),
            "settings" => Some(Self::Settings),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceFilter {
    All,
    Active,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeTone {
    Info,
    Error,
}

#[derive(Debug, Clone, Default)]
pub struct StartupOptions {
    pub initial_view: Option<ActiveView>,
    pub initial_theme: Option<ThemeMode>,
    pub initial_shelf: Option<ShelfEdge>,
    pub open_quick_settings: bool,
    pub exit_after_ms: Option<u64>,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    WindowResized(Size),
    KeyboardEscape,
    FocusSearch,
    ClearSearch,
    LaunchFirstFilteredApp,
    SwitchView(ActiveView),
    ToggleQuickSettings,
    SearchChanged(String),
    SelectCategory(String),
    LaunchApp(usize),
    NavigateDir(PathBuf),
    NavigateParent,
    NavigateHome,
    OpenFile(PathBuf),
    FileFilterChanged(String),
    ClearFileFilter,
    ToggleHiddenFiles,
    RefreshFiles,
    MountDrive(String),
    UnmountDrive(String),
    ServiceFilterChanged(String),
    SelectServiceStateFilter(ServiceFilter),
    ToggleTheme,
    ToggleShelfEdge,
    SetRamBudget(u64),
    RefreshSystem,
    SetPrimaryMonitor(String),
    SetMonitorMode(String, String),
    RequestPower(PowerAction),
    ConfirmPower,
    CancelPower,
    DismissNotice,
    AutoExit,
}

pub struct AyazShell {
    pub config: AyazConfig,
    pub active_view: ActiveView,
    pub quick_settings_open: bool,
    pub window_width: f32,
    pub search_query: String,
    pub selected_category: String,
    pub apps: Vec<AppEntry>,
    pub user_places: Vec<UserPlace>,
    pub current_dir: PathBuf,
    pub files: Vec<FileEntry>,
    pub file_filter: String,
    pub drives: Vec<DriveInfo>,
    pub monitors: Vec<MonitorInfo>,
    pub services: Vec<ServiceInfo>,
    pub service_filter: String,
    pub service_state_filter: ServiceFilter,
    pub telemetry: SystemTelemetry,
    pub clock_time: String,
    pub clock_date: String,
    pub status_notice: Option<(NoticeTone, String)>,
    pub pending_power_confirm: Option<PowerAction>,
    pub exit_after_ms: Option<u64>,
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
        if let Some(theme) = opts.initial_theme {
            config.theme = theme;
        }
        if let Some(shelf) = opts.initial_shelf {
            config.shelf_edge = shelf;
        }

        let mut collector = TelemetryCollector::new();
        let telemetry = collector.collect_full();
        let apps = AppLauncher::discover();
        let user_places = FileManager::quick_places();
        let current_dir = FileManager::home_dir();
        let files =
            FileManager::list_directory(&current_dir, config.show_hidden_files).unwrap_or_default();
        let drives = FileManager::list_removable_drives();
        let monitors = DisplayManager::list_monitors();
        let services = SystemController::list_systemd_services(48);
        let (clock_time, clock_date) = current_clock();

        Self {
            config,
            active_view: opts.initial_view.unwrap_or(ActiveView::Launcher),
            quick_settings_open: opts.open_quick_settings,
            window_width: 1280.0,
            search_query: String::new(),
            selected_category: "Tümü".to_string(),
            apps,
            user_places,
            current_dir,
            files,
            file_filter: String::new(),
            drives,
            monitors,
            services,
            service_filter: String::new(),
            service_state_filter: ServiceFilter::All,
            telemetry,
            clock_time,
            clock_date,
            status_notice: None,
            pending_power_confirm: None,
            exit_after_ms: opts.exit_after_ms,
            persist_config: true,
            collector,
        }
    }

    pub fn is_compact_layout(&self) -> bool {
        self.window_width < COMPACT_WIDTH_THRESHOLD
    }

    pub fn filtered_apps(&self) -> Vec<(usize, &AppEntry)> {
        let q = self.search_query.trim().to_lowercase();
        self.apps
            .iter()
            .enumerate()
            .filter(|(_, app)| {
                let cat_ok =
                    self.selected_category == "Tümü" || app.category == self.selected_category;
                let q_ok = q.is_empty()
                    || app.name.to_lowercase().contains(&q)
                    || app.comment.to_lowercase().contains(&q)
                    || app.category.to_lowercase().contains(&q);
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

    pub fn handle(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::Tick => {
                self.telemetry = self.collector.collect();
                let (t, d) = current_clock();
                self.clock_time = t;
                self.clock_date = d;
                Task::none()
            }
            Message::WindowResized(size) => {
                self.window_width = size.width;
                Task::none()
            }
            Message::KeyboardEscape => {
                if self.pending_power_confirm.is_some() {
                    self.pending_power_confirm = None;
                } else if self.quick_settings_open {
                    self.quick_settings_open = false;
                } else if self.status_notice.is_some() {
                    self.status_notice = None;
                } else if self.active_view == ActiveView::Launcher && !self.search_query.is_empty()
                {
                    self.search_query.clear();
                } else if self.active_view == ActiveView::Files && !self.file_filter.is_empty() {
                    self.file_filter.clear();
                } else if self.active_view == ActiveView::Monitor && !self.service_filter.is_empty()
                {
                    self.service_filter.clear();
                }
                Task::none()
            }
            Message::FocusSearch => {
                self.active_view = ActiveView::Launcher;
                self.quick_settings_open = false;
                self.pending_power_confirm = None;
                text_input::focus(launcher_search_id())
            }
            Message::ClearSearch => {
                self.search_query.clear();
                self.selected_category = "Tümü".to_string();
                Task::none()
            }
            Message::LaunchFirstFilteredApp => {
                if let Some((idx, _)) = self.filtered_apps().into_iter().next() {
                    self.launch_app(idx);
                } else {
                    self.set_notice(NoticeTone::Error, "Eşleşen uygulama bulunamadı");
                }
                Task::none()
            }
            Message::SwitchView(view) => {
                self.active_view = view;
                self.quick_settings_open = false;
                self.pending_power_confirm = None;
                if view == ActiveView::Files {
                    self.reload_files();
                } else if view == ActiveView::Monitor || view == ActiveView::Settings {
                    self.reload_system();
                }
                Task::none()
            }
            Message::ToggleQuickSettings => {
                self.quick_settings_open = !self.quick_settings_open;
                if !self.quick_settings_open {
                    self.pending_power_confirm = None;
                }
                Task::none()
            }
            Message::SearchChanged(q) => {
                self.search_query = q;
                Task::none()
            }
            Message::SelectCategory(cat) => {
                self.selected_category = cat;
                Task::none()
            }
            Message::LaunchApp(idx) => {
                self.launch_app(idx);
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
            Message::NavigateHome => {
                self.navigate_to(FileManager::home_dir());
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
            Message::ClearFileFilter => {
                self.file_filter.clear();
                Task::none()
            }
            Message::ToggleHiddenFiles => {
                self.config.show_hidden_files = !self.config.show_hidden_files;
                self.save_config();
                self.reload_files();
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
            Message::ServiceFilterChanged(q) => {
                self.service_filter = q;
                Task::none()
            }
            Message::SelectServiceStateFilter(filter) => {
                self.service_state_filter = filter;
                Task::none()
            }
            Message::ToggleTheme => {
                self.config.theme = self.config.theme.toggle();
                self.save_config();
                Task::none()
            }
            Message::ToggleShelfEdge => {
                self.config.shelf_edge = self.config.shelf_edge.toggle();
                self.save_config();
                Task::none()
            }
            Message::SetRamBudget(mb) => {
                self.config.ram_budget_mb = clamp_ram_budget(mb);
                self.save_config();
                self.set_notice(
                    NoticeTone::Info,
                    format!("Bellek bütçesi {} MB olarak ayarlandı", self.config.ram_budget_mb),
                );
                Task::none()
            }
            Message::RefreshSystem => {
                self.reload_system();
                self.set_notice(NoticeTone::Info, "Sistem ve ekran verileri yenilendi");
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
                match DisplayManager::set_mode(&out, &mode) {
                    Ok(ok) => self.set_notice(NoticeTone::Info, ok),
                    Err(err) => self.set_notice(NoticeTone::Error, err),
                }
                self.monitors = DisplayManager::list_monitors();
                Task::none()
            }
            Message::RequestPower(action) => {
                match action {
                    PowerAction::Reboot | PowerAction::PowerOff => {
                        self.quick_settings_open = true;
                        self.pending_power_confirm = Some(action);
                    }
                    PowerAction::Lock | PowerAction::Suspend => {
                        self.pending_power_confirm = None;
                        self.execute_power(action);
                    }
                }
                Task::none()
            }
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
            Message::DismissNotice => {
                self.status_notice = None;
                Task::none()
            }
            Message::AutoExit => iced::exit(),
        }
    }

    fn save_config(&self) {
        if self.persist_config {
            let _ = self.config.save();
        }
    }

    fn set_notice(&mut self, tone: NoticeTone, text: impl Into<String>) {
        self.status_notice = Some((tone, text.into()));
    }

    fn launch_app(&mut self, idx: usize) {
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
                self.status_notice = None;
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
    }
}

fn current_clock() -> (String, String) {
    let now = Local::now();
    (
        now.format("%H:%M").to_string(),
        now.format("%d.%m.%Y").to_string(),
    )
}
