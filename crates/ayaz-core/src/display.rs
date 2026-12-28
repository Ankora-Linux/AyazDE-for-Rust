use crate::security::{validate_display_mode, validate_display_output};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonitorInfo {
    pub name: String,
    pub primary: bool,
    pub active_mode: String,
    pub modes: Vec<String>,
}

pub struct DisplayManager;

impl DisplayManager {
    pub fn list_monitors() -> Vec<MonitorInfo> {
        let Ok(out) = Command::new("xrandr").arg("--query").output() else {
            return Vec::new();
        };
        if !out.status.success() {
            return Vec::new();
        }
        parse_xrandr_query(&String::from_utf8_lossy(&out.stdout))
    }

    pub fn set_primary(output: &str) -> Result<String, String> {
        let safe_out = validate_display_output(output)?;
        let res = Command::new("xrandr")
            .args(["--output", safe_out, "--primary"])
            .output()
            .map_err(|e| format!("xrandr çalıştırılamadı: {e}"))?;
        if res.status.success() {
            Ok(format!("{safe_out} birincil ekran yapıldı."))
        } else {
            Err(String::from_utf8_lossy(&res.stderr).trim().to_string())
        }
    }

    pub fn set_mode(output: &str, mode: &str) -> Result<String, String> {
        let safe_out = validate_display_output(output)?;
        let safe_mode = validate_display_mode(mode)?;
        let res = Command::new("xrandr")
            .args(["--output", safe_out, "--mode", safe_mode])
            .output()
            .map_err(|e| format!("xrandr çalıştırılamadı: {e}"))?;
        if res.status.success() {
            Ok(format!("{safe_out} çözünürlüğü {safe_mode} olarak ayarlandı."))
        } else {
            Err(String::from_utf8_lossy(&res.stderr).trim().to_string())
        }
    }
}

pub fn parse_xrandr_query(raw: &str) -> Vec<MonitorInfo> {
    let mut monitors: Vec<MonitorInfo> = Vec::new();
    let mut current: Option<MonitorInfo> = None;

    for line in raw.lines() {
        if line.contains(" connected") {
            if let Some(m) = current.take() {
                monitors.push(m);
            }
            let parts: Vec<&str> = line.split_whitespace().collect();
            if let Some(name) = parts.first() {
                let primary = parts.contains(&"primary");
                current = Some(MonitorInfo {
                    name: (*name).to_string(),
                    primary,
                    active_mode: String::new(),
                    modes: Vec::new(),
                });
            }
        } else if line.contains(" disconnected") {
            if let Some(m) = current.take() {
                monitors.push(m);
            }
        } else if line.starts_with("   ") {
            if let Some(mon) = current.as_mut() {
                let trimmed = line.trim();
                if let Some(mode_tok) = trimmed.split_whitespace().next() {
                    if mode_tok.contains('x') {
                        if !mon.modes.contains(&mode_tok.to_string()) {
                            mon.modes.push(mode_tok.to_string());
                        }
                        if trimmed.contains('*') && mon.active_mode.is_empty() {
                            mon.active_mode = mode_tok.to_string();
                        }
                    }
                }
            }
        }
    }

    if let Some(m) = current {
        monitors.push(m);
    }
    monitors
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xrandr_parser_extracts_multiple_monitors() {
        let sample = "\
Screen 0: minimum 320 x 200, current 3840 x 1080, maximum 16384 x 16384
eDP-1 connected primary 1920x1080+0+0 (normal left inverted right)
   1920x1080     60.00*+
   1600x900      60.00
HDMI-1 connected 1920x1080+1920+0 (normal left inverted right)
   1920x1080     75.00*+  60.00
   1280x720      60.00
DP-1 disconnected (normal left inverted right)
";
        let mons = parse_xrandr_query(sample);
        assert_eq!(mons.len(), 2);
        assert_eq!(mons[0].name, "eDP-1");
        assert!(mons[0].primary);
        assert_eq!(mons[0].active_mode, "1920x1080");
        assert_eq!(mons[1].name, "HDMI-1");
        assert!(!mons[1].primary);
        assert_eq!(mons[1].modes, vec!["1920x1080", "1280x720"]);
    }
}
