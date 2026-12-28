use std::process::ExitCode;

use ayaz_sys::ai::run_system_doctor;
use ayaz_sys::apps::scan_xdg_applications;
use ayaz_sys::config::FaceId;
use ayaz_sys::display::list_displays;
use ayaz_sys::ecosystem::{gaming_hub_status, list_webapps, phone_connect_status};
use ayaz_sys::memory::{collect_process_memory, trim_process_heap};
use ayaz_sys::network::{read_bluetooth_state, read_network_state};
use ayaz_sys::power::read_power_status;
use ayaz_sys::storage::list_storage_devices;
use ayaz_sys::systemd::list_core_services;
use ayaz_sys::telemetry::{collect_telemetry, list_processes};
use ayaz_sys::updater::check_updates;
use ayaz_sys::wm::list_x11_windows;
use serde::Serialize;

#[derive(Serialize)]
struct EcosystemSummary {
    phone: ayaz_sys::ecosystem::PhoneConnectStatus,
    gaming: ayaz_sys::ecosystem::GamingHubStatus,
    webapps: Vec<ayaz_sys::ecosystem::WebAppEntry>,
}

#[derive(Serialize)]
struct NetworkSummary {
    network: ayaz_sys::network::NetworkState,
    bluetooth: ayaz_sys::network::BluetoothState,
}

#[derive(Serialize)]
struct FaceInfo {
    code: &'static str,
    label: &'static str,
    subtitle: &'static str,
}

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
            let data = collect_telemetry();
            if json_mode {
                print_json(&data);
            } else {
                println!(
                    "{} ({}) | RAM: {}/{} MB | Kabuk RSS: {:.1} MB | Çekirdek: {}",
                    data.os_name,
                    data.init_system,
                    data.mem_used_mb,
                    data.mem_total_mb,
                    data.self_rss_mb,
                    data.kernel_version
                );
            }
        }
        "services" => {
            let data = list_core_services();
            if json_mode {
                print_json(&data);
            } else {
                for s in data {
                    println!("{:<28} {:<12} {}", s.unit, s.active_state, s.sub_state);
                }
            }
        }
        "processes" => {
            let data = list_processes(25);
            if json_mode {
                print_json(&data);
            } else {
                for p in data {
                    println!("{:<8} {:<24} {:.1} MB", p.pid, p.name, p.rss_kb as f32 / 1024.0);
                }
            }
        }
        "displays" => {
            let data = list_displays();
            if json_mode {
                print_json(&data);
            } else {
                for d in data {
                    println!("{:<12} connected={} mode={:?}", d.name, d.connected, d.current_mode);
                }
            }
        }
        "storage" => {
            let data = list_storage_devices();
            if json_mode {
                print_json(&data);
            } else {
                for d in data {
                    println!("{:<14} {:<8} {:<8} {:?}", d.dev_path, d.size, d.drive_kind, d.mountpoint);
                }
            }
        }
        "power" => {
            let data = read_power_status();
            if json_mode {
                print_json(&data);
            } else {
                println!(
                    "Pil: {:?} | Durum: {} | Parlaklık: %{} | Profil: {}",
                    data.battery_percent,
                    data.battery_state,
                    data.brightness_percent,
                    data.profile.label()
                );
            }
        }
        "network" => {
            let data = NetworkSummary {
                network: read_network_state(),
                bluetooth: read_bluetooth_state(),
            };
            if json_mode {
                print_json(&data);
            } else {
                println!(
                    "Ağ: {} ({}) | Bluetooth: {}",
                    data.network.connection_kind,
                    data.network.ssid_or_device,
                    if data.bluetooth.powered { "açık" } else { "kapalı" }
                );
            }
        }
        "updates" => {
            let data = check_updates();
            if json_mode {
                print_json(&data);
            } else {
                println!("Sürüm: {} | {}", data.system_version, data.note);
            }
        }
        "ecosystem" => {
            let data = EcosystemSummary {
                phone: phone_connect_status(),
                gaming: gaming_hub_status(),
                webapps: list_webapps(),
            };
            if json_mode {
                print_json(&data);
            } else {
                println!(
                    "KDE Connect: {} | Wine: {} | Steam: {} | WebApp: {}",
                    data.phone.installed,
                    data.gaming.wine,
                    data.gaming.steam,
                    data.webapps.len()
                );
            }
        }
        "faces" => {
            let data: Vec<FaceInfo> = FaceId::ALL
                .iter()
                .map(|f| FaceInfo {
                    code: f.code(),
                    label: f.label(),
                    subtitle: f.subtitle(),
                })
                .collect();
            if json_mode {
                print_json(&data);
            } else {
                for f in data {
                    println!("{:<10} {:<12} {}", f.code, f.label, f.subtitle);
                }
            }
        }
        "windows" => {
            let data = list_x11_windows();
            if json_mode {
                print_json(&data);
            } else {
                for w in data {
                    println!("{} [{}] {}", w.id, w.desktop, w.title);
                }
            }
        }
        "apps" => {
            let data = scan_xdg_applications();
            if json_mode {
                print_json(&data);
            } else {
                for a in data {
                    println!("{:<28} {}", a.id, a.name);
                }
            }
        }
        "doctor" => {
            let data = run_system_doctor();
            if json_mode {
                print_json(&data);
            } else {
                for c in data.checks {
                    println!("[{}] {} : {}", if c.ok { "OK" } else { "UYARI" }, c.name, c.detail);
                }
            }
        }
        "memory-trim" => {
            let before = collect_process_memory();
            let trimmed = trim_process_heap();
            let after = collect_process_memory();
            println!(
                "trimmed={} before_rss_kb={} after_rss_kb={}",
                trimmed, before.vm_rss_kb, after.vm_rss_kb
            );
        }
        "verify-session" => {
            let doc = run_system_doctor();
            let mem = collect_process_memory();
            println!(
                "SESSION_VERIFY init={} checks={} rss_kb={}",
                doc.init_system,
                doc.checks.len(),
                mem.vm_rss_kb
            );
        }
        _ => {
            println!("Kullanim: ayaz-sys-ctl <telemetry|services|processes|displays|storage|power|network|updates|ecosystem|faces|windows|apps|doctor|memory-trim|verify-session> [--json]");
        }
    }
    ExitCode::SUCCESS
}

fn print_json<T: serde::Serialize>(val: &T) {
    match serde_json::to_string_pretty(val) {
        Ok(s) => println!("{s}"),
        Err(e) => eprintln!("JSON hatası: {e}"),
    }
}
