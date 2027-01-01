mod assets;
mod icons;
mod state;
mod theme;
mod views;

use std::path::PathBuf;
use std::process::ExitCode;

use ayaz_sys::ai::run_system_doctor;
use ayaz_sys::config::{FaceId, ThemeMode};
use ayaz_sys::telemetry::collect_telemetry;
use iced::{window, Size};

use crate::state::{run_smoke_test, AyazShell, StartupOptions, WindowId};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = StartupOptions::default();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--version" => {
                println!("ayaz-de-native {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--self-check" => {
                let tele = collect_telemetry();
                let doc = run_system_doctor();
                println!(
                    "SELF_CHECK_OK os={} init={} rss_mb={:.1} doctor_checks={}",
                    tele.os_name,
                    tele.init_system,
                    tele.self_rss_mb,
                    doc.checks.len()
                );
                return ExitCode::SUCCESS;
            }
            "--smoke-test" => {
                return match run_smoke_test() {
                    Ok(summary) => {
                        println!("{summary}");
                        ExitCode::SUCCESS
                    }
                    Err(err) => {
                        eprintln!("SMOKE_FAIL: {err}");
                        ExitCode::from(2)
                    }
                };
            }
            "--desktop" => {
                opts.desktop_mode = true;
            }
            "--app" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_window = WindowId::from_cli(val);
                    i += 1;
                }
            }
            "--face" => {
                if let Some(val) = args.get(i + 1) {
                    opts.face_override = FaceId::from_cli(val);
                    i += 1;
                }
            }
            "--theme" => {
                if let Some(val) = args.get(i + 1) {
                    opts.theme_override = match val.to_ascii_lowercase().as_str() {
                        "light" | "acik" => Some(ThemeMode::Light),
                        "dark" | "koyu" => Some(ThemeMode::Dark),
                        _ => None,
                    };
                    i += 1;
                }
            }
            "--open-start" => opts.open_start = true,
            "--open-qs" => opts.open_qs = true,
            "--open-calendar" => opts.open_calendar = true,
            "--open-lock" => opts.open_lock = true,
            "--open-spotlight" => opts.open_spotlight = true,
            "--open-island" => opts.open_island = true,
            "--assets-dir" => {
                if let Some(val) = args.get(i + 1) {
                    opts.assets_dir = Some(PathBuf::from(val));
                    i += 1;
                }
            }
            "--size" => {
                if let Some(val) = args.get(i + 1) {
                    if let Some((w, h)) = val.split_once('x') {
                        if let (Ok(wf), Ok(hf)) = (w.parse::<f32>(), h.parse::<f32>()) {
                            opts.window_width = wf.clamp(800.0, 3840.0);
                            opts.window_height = hf.clamp(560.0, 2160.0);
                        }
                    }
                    i += 1;
                }
            }
            "--exit-after-ms" => {
                if let Some(val) = args.get(i + 1) {
                    opts.exit_after_ms = val.parse::<u64>().ok();
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    let size = Size::new(opts.window_width, opts.window_height);
    let decorations = !opts.desktop_mode;
    let result = iced::application(AyazShell::title, AyazShell::update, AyazShell::view)
        .theme(AyazShell::theme)
        .subscription(AyazShell::subscription)
        .window(window::Settings {
            size,
            decorations,
            ..window::Settings::default()
        })
        .antialiasing(true)
        .run_with(move || AyazShell::new(opts));

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("AyazDE başlatılamadı: {err}");
            ExitCode::from(1)
        }
    }
}
