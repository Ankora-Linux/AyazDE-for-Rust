use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::storage::list_storage_devices;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FlashTarget {
    pub dev_path: String,
    pub label: String,
    pub size: String,
    pub transport: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SnapshotEntry {
    pub id: String,
    pub date: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HardwareDevice {
    pub slot: String,
    pub kind: String,
    pub description: String,
}

pub fn is_live_session() -> bool {
    if Path::new("/run/live/medium").exists() || Path::new("/lib/live/mount/medium").exists() {
        return true;
    }
    fs::read_to_string("/proc/cmdline")
        .map(|s| s.contains("boot=live"))
        .unwrap_or(false)
}

pub fn launch_calamares_installer() -> SysResult<()> {
    let status = Command::new("pkexec")
        .arg("calamares")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| SysError::CommandFailed(format!("Calamares başlatılamadı: {e}")))?;
    let _ = status.id();
    Ok(())
}

pub fn list_usb_flash_targets() -> Vec<FlashTarget> {
    list_storage_devices()
        .into_iter()
        .filter(|d| {
            let is_usb = d.removable || d.transport.eq_ignore_ascii_case("usb");
            let is_root = d.mountpoint.as_deref() == Some("/");
            let is_whole_disk = !d.name.chars().last().is_some_and(|c| c.is_ascii_digit());
            is_usb && !is_root && is_whole_disk
        })
        .map(|d| FlashTarget {
            dev_path: d.dev_path,
            label: if d.label.is_empty() {
                "USB Sürücü".to_string()
            } else {
                d.label
            },
            size: d.size,
            transport: d.transport,
        })
        .collect()
}

pub fn list_system_snapshots() -> Vec<SnapshotEntry> {
    let Ok(out) = Command::new("timeshift").arg("--list").output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut list = Vec::new();
    for line in text.lines() {
        let cols: Vec<&str> = line.split_whitespace().collect();
        if cols.len() >= 4 && cols[0].bytes().all(|b| b.is_ascii_digit()) {
            let id = cols[2].to_string();
            let date = cols[2].to_string();
            let description = cols[3..].join(" ");
            list.push(SnapshotEntry {
                id,
                date,
                description,
            });
        }
    }
    list
}

pub fn scan_hardware_devices() -> Vec<HardwareDevice> {
    let Ok(out) = Command::new("lspci").output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    let mut list = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if let Some((slot, rest)) = line.split_once(' ') {
            if let Some((kind, desc)) = rest.split_once(':') {
                let kind_low = kind.to_ascii_lowercase();
                if kind_low.contains("vga")
                    || kind_low.contains("3d")
                    || kind_low.contains("network")
                    || kind_low.contains("audio")
                    || kind_low.contains("ethernet")
                {
                    list.push(HardwareDevice {
                        slot: slot.to_string(),
                        kind: kind.trim().to_string(),
                        description: desc.trim().to_string(),
                    });
                }
            }
        }
    }
    list
}
