use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::memory::read_self_rss_kb;
use crate::telemetry::is_systemd_active;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DoctorCheck {
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DoctorReport {
    pub checks: Vec<DoctorCheck>,
    pub init_system: String,
    pub self_rss_mb: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaStatus {
    pub reachable: bool,
    pub models: Vec<String>,
    pub note: String,
}

pub fn run_system_doctor() -> DoctorReport {
    let systemd = is_systemd_active();
    let (rss_kb, _) = read_self_rss_kb();
    let rss_mb = (rss_kb as f32) / 1024.0;
    let debian_sources = Path::new("/etc/apt/sources.list.d/debian.sources").exists();
    let zram_present = Path::new("/sys/block/zram0").exists();
    let display_set = std::env::var_os("DISPLAY").is_some()
        || std::env::var_os("WAYLAND_DISPLAY").is_some();

    let checks = vec![
        DoctorCheck {
            name: "Init sistemi".to_string(),
            ok: systemd,
            detail: if systemd {
                "systemd aktif".to_string()
            } else {
                "systemd algilanmadi".to_string()
            },
        },
        DoctorCheck {
            name: "Debian 13 APT kaynagi".to_string(),
            ok: debian_sources,
            detail: if debian_sources {
                "debian.sources mevcut".to_string()
            } else {
                "debian.sources bulunamadi".to_string()
            },
        },
        DoctorCheck {
            name: "ZRAM sikistirilmis takas".to_string(),
            ok: zram_present,
            detail: if zram_present {
                "zram0 etkin".to_string()
            } else {
                "zram0 bu ortamda yok".to_string()
            },
        },
        DoctorCheck {
            name: "Grafik oturum degiskeni".to_string(),
            ok: display_set,
            detail: if display_set {
                "DISPLAY veya WAYLAND_DISPLAY tanimli".to_string()
            } else {
                "Grafik sunucu degiskeni tanimli degil".to_string()
            },
        },
        DoctorCheck {
            name: "Kabuk bellek butcesi".to_string(),
            ok: rss_mb < 150.0,
            detail: format!("Surec RSS: {rss_mb:.1} MB"),
        },
    ];

    DoctorReport {
        checks,
        init_system: if systemd {
            "systemd".to_string()
        } else {
            "diger".to_string()
        },
        self_rss_mb: rss_mb,
    }
}

pub fn check_ollama_local() -> OllamaStatus {
    let addr: SocketAddr = SocketAddr::from(([127, 0, 0, 1], 11434));
    let timeout = Duration::from_millis(800);
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return OllamaStatus {
            reachable: false,
            models: Vec::new(),
            note: "Yerel Ollama servisi kapali veya kurulu degil (127.0.0.1:11434)".to_string(),
        };
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let req = "GET /api/tags HTTP/1.0\r\nHost: 127.0.0.1\r\n\r\n";
    if stream.write_all(req.as_bytes()).is_err() {
        return OllamaStatus {
            reachable: false,
            models: Vec::new(),
            note: "Ollama istegi gonderilemedi".to_string(),
        };
    }
    let mut buf = vec![0u8; 64 * 1024];
    let mut read_total = 0usize;
    loop {
        match stream.read(&mut buf[read_total..]) {
            Ok(0) => break,
            Ok(n) => {
                read_total += n;
                if read_total >= buf.len() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let raw = String::from_utf8_lossy(&buf[..read_total]);
    let body = raw
        .split_once("\r\n\r\n")
        .map(|(_, b)| b)
        .unwrap_or(raw.as_ref());
    let models = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v.get("models")?.as_array().cloned())
        .map(|arr| {
            arr.into_iter()
                .filter_map(|m| m.get("name")?.as_str().map(ToString::to_string))
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    OllamaStatus {
        reachable: true,
        note: format!("Yerel Ollama baglandi ({} model)", models.len()),
        models,
    }
}
