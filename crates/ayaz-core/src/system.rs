use crate::security::validate_unit_name;
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ServiceInfo {
    pub unit: String,
    pub active_state: String,
    pub sub_state: String,
    pub description: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerAction {
    Lock,
    Suspend,
    Reboot,
    PowerOff,
}

pub struct SystemController;

impl SystemController {
    pub fn list_systemd_services(limit: usize) -> Vec<ServiceInfo> {
        let Ok(out) = Command::new("systemctl")
            .args([
                "list-units",
                "--type=service",
                "--state=running,failed",
                "--no-pager",
                "--no-legend",
                "--plain",
            ])
            .output()
        else {
            return Vec::new();
        };
        if !out.status.success() {
            return Vec::new();
        }
        parse_systemctl_units(&String::from_utf8_lossy(&out.stdout), limit)
    }

    pub fn service_status(unit: &str) -> Result<String, String> {
        let safe_unit = validate_unit_name(unit)?;
        let out = Command::new("systemctl")
            .args(["is-active", safe_unit])
            .output()
            .map_err(|e| format!("systemctl çalıştırılamadı: {e}"))?;
        let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if text.is_empty() {
            Ok("bilinmiyor".to_string())
        } else {
            Ok(text)
        }
    }

    pub fn run_power_action(action: PowerAction) -> Result<String, String> {
        let (bin, args, label) = match action {
            PowerAction::Lock => ("loginctl", vec!["lock-session"], "Oturum kilitlendi"),
            PowerAction::Suspend => ("systemctl", vec!["suspend"], "Sistem uykuya alınıyor"),
            PowerAction::Reboot => ("systemctl", vec!["reboot"], "Sistem yeniden başlatılıyor"),
            PowerAction::PowerOff => ("systemctl", vec!["poweroff"], "Sistem kapatılıyor"),
        };
        let out = Command::new(bin)
            .args(&args)
            .output()
            .map_err(|e| format!("{bin} çalıştırılamadı: {e}"))?;
        if out.status.success() {
            Ok(label.to_string())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                format!("{bin} işlem kodu ile başarısız oldu")
            } else {
                err
            })
        }
    }
}

pub fn parse_systemctl_units(raw: &str, limit: usize) -> Vec<ServiceInfo> {
    let mut services = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(unit) = parts.next() else {
            continue;
        };
        let Some(_load) = parts.next() else {
            continue;
        };
        let Some(active) = parts.next() else {
            continue;
        };
        let Some(sub) = parts.next() else {
            continue;
        };
        let desc = parts.collect::<Vec<_>>().join(" ");
        services.push(ServiceInfo {
            unit: unit.to_string(),
            active_state: active.to_string(),
            sub_state: sub.to_string(),
            description: desc,
        });
        if services.len() >= limit {
            break;
        }
    }
    services
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn systemctl_parser_extracts_units() {
        let sample = "\
NetworkManager.service loaded active running Network Manager
systemd-journald.service loaded active running Journal Service
earlyoom.service loaded active running Early OOM Daemon
";
        let units = parse_systemctl_units(sample, 10);
        assert_eq!(units.len(), 3);
        assert_eq!(units[0].unit, "NetworkManager.service");
        assert_eq!(units[0].active_state, "active");
        assert_eq!(units[0].sub_state, "running");
        assert_eq!(units[0].description, "Network Manager");
    }

    #[test]
    fn systemctl_parser_handles_multipadding_columns() {
        let sample = "\
  NetworkManager.service              loaded    active   running   Network Manager Daemon
  broken-demo.service                 loaded    failed   failed    Example Broken   Service
  systemd-logind.service              loaded    active   running   User Login Management
";
        let units = parse_systemctl_units(sample, 10);
        assert_eq!(units.len(), 3);
        assert_eq!(units[0].unit, "NetworkManager.service");
        assert_eq!(units[0].active_state, "active");
        assert_eq!(units[0].sub_state, "running");
        assert_eq!(units[0].description, "Network Manager Daemon");
        assert_eq!(units[1].unit, "broken-demo.service");
        assert_eq!(units[1].active_state, "failed");
        assert_eq!(units[1].sub_state, "failed");
        assert_eq!(units[1].description, "Example Broken Service");
        assert_eq!(units[2].unit, "systemd-logind.service");
    }
}
