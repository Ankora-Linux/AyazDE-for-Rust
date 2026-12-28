use std::fs;
use std::process::Command;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpgradablePackage {
    pub name: String,
    pub candidate_version: String,
    pub current_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct UpdateSummary {
    pub system_version: String,
    pub os_pretty_name: String,
    pub upgradable: Vec<UpgradablePackage>,
    pub checked: bool,
    pub note: String,
}

pub fn read_system_version() -> String {
    if let Ok(raw) = fs::read_to_string("/etc/ankora-version") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "5.2.0".to_string()
}

pub fn parse_apt_upgradable(raw: &str) -> Vec<UpgradablePackage> {
    let mut items = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("Listing") || trimmed.starts_with("WARNING") {
            continue;
        }
        let Some((name_part, rest)) = trimmed.split_once('/') else {
            continue;
        };
        let cols: Vec<&str> = rest.split_whitespace().collect();
        if cols.len() < 2 {
            continue;
        }
        let candidate_version = cols[1].to_string();
        let current_version = rest
            .split_once("upgradable from: ")
            .map(|(_, v)| v.trim_end_matches(']').to_string())
            .unwrap_or_default();
        items.push(UpgradablePackage {
            name: name_part.trim().to_string(),
            candidate_version,
            current_version,
        });
    }
    items
}

pub fn check_updates() -> UpdateSummary {
    let system_version = read_system_version();
    let os_pretty_name = fs::read_to_string("/etc/os-release")
        .ok()
        .and_then(|raw| {
            raw.lines()
                .find_map(|l| l.strip_prefix("PRETTY_NAME="))
                .map(|v| v.trim_matches('"').to_string())
        })
        .unwrap_or_else(|| "Ankora Linux (Debian 13)".to_string());

    let Ok(out) = Command::new("apt").args(["list", "--upgradable"]).output() else {
        return UpdateSummary {
            system_version,
            os_pretty_name,
            upgradable: Vec::new(),
            checked: false,
            note: "APT aracı bu ortamda bulunamadı".to_string(),
        };
    };
    if !out.status.success() {
        return UpdateSummary {
            system_version,
            os_pretty_name,
            upgradable: Vec::new(),
            checked: false,
            note: "Güncelleme listesi sorgulanamadı".to_string(),
        };
    }
    let upgradable = parse_apt_upgradable(&String::from_utf8_lossy(&out.stdout));
    let note = if upgradable.is_empty() {
        "Sistem güncel".to_string()
    } else {
        format!("{} paket güncellenebilir", upgradable.len())
    };
    UpdateSummary {
        system_version,
        os_pretty_name,
        upgradable,
        checked: true,
        note,
    }
}
