use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct NetworkState {
    pub wifi_enabled: bool,
    pub connected: bool,
    pub connection_kind: String,
    pub ssid_or_device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WifiNetwork {
    pub ssid: String,
    pub signal: u8,
    pub security: String,
    pub active: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct BluetoothState {
    pub available: bool,
    pub powered: bool,
    pub connected_device: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MediaStatus {
    pub title: String,
    pub artist: String,
    pub player: String,
    pub playing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SystemNotification {
    pub title: String,
    pub body: String,
    pub timestamp: String,
}

pub fn read_network_state() -> NetworkState {
    let wifi_enabled = Command::new("nmcli")
        .args(["radio", "wifi"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().eq_ignore_ascii_case("enabled"))
        .unwrap_or(false);

    let active = Command::new("nmcli")
        .args(["-t", "-f", "TYPE,STATE,CONNECTION", "device"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();

    for line in active.lines() {
        let mut parts = line.splitn(3, ':');
        let kind = parts.next().unwrap_or("");
        let state = parts.next().unwrap_or("");
        let conn = parts.next().unwrap_or("");
        if state == "connected" && (kind == "wifi" || kind == "ethernet") {
            return NetworkState {
                wifi_enabled: wifi_enabled || kind == "wifi",
                connected: true,
                connection_kind: if kind == "wifi" {
                    "Wi-Fi".to_string()
                } else {
                    "Kablolu".to_string()
                },
                ssid_or_device: conn.to_string(),
            };
        }
    }

    NetworkState {
        wifi_enabled,
        connected: false,
        connection_kind: if wifi_enabled {
            "Bağlı değil".to_string()
        } else {
            "Kapalı".to_string()
        },
        ssid_or_device: String::new(),
    }
}

pub fn set_wifi_enabled(enabled: bool) -> SysResult<()> {
    let arg = if enabled { "on" } else { "off" };
    let status = Command::new("nmcli")
        .args(["radio", "wifi", arg])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("nmcli çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Wi-Fi durumu değiştirilemedi".to_string()))
    }
}

pub fn parse_nmcli_wifi_list(raw: &str) -> Vec<WifiNetwork> {
    let mut list = Vec::new();
    for line in raw.lines() {
        let mut parts = line.splitn(4, ':');
        let active = parts.next().unwrap_or("") == "yes";
        let signal = parts
            .next()
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(0)
            .min(100);
        let security = parts.next().unwrap_or("Açık").to_string();
        let ssid = parts.next().unwrap_or("").trim().to_string();
        if !ssid.is_empty() && !list.iter().any(|n: &WifiNetwork| n.ssid == ssid) {
            list.push(WifiNetwork {
                ssid,
                signal,
                security: if security.is_empty() {
                    "Açık".to_string()
                } else {
                    security
                },
                active,
            });
        }
    }
    list.sort_by(|a, b| b.active.cmp(&a.active).then_with(|| b.signal.cmp(&a.signal)));
    list
}

pub fn scan_wifi_networks() -> Vec<WifiNetwork> {
    let Ok(out) = Command::new("nmcli")
        .args(["-t", "-f", "ACTIVE,SIGNAL,SECURITY,SSID", "dev", "wifi", "list"])
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_nmcli_wifi_list(&String::from_utf8_lossy(&out.stdout))
}

pub fn read_bluetooth_state() -> BluetoothState {
    let Ok(out) = Command::new("bluetoothctl").arg("show").output() else {
        return BluetoothState {
            available: false,
            powered: false,
            connected_device: String::new(),
        };
    };
    if !out.status.success() {
        return BluetoothState::default();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let powered = text
        .lines()
        .any(|l| l.trim().eq_ignore_ascii_case("Powered: yes"));
    BluetoothState {
        available: true,
        powered,
        connected_device: String::new(),
    }
}

pub fn set_bluetooth_enabled(enabled: bool) -> SysResult<()> {
    let arg = if enabled { "on" } else { "off" };
    let status = Command::new("bluetoothctl")
        .args(["power", arg])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("bluetoothctl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(
            "Bluetooth durumu değiştirilemedi".to_string(),
        ))
    }
}

pub fn read_mpris_status() -> Option<MediaStatus> {
    let out = Command::new("playerctl")
        .args([
            "metadata",
            "--format",
            "{{status}}\t{{playerName}}\t{{artist}}\t{{title}}",
        ])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().next()?.trim();
    if line.is_empty() {
        return None;
    }
    let mut parts = line.splitn(4, '\t');
    let status = parts.next().unwrap_or("");
    let player = parts.next().unwrap_or("Medya").to_string();
    let artist = parts.next().unwrap_or("").to_string();
    let title = parts.next().unwrap_or("Bilinmeyen parça").to_string();
    Some(MediaStatus {
        title,
        artist,
        player,
        playing: status.eq_ignore_ascii_case("Playing"),
    })
}

pub fn send_mpris_command(cmd: &str) -> SysResult<()> {
    let allowed = match cmd {
        "play-pause" | "next" | "previous" | "pause" | "play" => cmd,
        _ => {
            return Err(SysError::InvalidInput(
                "Desteklenmeyen medya komutu".to_string(),
            ));
        }
    };
    let status = Command::new("playerctl")
        .arg(allowed)
        .status()
        .map_err(|e| SysError::CommandFailed(format!("playerctl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed("Medya komutu iletilemedi".to_string()))
    }
}

pub fn read_clipboard_text() -> String {
    if let Ok(out) = Command::new("xclip")
        .args(["-o", "-selection", "clipboard"])
        .output()
    {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout).to_string();
        }
    }
    if let Ok(out) = Command::new("xsel").args(["-ob"]).output() {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout).to_string();
        }
    }
    String::new()
}

pub fn send_desktop_notification(title: &str, body: &str) -> SysResult<()> {
    let clean_title = title.trim();
    let clean_body = body.trim();
    if clean_title.is_empty() || clean_title.contains('\0') || clean_body.contains('\0') {
        return Err(SysError::InvalidInput("Geçersiz bildirim metni".to_string()));
    }
    let _ = Command::new("notify-send")
        .args(["-a", "AyazDE", "--", clean_title, clean_body])
        .spawn();
    Ok(())
}
