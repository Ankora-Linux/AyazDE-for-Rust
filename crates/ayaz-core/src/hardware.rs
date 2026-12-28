use crate::security::{parse_desktop_exec, validate_package_name};
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatteryStatus {
    pub present: bool,
    pub percent: Option<u8>,
    pub charging: bool,
    pub label: String,
}

impl BatteryStatus {
    pub fn read() -> Self {
        let base = Path::new("/sys/class/power_supply");
        let Ok(entries) = fs::read_dir(base) else {
            return Self {
                present: false,
                percent: None,
                charging: false,
                label: "Pil bilgisi yok".to_string(),
            };
        };

        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.starts_with("BAT") {
                let p = entry.path();
                let percent = fs::read_to_string(p.join("capacity"))
                    .ok()
                    .and_then(|s| s.trim().parse::<u8>().ok())
                    .map(|v| v.min(100));
                let status = fs::read_to_string(p.join("status"))
                    .ok()
                    .map(|s| s.trim().to_ascii_lowercase())
                    .unwrap_or_default();
                let charging = status.contains("charging") && !status.contains("discharging");
                let label = match percent {
                    Some(pct) if charging => format!("Pil %{pct} (Şarj oluyor)"),
                    Some(pct) => format!("Pil %{pct}"),
                    None => "Pil algılandı".to_string(),
                };
                return Self {
                    present: true,
                    percent,
                    charging,
                    label,
                };
            }
        }

        Self {
            present: false,
            percent: None,
            charging: true,
            label: "AC güç / Masaüstü".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkStatus {
    pub manager_available: bool,
    pub connected: bool,
    pub interface_name: String,
    pub label: String,
}

impl NetworkStatus {
    pub fn read() -> Self {
        if let Ok(out) = Command::new("nmcli")
            .args(["-t", "-f", "TYPE,STATE,CONNECTION", "dev"])
            .output()
        {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                return parse_nmcli_devices(&text);
            }
        }

        if let Ok(entries) = fs::read_dir("/sys/class/net") {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name == "lo" {
                    continue;
                }
                let oper = fs::read_to_string(entry.path().join("operstate"))
                    .ok()
                    .map(|s| s.trim().to_string())
                    .unwrap_or_default();
                if oper == "up" {
                    return Self {
                        manager_available: false,
                        connected: true,
                        interface_name: name.clone(),
                        label: format!("Bağlı ({name})"),
                    };
                }
            }
        }

        Self {
            manager_available: false,
            connected: false,
            interface_name: String::new(),
            label: "Yönetici yok".to_string(),
        }
    }
}

pub fn parse_nmcli_devices(raw: &str) -> NetworkStatus {
    for line in raw.lines() {
        let mut parts = line.split(':');
        let dev_type = parts.next().unwrap_or("");
        let state = parts.next().unwrap_or("");
        let conn = parts.next().unwrap_or("");
        if state == "connected" && (dev_type == "wifi" || dev_type == "ethernet") {
            let label = if conn.is_empty() {
                dev_type.to_string()
            } else {
                conn.to_string()
            };
            return NetworkStatus {
                manager_available: true,
                connected: true,
                interface_name: dev_type.to_string(),
                label,
            };
        }
    }

    NetworkStatus {
        manager_available: true,
        connected: false,
        interface_name: String::new(),
        label: "Bağlı değil".to_string(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BluetoothStatus {
    pub present: bool,
    pub label: String,
}

impl BluetoothStatus {
    pub fn read() -> Self {
        let present = fs::read_dir("/sys/class/bluetooth")
            .ok()
            .is_some_and(|mut it| it.next().is_some());
        Self {
            present,
            label: if present {
                "Hazır".to_string()
            } else {
                "Yönetici yok".to_string()
            },
        }
    }
}

pub struct AudioController;

impl AudioController {
    pub fn set_volume(percent: u8) -> Result<String, String> {
        let pct = percent.min(100);
        let pct_arg = format!("{pct}%");
        if Command::new("wpctl")
            .args(["set-volume", "@DEFAULT_AUDIO_SINK@", &pct_arg])
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return Ok(format!("Ses düzeyi %{pct} olarak ayarlandı"));
        }
        if Command::new("pactl")
            .args(["set-sink-volume", "@DEFAULT_SINK@", &pct_arg])
            .output()
            .is_ok_and(|o| o.status.success())
        {
            return Ok(format!("Ses düzeyi %{pct} olarak ayarlandı"));
        }
        Ok(format!("Ses düzeyi önizleme: %{pct}"))
    }

    pub fn toggle_mute(muted: bool) -> Result<String, String> {
        let flag = if muted { "1" } else { "0" };
        let _ = Command::new("wpctl")
            .args(["set-mute", "@DEFAULT_AUDIO_SINK@", flag])
            .output();
        Ok(if muted {
            "Ses kapatıldı".to_string()
        } else {
            "Ses açıldı".to_string()
        })
    }
}

pub struct BrightnessController;

impl BrightnessController {
    pub fn set(percent: u8) -> Result<String, String> {
        let pct = percent.clamp(20, 100);
        let arg = format!("{pct}%");
        let _ = Command::new("brightnessctl").args(["set", &arg]).output();
        Ok(format!("Ekran parlaklığı: %{pct}"))
    }
}

pub struct OllamaStatus;

impl OllamaStatus {
    pub fn check_local() -> bool {
        let addr: SocketAddr = "127.0.0.1:11434".parse().expect("gecerli yerel adres");
        TcpStream::connect_timeout(&addr, Duration::from_millis(200)).is_ok()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoreCatalogItem {
    pub package: String,
    pub title: String,
    pub category: String,
    pub description: String,
    pub installed: bool,
}

pub struct PackageStore;

impl PackageStore {
    pub fn catalog_with_status() -> Vec<StoreCatalogItem> {
        let seeds: [(&str, &str, &str, &str); 10] = [
            (
                "firefox-esr",
                "Firefox ESR",
                "İnternet",
                "Açık kaynaklı web tarayıcısı",
            ),
            (
                "thunderbird",
                "Thunderbird",
                "İnternet",
                "E-posta ve takvim istemcisi",
            ),
            (
                "libreoffice",
                "LibreOffice",
                "Ofis",
                "Belge, tablo ve sunum ofis paketi",
            ),
            (
                "vlc",
                "VLC Medya Oynatıcı",
                "Medya",
                "Video ve ses oynatıcısı",
            ),
            (
                "gimp",
                "GIMP",
                "Medya",
                "Raster görsel ve fotoğraf düzenleyici",
            ),
            (
                "inkscape",
                "Inkscape",
                "Medya",
                "Vektör çizim ve SVG düzenleyici",
            ),
            (
                "git",
                "Git",
                "Geliştirme",
                "Dağıtık sürüm denetim sistemi",
            ),
            (
                "geany",
                "Geany",
                "Geliştirme",
                "Hafif kod ve metin düzenleyici",
            ),
            (
                "htop",
                "htop",
                "Sistem",
                "Uçbirim tabanlı süreç ve bellek izleyici",
            ),
            (
                "kdeconnect",
                "KDE Connect",
                "Sistem",
                "Telefon ve masaüstü yerel ağ köprüsü",
            ),
        ];

        seeds
            .iter()
            .map(|(pkg, title, cat, desc)| {
                let installed = is_dpkg_installed(pkg);
                StoreCatalogItem {
                    package: (*pkg).to_string(),
                    title: (*title).to_string(),
                    category: (*cat).to_string(),
                    description: (*desc).to_string(),
                    installed,
                }
            })
            .collect()
    }
}

fn is_dpkg_installed(pkg: &str) -> bool {
    let Ok(safe_pkg) = validate_package_name(pkg) else {
        return false;
    };
    let Ok(out) = Command::new("dpkg-query")
        .args(["-W", "-f=${Status}", safe_pkg])
        .output()
    else {
        return false;
    };
    out.status.success()
        && String::from_utf8_lossy(&out.stdout).contains("install ok installed")
}

pub struct SafeTerminal;

const ALLOWED_TERMINAL_BINS: [&str; 12] = [
    "uname", "uptime", "free", "df", "lsblk", "ls", "pwd", "whoami", "hostname", "date", "id",
    "ps",
];

impl SafeTerminal {
    pub fn run(line: &str) -> Result<Option<String>, String> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return Ok(Some(String::new()));
        }
        if trimmed == "clear" {
            return Ok(None);
        }
        if trimmed == "help" {
            return Ok(Some(format!(
                "Yerleşik güvenli komutlar: help, clear, {}",
                ALLOWED_TERMINAL_BINS.join(", ")
            )));
        }

        let (prog, args) = parse_desktop_exec(trimmed)?;
        if !ALLOWED_TERMINAL_BINS.contains(&prog.as_str()) {
            return Err(format!(
                "'{prog}' güvenlik izin listesinde değil. Harici uçbirim için 'Uçbirim Aç' düğmesini kullanın."
            ));
        }

        let out = Command::new(&prog)
            .args(&args)
            .output()
            .map_err(|e| format!("{prog} çalıştırılamadı: {e}"))?;

        let stdout = String::from_utf8_lossy(&out.stdout).trim_end().to_string();
        let stderr = String::from_utf8_lossy(&out.stderr).trim_end().to_string();
        let combined = match (stdout.is_empty(), stderr.is_empty()) {
            (false, true) => stdout,
            (true, false) => stderr,
            (false, false) => format!("{stdout}\n{stderr}"),
            (true, true) => "(çıktı yok)".to_string(),
        };
        Ok(Some(combined))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nmcli_parser_reads_connected_wifi() {
        let sample = "wifi:connected:Ankora-5G\nloopback:connected-externally:lo\n";
        let status = parse_nmcli_devices(sample);
        assert!(status.manager_available);
        assert!(status.connected);
        assert_eq!(status.label, "Ankora-5G");
    }

    #[test]
    fn safe_terminal_blocks_unlisted_binaries_and_handles_help() {
        let help = SafeTerminal::run("help").unwrap().unwrap();
        assert!(help.contains("uname"));
        assert!(SafeTerminal::run("clear").unwrap().is_none());
        assert!(SafeTerminal::run("rm -rf /").is_err());
        assert!(SafeTerminal::run("sh -c id").is_err());
    }
}
