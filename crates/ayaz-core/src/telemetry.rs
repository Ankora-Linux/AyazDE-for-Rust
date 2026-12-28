use std::fs;
use std::process::Command;

const DISK_REFRESH_INTERVAL_TICKS: u32 = 15;

#[derive(Debug, Clone, Default)]
pub struct MemoryStats {
    pub total_mb: u64,
    pub available_mb: u64,
    pub used_mb: u64,
    pub swap_total_mb: u64,
    pub swap_used_mb: u64,
}

impl MemoryStats {
    pub fn used_percent(&self) -> f32 {
        if self.total_mb == 0 {
            0.0
        } else {
            ((self.used_mb as f32 / self.total_mb as f32) * 100.0).clamp(0.0, 100.0)
        }
    }

    pub fn used_gb(&self) -> f32 {
        self.used_mb as f32 / 1024.0
    }

    pub fn total_gb(&self) -> f32 {
        self.total_mb as f32 / 1024.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ProcessInfo {
    pub pid: u32,
    pub name: String,
    pub rss_mb: f32,
}

#[derive(Debug, Clone, Default)]
pub struct SystemTelemetry {
    pub hostname: String,
    pub username: String,
    pub os_name: String,
    pub init_system: String,
    pub kernel_release: String,
    pub cpu_cores: usize,
    pub cpu_model: String,
    pub cpu_percent: f32,
    pub memory: MemoryStats,
    pub self_rss_mb: f32,
    pub uptime_seconds: u64,
    pub process_count: usize,
    pub disk_used_gb: f32,
    pub disk_total_gb: f32,
}

impl SystemTelemetry {
    pub fn uptime_formatted(&self) -> String {
        let hours = self.uptime_seconds / 3600;
        let minutes = (self.uptime_seconds % 3600) / 60;
        if hours > 0 {
            format!("{hours} sa {minutes} dk")
        } else {
            format!("{minutes} dk")
        }
    }
}

#[derive(Debug)]
pub struct TelemetryCollector {
    prev_cpu: Option<(u64, u64)>,
    hostname: String,
    username: String,
    os_name: String,
    init_system: String,
    kernel_release: String,
    cpu_cores: usize,
    cpu_model: String,
    disk_cache: Option<(f32, f32)>,
    ticks_since_disk: u32,
}

impl Default for TelemetryCollector {
    fn default() -> Self {
        Self::new()
    }
}

impl TelemetryCollector {
    pub fn new() -> Self {
        Self {
            prev_cpu: None,
            hostname: read_hostname(),
            username: read_username(),
            os_name: read_os_pretty_name(),
            init_system: detect_init_system(),
            kernel_release: read_kernel_release(),
            cpu_cores: std::thread::available_parallelism()
                .map(|n| n.get())
                .unwrap_or(1),
            cpu_model: read_cpu_model(),
            disk_cache: None,
            ticks_since_disk: 0,
        }
    }

    pub fn collect(&mut self) -> SystemTelemetry {
        let refresh_disk =
            self.disk_cache.is_none() || self.ticks_since_disk >= DISK_REFRESH_INTERVAL_TICKS;
        self.collect_inner(refresh_disk)
    }

    pub fn collect_full(&mut self) -> SystemTelemetry {
        self.collect_inner(true)
    }

    pub fn top_processes(limit: usize) -> Vec<ProcessInfo> {
        let Ok(entries) = fs::read_dir("/proc") else {
            return Vec::new();
        };
        let mut list = Vec::new();
        for entry in entries.flatten() {
            let fname = entry.file_name();
            let Some(pid_str) = fname.to_str() else {
                continue;
            };
            if !pid_str.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
            let Ok(pid) = pid_str.parse::<u32>() else {
                continue;
            };
            let proc_dir = entry.path();
            let Ok(status) = fs::read_to_string(proc_dir.join("status")) else {
                continue;
            };
            let Some(rss_kb) = parse_self_rss_kb(&status) else {
                continue;
            };
            if rss_kb == 0 {
                continue;
            }
            let name = fs::read_to_string(proc_dir.join("comm"))
                .ok()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| pid_str.to_string());
            list.push(ProcessInfo {
                pid,
                name,
                rss_mb: rss_kb as f32 / 1024.0,
            });
        }
        list.sort_by(|a, b| b.rss_mb.total_cmp(&a.rss_mb));
        list.truncate(limit);
        list
    }

    fn collect_inner(&mut self, refresh_disk: bool) -> SystemTelemetry {
        let cpu_percent = self.sample_cpu();
        let memory = read_meminfo().unwrap_or_default();
        let self_rss_mb = read_self_rss_kb()
            .map(|kb| kb as f32 / 1024.0)
            .unwrap_or(0.0);
        let uptime_seconds = read_uptime().unwrap_or(0);
        let process_count = count_processes();

        let (disk_used_gb, disk_total_gb) = if refresh_disk {
            let fresh = read_root_disk().unwrap_or((0.0, 0.0));
            self.disk_cache = Some(fresh);
            self.ticks_since_disk = 0;
            fresh
        } else {
            self.ticks_since_disk = self.ticks_since_disk.saturating_add(1);
            self.disk_cache.unwrap_or((0.0, 0.0))
        };

        SystemTelemetry {
            hostname: self.hostname.clone(),
            username: self.username.clone(),
            os_name: self.os_name.clone(),
            init_system: self.init_system.clone(),
            kernel_release: self.kernel_release.clone(),
            cpu_cores: self.cpu_cores,
            cpu_model: self.cpu_model.clone(),
            cpu_percent,
            memory,
            self_rss_mb,
            uptime_seconds,
            process_count,
            disk_used_gb,
            disk_total_gb,
        }
    }

    fn sample_cpu(&mut self) -> f32 {
        let Some(cur) = read_cpu_counters() else {
            return 0.0;
        };
        let pct = match self.prev_cpu {
            Some((prev_total, prev_idle)) if cur.0 > prev_total => {
                let dt = cur.0 - prev_total;
                let di = cur.1.saturating_sub(prev_idle);
                (100.0 * (1.0 - (di as f32 / dt as f32))).clamp(0.0, 100.0)
            }
            _ => 0.0,
        };
        self.prev_cpu = Some(cur);
        pct
    }
}

pub fn parse_self_rss_kb(status: &str) -> Option<u64> {
    for line in status.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            return rest.split_whitespace().next()?.parse::<u64>().ok();
        }
    }
    None
}

fn read_self_rss_kb() -> Option<u64> {
    let status = fs::read_to_string("/proc/self/status").ok()?;
    parse_self_rss_kb(&status)
}

pub fn parse_meminfo(content: &str) -> MemoryStats {
    let mut mem_total_kb = 0u64;
    let mut mem_avail_kb = 0u64;
    let mut mem_free_kb = 0u64;
    let mut swap_total_kb = 0u64;
    let mut swap_free_kb = 0u64;

    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else {
            continue;
        };
        let Some(val) = parts.next().and_then(|v| v.parse::<u64>().ok()) else {
            continue;
        };
        match key {
            "MemTotal:" => mem_total_kb = val,
            "MemAvailable:" => mem_avail_kb = val,
            "MemFree:" => mem_free_kb = val,
            "SwapTotal:" => swap_total_kb = val,
            "SwapFree:" => swap_free_kb = val,
            _ => {}
        }
    }

    let avail_kb = if mem_avail_kb > 0 {
        mem_avail_kb
    } else {
        mem_free_kb
    };
    let used_kb = mem_total_kb.saturating_sub(avail_kb);
    let swap_used_kb = swap_total_kb.saturating_sub(swap_free_kb);

    MemoryStats {
        total_mb: mem_total_kb / 1024,
        available_mb: avail_kb / 1024,
        used_mb: used_kb / 1024,
        swap_total_mb: swap_total_kb / 1024,
        swap_used_mb: swap_used_kb / 1024,
    }
}

fn read_meminfo() -> Option<MemoryStats> {
    let content = fs::read_to_string("/proc/meminfo").ok()?;
    Some(parse_meminfo(&content))
}

fn read_cpu_counters() -> Option<(u64, u64)> {
    let content = fs::read_to_string("/proc/stat").ok()?;
    let first = content.lines().next()?;
    let mut parts = first.split_whitespace();
    if parts.next()? != "cpu" {
        return None;
    }
    let vals: Vec<u64> = parts.filter_map(|p| p.parse().ok()).collect();
    if vals.len() < 4 {
        return None;
    }
    let total: u64 = vals.iter().sum();
    let idle = vals[3] + *vals.get(4).unwrap_or(&0);
    Some((total, idle))
}

fn read_cpu_model() -> String {
    if let Ok(content) = fs::read_to_string("/proc/cpuinfo") {
        for line in content.lines() {
            if let Some(rest) = line.strip_prefix("model name") {
                if let Some((_, val)) = rest.split_once(':') {
                    let trimmed = val.trim();
                    if !trimmed.is_empty() {
                        return trimmed.to_string();
                    }
                }
            }
        }
    }
    "Bilinmeyen işlemci".to_string()
}

fn read_uptime() -> Option<u64> {
    let content = fs::read_to_string("/proc/uptime").ok()?;
    let first = content.split_whitespace().next()?;
    first.parse::<f64>().ok().map(|v| v as u64)
}

fn count_processes() -> usize {
    fs::read_dir("/proc")
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| {
                    e.file_name()
                        .to_str()
                        .is_some_and(|s| s.chars().all(|c| c.is_ascii_digit()))
                })
                .count()
        })
        .unwrap_or(0)
}

fn read_hostname() -> String {
    fs::read_to_string("/etc/hostname")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "ankora".to_string())
}

fn read_username() -> String {
    std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "ankora".to_string())
}

fn read_os_pretty_name() -> String {
    if let Ok(content) = fs::read_to_string("/etc/os-release") {
        for line in content.lines() {
            if let Some(rest) = line.strip_prefix("PRETTY_NAME=") {
                return rest.trim_matches('"').to_string();
            }
        }
    }
    "Ankora Linux (Debian 13 Trixie)".to_string()
}

fn detect_init_system() -> String {
    if std::path::Path::new("/run/systemd/system").is_dir() {
        "systemd".to_string()
    } else if cfg!(target_os = "linux") {
        "init (konteyner/yerel)".to_string()
    } else {
        "yerel önizleme".to_string()
    }
}

fn read_kernel_release() -> String {
    fs::read_to_string("/proc/sys/kernel/osrelease")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| std::env::consts::OS.to_string())
}

fn read_root_disk() -> Option<(f32, f32)> {
    let out = Command::new("df").args(["-Pk", "/"]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let line = text.lines().nth(1)?;
    let fields: Vec<&str> = line.split_whitespace().collect();
    if fields.len() < 4 {
        return None;
    }
    let total_kb: f32 = fields[1].parse().ok()?;
    let used_kb: f32 = fields[2].parse().ok()?;
    let gb = 1024.0 * 1024.0;
    Some((used_kb / gb, total_kb / gb))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meminfo_parser_computes_net_used_ram() {
        let sample = "\
MemTotal:        2048000 kB
MemFree:          400000 kB
MemAvailable:    1638400 kB
SwapTotal:       1048576 kB
SwapFree:         943718 kB
";
        let stats = parse_meminfo(sample);
        assert_eq!(stats.total_mb, 2000);
        assert_eq!(stats.available_mb, 1600);
        assert_eq!(stats.used_mb, 400);
        assert_eq!(stats.swap_total_mb, 1024);
        assert!(stats.swap_used_mb > 100);
        assert!((stats.used_percent() - 20.0).abs() < 0.1);
    }

    #[test]
    fn self_rss_parser_reads_vmrss_kb() {
        let sample = "Name:\tayaz-shell\nVmPeak:\t   32000 kB\nVmRSS:\t   18432 kB\nThreads:\t2\n";
        assert_eq!(parse_self_rss_kb(sample), Some(18432));
        assert_eq!(parse_self_rss_kb("Name:\tempty\n"), None);
    }
}
