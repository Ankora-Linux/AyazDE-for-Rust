use ayaz_core::{
    AppEntry, AppLauncher, AyazConfig, DisplayManager, DriveInfo, FileEntry, FileManager,
    MonitorInfo, PowerAction, ServiceInfo, SystemController, SystemTelemetry, TelemetryCollector,
};
use chrono::Local;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Launcher,
    Files,
    Monitor,
    Settings,
}

#[derive(Debug, Clone)]
pub enum Message {
    Tick,
    SwitchView(ActiveView),
    ToggleQuickSettings,
    SearchChanged(String),
    SelectCategory(String),
    LaunchApp(usize),
    NavigateDir(PathBuf),
    NavigateParent,
    NavigateHome,
    OpenFile(PathBuf),
    ToggleHiddenFiles,
    RefreshFiles,
    MountDrive(String),
    UnmountDrive(String),
    ToggleTheme,
    ToggleShelfEdge,
    RefreshSystem,
    SetPrimaryMonitor(String),
    SetMonitorMode(String, String),
    RunPower(PowerAction),
    DismissNotice,
}

pub struct AyazShell {
    pub config: AyazConfig,
    pub active_view: ActiveView,
    pub quick_settings_open: bool,
    pub search_query: String,
    pub selected_category: String,
    pub apps: Vec<AppEntry>,
    pub current_dir: PathBuf,
    pub files: Vec<FileEntry>,
    pub drives: Vec<DriveInfo>,
    pub monitors: Vec<MonitorInfo>,
    pub services: Vec<ServiceInfo>,
    pub telemetry: SystemTelemetry,
    pub clock_time: String,
    pub clock_date: String,
    pub status_notice: Option<String>,
    collector: TelemetryCollector,
}

impl AyazShell {
    pub fn init() -> Self {
        let config = AyazConfig::load();
        let mut collector = TelemetryCollector::new();
        let telemetry = collector.collect();
        let apps = AppLauncher::discover();
        let current_dir = FileManager::home_dir();
        let files =
            FileManager::list_directory(&current_dir, config.show_hidden_files).unwrap_or_default();
        let drives = FileManager::list_removable_drives();
        let monitors = DisplayManager::list_monitors();
        let services = SystemController::list_systemd_services(24);
        let (clock_time, clock_date) = current_clock();

        Self {
            config,
            active_view: ActiveView::Launcher,
            quick_settings_open: false,
            search_query: String::new(),
            selected_category: "Tümü".to_string(),
            apps,
            current_dir,
            files,
            drives,
            monitors,
            services,
            telemetry,
            clock_time,
            clock_date,
            status_notice: None,
            collector,
        }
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

    pub fn handle(&mut self, msg: Message) {
        match msg {
            Message::Tick => {
                self.telemetry = self.collector.collect();
                let (t, d) = current_clock();
                self.clock_time = t;
                self.clock_date = d;
            }
            Message::SwitchView(view) => {
                self.active_view = view;
                self.quick_settings_open = false;
                if view == ActiveView::Files {
                    self.reload_files();
                } else if view == ActiveView::Monitor || view == ActiveView::Settings {
                    self.reload_system();
                }
            }
            Message::ToggleQuickSettings => {
                self.quick_settings_open = !self.quick_settings_open;
            }
            Message::SearchChanged(q) => {
                self.search_query = q;
            }
            Message::SelectCategory(cat) => {
                self.selected_category = cat;
            }
            Message::LaunchApp(idx) => {
                if let Some(app) = self.apps.get(idx) {
                    match AppLauncher::launch(app) {
                        Ok(ok) => self.status_notice = Some(ok),
                        Err(err) => self.status_notice = Some(err),
                    }
                }
            }
            Message::NavigateDir(path) => {
                match FileManager::list_directory(&path, self.config.show_hidden_files) {
                    Ok(entries) => {
                        self.current_dir = path;
                        self.files = entries;
                        self.status_notice = None;
                    }
                    Err(err) => self.status_notice = Some(err),
                }
            }
            Message::NavigateParent => {
                if let Some(parent) = self.current_dir.parent().map(PathBuf::from) {
                    self.handle(Message::NavigateDir(parent));
                }
            }
            Message::NavigateHome => {
                self.handle(Message::NavigateDir(FileManager::home_dir()));
            }
            Message::OpenFile(path) => match FileManager::open_path(&path) {
                Ok(ok) => self.status_notice = Some(ok),
                Err(err) => self.status_notice = Some(err),
            },
            Message::ToggleHiddenFiles => {
                self.config.show_hidden_files = !self.config.show_hidden_files;
                let _ = self.config.save();
                self.reload_files();
            }
            Message::RefreshFiles => {
                self.reload_files();
                self.status_notice = Some("Dosya ve disk listesi yenilendi.".to_string());
            }
            Message::MountDrive(dev) => {
                match FileManager::mount_drive(&dev) {
                    Ok(ok) => self.status_notice = Some(ok),
                    Err(err) => self.status_notice = Some(err),
                }
                self.drives = FileManager::list_removable_drives();
            }
            Message::UnmountDrive(dev) => {
                match FileManager::unmount_drive(&dev) {
                    Ok(ok) => self.status_notice = Some(ok),
                    Err(err) => self.status_notice = Some(err),
                }
                self.drives = FileManager::list_removable_drives();
            }
            Message::ToggleTheme => {
                self.config.theme = self.config.theme.toggle();
                let _ = self.config.save();
            }
            Message::ToggleShelfEdge => {
                self.config.shelf_edge = self.config.shelf_edge.toggle();
                let _ = self.config.save();
            }
            Message::RefreshSystem => {
                self.reload_system();
                self.status_notice = Some("Sistem ve ekran verileri yenilendi.".to_string());
            }
            Message::SetPrimaryMonitor(out) => {
                match DisplayManager::set_primary(&out) {
                    Ok(ok) => self.status_notice = Some(ok),
                    Err(err) => self.status_notice = Some(err),
                }
                self.monitors = DisplayManager::list_monitors();
            }
            Message::SetMonitorMode(out, mode) => {
                match DisplayManager::set_mode(&out, &mode) {
                    Ok(ok) => self.status_notice = Some(ok),
                    Err(err) => self.status_notice = Some(err),
                }
                self.monitors = DisplayManager::list_monitors();
            }
            Message::RunPower(action) => match SystemController::run_power_action(action) {
                Ok(ok) => self.status_notice = Some(ok),
                Err(err) => self.status_notice = Some(err),
            },
            Message::DismissNotice => {
                self.status_notice = None;
            }
        }
    }

    fn reload_files(&mut self) {
        self.files = FileManager::list_directory(&self.current_dir, self.config.show_hidden_files)
            .unwrap_or_default();
        self.drives = FileManager::list_removable_drives();
    }

    fn reload_system(&mut self) {
        self.telemetry = self.collector.collect();
        self.monitors = DisplayManager::list_monitors();
        self.services = SystemController::list_systemd_services(24);
    }
}

fn current_clock() -> (String, String) {
    let now = Local::now();
    (
        now.format("%H:%M").to_string(),
        now.format("%d.%m.%Y").to_string(),
    )
}
