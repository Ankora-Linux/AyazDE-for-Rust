use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

pub const RAM_BUDGET_MIN_MB: u64 = 256;
pub const RAM_BUDGET_MAX_MB: u64 = 2048;

pub fn clamp_ram_budget(mb: u64) -> u64 {
    mb.clamp(RAM_BUDGET_MIN_MB, RAM_BUDGET_MAX_MB)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

impl ThemeMode {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Koyu (Kıyı)",
            Self::Light => "Açık (Kıyı)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ShelfEdge {
    #[default]
    Left,
    Bottom,
}

impl ShelfEdge {
    pub fn toggle(self) -> Self {
        match self {
            Self::Left => Self::Bottom,
            Self::Bottom => Self::Left,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "Sol Dikey Raf (56 px)",
            Self::Bottom => "Alt Yatay Çubuk (52 px)",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AyazConfig {
    pub theme: ThemeMode,
    pub shelf_edge: ShelfEdge,
    pub ram_budget_mb: u64,
    pub show_hidden_files: bool,
}

impl Default for AyazConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            shelf_edge: ShelfEdge::Left,
            ram_budget_mb: 650,
            show_hidden_files: false,
        }
    }
}

impl AyazConfig {
    pub fn config_path() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("ankora").join("ayaz-rust.json"))
    }

    pub fn load() -> Self {
        let Some(path) = Self::config_path() else {
            return Self::default();
        };
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        let mut cfg: Self = serde_json::from_str(&raw).unwrap_or_default();
        cfg.ram_budget_mb = clamp_ram_budget(cfg.ram_budget_mb);
        cfg
    }

    pub fn save(&self) -> Result<(), String> {
        let Some(path) = Self::config_path() else {
            return Err("Yapılandırma dizini bulunamadı".to_string());
        };
        let Some(parent) = path.parent() else {
            return Err("Yapılandırma üst dizini geçersiz".to_string());
        };
        fs::create_dir_all(parent)
            .map_err(|e| format!("Yapılandırma dizini oluşturulamadı: {e}"))?;

        let mut normalized = self.clone();
        normalized.ram_budget_mb = clamp_ram_budget(normalized.ram_budget_mb);
        let body = serde_json::to_string_pretty(&normalized)
            .map_err(|e| format!("Ayarlar serileştirilemedi: {e}"))?;

        let tmp_path = parent.join(format!(".ayaz-rust.json.tmp.{}", std::process::id()));
        if let Err(err) = fs::write(&tmp_path, body) {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("Geçici ayar dosyası yazılamadı: {err}"));
        }

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = fs::Permissions::from_mode(0o600);
            if let Err(err) = fs::set_permissions(&tmp_path, perms) {
                let _ = fs::remove_file(&tmp_path);
                return Err(format!("Ayar dosyası izinleri ayarlanamadı: {err}"));
            }
        }

        if let Err(err) = fs::rename(&tmp_path, &path) {
            let _ = fs::remove_file(&tmp_path);
            return Err(format!("Ayarlar atomik olarak kaydedilemedi: {err}"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_serialization() {
        let cfg = AyazConfig {
            theme: ThemeMode::Light,
            shelf_edge: ShelfEdge::Bottom,
            ram_budget_mb: 512,
            show_hidden_files: true,
        };
        let json = serde_json::to_string(&cfg).unwrap();
        let parsed: AyazConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(cfg, parsed);
    }

    #[test]
    fn toggles_switch_cleanly() {
        assert_eq!(ThemeMode::Dark.toggle(), ThemeMode::Light);
        assert_eq!(ThemeMode::Light.toggle(), ThemeMode::Dark);
        assert_eq!(ShelfEdge::Left.toggle(), ShelfEdge::Bottom);
        assert_eq!(ShelfEdge::Bottom.toggle(), ShelfEdge::Left);
    }

    #[test]
    fn ram_budget_clamps_to_safe_bounds() {
        assert_eq!(clamp_ram_budget(0), RAM_BUDGET_MIN_MB);
        assert_eq!(clamp_ram_budget(128), RAM_BUDGET_MIN_MB);
        assert_eq!(clamp_ram_budget(650), 650);
        assert_eq!(clamp_ram_budget(9999), RAM_BUDGET_MAX_MB);
    }
}
