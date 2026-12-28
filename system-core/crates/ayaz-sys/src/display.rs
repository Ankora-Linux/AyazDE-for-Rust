use std::fs;
use std::path::PathBuf;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DisplayOutput {
    pub name: String,
    pub connected: bool,
    pub primary: bool,
    pub current_mode: Option<String>,
    pub position: Option<String>,
    pub modes: Vec<String>,
}

pub fn parse_xrandr_output(raw: &str) -> Vec<DisplayOutput> {
    let mut outputs = Vec::new();
    let mut current: Option<DisplayOutput> = None;

    for line in raw.lines() {
        if line.starts_with(' ') || line.starts_with('\t') {
            if let Some(ref mut out) = current {
                let mut parts = line.split_whitespace();
                if let Some(mode) = parts.next() {
                    if mode.contains('x') && mode.bytes().all(|b| b.is_ascii_digit() || b == b'x') {
                        if line.contains('*') {
                            out.current_mode = Some(mode.to_string());
                        }
                        if !out.modes.iter().any(|m| m == mode) {
                            out.modes.push(mode.to_string());
                        }
                    }
                }
            }
            continue;
        }
        if let Some(finished) = current.take() {
            outputs.push(finished);
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        if tokens.len() >= 2 && (tokens[1] == "connected" || tokens[1] == "disconnected") {
            let connected = tokens[1] == "connected";
            let primary = tokens.contains(&"primary");
            let position = tokens.iter().find_map(|tok| {
                if tok.contains('x') && tok.contains('+') {
                    let (_, pos) = tok.split_once('+')?;
                    Some(pos.to_string())
                } else {
                    None
                }
            });
            current = Some(DisplayOutput {
                name: tokens[0].to_string(),
                connected,
                primary,
                current_mode: None,
                position,
                modes: Vec::new(),
            });
        }
    }
    if let Some(finished) = current.take() {
        outputs.push(finished);
    }
    outputs
}

pub fn list_displays() -> Vec<DisplayOutput> {
    let Ok(out) = Command::new("xrandr").arg("--query").output() else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse_xrandr_output(&String::from_utf8_lossy(&out.stdout))
}

fn find_backlight_dir() -> Option<PathBuf> {
    let entries = fs::read_dir("/sys/class/backlight").ok()?;
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join("brightness").exists() && p.join("max_brightness").exists())
        .collect();
    dirs.sort();
    dirs.into_iter().next()
}

pub fn read_backlight_percent() -> Option<u32> {
    let dir = find_backlight_dir()?;
    let cur: u64 = fs::read_to_string(dir.join("brightness"))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    let max: u64 = fs::read_to_string(dir.join("max_brightness"))
        .ok()?
        .trim()
        .parse()
        .ok()?;
    if max == 0 {
        return None;
    }
    Some(((cur * 100) / max).min(100) as u32)
}

pub fn set_backlight_percent(pct: u32) -> SysResult<()> {
    let clamped = pct.clamp(5, 100);
    let dir = find_backlight_dir()
        .ok_or_else(|| SysError::NotSupported("Donanim parlaklik aygiti bulunamadi".to_string()))?;
    let max: u64 = fs::read_to_string(dir.join("max_brightness"))?
        .trim()
        .parse()
        .map_err(|_| SysError::CommandFailed("max_brightness okunamadi".to_string()))?;
    let value = ((max * u64::from(clamped)) / 100).max(1);
    fs::write(dir.join("brightness"), value.to_string())?;
    Ok(())
}

pub fn apply_night_light(enabled: bool, temp_k: u32) -> SysResult<()> {
    let clamped_temp = temp_k.clamp(2500, 6500);
    let displays = list_displays();
    let connected: Vec<&DisplayOutput> = displays.iter().filter(|d| d.connected).collect();
    if connected.is_empty() {
        return Err(SysError::NotSupported("Bagli ekran bulunamadi".to_string()));
    }
    let gamma = if enabled {
        let ratio = (clamped_temp as f32 - 2500.0) / 4000.0;
        let g = 0.72 + (ratio * 0.28);
        let b = 0.45 + (ratio * 0.55);
        format!("1.0:{g:.2}:{b:.2}")
    } else {
        "1.0:1.0:1.0".to_string()
    };
    for out in connected {
        let status = Command::new("xrandr")
            .args(["--output", &out.name, "--gamma", &gamma])
            .status()
            .map_err(|e| SysError::CommandFailed(format!("xrandr calistirilamadi: {e}")))?;
        if !status.success() {
            return Err(SysError::CommandFailed(format!(
                "{} icin gece isigi uygulanamadi",
                out.name
            )));
        }
    }
    Ok(())
}
