#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

use std::process::ExitCode;

fn main() -> ExitCode {
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--version" | "-v" => {
                println!("Total Control {}", core::updater::CURRENT_VERSION);
                return ExitCode::SUCCESS;
            }
            "--diagnostics" => {
                // Safe read-only diagnostic check (no GUI window, no hardware writes)
                let id = core::hardware::win_sys::read_system_identity();
                let conflicts = core::hardware::win_sys::check_service_conflicts();
                let pawn_ok = core::hardware::pawnio::PawnIo::open().is_ok();
                let nvml_ok = core::hardware::nvidia::NvidiaMonitor::open().is_ok();
                let msi_hid = core::rgb::msi_hid::is_ms7d99_present();
                println!("Total Control {} — Safe Read-Only Diagnostics", core::updater::CURRENT_VERSION);
                println!("  PC: {} | Board: {} (BIOS {})", id.computer_name, id.motherboard_model, id.bios_version);
                println!("  CPU: {}", id.cpu_name);
                println!("  PawnIO: {pawn_ok} | NVML: {nvml_ok} | MSI 7D99 HID: {msi_hid}");
                println!(
                    "  Services: FanControl={} MysticLight={} LightKeeper={} MSICenter={}",
                    conflicts.fancontrol_running,
                    conflicts.mystic_light_running,
                    conflicts.lightkeeper_running,
                    conflicts.msi_center_running
                );
                return ExitCode::SUCCESS;
            }
            _ => {}
        }
    }

    let viewport = egui::ViewportBuilder::default()
        .with_title("Total Control")
        .with_inner_size([1280.0, 780.0])
        .with_min_inner_size([1024.0, 680.0])
        .with_icon(ui::logo::build_window_icon());

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    match eframe::run_native(
        "Total Control",
        options,
        Box::new(|cc| Ok(Box::new(ui::TotalControlApp::new(cc)))),
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Failed to launch Total Control: {e}");
            ExitCode::FAILURE
        }
    }
}
