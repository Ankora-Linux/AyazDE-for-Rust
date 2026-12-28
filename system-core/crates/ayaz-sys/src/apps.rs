use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::security::sanitize_desktop_exec;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum MenuCategory {
    #[default]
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

impl MenuCategory {
    pub const ALL: [Self; 9] = [
        Self::Favorites,
        Self::All,
        Self::Internet,
        Self::Office,
        Self::Media,
        Self::Dev,
        Self::Games,
        Self::System,
        Self::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Favorites => "Sık Kullanılanlar",
            Self::All => "Tüm Uygulamalar",
            Self::Internet => "İnternet",
            Self::Office => "Ofis",
            Self::Media => "Çoklu Ortam",
            Self::Dev => "Geliştirme",
            Self::Games => "Oyun",
            Self::System => "Sistem",
            Self::Settings => "Ayarlar",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DesktopApp {
    pub id: String,
    pub name: String,
    pub comment: String,
    pub exec: String,
    pub icon: String,
    pub categories: Vec<String>,
    pub terminal: bool,
}

impl DesktopApp {
    pub fn menu_category(&self) -> MenuCategory {
        let hay = format!(
            "{} {} {}",
            self.id.to_lowercase(),
            self.name.to_lowercase(),
            self.categories.join(" ").to_lowercase()
        );
        if hay.contains("game")
            || hay.contains("steam")
            || hay.contains("lutris")
            || hay.contains("wine")
            || hay.contains("supertux")
        {
            MenuCategory::Games
        } else if hay.contains("network")
            || hay.contains("webbrowser")
            || hay.contains("firefox")
            || hay.contains("brave")
            || hay.contains("chromium")
            || hay.contains("telegram")
            || hay.contains("discord")
        {
            MenuCategory::Internet
        } else if hay.contains("development")
            || hay.contains("ide")
            || hay.contains("code")
            || hay.contains("geany")
        {
            MenuCategory::Dev
        } else if hay.contains("office")
            || hay.contains("libreoffice")
            || hay.contains("onlyoffice")
            || hay.contains("calc")
            || hay.contains("writer")
        {
            MenuCategory::Office
        } else if hay.contains("audio")
            || hay.contains("video")
            || hay.contains("graphics")
            || hay.contains("vlc")
            || hay.contains("gimp")
            || hay.contains("inkscape")
            || hay.contains("obs")
        {
            MenuCategory::Media
        } else if hay.contains("settings") || hay.contains("preferences") {
            MenuCategory::Settings
        } else {
            MenuCategory::System
        }
    }
}

pub fn launcher_norm(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        let mapped = match ch {
            'Ğ' | 'ğ' => Some('g'),
            'Ü' | 'ü' => Some('u'),
            'Ş' | 'ş' => Some('s'),
            'Ö' | 'ö' => Some('o'),
            'Ç' | 'ç' => Some('c'),
            'İ' | 'I' | 'ı' => Some('i'),
            'Â' | 'â' => Some('a'),
            ' ' | '-' | '_' | '.' | '(' | ')' | '/' | ',' | ':' => None,
            other => Some(other.to_ascii_lowercase()),
        };
        if let Some(c) = mapped {
            out.push(c);
        }
    }
    out
}

pub fn parse_desktop_file(id: &str, content: &str) -> Option<DesktopApp> {
    let mut in_entry = false;
    let mut name = None;
    let mut name_tr = None;
    let mut comment = String::new();
    let mut comment_tr = None;
    let mut exec = None;
    let mut icon = String::new();
    let mut categories = Vec::new();
    let mut terminal = false;
    let mut hidden = false;
    let mut no_display = false;
    let mut app_type = String::new();

    for raw_line in content.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        if !in_entry {
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim();
        match key {
            "Type" => app_type = val.to_string(),
            "Name" => name = Some(val.to_string()),
            "Name[tr]" | "Name[tr_TR]" => name_tr = Some(val.to_string()),
            "Comment" => comment = val.to_string(),
            "Comment[tr]" | "Comment[tr_TR]" => comment_tr = Some(val.to_string()),
            "Exec" => exec = Some(val.to_string()),
            "Icon" => icon = val.to_string(),
            "Categories" => {
                categories = val
                    .split(';')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .collect();
            }
            "Terminal" => terminal = val.eq_ignore_ascii_case("true"),
            "Hidden" => hidden = val.eq_ignore_ascii_case("true"),
            "NoDisplay" => no_display = val.eq_ignore_ascii_case("true"),
            _ => {}
        }
    }

    if hidden || no_display || (!app_type.is_empty() && app_type != "Application") {
        return None;
    }
    let final_name = name_tr.or(name)?;
    let final_exec = exec?;
    if final_name.is_empty() || final_exec.is_empty() {
        return None;
    }
    Some(DesktopApp {
        id: id.to_string(),
        name: final_name,
        comment: comment_tr.unwrap_or(comment),
        exec: final_exec,
        icon,
        categories,
        terminal,
    })
}

pub fn strip_exec_field_codes(exec: &str) -> Vec<String> {
    sanitize_desktop_exec(exec).unwrap_or_default()
}

pub fn scan_xdg_applications() -> Vec<DesktopApp> {
    let mut map: BTreeMap<String, DesktopApp> = BTreeMap::new();
    let mut dirs = vec![PathBuf::from("/usr/share/applications")];
    if let Some(data_dir) = dirs::data_dir() {
        dirs.push(data_dir.join("applications"));
    }
    for dir in dirs {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("desktop") {
                continue;
            }
            let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            let Ok(content) = fs::read_to_string(&path) else {
                continue;
            };
            if let Some(app) = parse_desktop_file(stem, &content) {
                map.insert(app.name.to_lowercase() + ":" + stem, app);
            }
        }
    }
    map.into_values().collect()
}

pub fn scan_desktop_shortcuts() -> Vec<String> {
    let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
    let candidates = [
        dirs::desktop_dir().unwrap_or_else(|| home.join("Desktop")),
        home.join("Masaüstü"),
    ];
    let mut names = Vec::new();
    for dir in candidates {
        let Ok(entries) = fs::read_dir(dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with('.') && !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names.sort_by_key(|a| a.to_lowercase());
    names.truncate(12);
    names
}

pub fn launch_app_detached(exec: &str) -> SysResult<()> {
    let argv = sanitize_desktop_exec(exec)?;
    let Some((program, args)) = argv.split_first() else {
        return Err(SysError::InvalidInput("Uygulama komutu boş".to_string()));
    };
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .env_remove("WEBKIT_DISABLE_SANDBOX_THIS_IS_DANGEROUS");
    cmd.spawn()
        .map(|_| ())
        .map_err(|e| SysError::CommandFailed(format!("{program} başlatılamadı: {e}")))
}
