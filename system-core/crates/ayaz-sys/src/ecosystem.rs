use std::fs;
use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::files::xdg_user_dirs;
use crate::security::{
    validate_http_url, validate_keyboard, validate_language, validate_timezone, validate_username,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PhoneConnectStatus {
    pub installed: bool,
    pub devices: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WebAppEntry {
    pub id: String,
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct GamingHubStatus {
    pub wine: bool,
    pub steam: bool,
    pub lutris: bool,
    pub gamemode: bool,
    pub vulkan: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SystemUserInfo {
    pub username: String,
    pub uid: u32,
    pub home: String,
    pub shell: String,
}

pub fn phone_connect_status() -> PhoneConnectStatus {
    let Ok(out) = Command::new("kdeconnect-cli")
        .arg("--list-available")
        .output()
    else {
        return PhoneConnectStatus {
            installed: false,
            devices: Vec::new(),
        };
    };
    if !out.status.success() {
        return PhoneConnectStatus {
            installed: true,
            devices: Vec::new(),
        };
    }
    let devices = String::from_utf8_lossy(&out.stdout)
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.ends_with("devices found"))
        .map(ToString::to_string)
        .collect();
    PhoneConnectStatus {
        installed: true,
        devices,
    }
}

pub fn list_webapps() -> Vec<WebAppEntry> {
    let Some(data_dir) = dirs::data_dir() else {
        return Vec::new();
    };
    let apps_dir = data_dir.join("applications");
    let Ok(entries) = fs::read_dir(apps_dir) else {
        return Vec::new();
    };
    let mut items = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(fname) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        if !fname.starts_with("ankora-webapp-") || !fname.ends_with(".desktop") {
            continue;
        }
        let Ok(raw) = fs::read_to_string(&path) else {
            continue;
        };
        let mut name = String::new();
        let mut url = String::new();
        for line in raw.lines() {
            if let Some(v) = line.strip_prefix("Name=") {
                name = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("X-Ankora-URL=") {
                url = v.trim().to_string();
            }
        }
        if !name.is_empty() {
            items.push(WebAppEntry {
                id: fname.trim_end_matches(".desktop").to_string(),
                name,
                url,
            });
        }
    }
    items.sort_by_key(|a| a.name.to_lowercase());
    items
}

pub fn add_webapp(name: &str, url: &str) -> SysResult<WebAppEntry> {
    let clean_name = name.trim();
    if clean_name.is_empty() || clean_name.len() > 64 || clean_name.contains('\n') {
        return Err(SysError::InvalidInput("Geçersiz uygulama adı".to_string()));
    }
    let clean_url = validate_http_url(url)?;
    let slug: String = clean_name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    let slug = slug.trim_matches('-').to_string();
    if slug.is_empty() {
        return Err(SysError::InvalidInput(
            "Uygulama adı geçerli ASCII harf veya rakam içermeli".to_string(),
        ));
    }
    let id = format!("ankora-webapp-{slug}");
    let data_dir = dirs::data_dir()
        .ok_or_else(|| SysError::NotSupported("Veri dizini belirlenemedi".to_string()))?;
    let apps_dir = data_dir.join("applications");
    fs::create_dir_all(&apps_dir)?;
    let content = format!(
        "[Desktop Entry]\nType=Application\nName={clean_name}\nExec=xdg-open {clean_url}\nIcon=applications-internet\nCategories=Network;\nX-Ankora-URL={clean_url}\n"
    );
    fs::write(apps_dir.join(format!("{id}.desktop")), content)?;
    Ok(WebAppEntry {
        id,
        name: clean_name.to_string(),
        url: clean_url.to_string(),
    })
}

pub fn remove_webapp(id: &str) -> SysResult<()> {
    if !id.starts_with("ankora-webapp-") || id.contains('/') || id.contains("..") {
        return Err(SysError::InvalidInput("Geçersiz WebApp kimliği".to_string()));
    }
    let data_dir = dirs::data_dir()
        .ok_or_else(|| SysError::NotSupported("Veri dizini belirlenemedi".to_string()))?;
    let path = data_dir.join("applications").join(format!("{id}.desktop"));
    if path.exists() {
        fs::remove_file(path)?;
    }
    Ok(())
}

pub fn gaming_hub_status() -> GamingHubStatus {
    GamingHubStatus {
        wine: command_exists("wine"),
        steam: command_exists("steam"),
        lutris: command_exists("lutris"),
        gamemode: command_exists("gamemoderun"),
        vulkan: command_exists("vulkaninfo"),
    }
}

pub fn take_screenshot_file() -> SysResult<PathBuf> {
    let dir = xdg_user_dirs().pictures.join("Screenshots");
    fs::create_dir_all(&dir)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let out_path = dir.join(format!("ankora-{stamp}.png"));
    let out_str = out_path.to_string_lossy().to_string();

    let attempts: &[(&str, &[&str])] = &[
        ("scrot", &[out_str.as_str()]),
        ("maim", &[out_str.as_str()]),
        ("import", &["-window", "root", out_str.as_str()]),
    ];

    for (prog, args) in attempts {
        if let Ok(status) = Command::new(prog)
            .args(*args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
        {
            if status.success() && out_path.exists() {
                return Ok(out_path);
            }
        }
    }
    Err(SysError::CommandFailed(
        "Ekran görüntüsü aracı (scrot, maim veya import) bulunamadı".to_string(),
    ))
}

pub fn list_system_users() -> Vec<SystemUserInfo> {
    let Ok(raw) = fs::read_to_string("/etc/passwd") else {
        return Vec::new();
    };
    parse_passwd_users(&raw)
}

pub fn parse_passwd_users(raw: &str) -> Vec<SystemUserInfo> {
    let mut users = Vec::new();
    for line in raw.lines() {
        let cols: Vec<&str> = line.split(':').collect();
        if cols.len() < 7 {
            continue;
        }
        let Ok(uid) = cols[2].parse::<u32>() else {
            continue;
        };
        if (1000..65534).contains(&uid) && validate_username(cols[0]).is_ok() {
            users.push(SystemUserInfo {
                username: cols[0].to_string(),
                uid,
                home: cols[5].to_string(),
                shell: cols[6].to_string(),
            });
        }
    }
    users
}

pub fn current_username() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "ankora".to_string())
}

pub fn apply_keyboard_layout(layout: &str) -> SysResult<()> {
    let clean = validate_keyboard(layout)?;
    let (code, variant) = if clean == "tr_f" {
        ("tr", Some("f"))
    } else {
        (clean, None)
    };
    let mut cmd = Command::new("setxkbmap");
    cmd.arg(code);
    if let Some(v) = variant {
        cmd.args(["-variant", v]);
    }
    let status = cmd
        .status()
        .map_err(|e| SysError::CommandFailed(format!("setxkbmap çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Klavye düzeni değiştirilemedi".to_string()))
    }
}

pub fn apply_timezone(tz: &str) -> SysResult<()> {
    let clean = validate_timezone(tz)?;
    let status = Command::new("pkexec")
        .args(["timedatectl", "set-timezone", clean])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("timedatectl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Saat dilimi güncellenemedi".to_string()))
    }
}

pub fn apply_language(lang: &str) -> SysResult<()> {
    let clean = validate_language(lang)?;
    let arg = format!("LANG={clean}");
    let status = Command::new("pkexec")
        .args(["localectl", "set-locale", &arg])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("localectl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Sistem dili güncellenemedi".to_string()))
    }
}

fn command_exists(name: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_var).any(|dir| dir.join(name).is_file())
}
