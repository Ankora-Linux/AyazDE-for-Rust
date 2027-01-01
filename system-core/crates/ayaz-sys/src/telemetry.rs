use std::fs;
use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::error::{SysError, SysResult};
use crate::memory::{read_self_rss_kb, read_zram_stats};
use crate::power::read_sysfs_power;
use crate::security::validate_kill_pid;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemTelemetry {
    pub os_name: String,
    pub kernel_version: String,
    pub init_system: String,
    pub hostname: String,
    pub uptime_secs: u64,
    pub mem_total_mb: u64,
    pub mem_used_mb: u64,
    pub mem_available_mb: u64,
    pub swap_total_mb: u64,
    pub swap_used_mb: u64,
    pub self_rss_mb: f32,
    pub zram_used_mb: u64,
    pub cpu_cores: usize,
    pub load_avg_1m: f32,
    pub battery_percent: Option<u8>,
    pub ac_online: bool,
    pub disk_used_gb: f32,
    pub disk_total_gb: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub rss_kb: u64,
    pub state: String,
}

pub fn is_systemd_active() -> bool {
    Path::new("/run/systemd/system").is_dir()
}

pub fn collect_telemetry() -> SystemTelemetry {
    let os_name = read_os_pretty_name().unwrap_or_else(|| "Ankora Linux".to_string());
    let kernel_version = read_kernel_version();
    let init_system = if is_systemd_active() {
        "systemd".to_string()
    } else if cfg!(target_os = "linux") {
        "SysVinit / Diğer".to_string()
    } else {
        std::env::consts::OS.to_string()
    };
    let hostname = fs::read_to_string("/etc/hostname")
        .or_else(|_| fs::read_to_string("/proc/sys/kernel/hostname"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "ankora".to_string());
    let uptime_secs = fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map(|v| v.max(0.0) as u64)
        .unwrap_or(0);

    let (mem_total_kb, mem_avail_kb, swap_total_kb, swap_free_kb) = read_meminfo();
    let mem_used_kb = mem_total_kb.saturating_sub(mem_avail_kb);
    let swap_used_kb = swap_total_kb.saturating_sub(swap_free_kb);
    let (self_rss_kb, _) = read_self_rss_kb();
    let (zram_used_kb, _) = read_zram_stats();
    let cpu_cores = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    let load_avg_1m = fs::read_to_string("/proc/loadavg")
        .ok()
        .and_then(|s| s.split_whitespace().next()?.parse::<f32>().ok())
        .unwrap_or(0.0);
    let (_, battery_percent, _, ac_online) = read_sysfs_power();
    let (disk_used_gb, disk_total_gb) = read_root_disk_usage();

    SystemTelemetry {
        os_name,
        kernel_version,
        init_system,
        hostname,
        uptime_secs,
        mem_total_mb: mem_total_kb / 1024,
        mem_used_mb: mem_used_kb / 1024,
        mem_available_mb: mem_avail_kb / 1024,
        swap_total_mb: swap_total_kb / 1024,
        swap_used_mb: swap_used_kb / 1024,
        self_rss_mb: (self_rss_kb as f32) / 1024.0,
        zram_used_mb: zram_used_kb / 1024,
        cpu_cores,
        load_avg_1m,
        battery_percent,
        ac_online,
        disk_used_gb,
        disk_total_gb,
    }
}

pub fn list_processes(limit: usize) -> Vec<ProcessEntry> {
    let Ok(entries) = fs::read_dir("/proc") else {
        return Vec::new();
    };
    let mut list = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        let Ok(status) = fs::read_to_string(entry.path().join("status")) else {
            continue;
        };
        let mut proc_name = String::new();
        let mut rss_kb = 0u64;
        let mut state = String::new();
        for line in status.lines() {
            if let Some(v) = line.strip_prefix("Name:") {
                proc_name = v.trim().to_string();
            } else if let Some(v) = line.strip_prefix("VmRSS:") {
                rss_kb = first_u64(v);
            } else if let Some(v) = line.strip_prefix("State:") {
                state = v.trim().to_string();
            }
        }
        if !proc_name.is_empty() {
            list.push(ProcessEntry {
                pid,
                name: proc_name,
                rss_kb,
                state,
            });
        }
    }
    list.sort_by(|a, b| b.rss_kb.cmp(&a.rss_kb).then_with(|| a.pid.cmp(&b.pid)));
    list.truncate(limit.max(1));
    list
}

pub fn kill_process(pid: u32) -> SysResult<()> {
    let safe_pid = validate_kill_pid(pid)?;
    let pid_arg = safe_pid.to_string();
    let status = Command::new("kill")
        .args(["-TERM", &pid_arg])
        .status()
        .map_err(|e| SysError::CommandFailed(format!("kill çalıştırılamadı: {e}")))?;
    if status.success() {
        Ok(())
    } else {
        Err(SysError::CommandFailed(format!(
            "Süreç ({safe_pid}) sonlandırılamadı"
        )))
    }
}

fn read_os_pretty_name() -> Option<String> {
    let raw = fs::read_to_string("/etc/os-release").ok()?;
    for line in raw.lines() {
        if let Some(val) = line.strip_prefix("PRETTY_NAME=") {
            return Some(val.trim_matches('"').to_string());
        }
    }
    None
}

fn read_kernel_version() -> String {
    if let Ok(raw) = fs::read_to_string("/proc/sys/kernel/osrelease") {
        let trimmed = raw.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "bilinmiyor".to_string()
}

pub fn parse_meminfo(content: &str) -> (u64, u64, u64, u64) {
    let mut mem_total = 0u64;
    let mut mem_avail = 0u64;
    let mut swap_total = 0u64;
    let mut swap_free = 0u64;
    for line in content.lines() {
        if let Some(v) = line.strip_prefix("MemTotal:") {
            mem_total = first_u64(v);
        } else if let Some(v) = line.strip_prefix("MemAvailable:") {
            mem_avail = first_u64(v);
        } else if let Some(v) = line.strip_prefix("SwapTotal:") {
            swap_total = first_u64(v);
        } else if let Some(v) = line.strip_prefix("SwapFree:") {
            swap_free = first_u64(v);
        }
    }
    (mem_total, mem_avail, swap_total, swap_free)
}

fn read_meminfo() -> (u64, u64, u64, u64) {
    let Ok(raw) = fs::read_to_string("/proc/meminfo") else {
        return (0, 0, 0, 0);
    };
    parse_meminfo(&raw)
}

fn read_root_disk_usage() -> (f32, f32) {
    #[cfg(target_os = "linux")]
    {
        if let Ok(out) = Command::new("df").args(["-B1", "/"]).output() {
            if out.status.success() {
                let text = String::from_utf8_lossy(&out.stdout);
                if let Some(line) = text.lines().nth(1) {
                    let cols: Vec<&str> = line.split_whitespace().collect();
                    if cols.len() >= 3 {
                        let total = cols[1].parse::<u64>().unwrap_or(0) as f64;
                        let used = cols[2].parse::<u64>().unwrap_or(0) as f64;
                        let gib = 1024.0 * 1024.0 * 1024.0;
                        return ((used / gib) as f32, (total / gib) as f32);
                    }
                }
            }
        }
    }
    (0.0, 0.0)
}

fn first_u64(raw: &str) -> u64 {
    raw.split_whitespace()
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
}
