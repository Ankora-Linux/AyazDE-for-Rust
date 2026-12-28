use std::fs;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct ProcessMemoryInfo {
    pub vm_rss_kb: u64,
    pub vm_hwm_kb: u64,
    pub zram_used_kb: u64,
    pub zram_total_kb: u64,
}

pub fn read_self_rss_kb() -> (u64, u64) {
    let Ok(status) = fs::read_to_string("/proc/self/status") else {
        return (0, 0);
    };
    parse_proc_status_rss(&status)
}

pub fn parse_proc_status_rss(content: &str) -> (u64, u64) {
    let mut rss = 0u64;
    let mut hwm = 0u64;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            rss = parse_leading_u64(rest);
        } else if let Some(rest) = line.strip_prefix("VmHWM:") {
            hwm = parse_leading_u64(rest);
        }
    }
    (rss, hwm)
}

pub fn read_zram_stats() -> (u64, u64) {
    let used_bytes = fs::read_to_string("/sys/block/zram0/mm_stat")
        .ok()
        .and_then(|s| s.split_whitespace().nth(2)?.parse::<u64>().ok())
        .unwrap_or(0);
    let total_bytes = fs::read_to_string("/sys/block/zram0/disksize")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    (used_bytes / 1024, total_bytes / 1024)
}

pub fn collect_process_memory() -> ProcessMemoryInfo {
    let (vm_rss_kb, vm_hwm_kb) = read_self_rss_kb();
    let (zram_used_kb, zram_total_kb) = read_zram_stats();
    ProcessMemoryInfo {
        vm_rss_kb,
        vm_hwm_kb,
        zram_used_kb,
        zram_total_kb,
    }
}

pub fn trim_process_heap() -> bool {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        extern "C" {
            fn malloc_trim(pad: usize) -> i32;
        }
        // SAFETY: malloc_trim(0) releases free glibc arena pages with no pointer arguments.
        let rc = unsafe { malloc_trim(0) };
        return rc != 0;
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    {
        false
    }
}

fn parse_leading_u64(raw: &str) -> u64 {
    raw.split_whitespace()
        .next()
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
}
