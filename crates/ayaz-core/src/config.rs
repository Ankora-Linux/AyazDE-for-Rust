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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FaceId {
    #[default]
    Kiyi,
    Arduvaz,
    Bakir,
    Bostan,
    Civata,
    Legacy,
}

impl FaceId {
    pub const ALL: [Self; 6] = [
        Self::Kiyi,
        Self::Arduvaz,
        Self::Bakir,
        Self::Bostan,
        Self::Civata,
        Self::Legacy,
    ];

    pub fn from_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "5" | "kiyi" => Some(Self::Kiyi),
            "default" | "1" | "arduvaz" => Some(Self::Arduvaz),
            "2" | "bakir" => Some(Self::Bakir),
            "3" | "bostan" => Some(Self::Bostan),
            "8" | "civata" => Some(Self::Civata),
            "legacy" | "6" | "classic" | "klasik" => Some(Self::Legacy),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Kiyi => "Kıyı",
            Self::Arduvaz => "Arduvaz",
            Self::Bakir => "Bakır",
            Self::Bostan => "Bostan",
            Self::Civata => "Cıvata",
            Self::Legacy => "Klasik 4.7",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::Kiyi => "Sol 56 px dikey raf veya alt 52 px yatay çubuk",
            Self::Arduvaz => "İkili yüzen kapsül alt panel ve sade masaüstü",
            Self::Bakir => "Sıcak grafit yüzeyler ve mat bakır vurgu",
            Self::Bostan => "Üst menü çubuğu ve ortalanmış yüzen dock",
            Self::Civata => "Üst 32 px teknik Waybar şeridi ve keskin kenarlar",
            Self::Legacy => "Tam genişlik klasik alt görev çubuğu",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Kiyi => "5",
            Self::Arduvaz => "default",
            Self::Bakir => "2",
            Self::Bostan => "3",
            Self::Civata => "8",
            Self::Legacy => "legacy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemePreset {
    #[default]
    KiyiDark,
    KiyiLight,
    ArduvazDark,
    ArduvazLight,
    Bakir,
    Bostan,
    Civata,
    ClassicDark,
}

impl ThemePreset {
    pub const ALL: [Self; 8] = [
        Self::KiyiDark,
        Self::KiyiLight,
        Self::ArduvazDark,
        Self::ArduvazLight,
        Self::Bakir,
        Self::Bostan,
        Self::Civata,
        Self::ClassicDark,
    ];

    pub fn from_cli(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "kiyi-dark" | "kiyi" | "dark" => Some(Self::KiyiDark),
            "kiyi-light" | "light" => Some(Self::KiyiLight),
            "arduvaz-dark" | "arduvaz" => Some(Self::ArduvazDark),
            "arduvaz-light" => Some(Self::ArduvazLight),
            "bakir" => Some(Self::Bakir),
            "bostan" => Some(Self::Bostan),
            "civata" => Some(Self::Civata),
            "classic-dark" | "classic" | "legacy" => Some(Self::ClassicDark),
            _ => None,
        }
    }

    pub fn is_light(self) -> bool {
        matches!(
            self,
            Self::KiyiLight | Self::ArduvazLight | Self::Bostan | Self::Civata
        )
    }

    pub fn to_mode(self) -> ThemeMode {
        if self.is_light() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        }
    }

    pub fn toggle_light_dark(self) -> Self {
        match self {
            Self::KiyiDark => Self::KiyiLight,
            Self::KiyiLight => Self::KiyiDark,
            Self::ArduvazDark => Self::ArduvazLight,
            Self::ArduvazLight => Self::ArduvazDark,
            Self::Bakir => Self::ArduvazLight,
            Self::Bostan => Self::Bakir,
            Self::Civata => Self::ClassicDark,
            Self::ClassicDark => Self::Civata,
        }
    }

    pub fn default_wallpaper(self) -> WallpaperId {
        match self {
            Self::KiyiDark | Self::ArduvazDark => WallpaperId::Arduvaz,
            Self::KiyiLight | Self::ArduvazLight => WallpaperId::ArduvazAcik,
            Self::Bakir => WallpaperId::Bakir,
            Self::Bostan => WallpaperId::Bostan,
            Self::Civata => WallpaperId::Civata,
            Self::ClassicDark => WallpaperId::Kobalt,
        }
    }

    pub fn default_for_face(face: FaceId) -> Self {
        match face {
            FaceId::Kiyi => Self::KiyiDark,
            FaceId::Arduvaz => Self::ArduvazDark,
            FaceId::Bakir => Self::Bakir,
            FaceId::Bostan => Self::Bostan,
            FaceId::Civata => Self::Civata,
            FaceId::Legacy => Self::ClassicDark,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::KiyiDark => "Kıyı Koyu",
            Self::KiyiLight => "Kıyı Açık",
            Self::ArduvazDark => "Arduvaz Koyu",
            Self::ArduvazLight => "Arduvaz Açık",
            Self::Bakir => "Bakır",
            Self::Bostan => "Bostan",
            Self::Civata => "Cıvata",
            Self::ClassicDark => "Klasik 4.7",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::KiyiDark => "Obsidyen raf ve mavi vurgu",
            Self::KiyiLight => "Mimari kâğıt ve mavi vurgu",
            Self::ArduvazDark => "Antrasit mat yüzey ve buz mavi",
            Self::ArduvazLight => "Sıcak taş kâğıt ve kiremit vurgu",
            Self::Bakir => "Sıcak grafit ve mat bakır vurgu",
            Self::Bostan => "Adaçayı yeşili, mat açık",
            Self::Civata => "Teknik kâğıt, is ve kobalt",
            Self::ClassicDark => "Modern grafit ve mavi vurgu",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum WallpaperId {
    #[default]
    Arduvaz,
    ArduvazAcik,
    Bakir,
    Bostan,
    Civata,
    Kobalt,
}

impl WallpaperId {
    pub const ALL: [Self; 6] = [
        Self::Arduvaz,
        Self::ArduvazAcik,
        Self::Bakir,
        Self::Bostan,
        Self::Civata,
        Self::Kobalt,
    ];

    pub fn filename(self) -> &'static str {
        match self {
            Self::Arduvaz => "wallpaper-arduvaz.jpg",
            Self::ArduvazAcik => "wallpaper-arduvaz-acik.jpg",
            Self::Bakir => "wallpaper-bakir.jpg",
            Self::Bostan => "wallpaper-bostan.jpg",
            Self::Civata => "wallpaper-civata.jpg",
            Self::Kobalt => "wallpaper-kobalt.jpg",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Arduvaz => "Arduvaz Koyu",
            Self::ArduvazAcik => "Arduvaz Açık",
            Self::Bakir => "Bakır Dağ",
            Self::Bostan => "Bostan Vadi",
            Self::Civata => "Cıvata Zirve",
            Self::Kobalt => "Kobalt Gece",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum KeyboardLayout {
    #[default]
    TrQ,
    TrF,
    Us,
}

impl KeyboardLayout {
    pub const ALL: [Self; 3] = [Self::TrQ, Self::TrF, Self::Us];

    pub fn label(self) -> &'static str {
        match self {
            Self::TrQ => "Türkçe Q",
            Self::TrF => "Türkçe F",
            Self::Us => "İngilizce US",
        }
    }

    pub fn xkb_code(self) -> &'static str {
        match self {
            Self::TrQ => "tr",
            Self::TrF => "tr(f)",
            Self::Us => "us",
        }
    }
}

fn default_true() -> bool {
    true
}

fn default_city() -> String {
    "Ankara".to_string()
}

fn default_volume() -> u8 {
    72
}

fn default_brightness() -> u8 {
    100
}

fn default_ram_budget() -> u64 {
    650
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AyazConfig {
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default)]
    pub shelf_edge: ShelfEdge,
    #[serde(default = "default_ram_budget")]
    pub ram_budget_mb: u64,
    #[serde(default)]
    pub show_hidden_files: bool,
    #[serde(default)]
    pub face: FaceId,
    #[serde(default)]
    pub theme_preset: ThemePreset,
    #[serde(default)]
    pub wallpaper: WallpaperId,
    #[serde(default)]
    pub keyboard_layout: KeyboardLayout,
    #[serde(default = "default_true")]
    pub show_clock_widget: bool,
    #[serde(default = "default_true")]
    pub show_weather_widget: bool,
    #[serde(default = "default_true")]
    pub show_memory_widget: bool,
    #[serde(default)]
    pub dynamic_island: bool,
    #[serde(default)]
    pub night_light: bool,
    #[serde(default)]
    pub focus_mode: bool,
    #[serde(default)]
    pub battery_saver: bool,
    #[serde(default)]
    pub eco_ram_mode: bool,
    #[serde(default)]
    pub hide_welcome: bool,
    #[serde(default = "default_city")]
    pub weather_city: String,
    #[serde(default = "default_volume")]
    pub volume_percent: u8,
    #[serde(default)]
    pub volume_muted: bool,
    #[serde(default = "default_brightness")]
    pub brightness_percent: u8,
}

impl Default for AyazConfig {
    fn default() -> Self {
        Self {
            theme: ThemeMode::Dark,
            shelf_edge: ShelfEdge::Left,
            ram_budget_mb: 650,
            show_hidden_files: false,
            face: FaceId::Kiyi,
            theme_preset: ThemePreset::KiyiDark,
            wallpaper: WallpaperId::Arduvaz,
            keyboard_layout: KeyboardLayout::TrQ,
            show_clock_widget: true,
            show_weather_widget: true,
            show_memory_widget: true,
            dynamic_island: false,
            night_light: false,
            focus_mode: false,
            battery_saver: false,
            eco_ram_mode: false,
            hide_welcome: false,
            weather_city: default_city(),
            volume_percent: default_volume(),
            volume_muted: false,
            brightness_percent: default_brightness(),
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
        cfg.normalize();
        cfg
    }

    pub fn normalize(&mut self) {
        self.ram_budget_mb = clamp_ram_budget(self.ram_budget_mb);
        self.volume_percent = self.volume_percent.min(100);
        self.brightness_percent = self.brightness_percent.clamp(20, 100);
        self.theme = self.theme_preset.to_mode();
        if self.weather_city.trim().is_empty() {
            self.weather_city = default_city();
        }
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
        normalized.normalize();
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
    fn config_roundtrip_and_legacy_json_compat() {
        let legacy = r#"{"theme":"Light","shelf_edge":"Bottom","ram_budget_mb":512,"show_hidden_files":true}"#;
        let parsed: AyazConfig = serde_json::from_str(legacy).unwrap();
        assert_eq!(parsed.ram_budget_mb, 512);
        assert!(parsed.show_hidden_files);
        assert_eq!(parsed.face, FaceId::Kiyi);
        assert_eq!(parsed.weather_city, "Ankara");

        let mut full = AyazConfig {
            face: FaceId::Bostan,
            theme_preset: ThemePreset::Bostan,
            wallpaper: WallpaperId::Bostan,
            keyboard_layout: KeyboardLayout::TrF,
            volume_percent: 150,
            brightness_percent: 5,
            ..AyazConfig::default()
        };
        full.normalize();
        assert_eq!(full.volume_percent, 100);
        assert_eq!(full.brightness_percent, 20);
        let json = serde_json::to_string(&full).unwrap();
        let reparsed: AyazConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(reparsed, full);
    }

    #[test]
    fn toggles_and_cli_mappings_work() {
        assert_eq!(ThemeMode::Dark.toggle(), ThemeMode::Light);
        assert_eq!(ShelfEdge::Left.toggle(), ShelfEdge::Bottom);
        assert_eq!(FaceId::from_cli("5"), Some(FaceId::Kiyi));
        assert_eq!(FaceId::from_cli("default"), Some(FaceId::Arduvaz));
        assert_eq!(FaceId::from_cli("3"), Some(FaceId::Bostan));
        assert_eq!(FaceId::from_cli("8"), Some(FaceId::Civata));
        assert_eq!(ThemePreset::from_cli("civata"), Some(ThemePreset::Civata));
        assert_eq!(
            ThemePreset::Bostan.default_wallpaper(),
            WallpaperId::Bostan
        );
    }

    #[test]
    fn ram_budget_clamps_to_safe_bounds() {
        assert_eq!(clamp_ram_budget(0), RAM_BUDGET_MIN_MB);
        assert_eq!(clamp_ram_budget(128), RAM_BUDGET_MIN_MB);
        assert_eq!(clamp_ram_budget(650), 650);
        assert_eq!(clamp_ram_budget(9999), RAM_BUDGET_MAX_MB);
    }
}
