use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::error::{SysError, SysResult};
use crate::memory::read_self_rss_kb;
use crate::security::validate_loopback_url;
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
    pub host: String,
    pub models: Vec<String>,
    pub recommended_model: String,
    pub note: String,
}

pub fn recommended_model_for_ram_mb(total_mb: u64) -> &'static str {
    if total_mb >= 12 * 1024 {
        "qwen2.5:7b"
    } else if total_mb >= 6 * 1024 {
        "qwen2.5:3b"
    } else {
        "qwen2.5:1.5b"
    }
}

pub fn run_system_doctor() -> DoctorReport {
    let systemd = is_systemd_active();
    let (rss_kb, _) = read_self_rss_kb();
    let rss_mb = (rss_kb as f32) / 1024.0;
    let debian_sources = Path::new("/etc/apt/sources.list.d/debian.sources").exists();
    let zram_present = Path::new("/sys/block/zram0").exists();
    let earlyoom_bin = Path::new("/usr/bin/earlyoom").exists() || Path::new("/usr/sbin/earlyoom").exists();
    let display_set =
        std::env::var_os("DISPLAY").is_some() || std::env::var_os("WAYLAND_DISPLAY").is_some();

    let checks = vec![
        DoctorCheck {
            name: "Init sistemi".to_string(),
            ok: systemd,
            detail: if systemd {
                "systemd etkin (Debian 13 Trixie)".to_string()
            } else {
                "systemd bu ortamda aktif değil".to_string()
            },
        },
        DoctorCheck {
            name: "Debian 13 APT kaynağı".to_string(),
            ok: debian_sources,
            detail: if debian_sources {
                "/etc/apt/sources.list.d/debian.sources hazır".to_string()
            } else {
                "debian.sources bulunamadı".to_string()
            },
        },
        DoctorCheck {
            name: "ZRAM sıkıştırılmış takas".to_string(),
            ok: zram_present,
            detail: if zram_present {
                "zram0 etkin".to_string()
            } else {
                "zram0 bu ortamda yok".to_string()
            },
        },
        DoctorCheck {
            name: "Erken bellek koruması (earlyoom)".to_string(),
            ok: earlyoom_bin,
            detail: if earlyoom_bin {
                "earlyoom kurulu".to_string()
            } else {
                "earlyoom bu ortamda kurulu değil".to_string()
            },
        },
        DoctorCheck {
            name: "Grafik oturum değişkeni".to_string(),
            ok: display_set,
            detail: if display_set {
                "DISPLAY veya WAYLAND_DISPLAY tanımlı".to_string()
            } else {
                "Grafik sunucu değişkeni tanımlı değil".to_string()
            },
        },
        DoctorCheck {
            name: "Kabuk bellek bütçesi".to_string(),
            ok: rss_mb < 150.0,
            detail: format!("Süreç RSS: {rss_mb:.1} MB (hedef < 150 MB)"),
        },
    ];

    DoctorReport {
        checks,
        init_system: if systemd {
            "systemd".to_string()
        } else {
            "diğer".to_string()
        },
        self_rss_mb: rss_mb,
    }
}

pub fn check_ollama_local(host_url: &str, total_ram_mb: u64) -> OllamaStatus {
    let recommended_model = recommended_model_for_ram_mb(total_ram_mb).to_string();
    let Ok((host, port)) = validate_loopback_url(host_url) else {
        return OllamaStatus {
            reachable: false,
            host: host_url.to_string(),
            models: Vec::new(),
            recommended_model,
            note: "Güvenlik sınırı: yalnızca yerel Ollama adresi kullanılabilir".to_string(),
        };
    };
    let timeout = Duration::from_millis(800);
    let Ok(mut addrs) = (host.as_str(), port).to_socket_addrs() else {
        return offline_ollama(host_url, recommended_model);
    };
    let Some(addr) = addrs.next() else {
        return offline_ollama(host_url, recommended_model);
    };
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, timeout) else {
        return offline_ollama(host_url, recommended_model);
    };
    let _ = stream.set_read_timeout(Some(timeout));
    let _ = stream.set_write_timeout(Some(timeout));
    let req = format!("GET /api/tags HTTP/1.0\r\nHost: {host}:{port}\r\n\r\n");
    if stream.write_all(req.as_bytes()).is_err() {
        return offline_ollama(host_url, recommended_model);
    }
    let body = read_http_body(&mut stream, 64 * 1024);
    let models = serde_json::from_str::<Value>(&body)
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
        host: format!("http://{host}:{port}"),
        note: format!("Yerel Ollama bağlı ({} model)", models.len()),
        models,
        recommended_model,
    }
}

pub fn query_ollama_local(host_url: &str, model: &str, prompt: &str) -> SysResult<String> {
    let (host, port) = validate_loopback_url(host_url)?;
    let clean_prompt = prompt.trim();
    if clean_prompt.is_empty() {
        return Err(SysError::InvalidInput("Boş soru gönderilemez".to_string()));
    }
    let clean_model = model.trim();
    if clean_model.is_empty() || clean_model.contains('\n') {
        return Err(SysError::InvalidInput("Geçersiz model adı".to_string()));
    }
    let addr = (host.as_str(), port)
        .to_socket_addrs()
        .map_err(|e| SysError::CommandFailed(format!("Adres çözülemedi: {e}")))?
        .next()
        .ok_or_else(|| SysError::CommandFailed("Yerel AI adresi bulunamadı".to_string()))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_secs(2))
        .map_err(|_| SysError::CommandFailed("Yerel Ollama servisi çalışmıyor".to_string()))?;
    let _ = stream.set_read_timeout(Some(Duration::from_secs(12)));
    let _ = stream.set_write_timeout(Some(Duration::from_secs(4)));
    let payload = json!({
        "model": clean_model,
        "prompt": clean_prompt,
        "stream": false
    })
    .to_string();
    let req = format!(
        "POST /api/generate HTTP/1.0\r\nHost: {host}:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{payload}",
        payload.len()
    );
    stream
        .write_all(req.as_bytes())
        .map_err(|e| SysError::CommandFailed(format!("İstek gönderilemedi: {e}")))?;
    let body = read_http_body(&mut stream, 256 * 1024);
    let parsed: Value = serde_json::from_str(&body)
        .map_err(|_| SysError::CommandFailed("Ollama yanıtı okunamadı".to_string()))?;
    if let Some(err) = parsed.get("error").and_then(Value::as_str) {
        return Err(SysError::CommandFailed(err.to_string()));
    }
    Ok(parsed
        .get("response")
        .and_then(Value::as_str)
        .unwrap_or("Yanıt boş döndü.")
        .trim()
        .to_string())
}

fn offline_ollama(host_url: &str, recommended_model: String) -> OllamaStatus {
    OllamaStatus {
        reachable: false,
        host: host_url.to_string(),
        models: Vec::new(),
        recommended_model,
        note: "Yerel Ollama kapalı veya kurulu değil (127.0.0.1:11434)".to_string(),
    }
}

fn read_http_body(stream: &mut TcpStream, limit: usize) -> String {
    let mut buf = vec![0u8; limit];
    let mut total = 0usize;
    loop {
        match stream.read(&mut buf[total..]) {
            Ok(0) => break,
            Ok(n) => {
                total += n;
                if total >= buf.len() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let raw = String::from_utf8_lossy(&buf[..total]);
    raw.split_once("\r\n\r\n")
        .map(|(_, b)| b.to_string())
        .unwrap_or_else(|| raw.to_string())
}
