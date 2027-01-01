use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::config::PowerProfile;
use crate::display;
use crate::error::{SysError, SysResult};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct PowerStatus {
    pub has_battery: bool,
    pub battery_percent: Option<u8>,
    pub battery_state: String,
    pub ac_online: bool,
    pub brightness_percent: u32,
    pub profile: PowerProfile,
}

pub fn read_power_status() -> PowerStatus {
    let (has_battery, battery_percent, battery_state, ac_online) = read_sysfs_power();
    let brightness_percent = display::read_backlight_percent().unwrap_or(100);
    let profile = read_active_profile();
    PowerStatus {
        has_battery,
        battery_percent,
        battery_state,
        ac_online,
        brightness_percent,
        profile,
    }
}

pub fn read_sysfs_power() -> (bool, Option<u8>, String, bool) {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return (false, None, "Masaüstü (AC)".to_string(), true);
    };
    let mut has_battery = false;
    let mut battery_percent = None;
    let mut battery_state = String::new();
    let mut ac_online = false;
    let mut saw_ac = false;

    for entry in entries.flatten() {
        let path = entry.path();
        let kind = fs::read_to_string(path.join("type")).unwrap_or_default();
        match kind.trim() {
            "Battery" => {
                has_battery = true;
                if battery_percent.is_none() {
                    if let Ok(cap) = fs::read_to_string(path.join("capacity")) {
                        battery_percent = cap.trim().parse::<u8>().ok().map(|v| v.min(100));
                    }
                    if let Ok(st) = fs::read_to_string(path.join("status")) {
                        battery_state = match st.trim() {
                            "Charging" => "Şarj oluyor".to_string(),
                            "Discharging" => "Pilde çalışıyor".to_string(),
                            "Full" => "Dolu".to_string(),
                            "Not charging" => "Şarj beklemede".to_string(),
                            other => other.to_string(),
                        };
                    }
                }
            }
            "Mains" => {
                saw_ac = true;
                if let Ok(online) = fs::read_to_string(path.join("online")) {
                    if online.trim() == "1" {
                        ac_online = true;
                    }
                }
            }
            _ => {}
        }
    }

    if !saw_ac {
        ac_online = true;
    }
    if battery_state.is_empty() {
        battery_state = if has_battery {
            "Bilinmiyor".to_string()
        } else {
            "Masaüstü (AC)".to_string()
        };
    }
    (has_battery, battery_percent, battery_state, ac_online)
}

pub fn set_brightness_percent(pct: u32) -> SysResult<u32> {
    let clamped = pct.clamp(20, 100);
    if display::set_backlight_percent(clamped).is_ok() {
        return Ok(clamped);
    }
    let val = format!("{clamped}%");
    if let Ok(status) = Command::new("brightnessctl").args(["set", &val]).status() {
        if status.success() {
            return Ok(clamped);
        }
    }
    let factor = format!("{:.2}", (clamped as f32) / 100.0);
    let outs = display::list_displays();
    for out in outs.into_iter().filter(|d| d.connected) {
        let _ = Command::new("xrandr")
            .args(["--output", &out.name, "--brightness", &factor])
            .status();
    }
    Ok(clamped)
}

pub fn read_active_profile() -> PowerProfile {
    if let Ok(out) = Command::new("powerprofilesctl").arg("get").output() {
        if out.status.success() {
            return match String::from_utf8_lossy(&out.stdout).trim() {
                "power-saver" => PowerProfile::PowerSaver,
                "performance" => PowerProfile::Performance,
                _ => PowerProfile::Balanced,
            };
        }
    }
    let gov_path = PathBuf::from("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor");
    if let Ok(gov) = fs::read_to_string(gov_path) {
        return match gov.trim() {
            "powersave" => PowerProfile::PowerSaver,
            "performance" => PowerProfile::Performance,
            _ => PowerProfile::Balanced,
        };
    }
    PowerProfile::Balanced
}

pub fn set_power_profile(profile: PowerProfile) -> SysResult<()> {
    let status = Command::new("powerprofilesctl")
        .args(["set", profile.cli_name()])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("powerprofilesctl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(
            "Güç profili değiştirilemedi".to_string(),
        ))
    }
}

pub fn apply_night_light(enabled: bool, temp_k: u32) -> SysResult<()> {
    display::apply_night_light(enabled, temp_k)
}
