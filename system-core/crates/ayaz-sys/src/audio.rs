use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct AudioState {
    pub volume_percent: u32,
    pub muted: bool,
}

impl Default for AudioState {
    fn default() -> Self {
        Self {
            volume_percent: 84,
            muted: false,
        }
    }
}

pub fn read_audio_state() -> AudioState {
    if let Ok(out) = Command::new("pactl")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
    {
        if out.status.success() {
            let text = String::from_utf8_lossy(&out.stdout);
            let vol = text
                .split('%')
                .next()
                .and_then(|s| s.split_whitespace().last())
                .and_then(|v| v.parse::<u32>().ok())
                .unwrap_or(0)
                .min(100);
            let muted = Command::new("pactl")
                .args(["get-sink-mute", "@DEFAULT_SINK@"])
                .output()
                .ok()
                .map(|m| String::from_utf8_lossy(&m.stdout).contains("yes"))
                .unwrap_or(false);
            return AudioState {
                volume_percent: vol,
                muted,
            };
        }
    }
    AudioState::default()
}

pub fn set_volume_percent(pct: u32) -> SysResult<()> {
    let clamped = pct.min(100);
    let arg = format!("{clamped}%");
    let status = Command::new("pactl")
        .args(["set-sink-volume", "@DEFAULT_SINK@", &arg])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("pactl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(
            "Ses seviyesi ayarlanamadı".to_string(),
        ))
    }
}

pub fn toggle_mute() -> SysResult<()> {
    let status = Command::new("pactl")
        .args(["set-sink-mute", "@DEFAULT_SINK@", "toggle"])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("pactl çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(
            "Sessiz durumu değiştirilemedi".to_string(),
        ))
    }
}
