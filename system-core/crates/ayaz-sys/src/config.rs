use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::SysResult;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum ShelfPosition {
    Left,
    Bottom,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ShellConfig {
    pub theme: ThemeMode,
    pub shelf_position: ShelfPosition,
    pub night_light: bool,
    pub night_light_temp: u32,
    pub show_hidden_files: bool,
    pub pinned_apps: Vec<String>,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            shelf_position: ShelfPosition::Left,
            night_light: false,
            night_light_temp: 4200,
            show_hidden_files: false,
            pinned_apps: vec![
                "firefox-esr".to_string(),
                "geany".to_string(),
                "libreoffice".to_string(),
                "vlc".to_string(),
            ],
        }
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
    fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<ShellConfig>(&raw).ok())
        .unwrap_or_default()
}

pub fn save_config_atomic(cfg: &ShellConfig) -> SysResult<()> {
    save_config_atomic_to(&config_path(), cfg)
}

pub fn save_config_atomic_to(path: &Path, cfg: &ShellConfig) -> SysResult<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp_path = path.with_extension("json.tmp");
    let body = serde_json::to_string_pretty(cfg)
        .map_err(|e| crate::error::SysError::CommandFailed(format!("JSON hatasi: {e}")))?;
    fs::write(&tmp_path, body)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(&tmp_path, fs::Permissions::from_mode(0o600));
    }
    fs::rename(&tmp_path, path)?;
    Ok(())
}
