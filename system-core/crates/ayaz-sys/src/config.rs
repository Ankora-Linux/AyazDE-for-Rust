use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum FaceId {
    #[default]
    Arduvaz,
    Bakir,
    Bostan,
    Civata,
    Legacy,
}

impl FaceId {
    pub const ALL: [Self; 5] = [
        Self::Arduvaz,
        Self::Bakir,
        Self::Bostan,
        Self::Civata,
        Self::Legacy,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::Arduvaz => "default",
            Self::Bakir => "2",
            Self::Bostan => "3",
            Self::Civata => "8",
            Self::Legacy => "legacy",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Arduvaz => "Arduvaz",
            Self::Bakir => "Bakır",
            Self::Bostan => "Bostan",
            Self::Civata => "Cıvata",
            Self::Legacy => "Klasik 4.7",
        }
    }

    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Arduvaz => "İkili yüzen kapsül, açık/koyu",
            Self::Bakir => "Sıcak grafit, alt kapsül",
            Self::Bostan => "Üst menü çubuğu ve cam dock",
            Self::Civata => "Waybar modülleri ve kobalt çerçeve",
            Self::Legacy => "Alt görev çubuğu ve Dinamik Ada",
        }
    }

    pub fn from_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "default" | "arduvaz" | "1" => Some(Self::Arduvaz),
            "2" | "bakir" => Some(Self::Bakir),
            "3" | "bostan" => Some(Self::Bostan),
            "8" | "civata" => Some(Self::Civata),
            "legacy" | "klasik" | "4.7" => Some(Self::Legacy),
            _ => None,
        }
    }

    pub fn default_theme(self) -> ThemeMode {
        match self {
            Self::Arduvaz | Self::Bakir | Self::Legacy => ThemeMode::Dark,
            Self::Bostan | Self::Civata => ThemeMode::Light,
        }
    }

    pub fn default_accent_hex(self, theme: ThemeMode) -> &'static str {
        match (self, theme) {
            (Self::Arduvaz, ThemeMode::Dark) => "#3b82f6",
            (Self::Arduvaz, ThemeMode::Light) => "#2563eb",
            (Self::Bakir, _) => "#d88c5a",
            (Self::Bostan, _) => "#3b7230",
            (Self::Civata, _) => "#1d4ed8",
            (Self::Legacy, _) => "#4cc2ff",
        }
    }

    pub fn default_wallpaper(self, theme: ThemeMode) -> &'static str {
        match (self, theme) {
            (Self::Arduvaz, ThemeMode::Dark) => "wallpaper-arduvaz.jpg",
            (Self::Arduvaz, ThemeMode::Light) => "wallpaper-arduvaz-acik.jpg",
            (Self::Bakir, _) => "wallpaper-bakir.jpg",
            (Self::Bostan, _) => "wallpaper-bostan.jpg",
            (Self::Civata, _) => "wallpaper-civata.jpg",
            (Self::Legacy, _) => "wallpaper-mountain.jpg",
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ThemeId {
    #[default]
    Dark,
    Light,
    Bakir,
    Bostan,
    Civata,
    ClassicDark,
}

impl ThemeId {
    pub fn as_mode(self) -> ThemeMode {
        match self {
            Self::Light | Self::Bostan | Self::Civata => ThemeMode::Light,
            Self::Dark | Self::Bakir | Self::ClassicDark => ThemeMode::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum PanelPosition {
    #[default]
    Bottom,
    Top,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum TaskbarAlign {
    #[default]
    Center,
    Left,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum ShelfPosition {
    Left,
    #[default]
    Bottom,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum PowerProfile {
    PowerSaver,
    #[default]
    Balanced,
    Performance,
}

impl PowerProfile {
    pub fn label(self) -> &'static str {
        match self {
            Self::PowerSaver => "Pil Tasarrufu",
            Self::Balanced => "Dengeli",
            Self::Performance => "Performans",
        }
    }

    pub fn cli_name(self) -> &'static str {
        match self {
            Self::PowerSaver => "power-saver",
            Self::Balanced => "balanced",
            Self::Performance => "performance",
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_taskbar_height() -> u16 {
    46
}

fn default_corner_radius() -> u16 {
    10
}

fn default_night_light_temp() -> u32 {
    4200
}

fn default_ram_budget_mb() -> u32 {
    650
}

fn default_workspace() -> u8 {
    1
}

fn default_accent() -> String {
    "#3b82f6".to_string()
}

fn default_wallpaper() -> String {
    "wallpaper-arduvaz.jpg".to_string()
}

fn default_keyboard() -> String {
    "tr".to_string()
}

fn default_language() -> String {
    "tr_TR.UTF-8".to_string()
}

fn default_timezone() -> String {
    "Europe/Istanbul".to_string()
}

fn default_ollama_host() -> String {
    "http://127.0.0.1:11434".to_string()
}

fn default_ollama_model() -> String {
    "qwen2.5:3b".to_string()
}

fn default_pinned_apps() -> Vec<String> {
    vec![
        "files".to_string(),
        "brave".to_string(),
        "store".to_string(),
        "terminal".to_string(),
        "settings".to_string(),
    ]
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShellConfig {
    #[serde(default)]
    pub face: FaceId,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default = "default_true")]
    pub full_system_theme: bool,
    #[serde(default = "default_wallpaper")]
    pub wallpaper: String,
    #[serde(default = "default_accent")]
    pub accent_hex: String,
    #[serde(default)]
    pub panel_position: PanelPosition,
    #[serde(default)]
    pub taskbar_align: TaskbarAlign,
    #[serde(default)]
    pub shelf_position: ShelfPosition,
    #[serde(default = "default_taskbar_height")]
    pub taskbar_height: u16,
    #[serde(default = "default_corner_radius")]
    pub corner_radius: u16,
    #[serde(default = "default_true")]
    pub dynamic_island_enabled: bool,
    #[serde(default)]
    pub dnd_mode: bool,
    #[serde(default)]
    pub night_light: bool,
    #[serde(default = "default_night_light_temp")]
    pub night_light_temp: u32,
    #[serde(default)]
    pub power_profile: PowerProfile,
    #[serde(default)]
    pub battery_saver: bool,
    #[serde(default = "default_ram_budget_mb")]
    pub ram_budget_mb: u32,
    #[serde(default)]
    pub show_hidden_files: bool,
    #[serde(default = "default_true")]
    pub desktop_widgets_enabled: bool,
    #[serde(default)]
    pub first_run_completed: bool,
    #[serde(default = "default_workspace")]
    pub active_workspace: u8,
    #[serde(default = "default_keyboard")]
    pub keyboard_layout: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_timezone")]
    pub timezone: String,
    #[serde(default = "default_ollama_host")]
    pub ollama_host: String,
    #[serde(default = "default_ollama_model")]
    pub ollama_model: String,
    #[serde(default)]
    pub lock_pin_salt: String,
    #[serde(default)]
    pub lock_pin_hash: String,
    #[serde(default = "default_pinned_apps")]
    pub pinned_apps: Vec<String>,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            face: FaceId::Arduvaz,
            theme: ThemeMode::Dark,
            full_system_theme: true,
            wallpaper: default_wallpaper(),
            accent_hex: default_accent(),
            panel_position: PanelPosition::Bottom,
            taskbar_align: TaskbarAlign::Center,
            shelf_position: ShelfPosition::Bottom,
            taskbar_height: default_taskbar_height(),
            corner_radius: default_corner_radius(),
            dynamic_island_enabled: true,
            dnd_mode: false,
            night_light: false,
            night_light_temp: default_night_light_temp(),
            power_profile: PowerProfile::Balanced,
            battery_saver: false,
            ram_budget_mb: default_ram_budget_mb(),
            show_hidden_files: false,
            desktop_widgets_enabled: true,
            first_run_completed: false,
            active_workspace: default_workspace(),
            keyboard_layout: default_keyboard(),
            language: default_language(),
            timezone: default_timezone(),
            ollama_host: default_ollama_host(),
            ollama_model: default_ollama_model(),
            lock_pin_salt: String::new(),
            lock_pin_hash: String::new(),
            pinned_apps: default_pinned_apps(),
        }
    }
}

impl ShellConfig {
    pub fn apply_face(&mut self, face: FaceId) {
        self.face = face;
        if self.full_system_theme {
            self.theme = face.default_theme();
            self.wallpaper = face.default_wallpaper(self.theme).to_string();
            self.accent_hex = face.default_accent_hex(self.theme).to_string();
        }
        self.sanitize();
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode) {
        self.theme = mode;
        if self.face == FaceId::Arduvaz && self.full_system_theme {
            self.wallpaper = self.face.default_wallpaper(mode).to_string();
            self.accent_hex = self.face.default_accent_hex(mode).to_string();
        }
    }

    pub fn effective_theme_id(&self) -> ThemeId {
        match self.face {
            FaceId::Arduvaz => match self.theme {
                ThemeMode::Dark => ThemeId::Dark,
                ThemeMode::Light => ThemeId::Light,
            },
            FaceId::Bakir => ThemeId::Bakir,
            FaceId::Bostan => ThemeId::Bostan,
            FaceId::Civata => ThemeId::Civata,
            FaceId::Legacy => ThemeId::ClassicDark,
        }
    }

    pub fn sanitize(&mut self) {
        self.taskbar_height = self.taskbar_height.clamp(36, 60);
        self.corner_radius = self.corner_radius.clamp(6, 14);
        self.night_light_temp = self.night_light_temp.clamp(2500, 6500);
        self.ram_budget_mb = self.ram_budget_mb.clamp(256, 2048);
        self.active_workspace = self.active_workspace.clamp(1, 4);
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("ayaz-de")
        .join("native-shell.json")
}

pub fn load_config() -> ShellConfig {
    load_config_from(&config_path())
}

pub fn load_config_from(path: &Path) -> ShellConfig {
    let mut cfg = fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<ShellConfig>(&raw).ok())
        .unwrap_or_default();
    cfg.sanitize();
    cfg
}

pub fn save_config_atomic(cfg: &ShellConfig) -> SysResult<()> {
    save_config_atomic_to(&config_path(), cfg)
}

pub fn save_config_atomic_to(path: &Path, cfg: &ShellConfig) -> SysResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut clean = cfg.clone();
    clean.sanitize();
    let tmp_path = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(&clean)
        .map_err(|e| SysError::CommandFailed(format!("JSON serileştirme hatası: {e}")))?;
    fs::write(&tmp_path, body)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&tmp_path, path)?;
    Ok(())
}
