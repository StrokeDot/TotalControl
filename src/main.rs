#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod core;
mod ui;

use std::process::ExitCode;

fn main() -> ExitCode {
    core::logger::init();
    let mut start_minimized = false;
    let mut wait_for_relaunch = false;
    if let [_, what, pid] = std::env::args().collect::<Vec<_>>().as_slice() {
        if what == "--guard" || what == "--guard-start" {
            core::guard::run(what, pid);
            return ExitCode::SUCCESS;
        }
    }
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--version" | "-v" => {
                println!("Total Control {}", core::updater::CURRENT_VERSION);
                return ExitCode::SUCCESS;
            }
            "--minimized" | "--tray" => {
                start_minimized = true;
            }
            "--relaunch" => {
                wait_for_relaunch = true;
            }
            "--tasks" => {
                return ui::task_window::run();
            }
            "--install-autostart" => {
                match std::env::current_exe()
                    .map_err(|e| format!("current_exe: {e}"))
                    .and_then(|exe| core::autostart::set_autostart(true, &exe))
                {
                    Ok(()) => return ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--uninstall-autostart" => {
                core::cpu_speed::remove_limit(); // also the uninstaller's last chance to clean up
                match std::env::current_exe()
                    .map_err(|e| format!("current_exe: {e}"))
                    .and_then(|exe| core::autostart::set_autostart(false, &exe))
                {
                    Ok(()) => return ExitCode::SUCCESS,
                    Err(e) => {
                        eprintln!("{e}");
                        return ExitCode::FAILURE;
                    }
                }
            }
            "--diagnostics" => {
                // Safe read-only diagnostic check (no GUI window, no hardware writes)
                let mut safe_cfg = core::config::AppConfig::default();
                safe_cfg.enable_fan_control = false;
                safe_cfg.enable_rgb_control = false;

                let mut hw = core::hardware::HardwareManager::new();
                let snap = hw.poll_and_apply(&safe_cfg);
                let rgb = core::rgb::RgbManager::new(hw.pawnio());

                println!("Total Control {} — Safe Read-Only Diagnostics", core::updater::CURRENT_VERSION);
                println!(
                    "  PC: {} | Board: {} (BIOS {})",
                    snap.identity.computer_name, snap.identity.motherboard_model, snap.identity.bios_version
                );
                println!(
                    "  CPU: {} ({:.1}% | temp: {:?} via {})",
                    snap.identity.cpu_name, snap.cpu_usage_pct, snap.cpu_temp_c, snap.cpu_temp_source
                );
                println!(
                    "  GPU: {:?} ({:?}% | temp: {:?}°C | power: {:?}W)",
                    snap.gpu_name, snap.gpu_usage_pct, snap.gpu_temp_c, snap.gpu_power_w
                );
                println!("  RAM: {:.2} / {:.2} GB ({:.1}%) — {} ({})", snap.ram_used_gb, snap.ram_total_gb, snap.ram_usage_pct, snap.identity.ram_kit_summary(), snap.identity.ram_brand_summary());
                for (i, stick) in snap.identity.ram_sticks.iter().enumerate() {
                    println!(
                        "    - Stick {}: {} | {} GB {} @ {} MT/s | {}",
                        i + 1, stick.slot_name, stick.capacity_gb, stick.memory_type, stick.speed_mts, stick.display_model()
                    );
                }
                println!(
                    "  Backends: Elevated={} | PawnIO={} (v0x{:X}) | NCT6687D={} | NVML={} | MSI 7D99 HID={}",
                    snap.is_elevated, snap.pawnio_available, snap.pawnio_version, snap.nct6687d_available, snap.nvml_available, rgb.status.motherboard_detected
                );
                if let Some(p) = hw.pawnio() {
                    if let Err(e) = p.read_intel_package_temp_c() {
                        println!("  PawnIO MSR note: {e}");
                    }
                }
                println!("  RGB RAM: {}", rgb.status.ram_detail);
                println!("  Detected Fans ({}):", snap.fans.len());
                for f in &snap.fans {
                    println!(
                        "    - {} [{}]: {} RPM | current {:.0}% | auto target {:.0}% | ctrl={}",
                        f.label, f.id, f.rpm, f.current_percent, f.target_percent, f.controllable
                    );
                }
                println!(
                    "  Services: FanControl={} MysticLight={} LightKeeper={} MSICenter={}",
                    snap.conflicts.fancontrol_running,
                    snap.conflicts.mystic_light_running,
                    snap.conflicts.lightkeeper_running,
                    snap.conflicts.msi_center_running
                );
                return ExitCode::SUCCESS;
            }
            "--check-drivers" => {
                let id = core::hardware::win_sys::read_system_identity();
                let mut rep = core::driver_checker::scan_installed_drivers(
                    &id.motherboard_model,
                    &id.bios_version,
                    &id.bios_date,
                );
                core::driver_checker::check_all_online_updates(&mut rep);
                println!("Total Control {} — Live Drivers & BIOS Check", core::updater::CURRENT_VERSION);
                println!("  Summary: {}", rep.online_check_note);
                for item in &rep.items {
                    println!(
                        "  - {:26} | Installed: {:16} ({:18}) | Latest: {:16} ({:12}) | {:?} {}",
                        item.kind.label(),
                        item.installed_version,
                        item.installed_date,
                        item.latest_version.as_deref().unwrap_or("—"),
                        item.latest_date.as_deref().unwrap_or("—"),
                        item.status,
                        item.release_notes.as_deref().unwrap_or("")
                    );
                }
                return ExitCode::SUCCESS;
            }
            _ => {}
        }
    }

    // Single-instance guard: if Total Control is already running in the tray, wake it and exit.
    let _single_instance = match core::tray::SingleInstanceGuard::acquire_or_wake_existing(wait_for_relaunch) {
        Some(g) => g,
        None => return ExitCode::SUCCESS,
    };
    core::guard::start();

    let viewport = egui::ViewportBuilder::default()
        .with_title("Total Control")
        .with_inner_size([1320.0, 840.0])
        .with_min_inner_size([1080.0, 700.0])
        .with_visible(!start_minimized)
        .with_icon(ui::logo::build_window_icon());

    let options = eframe::NativeOptions {
        viewport,
        #[cfg(windows)]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::windows::EventLoopBuilderExtWindows;
            builder.with_msg_hook(|msg| {
                core::tray::watch_posted_message(msg);
                false // the window still gets the message
            });
        })),
        ..Default::default()
    };

    core::logger::info(
        "app",
        format!(
            "Launching Total Control v{} (minimized={}, relaunch={})",
            core::updater::CURRENT_VERSION,
            start_minimized,
            wait_for_relaunch
        ),
    );

    match eframe::run_native(
        "Total Control",
        options,
        Box::new(move |cc| Ok(Box::new(ui::TotalControlApp::new(cc, start_minimized)))),
    ) {
        Ok(()) => {
            core::guard::say_goodbye();
            core::logger::info("app", "Total Control exited cleanly");
            ExitCode::SUCCESS
        }
        Err(e) => {
            core::logger::error("app", format!("Failed to launch eframe/Total Control: {e}"));
            eprintln!("Failed to launch Total Control: {e}");
            ExitCode::FAILURE
        }
    }
}
