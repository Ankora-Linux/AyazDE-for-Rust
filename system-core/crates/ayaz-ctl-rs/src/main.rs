use std::process::ExitCode;

use ayaz_sys::ai::run_system_doctor;
use ayaz_sys::apps::scan_xdg_applications;
use ayaz_sys::display::list_displays;
use ayaz_sys::memory::{collect_process_memory, trim_process_heap};
use ayaz_sys::storage::list_storage_devices;
use ayaz_sys::systemd::list_core_services;
use ayaz_sys::telemetry::collect_telemetry;
use ayaz_sys::wm::list_x11_windows;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let json_mode = args.iter().any(|a| a == "--json");
    let cmd = args
        .iter()
        .find(|a| !a.starts_with('-'))
        .map(String::as_str)
        .unwrap_or("help");

    match cmd {
        "telemetry" => {
            let t = collect_telemetry();
            if json_mode {
                print_json(&t);
            } else {
                println!(
                    "{} | {} | {} | RAM {}/{} MB | RSS {:.1} MB | Cekirdek {}",
                    t.os_name,
                    t.kernel_version,
                    t.init_system,
                    t.mem_used_mb,
                    t.mem_total_mb,
                    t.self_rss_mb,
                    t.cpu_cores
                );
            }
            ExitCode::SUCCESS
        }
        "services" => {
            let list = list_core_services();
            if json_mode {
                print_json(&list);
            } else {
                for s in list {
                    println!("{:<28} {:<12} {}", s.unit, s.active_state, s.sub_state);
                }
            }
            ExitCode::SUCCESS
        }
        "displays" => {
            let list = list_displays();
            if json_mode {
                print_json(&list);
            } else if list.is_empty() {
                println!("Bagli ekran bilgisi alinamadi");
            } else {
                for d in list {
                    println!(
                        "{:<12} connected={} primary={} mode={}",
                        d.name,
                        d.connected,
                        d.primary,
                        d.current_mode.unwrap_or_else(|| "-".to_string())
                    );
                }
            }
            ExitCode::SUCCESS
        }
        "storage" => {
            let list = list_storage_devices();
            if json_mode {
                print_json(&list);
            } else if list.is_empty() {
                println!("Depolama aygiti listelenemedi");
            } else {
                for b in list {
                    println!(
                        "{:<12} {:<8} {:<8} {}",
                        b.dev_path,
                        b.size,
                        b.drive_kind,
                        b.mountpoint.unwrap_or_else(|| "-".to_string())
                    );
                }
            }
            ExitCode::SUCCESS
        }
        "windows" => {
            let list = list_x11_windows();
            if json_mode {
                print_json(&list);
            } else {
                for w in list {
                    println!("{} {:<24} {}", w.id, w.wm_class, w.title);
                }
            }
            ExitCode::SUCCESS
        }
        "apps" => {
            let list = scan_xdg_applications();
            if json_mode {
                print_json(&list);
            } else {
                println!("Toplam {} uygulama bulundu", list.len());
                for app in list.iter().take(40) {
                    println!("{} ({})", app.name, app.id);
                }
            }
            ExitCode::SUCCESS
        }
        "doctor" => {
            let report = run_system_doctor();
            if json_mode {
                print_json(&report);
            } else {
                println!(
                    "Init: {} | RSS: {:.1} MB",
                    report.init_system, report.self_rss_mb
                );
                for c in report.checks {
                    let badge = if c.ok { "OK" } else { "UYARI" };
                    println!("[{badge}] {}: {}", c.name, c.detail);
                }
            }
            ExitCode::SUCCESS
        }
        "memory-trim" => {
            let trimmed = trim_process_heap();
            let info = collect_process_memory();
            if json_mode {
                print_json(&serde_json::json!({
                    "trimmed": trimmed,
                    "memory": info,
                }));
            } else {
                println!(
                    "malloc_trim={trimmed} | VmRSS={} KB | VmHWM={} KB | ZRAM={}/{} KB",
                    info.vm_rss_kb, info.vm_hwm_kb, info.zram_used_kb, info.zram_total_kb
                );
            }
            ExitCode::SUCCESS
        }
        "verify-session" => {
            let t = collect_telemetry();
            let report = run_system_doctor();
            let payload = serde_json::json!({
                "init_system": t.init_system,
                "self_rss_mb": t.self_rss_mb,
                "checks": report.checks,
            });
            print_json(&payload);
            ExitCode::SUCCESS
        }
        "help" | "-h" | "--help" => {
            println!("Kullanim: ayaz-sys-ctl <alt-komut> [--json]");
            println!(
                "Alt komutlar: telemetry, services, displays, storage, windows, apps, doctor, memory-trim, verify-session"
            );
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("Bilinmeyen alt komut: {other}");
            ExitCode::from(2)
        }
    }
}

fn print_json<T: serde::Serialize>(val: &T) {
    match serde_json::to_string_pretty(val) {
        Ok(s) => println!("{s}"),
        Err(e) => eprintln!("JSON hatasi: {e}"),
    }
}
