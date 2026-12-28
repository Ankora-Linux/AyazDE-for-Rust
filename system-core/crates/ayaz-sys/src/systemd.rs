use std::fs;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::security::validate_unit_name;

pub const CORE_SERVICE_ALLOWLIST: &[&str] = &[
    "NetworkManager.service",
    "lightdm.service",
    "systemd-timesyncd.service",
    "ankora-zram.service",
    "earlyoom.service",
    "tlp.service",
    "acpid.service",
    "ufw.service",
    "bluetooth.service",
    "cups.service",
    "systemd-journald.service",
    "dbus.service",
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ServiceEntry {
    pub unit: String,
    pub active_state: String,
    pub sub_state: String,
    pub load_state: String,
    pub description: String,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PowerAction {
    Lock,
    Logout,
    Suspend,
    Reboot,
    Poweroff,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegionSettings {
    pub timezone: String,
    pub keyboard: String,
    pub language: String,
}

pub fn parse_systemctl_show(unit: &str, stdout: &str) -> ServiceEntry {
    let mut active_state = "unknown".to_string();
    let mut sub_state = "unknown".to_string();
    let mut load_state = "not-found".to_string();
    let mut description = String::new();
    for line in stdout.lines() {
        if let Some(v) = line.strip_prefix("ActiveState=") {
            active_state = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("SubState=") {
            sub_state = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("LoadState=") {
            load_state = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Description=") {
            description = v.trim().to_string();
        }
    }
    ServiceEntry {
        unit: unit.to_string(),
        active_state,
        sub_state,
        load_state,
        description,
    }
}

pub fn list_core_services() -> Vec<ServiceEntry> {
    let mut entries = Vec::with_capacity(CORE_SERVICE_ALLOWLIST.len());
    for unit in CORE_SERVICE_ALLOWLIST {
        if validate_unit_name(unit).is_err() {
            continue;
        }
        let entry = Command::new("systemctl")
            .args([
                "show",
                unit,
                "--no-pager",
                "--property=LoadState,ActiveState,SubState,Description",
            ])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| parse_systemctl_show(unit, &String::from_utf8_lossy(&out.stdout)))
            .unwrap_or_else(|| ServiceEntry {
                unit: (*unit).to_string(),
                active_state: "unavailable".to_string(),
                sub_state: "offline".to_string(),
                load_state: "unknown".to_string(),
                description: "Bu ortamda systemd sorgulanamadı".to_string(),
            });
        entries.push(entry);
    }
    entries
}

pub fn execute_power_action(action: PowerAction) -> SysResult<String> {
    let (program, args): (&str, &[&str]) = match action {
        PowerAction::Lock => ("loginctl", &["lock-session"]),
        PowerAction::Logout => ("openbox", &["--exit"]),
        PowerAction::Suspend => ("systemctl", &["suspend"]),
        PowerAction::Reboot => ("systemctl", &["reboot"]),
        PowerAction::Poweroff => ("systemctl", &["poweroff"]),
    };
    let status = Command::new(program)
        .args(args)
        .status()
        .map_err(|e| SysError::CommandFailed(format!("{program} çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(format!("{program} komutu gönderildi"))
    } else {
        Err(SysError::CommandFailed(format!(
            "{program} hata koduyla döndü: {:?}",
            status.code()
        )))
    }
}

pub fn read_region_settings() -> RegionSettings {
    let timezone = fs::read_to_string("/etc/timezone")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Europe/Istanbul".to_string());
    let keyboard = fs::read_to_string("/etc/default/keyboard")
        .ok()
        .and_then(|raw| {
            raw.lines()
                .find_map(|l| l.strip_prefix("XKBLAYOUT="))
                .map(|v| v.trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "tr".to_string());
    let language = fs::read_to_string("/etc/default/locale")
        .ok()
        .and_then(|raw| {
            raw.lines()
                .find_map(|l| l.strip_prefix("LANG="))
                .map(|v| v.trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "tr_TR.UTF-8".to_string());
    RegionSettings {
        timezone,
        keyboard,
        language,
    }
}
