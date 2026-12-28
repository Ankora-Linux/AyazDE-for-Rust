mod icons;
mod state;
mod theme;
mod views;

use std::process::ExitCode;

use ayaz_sys::ai::run_system_doctor;
use ayaz_sys::telemetry::collect_telemetry;
use iced::Size;

use crate::state::{run_smoke_test, ActiveView, AyazShell, StartupOptions};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut opts = StartupOptions::default();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--version" => {
                println!("ayaz-de-native {} (pure Rust, iced 0.13, zero WebView)", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            "--self-check" => {
                let t = collect_telemetry();
                let d = run_system_doctor();
                println!(
                    "SELF_CHECK_OK os='{}' init='{}' checks={} rss_mb={:.1}",
                    t.os_name,
                    t.init_system,
                    d.checks.len(),
                    t.self_rss_mb
                );
                return ExitCode::SUCCESS;
            }
            "--smoke-test" => match run_smoke_test() {
                Ok(summary) => {
                    println!("{summary}");
                    return ExitCode::SUCCESS;
                }
                Err(err) => {
                    eprintln!("SMOKE_FAIL: {err}");
                    return ExitCode::from(1);
                }
            },
            "--app" => {
                if let Some(val) = args.get(i + 1) {
                    opts.initial_view = ActiveView::from_arg(val);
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

    let result = iced::application(AyazShell::title, AyazShell::update, AyazShell::view)
        .theme(AyazShell::theme)
        .subscription(AyazShell::subscription)
        .window_size(Size::new(1240.0, 680.0))
        .antialiasing(true)
        .run_with(move || AyazShell::new(opts));

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("AyazDE baslatilamadi: {err}");
            ExitCode::from(1)
        }
    }
}
