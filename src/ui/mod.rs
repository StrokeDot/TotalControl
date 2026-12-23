pub mod apps_page;
pub mod look;
pub mod perf_page;
#[cfg(test)]
mod snapshot;
pub mod task_window;
pub mod charts;
pub mod dashboard;
pub mod icons;
pub mod logo;
pub mod theme;
pub mod views;

use crate::core::autostart;
use crate::core::config::AppConfig;
use crate::core::driver_checker::{self, DriverAuditReport, DriverInstallResult, DriverItem, UpdateKind};
use crate::core::hardware::pawnio::PawnIo;
use crate::core::hardware::{HardwareManager, HardwareSnapshot, TelemetryHistory, TelemetryPoint};
use crate::core::phone_server::PhoneServer;
use crate::core::rgb::{RgbManager, SleepRgbController, SleepRgbSnapshot};
use crate::core::tray::{SystemTray, TrayCommand};
use crate::core::updater::{self, UpdateInfo};
use crate::ui::icons::{IconKind, paint_icon};
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, vec2};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavPage {
    Dashboard,
    Cooling,
    LightingMotherboard,
    LightingRam,
    Performance,
    Apps,
    PhoneMonitor,
    DriversAndBios,
    Profiles,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartWindow {
    OneMin,
    FiveMin,
    FifteenMin,
    OneHour,
}

impl ChartWindow {
    pub const ALL: [ChartWindow; 4] = [
        ChartWindow::OneMin,
        ChartWindow::FiveMin,
        ChartWindow::FifteenMin,
        ChartWindow::OneHour,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ChartWindow::OneMin => "1 min",
            ChartWindow::FiveMin => "5 min",
            ChartWindow::FifteenMin => "15 min",
            ChartWindow::OneHour => "1 hour",
        }
    }

    pub fn seconds(self) -> usize {
        match self {
            ChartWindow::OneMin => 60,
            ChartWindow::FiveMin => 300,
            ChartWindow::FifteenMin => 900,
            ChartWindow::OneHour => 3600,
        }
    }
}

pub struct TotalControlApp {
    pub config: AppConfig,
    hw_shared: Arc<Mutex<HardwareManager>>,
    pawnio_ref: Option<Arc<PawnIo>>,
    hw_config_shared: Arc<Mutex<AppConfig>>,
    hw_latest_snapshot: Arc<Mutex<HardwareSnapshot>>,
    hw_history: Arc<Mutex<TelemetryHistory>>,
    hw_mode_changed: Arc<AtomicBool>,
    hw_wake: Arc<(Mutex<bool>, Condvar)>,
    hw_stop: Arc<AtomicBool>,
    hw_thread: Option<thread::JoinHandle<()>>,
    pub rgb: RgbManager,
    pub phone: PhoneServer,
    pub snapshot: HardwareSnapshot,
    pub textures: logo::UiTextures,
    pub page: NavPage,
    last_rendered_page: NavPage,
    page_transition_start: Option<Instant>,
    sidebar_pill_y: Option<f32>,
    sidebar_pill_rect: Option<egui::Rect>,
    pub lighting_expanded: bool,
    pub selected_mb_header: crate::core::rgb::msi_hid::MsiHeaderTarget,
    /// `None` = normal / unselected resting state; `Some(i)` = stick `i` highlighted & focused!
    pub selected_ram_stick: Option<usize>,
    /// Smooth 60 FPS lift/highlight animation state (`0.0` normal .. `1.0` highlighted) per stick.
    pub ram_stick_lifts: [f32; 4],
    /// Smooth 60 FPS dt-integrated rotation angles (radians) per detected fan ID.
    pub fan_angles: HashMap<String, f32>,
    /// Smoothly interpolated [CPU, RAM, GPU, VRAM] usage percentages (`0.0..=100.0`) for fluid consumption bars.
    pub perf_smooth: [f32; 4],
    /// Tracks whether the window was minimized or hidden to tray on the previous frame.
    was_window_sleeping: bool,
    /// Starts a smooth ~650ms fan spin-up & wake shimmer whenever un-minimized / restored from tray.
    wake_anim_start: Option<Instant>,
    pub chart_window: ChartWindow,
    pub focused_metric: Option<charts::MetricSeries>,
    pub driver_report: DriverAuditReport,
    pub driver_check_rx: Option<Receiver<DriverAuditReport>>,
    pub checking_drivers: bool,
    pub installing_driver: Option<UpdateKind>,
    pub driver_install_rx: Option<Receiver<(UpdateKind, Result<DriverInstallResult, String>)>>,
    pub show_bios_guide: bool,
    pub app_update: Option<Result<UpdateInfo, String>>,
    pub app_update_rx: Option<Receiver<Result<UpdateInfo, String>>>,
    pub checking_app_update: bool,
    pub toast: Option<(String, Instant)>,
    pub new_profile_name: String,
    pub apps: apps_page::AppsPage,
    pub hidden_to_tray: bool,
    pub allow_exit: Arc<AtomicBool>,
    pub sleep_rgb: Arc<SleepRgbController>,
    pub tray: SystemTray,
    last_frame: Instant,
    last_rgb_apply: Instant,
    last_window_repair: Instant,
    pending_ram_rgb_apply: bool,
    pending_mb_rgb_apply: bool,
    config_dirty: bool,
}

impl TotalControlApp {
    pub fn new(cc: &eframe::CreationContext<'_>, start_minimized: bool) -> Self {
        theme::apply_theme(&cc.egui_ctx);
        let textures = logo::UiTextures::load(&cc.egui_ctx);

        let mut config = AppConfig::load_default();
        config.start_with_windows = autostart::is_autostart_enabled();
        let mut hw = HardwareManager::new();
        let pawnio_ref = hw.pawnio_arc();
        let rgb = RgbManager::new(pawnio_ref.as_deref());
        let mut phone = PhoneServer::new(config.phone_port);
        if config.phone_server_enabled {
            if let Err(e) = phone.start() {
                crate::core::logger::error("phone", format!("Phone Monitor bind error: {e}"));
                phone.last_error = Some(e);
            }
        }

        let snapshot = hw.poll_and_apply(&config);
        crate::core::logger::info(
            "hw",
            format!(
                "Initialized: PC='{}' Board='{}' BIOS='{}' Elevated={} PawnIO={} NCT6687D={} NVML={} Fans={} MSI_HID={} RAM_RGB={}",
                snapshot.identity.computer_name,
                snapshot.identity.motherboard_model,
                snapshot.identity.bios_version,
                snapshot.is_elevated,
                snapshot.pawnio_available,
                snapshot.nct6687d_available,
                snapshot.nvml_available,
                snapshot.fans.len(),
                rgb.status.motherboard_detected,
                rgb.status.ram_modules_detected.len()
            ),
        );
        let detected_ram = snapshot.identity.ram_sticks.len().max(1);
        for p in &mut config.profiles {
            p.sync_ram_stick_count(detected_ram);
        }
        let initial_mode = config.active_profile().cooling_mode;
        let allow_exit = Arc::new(AtomicBool::new(false));
        let initial_sleep_rgb = build_sleep_rgb_snapshot(&config, &rgb, &snapshot);
        let sleep_rgb = Arc::new(SleepRgbController::new(pawnio_ref.clone(), initial_sleep_rgb));

        let hw_config_shared = Arc::new(Mutex::new(config.clone()));
        let hw_mode_changed = Arc::new(AtomicBool::new(false));
        let hw_resumed = Arc::new(AtomicBool::new(false));
        let hw_wake = Arc::new((Mutex::new(false), Condvar::new()));
        // Tray -> worker bridge: works even while the window is hidden (UI thread asleep).
        let hw_notify: crate::core::tray::HwNotify = {
            let cfg = Arc::clone(&hw_config_shared);
            let mode_changed = Arc::clone(&hw_mode_changed);
            let resumed = Arc::clone(&hw_resumed);
            let wake = Arc::clone(&hw_wake);
            Arc::new(move |cmd: TrayCommand| {
                match cmd {
                    TrayCommand::SetCoolingMode(mode) => {
                        if let Ok(mut c) = cfg.lock() {
                            c.active_profile_mut().cooling_mode = mode;
                            if mode != crate::core::engine::CoolingMode::Custom {
                                for ch in &mut c.fan_channels {
                                    ch.manual_override = false;
                                }
                            }
                        }
                        mode_changed.store(true, Ordering::SeqCst);
                    }
                    TrayCommand::SetCpuCool(cool) => {
                        if let Ok(mut c) = cfg.lock() {
                            c.cpu_cool = cool;
                        }
                    }
                    TrayCommand::SetCpuFullInGames(on) => {
                        if let Ok(mut c) = cfg.lock() {
                            c.cpu_full_in_games = on;
                        }
                    }
                    TrayCommand::SystemResumed => resumed.store(true, Ordering::SeqCst),
                    _ => return,
                }
                let (ref lock, ref cvar) = *wake;
                if let Ok(mut nudged) = lock.lock() {
                    *nudged = true;
                    cvar.notify_one();
                }
            })
        };
        let tray = SystemTray::start(
            cc.egui_ctx.clone(),
            initial_mode,
            start_minimized,
            Arc::clone(&allow_exit),
            Arc::clone(&sleep_rgb),
            hw_notify,
        );
        if config.apply_rgb_on_startup {
            sleep_rgb.apply_startup_async();
        }
        if start_minimized {
            cc.egui_ctx
                .send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        let initial_history = hw.history.clone();
        let hw_shared = Arc::new(Mutex::new(hw));
        let hw_latest_snapshot = Arc::new(Mutex::new(snapshot.clone()));
        let hw_history = Arc::new(Mutex::new(initial_history));
        let hw_stop = Arc::new(AtomicBool::new(false));

        // Seed PhoneServer immediately with the initial snapshot
        {
            let prof = config.active_profile();
            phone.update_state(
                snapshot.clone(),
                prof.name.clone(),
                prof.cooling_mode.label().to_string(),
                prof.motherboard_rgb.clone(),
                prof.ram_rgb.clone(),
            );
        }

        // Dedicated 1 Hz background hardware worker: keeps fan curves, AIO protection, Phone Monitor,
        // and System Tray tooltip 100% live even while hidden in the System Tray (0% UI GPU)!
        let hw_thread = {
            let hw_shared_bg = Arc::clone(&hw_shared);
            let cfg_bg = Arc::clone(&hw_config_shared);
            let snap_bg = Arc::clone(&hw_latest_snapshot);
            let hist_bg = Arc::clone(&hw_history);
            let mode_changed_bg = Arc::clone(&hw_mode_changed);
            let resumed_bg = Arc::clone(&hw_resumed);
            let wake_bg = Arc::clone(&hw_wake);
            let stop_bg = Arc::clone(&hw_stop);
            let phone_bg = Arc::clone(&phone.shared);
            let tray_status_bg = tray.status_handle();
            thread::Builder::new()
                .name("tc-hw-worker".into())
                .spawn(move || {
                    let mut last_emergency = false;
                    let mut cpu_speed = crate::core::cpu_speed::Controller::default();
                    let mut last_fan_err: Option<String> = None;
                    let (ref lock, ref cvar) = *wake_bg;
                    loop {
                        {
                            let guard = lock.lock().unwrap_or_else(|e| e.into_inner());
                            let (mut nudged, _) = cvar
                                .wait_timeout(guard, Duration::from_secs(1))
                                .unwrap_or_else(|e| e.into_inner());
                            *nudged = false;
                        }
                        if stop_bg.load(Ordering::SeqCst) {
                            break;
                        }
                        let cfg = match cfg_bg.lock() {
                            Ok(g) => g.clone(),
                            Err(_) => continue,
                        };
                        cpu_speed.tick(cfg.cpu_cool, cfg.cpu_full_in_games);
                        let poll_t0 = Instant::now();
                        let snap = {
                            let mut hw_guard = match hw_shared_bg.lock() {
                                Ok(g) => g,
                                Err(_) => continue,
                            };
                            if resumed_bg.swap(false, Ordering::SeqCst) {
                                crate::core::logger::info(
                                    "power",
                                    "Worker: system resumed -> re-applying fan duties to hardware",
                                );
                                hw_guard.notify_system_resumed();
                            }
                            if mode_changed_bg.swap(false, Ordering::SeqCst) {
                                hw_guard.notify_cooling_mode_changed();
                            }
                            hw_guard.poll_and_apply(&cfg)
                        };
                        let poll_ms = poll_t0.elapsed().as_millis();
                        if poll_ms >= 500 {
                            crate::core::logger::warn(
                                "hw",
                                format!("Slow hardware poll_and_apply took {poll_ms} ms"),
                            );
                        }

                        if snap.emergency_cooling != last_emergency {
                            last_emergency = snap.emergency_cooling;
                            if snap.emergency_cooling {
                                let fans: Vec<String> = snap
                                    .fans
                                    .iter()
                                    .map(|f| format!("{}={}RPM({:.0}%)", f.label, f.rpm, f.current_percent))
                                    .collect();
                                crate::core::logger::warn(
                                    "thermal",
                                    format!(
                                        "Thermal Guard ENGAGED: CPU={:?}C GPU={:?}C fans=[{}]",
                                        snap.cpu_temp_c,
                                        snap.gpu_temp_c,
                                        fans.join(", ")
                                    ),
                                );
                            } else {
                                crate::core::logger::info(
                                    "thermal",
                                    format!(
                                        "Thermal Guard disengaged: CPU={:?}C GPU={:?}C",
                                        snap.cpu_temp_c, snap.gpu_temp_c
                                    ),
                                );
                            }
                        }

                        if snap.last_fan_error != last_fan_err {
                            last_fan_err = snap.last_fan_error.clone();
                            if let Some(ref err) = snap.last_fan_error {
                                crate::core::logger::error("fans", format!("Fan control write warning: {err}"));
                            }
                        }

                        if let Ok(mut s) = snap_bg.lock() {
                            *s = snap.clone();
                        }
                        if let Ok(mut h) = hist_bg.lock() {
                            h.push(TelemetryPoint {
                                cpu_pct: snap.cpu_usage_pct,
                                gpu_pct: snap.gpu_usage_pct.unwrap_or(0.0),
                                ram_pct: snap.ram_usage_pct,
                                vram_pct: snap.vram_usage_pct(),
                                cpu_temp_c: snap.cpu_temp_c.unwrap_or(0.0),
                                gpu_temp_c: snap.gpu_temp_c.unwrap_or(0.0),
                            });
                        }

                        let prof = cfg.active_profile();
                        if let Ok(mut p) = phone_bg.lock() {
                            p.snapshot = snap.clone();
                            p.active_profile = prof.name.clone();
                            p.cooling_mode = prof.cooling_mode.label().to_string();
                            p.motherboard_rgb = prof.motherboard_rgb.clone();
                            p.ram_rgb = prof.ram_rgb.clone();
                        }
                        let cpu = snap
                            .cpu_temp_c
                            .map(|t| format!("{t:.0}°C"))
                            .unwrap_or_else(|| "—".into());
                        let gpu = snap
                            .gpu_temp_c
                            .map(|t| format!("{t:.0}°C"))
                            .unwrap_or_else(|| "—".into());
                        let tip = format!(
                            "Total Control · {} · CPU {cpu} · GPU {gpu}",
                            prof.cooling_mode.label()
                        );
                        tray_status_bg.update_status(prof.cooling_mode, tip);
                    }
                })
                .ok()
        };

        let id = &snapshot.identity;
        let (sup_lbl, sup_url) = id.support_page_info();
        let driver_report = DriverAuditReport {
            board_model: id.motherboard_model.clone(),
            bios_version: id.bios_version.clone(),
            vendor_brand: id.vendor_brand().into(),
            system_model: id.system_model.clone(),
            is_laptop: id.chassis == crate::core::hardware::ChassisKind::Laptop,
            support_label: sup_lbl.into(),
            support_url: sup_url,
            items: Vec::new(),
            online_checked: false,
            firewall_blocked: false,
            last_checked_at: None,
            online_check_note: "Checking official manufacturer, NVIDIA & Microsoft update catalogs in background...".into(),
            last_backup_dir: None,
        };

        let initial_perf_smooth = [
            snapshot.cpu_usage_pct.clamp(0.0, 100.0),
            snapshot.ram_usage_pct.clamp(0.0, 100.0),
            snapshot.gpu_usage_pct.unwrap_or(0.0).clamp(0.0, 100.0),
            snapshot.vram_usage_pct().clamp(0.0, 100.0),
        ];

        let mut app = Self {
            config,
            hw_shared,
            pawnio_ref,
            hw_config_shared,
            hw_latest_snapshot,
            hw_history,
            hw_mode_changed,
            hw_wake,
            hw_stop,
            hw_thread,
            rgb,
            phone,
            snapshot,
            textures,
            page: NavPage::Dashboard,
            last_rendered_page: NavPage::Dashboard,
            page_transition_start: None,
            sidebar_pill_y: None,
            sidebar_pill_rect: None,
            lighting_expanded: true,
            selected_mb_header: crate::core::rgb::msi_hid::MsiHeaderTarget::AllHeaders,
            selected_ram_stick: None,
            ram_stick_lifts: [0.0; 4],
            fan_angles: HashMap::new(),
            perf_smooth: initial_perf_smooth,
            was_window_sleeping: start_minimized,
            wake_anim_start: None,
            chart_window: ChartWindow::OneMin,
            focused_metric: None,
            driver_report,
            driver_check_rx: None,
            checking_drivers: false,
            installing_driver: None,
            driver_install_rx: None,
            show_bios_guide: false,
            app_update: None,
            app_update_rx: None,
            checking_app_update: false,
            toast: None,
            new_profile_name: String::new(),
            apps: apps_page::AppsPage::new(crate::core::task_manager::NET_PAGE),
            hidden_to_tray: start_minimized,
            allow_exit,
            sleep_rgb,
            tray,
            last_frame: Instant::now(),
            last_rgb_apply: Instant::now() - Duration::from_secs(1),
            last_window_repair: Instant::now() - Duration::from_secs(5),
            pending_ram_rgb_apply: false,
            pending_mb_rgb_apply: false,
            config_dirty: false,
        };

        // Fast non-blocking background scan + live official catalog check so status is ready immediately
        app.start_driver_scan(true);
        app
    }

    pub fn pawnio_arc(&self) -> Option<Arc<PawnIo>> {
        self.pawnio_ref.clone()
    }

    pub fn history_window(&self, seconds: usize, max_points: usize) -> Vec<(f32, TelemetryPoint)> {
        self.hw_history
            .lock()
            .map(|h| h.window(seconds, max_points))
            .unwrap_or_default()
    }

    /// Pushes updated config to the 1 Hz background hardware worker and wakes it immediately.
    pub fn sync_hw_worker(&self, mode_changed: bool) {
        if let Ok(mut cfg) = self.hw_config_shared.lock() {
            *cfg = self.config.clone();
        }
        if mode_changed {
            self.hw_mode_changed.store(true, Ordering::SeqCst);
        }
        let (ref lock, ref cvar) = *self.hw_wake;
        if let Ok(mut nudged) = lock.lock() {
            *nudged = true;
            cvar.notify_one();
        }
    }

    pub fn restore_fans_to_default(&self) {
        self.sync_hw_worker(false);
        if let Ok(mut hw) = self.hw_shared.lock() {
            hw.restore_fans_to_default();
        }
    }

    pub fn request_full_quit(&mut self, ctx: &egui::Context) {
        self.allow_exit.store(true, Ordering::SeqCst);
        self.hidden_to_tray = false;
        self.tray.set_hidden(false);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    }

    fn sync_tray_tooltip(&self) {
        let mode = self.config.active_profile().cooling_mode;
        let cpu = self
            .snapshot
            .cpu_temp_c
            .map(|t| format!("{t:.0}°C"))
            .unwrap_or_else(|| "—".into());
        let gpu = self
            .snapshot
            .gpu_temp_c
            .map(|t| format!("{t:.0}°C"))
            .unwrap_or_else(|| "—".into());
        let tip = format!("Total Control · {} · CPU {cpu} · GPU {gpu}", mode.label());
        self.tray.update_status(mode, tip);
    }

    pub fn sync_sleep_rgb(&self) {
        self.sleep_rgb
            .update_snapshot(build_sleep_rgb_snapshot(&self.config, &self.rgb, &self.snapshot));
    }

    fn handle_tray_commands(&mut self, ctx: &egui::Context) {
        while let Some(cmd) = self.tray.try_recv() {
            match cmd {
                TrayCommand::ShowWindow => {
                    crate::core::logger::info("ui", "Restoring window cleanly on main thread from System Tray");
                    self.hidden_to_tray = false;
                    self.tray.set_hidden(false);
                    self.was_window_sleeping = false;
                    self.trigger_wake_animation();
                    // Queued safely for eframe/winit to apply AFTER this dark frame renders (zero re-entrancy / zero white flash).
                    // Only send Minimized(false) when actually minimized so we never overwrite a maximized window's GWL_STYLE!
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    if ctx.input(|i| i.viewport().minimized == Some(true)) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    ctx.request_repaint();
                }
                TrayCommand::SetCoolingMode(mode) => {
                    crate::core::logger::info("tray", format!("Cooling mode changed from tray: {}", mode.label()));
                    self.set_cooling_mode(mode);
                    self.sync_tray_tooltip();
                }
                TrayCommand::SetCpuCool(cool) => {
                    self.config.cpu_cool = cool;
                    self.mark_dirty();
                }
                TrayCommand::SetCpuFullInGames(on) => {
                    self.config.cpu_full_in_games = on;
                    self.mark_dirty();
                }
                TrayCommand::SystemResumed => {
                    crate::core::logger::info("power", "SystemResumed -> nudging background hardware worker");
                    self.sync_hw_worker(true);
                    self.sync_sleep_rgb();
                    self.sync_tray_tooltip();
                }
                TrayCommand::QuitApp => {
                    crate::core::logger::info("tray", "Quit requested from System Tray");
                    self.request_full_quit(ctx);
                }
            }
        }
    }

    pub fn fan_angle(&self, fan_id: &str) -> f32 {
        self.fan_angles.get(fan_id).copied().unwrap_or(0.0)
    }

    /// Triggers a smooth ~900ms fan spin-up & glass settle animation when restoring from minimized/tray.
    pub fn trigger_wake_animation(&mut self) {
        if !self.config.low_gpu_mode {
            let now = Instant::now();
            self.wake_anim_start = Some(now);
            self.page_transition_start = Some(now);
        }
    }

    /// Returns decaying `0.0..=1.0` fan wake-up shimmer pulse right after un-minimizing.
    pub fn wake_pulse(&self) -> f32 {
        if self.config.low_gpu_mode {
            return 0.0;
        }
        let Some(start) = self.wake_anim_start else {
            return 0.0;
        };
        logo::wake_spin_factor(start.elapsed().as_secs_f32()).1
    }

    /// Handles clicking a 3D SVG RAM stick or background:
    /// - Click stick A -> highlight stick A
    /// - Click stick A again (or background) -> smoothly return to normal
    /// - Click stick B -> switch highlight to stick B
    pub fn handle_ram_preview_event(&mut self, ev: logo::RamPreviewEvent) -> bool {
        match ev {
            logo::RamPreviewEvent::None => false,
            logo::RamPreviewEvent::ToggleStick(idx) => {
                if !self.config.active_profile().ram_sync_all && self.selected_ram_stick == Some(idx) {
                    self.selected_ram_stick = None;
                } else {
                    self.selected_ram_stick = Some(idx);
                    if self.config.active_profile().ram_sync_all {
                        self.config.active_profile_mut().ram_sync_all = false;
                        self.mark_dirty();
                    }
                }
                true
            }
            logo::RamPreviewEvent::ClearSelection => {
                if self.selected_ram_stick.is_some() {
                    self.selected_ram_stick = None;
                    true
                } else {
                    false
                }
            }
        }
    }

    fn advance_animations(&mut self, animate_fans: bool) -> (bool, bool) {
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame).as_secs_f32().clamp(0.0, 0.05);
        self.last_frame = now;

        // Detect any page change (sidebar, topbar, or dashboard button) and launch smooth 180ms transition
        if self.page != self.last_rendered_page {
            self.last_rendered_page = self.page;
            if self.config.low_gpu_mode {
                self.page_transition_start = None;
            } else {
                self.page_transition_start = Some(now);
            }
        }

        // Smooth 900ms fan spin-up right after restoring from minimized or System Tray
        let mut wake_animating = false;
        let wake_speed_mult = if self.config.low_gpu_mode {
            self.wake_anim_start = None;
            1.0
        } else if let Some(start) = self.wake_anim_start {
            let elapsed = start.elapsed().as_secs_f32();
            let (mult, pulse) = logo::wake_spin_factor(elapsed);
            if pulse <= 0.001 && mult >= 0.999 {
                self.wake_anim_start = None;
                1.0
            } else {
                wake_animating = true;
                mult
            }
        } else {
            1.0
        };

        // Smooth dt-integrated rotation only when a fan-bearing page is actively focused & not in Low-GPU mode
        if animate_fans && !self.config.low_gpu_mode {
            for f in &self.snapshot.fans {
                let omega = logo::fan_angular_velocity_rad_s(f.rpm) * wake_speed_mult;
                let entry = self.fan_angles.entry(f.id.clone()).or_insert(0.0);
                *entry = (*entry + omega * dt).rem_euclid(std::f32::consts::TAU);
            }
        }

        // Smooth spring-like highlight lift/return animation for each RAM stick
        let sync_all = self.config.active_profile().ram_sync_all;
        let speed = if self.config.low_gpu_mode { 1.0 } else { (dt * 12.0).clamp(0.0, 1.0) };
        let mut ram_animating = false;
        for (i, lift) in self.ram_stick_lifts.iter_mut().enumerate() {
            let target = if !sync_all && self.selected_ram_stick == Some(i) {
                1.0_f32
            } else {
                0.0_f32
            };
            if (*lift - target).abs() >= 0.005 {
                *lift += (target - *lift) * speed;
                if (*lift - target).abs() < 0.005 {
                    *lift = target;
                } else {
                    ram_animating = true;
                }
            } else {
                *lift = target;
            }
        }

        // Smooth sidebar active-pill vertical glide + 180ms tab content fade-in
        let mut tab_animating = false;
        if let Some(target_rect) = self.sidebar_pill_rect {
            if self.config.low_gpu_mode {
                self.sidebar_pill_y = Some(target_rect.top());
            } else {
                let y = self.sidebar_pill_y.get_or_insert(target_rect.top());
                let diff = target_rect.top() - *y;
                if diff.abs() >= 0.4 {
                    *y += diff * (dt * 22.0).clamp(0.0, 1.0);
                    if (target_rect.top() - *y).abs() < 0.4 {
                        *y = target_rect.top();
                    } else {
                        tab_animating = true;
                    }
                } else {
                    *y = target_rect.top();
                }
            }
        }
        if let Some(start) = self.page_transition_start {
            if self.config.low_gpu_mode || start.elapsed() >= Duration::from_millis(185) {
                self.page_transition_start = None;
            } else {
                tab_animating = true;
            }
        }

        // Smoothly glide Live Performance consumption bars (CPU, RAM, GPU, VRAM)
        let perf_targets = [
            self.snapshot.cpu_usage_pct.clamp(0.0, 100.0),
            self.snapshot.ram_usage_pct.clamp(0.0, 100.0),
            self.snapshot.gpu_usage_pct.unwrap_or(0.0).clamp(0.0, 100.0),
            self.snapshot.vram_usage_pct().clamp(0.0, 100.0),
        ];
        let perf_animating = step_smooth_metrics(
            &mut self.perf_smooth,
            perf_targets,
            dt,
            self.config.low_gpu_mode,
        );

        (ram_animating, tab_animating || wake_animating || perf_animating)
    }

    /// Returns cubic ease-out progress `0.0..=1.0` for the current tab switch (`1.0` when settled).
    fn page_transition_ease(&self) -> f32 {
        if self.config.low_gpu_mode {
            return 1.0;
        }
        let Some(start) = self.page_transition_start else {
            return 1.0;
        };
        let t = (start.elapsed().as_secs_f32() / 0.18).clamp(0.0, 1.0);
        1.0 - (1.0 - t).powi(3)
    }

    pub fn detected_ram_count(&self) -> usize {
        self.snapshot.identity.ram_sticks.len().max(1)
    }

    fn has_visible_rgb_animation(&self) -> bool {
        let is_anim = |z: &crate::core::rgb::ZoneLightingConfig| {
            z.enabled
                && !matches!(
                    z.effect,
                    crate::core::rgb::RgbEffect::Off | crate::core::rgb::RgbEffect::Static
                )
        };
        let prof = self.config.active_profile();
        let mb_anim = is_anim(&prof.motherboard_rgb);
        let ram_anim = if prof.ram_sync_all {
            is_anim(&prof.ram_rgb)
        } else {
            prof.ram_sticks.iter().any(is_anim)
        };
        match self.page {
            NavPage::Dashboard => mb_anim || ram_anim,
            NavPage::LightingMotherboard => mb_anim,
            NavPage::LightingRam => ram_anim,
            _ => false,
        }
    }

    pub fn set_cooling_mode(&mut self, mode: crate::core::engine::CoolingMode) {
        self.config.active_profile_mut().cooling_mode = mode;
        if mode != crate::core::engine::CoolingMode::Custom {
            // Switching back to any automatic/steady preset hands all fans back to auto curves
            for ch in &mut self.config.fan_channels {
                ch.manual_override = false;
            }
        }
        self.mark_dirty();
        self.sync_hw_worker(true);
        if self.config.enable_fan_control && !self.snapshot.conflicts.fancontrol_running {
            if self.snapshot.emergency_cooling {
                self.notify(format!(
                    "{} selected — Thermal Guard (95°C+) is temporarily holding 100% to protect CPU.",
                    mode.label()
                ));
            } else if mode == crate::core::engine::CoolingMode::Custom {
                self.notify("Custom mode active — drag any fan slider on the Dashboard or open Curves >.");
            } else {
                self.notify(format!("Cooling set to {} — {}", mode.label(), mode.description()));
            }
        } else {
            self.notify(format!(
                "{} saved (Enable Auto Cooling to apply live to hardware).",
                mode.label()
            ));
        }
    }

    /// Sets a custom manual duty % for a fan dragged on the Dashboard in Custom mode
    /// (always enforcing the >=65% AIO liquid pump floor so the pump can never stall).
    pub fn set_custom_fan_duty(&mut self, fan_id: &str, label: &str, is_pump: bool, raw_pct: f32) {
        let clamped = clamp_custom_fan_percent(is_pump, raw_pct);
        if let Some(ch) = self.config.fan_channels.iter_mut().find(|c| c.id == fan_id) {
            ch.manual_override = true;
            ch.manual_percent = clamped;
        } else {
            let mut ch = crate::core::config::FanChannelConfig::default_for(fan_id, label);
            if is_pump {
                ch.min_percent = 65.0;
            }
            ch.manual_override = true;
            ch.manual_percent = clamped;
            self.config.fan_channels.push(ch);
        }
        self.mark_dirty();
        self.sync_hw_worker(true);
    }

    pub fn enable_live_fan_control_if_safe(&mut self) -> bool {
        if self.snapshot.conflicts.fancontrol_running {
            self.notify("FanControl.Service is still running. Stop it first before enabling Live Auto Cooling.");
            return false;
        }
        if !self.snapshot.is_elevated {
            self.notify("Run Total Control as Administrator so PawnIO can drive NCT6687D motherboard fans.");
            return false;
        }
        self.config.enable_fan_control = true;
        self.mark_dirty();
        self.sync_hw_worker(true);
        self.notify("Live Auto Cooling ENABLED — AIO Pump (safe >=65%), Radiator Fans & GPU Fans now track temperatures automatically!");
        true
    }

    pub fn enable_live_rgb_if_safe(&mut self) -> bool {
        if self.snapshot.conflicts.has_rgb_conflict() {
            self.notify("MSI Mystic Light / LightKeeperService is running. Stop it before enabling Live RGB control.");
            return false;
        }
        self.config.enable_rgb_control = true;
        self.mark_dirty();
        self.rgb.probe(self.pawnio_ref.as_deref());
        true
    }

    pub fn apply_ram_rgb_throttled(&mut self) {
        if self.last_rgb_apply.elapsed() >= Duration::from_millis(140) {
            self.last_rgb_apply = Instant::now();
            self.pending_ram_rgb_apply = false;
            self.apply_ram_rgb(false);
        } else {
            self.pending_ram_rgb_apply = true;
        }
    }

    pub fn apply_motherboard_rgb_throttled(&mut self) {
        if self.last_rgb_apply.elapsed() >= Duration::from_millis(140) {
            self.last_rgb_apply = Instant::now();
            self.pending_mb_rgb_apply = false;
            self.apply_motherboard_rgb(false);
        } else {
            self.pending_mb_rgb_apply = true;
        }
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn mark_dirty(&mut self) {
        self.config_dirty = true;
        self.sync_hw_worker(false);
        self.sync_sleep_rgb();
    }

    pub fn start_driver_scan(&mut self, check_online: bool) {
        if self.checking_drivers {
            return;
        }
        self.checking_drivers = true;
        let identity = self.snapshot.identity.clone();
        let (tx, rx) = mpsc::channel();
        self.driver_check_rx = Some(rx);
        thread::spawn(move || {
            let mut rep = driver_checker::scan_installed_drivers_for_identity(&identity);
            if check_online {
                driver_checker::check_all_online_updates(&mut rep);
            }
            let _ = tx.send(rep);
        });
    }

    pub fn start_driver_install(&mut self, item: DriverItem) {
        if self.installing_driver.is_some() {
            return;
        }
        let kind = item.kind;
        self.installing_driver = Some(kind);
        self.notify(format!(
            "Backing up current driver & downloading official {} update...",
            kind.label()
        ));
        let (tx, rx) = mpsc::channel();
        self.driver_install_rx = Some(rx);
        thread::spawn(move || {
            let res = driver_checker::install_driver_update(&item);
            let _ = tx.send((kind, res));
        });
    }

    pub fn start_app_update_check(&mut self) {
        if self.checking_app_update {
            return;
        }
        self.checking_app_update = true;
        let (tx, rx) = mpsc::channel();
        self.app_update_rx = Some(rx);
        thread::spawn(move || {
            let _ = tx.send(updater::check_for_updates());
        });
    }

    pub fn apply_motherboard_rgb(&mut self, save_to_flash: bool) {
        if !self.config.enable_rgb_control {
            self.notify("RGB takeover is OFF (Safe Monitor Mode). Enable RGB Control in Settings to write to hardware.");
            return;
        }
        if self.snapshot.conflicts.has_rgb_conflict() {
            self.notify("MSI Mystic Light / LightKeeperService is running. Stop it before writing RGB.");
            return;
        }
        let cfg = self.config.active_profile().motherboard_rgb.clone();
        match self.rgb.apply_motherboard(&cfg, self.selected_mb_header, save_to_flash) {
            Ok(()) => self.notify("Motherboard RGB updated!"),
            Err(e) => {
                crate::core::logger::warn("rgb", format!("Motherboard RGB apply failed: {e}"));
                self.notify(format!("Motherboard RGB: {e}"));
            }
        }
    }

    pub fn apply_ram_rgb(&mut self, save_to_dimm: bool) {
        if !self.config.enable_rgb_control {
            self.notify("RGB takeover is OFF (Safe Monitor Mode). Enable RGB Control in Settings to write to hardware.");
            return;
        }
        if self.snapshot.conflicts.has_rgb_conflict() {
            self.notify("MSI Mystic Light / LightKeeperService is running. Stop it before writing RAM RGB.");
            return;
        }
        let prof = self.config.active_profile().clone();
        match self.rgb.apply_ram(
            self.pawnio_ref.as_deref(),
            &prof.ram_rgb,
            &prof.ram_sticks,
            prof.ram_sync_all,
            save_to_dimm,
        ) {
            Ok(()) => self.notify(
                self.rgb
                    .status
                    .last_apply_message
                    .clone()
                    .unwrap_or_else(|| "RAM RGB updated!".into()),
            ),
            Err(e) => {
                crate::core::logger::warn("rgb", format!("RAM RGB apply failed: {e}"));
                self.notify(format!("RAM RGB: {e}"));
            }
        }
    }

    fn poll_background_tasks(&mut self) {
        if self.config.enable_rgb_control && self.last_rgb_apply.elapsed() >= Duration::from_millis(140) {
            if self.pending_ram_rgb_apply {
                self.pending_ram_rgb_apply = false;
                self.last_rgb_apply = Instant::now();
                self.apply_ram_rgb(false);
            } else if self.pending_mb_rgb_apply {
                self.pending_mb_rgb_apply = false;
                self.last_rgb_apply = Instant::now();
                self.apply_motherboard_rgb(false);
            }
        }
        if let Some(rx) = &self.driver_check_rx {
            if let Ok(mut rep) = rx.try_recv() {
                if rep.last_backup_dir.is_none() {
                    rep.last_backup_dir = self.driver_report.last_backup_dir.clone();
                }
                self.driver_report = rep;
                self.checking_drivers = false;
                self.driver_check_rx = None;
            }
        }
        if let Some(rx) = &self.driver_install_rx {
            if let Ok((_kind, res)) = rx.try_recv() {
                self.installing_driver = None;
                self.driver_install_rx = None;
                match res {
                    Ok(done) => {
                        if let Some(bak) = done.backup_dir {
                            self.driver_report.last_backup_dir = Some(bak);
                        }
                        self.notify(done.summary);
                        self.start_driver_scan(true);
                    }
                    Err(e) => {
                        crate::core::logger::error("drivers", format!("Driver update error: {e}"));
                        self.notify(format!("Driver update note: {e}"));
                    }
                }
            }
        }
        if let Some(rx) = &self.app_update_rx {
            if let Ok(res) = rx.try_recv() {
                if let Err(ref e) = res {
                    crate::core::logger::warn("updater", format!("Update check failed: {e}"));
                }
                self.app_update = Some(res);
                self.checking_app_update = false;
                self.app_update_rx = None;
            }
        }
        // Pull latest telemetry snapshot non-blockingly from the 1 Hz background hardware worker
        if let Ok(latest) = self.hw_latest_snapshot.try_lock() {
            if latest.timestamp != self.snapshot.timestamp {
                self.snapshot = latest.clone();
                self.sync_sleep_rgb();
            }
        }
        if self.config_dirty {
            if let Err(e) = self.config.save_default() {
                crate::core::logger::error("config", format!("Failed saving config: {e}"));
            }
            self.config_dirty = false;
        }
    }
}

impl eframe::App for TotalControlApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        // Guarantee dark navy clear color on every OpenGL frame (never flashes white!)
        theme::BG_DEEP.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let frame_t0 = Instant::now();
        self.handle_tray_commands(ctx);

        // Close button [X] hides Total Control to the System Tray so fans & Phone Monitor stay alive.
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_exit.load(Ordering::SeqCst)
            && self.config.minimize_to_tray
            && crate::core::tray::close_is_end_task()
        {
            // End task means end: quit (fans handed back in on_exit) instead of hiding in the tray
            crate::core::logger::info("ui", "End task -> quitting");
            self.allow_exit.store(true, Ordering::SeqCst);
        }
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_exit.load(Ordering::SeqCst)
            && self.config.minimize_to_tray
        {
            crate::core::logger::info("ui", "Close [X] clicked -> hiding window to System Tray");
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            self.hidden_to_tray = true;
            self.tray.set_hidden(true);
            let _ = self.config.save_default();
            self.config_dirty = false;
        }

        self.poll_background_tasks();

        if self.hidden_to_tray {
            self.was_window_sleeping = true;
            // Zero UI CPU & GPU while hidden in the System Tray — the 1 Hz background tc-hw-worker
            // handles fans, thermal guard, Phone Monitor, sleep resume, and tray tooltip independently.
            return;
        }

        let (minimized, focused, inner_size) = ctx.input(|i| {
            let vp = i.viewport();
            let sz = vp.inner_rect.map(|r| r.size());
            (vp.minimized.unwrap_or(false), vp.focused.unwrap_or(true), sz)
        });
        // Self-heal if Windows/DWM or a fullscreen game ever collapses our visible window to a tiny 0x0/16x38 stub
        if !minimized
            && !self.hidden_to_tray
            && self.last_window_repair.elapsed() >= Duration::from_millis(1500)
        {
            if let Some(sz) = inner_size {
                if sz.x < 600.0 || sz.y < 400.0 {
                    self.last_window_repair = Instant::now();
                    crate::core::logger::warn(
                        "ui",
                        format!(
                            "Detected collapsed visible window ({:.0}x{:.0}) -> restoring to 1320x840",
                            sz.x, sz.y
                        ),
                    );
                    ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(1320.0, 840.0)));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    self.tray.repair_collapsed_window_if_needed();
                }
            }
        }
        if minimized {
            self.was_window_sleeping = true;
        } else if self.was_window_sleeping {
            // Window was just restored from taskbar minimize or System Tray -> play crisp fan spin-up!
            self.was_window_sleeping = false;
            self.trigger_wake_animation();
        }
        // Animate fans whenever the window is open & visible (sleep ONLY when minimized, hidden to tray, or in Low-GPU mode)
        let animate_fans = !minimized
            && !self.hidden_to_tray
            && !self.config.low_gpu_mode
            && matches!(self.page, NavPage::Dashboard | NavPage::Cooling);
        let (ram_animating, tab_animating) = self.advance_animations(animate_fans);

        let any_fan_spinning = self.snapshot.fans.iter().any(|f| f.rpm > 0);
        let rgb_animating = self.has_visible_rgb_animation();
        let repaint_after = choose_repaint_interval(
            minimized,
            focused,
            self.page,
            any_fan_spinning,
            rgb_animating,
            ram_animating,
            tab_animating,
            self.config.low_gpu_mode,
            self.pending_ram_rgb_apply || self.pending_mb_rgb_apply,
            self.checking_drivers || self.checking_app_update || self.installing_driver.is_some(),
        );
        ctx.request_repaint_after(repaint_after);

        // Top navigation bar with owner's real logo + vector buttons
        egui::TopBottomPanel::top("tc_topbar")
            .exact_height(42.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::BG_TOPBAR)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER_SUBTLE))
                    .inner_margin(Margin::symmetric(16, 5)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (logo_rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
                    logo::paint_logo_image(ui.painter(), logo_rect, &self.textures.logo, false);
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Total Control")
                            .size(16.5)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(2.0);
                        if self.config.enable_fan_control {
                            logo::status_pill(ui, "Auto Cooling Active", theme::NEON_GREEN);
                        } else {
                            logo::status_pill(ui, "Safe Monitor Mode", theme::NEON_CYAN);
                        }

                        // Driver / system updates pill right next to Auto Cooling Active (clicks straight to Drivers & BIOS)
                        let updates_n = self.driver_report.updates_available_count();
                        if updates_n > 0 {
                            ui.add_space(8.0);
                            let upd_lbl = if updates_n == 1 {
                                "1 Driver Update".to_string()
                            } else {
                                format!("{updates_n} Updates Available")
                            };
                            if logo::status_pill_button(ui, &upd_lbl, theme::NEON_AMBER)
                                .on_hover_text("Click to review and install available updates in Drivers & BIOS")
                                .clicked()
                            {
                                self.page = NavPage::DriversAndBios;
                            }
                        }
                    });
                });
            });

        // Left sidebar with crisp vector icons + signature bottom-left neon aurora wave!
        egui::SidePanel::left("tc_sidebar")
            .exact_width(192.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(theme::BG_SIDEBAR)
                    .stroke(Stroke::new(1.0_f32, theme::BORDER_SUBTLE))
                    .inner_margin(Margin::symmetric(10, 14)),
            )
            .show(ctx, |ui| {
                let time = if self.config.low_gpu_mode { 0.0 } else { ui.input(|i| i.time) };
                logo::paint_sidebar_aurora(ui.painter(), ui.max_rect(), time);
                // Paint the smoothly gliding frosted-violet active pill behind sidebar items
                if let (Some(target_rect), Some(y)) = (self.sidebar_pill_rect, self.sidebar_pill_y) {
                    let glide_rect = egui::Rect::from_min_size(
                        egui::pos2(target_rect.left(), y),
                        target_rect.size(),
                    );
                    paint_active_sidebar_pill(ui.painter(), glide_rect);
                }
                self.render_sidebar(ui);
            });

        // Main content area with silky 180ms tab cross-fade + subtle upward settle
        let ease = self.page_transition_ease();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(theme::BG_DEEP)
                    .inner_margin(Margin::symmetric(14, 10)),
            )
            .show(ctx, |ui| {
                if let Some((ref msg, when)) = self.toast {
                    if when.elapsed() < Duration::from_secs(6) {
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(28, 22, 58))
                            .stroke(Stroke::new(1.0_f32, theme::NEON_PURPLE))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(12, 7))
                            .show(ui, |ui| {
                                ui.label(RichText::new(msg).color(theme::TEXT_PRIMARY).size(12.5));
                            });
                        ui.add_space(8.0);
                    }
                }

                let slide_offset = (1.0 - ease) * 9.0;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if slide_offset > 0.2 {
                        ui.add_space(slide_offset);
                    }
                    match self.page {
                        NavPage::Dashboard => dashboard::render_dashboard(self, ui),
                        NavPage::Cooling => views::render_cooling_page(self, ui),
                        NavPage::LightingMotherboard => views::render_lighting_page(self, ui, true),
                        NavPage::LightingRam => views::render_lighting_page(self, ui, false),
                        NavPage::Performance => views::render_performance_page(self, ui),
                        NavPage::Apps => apps_page::render_apps_page(self, ui),
                        NavPage::PhoneMonitor => views::render_phone_page(self, ui),
                        NavPage::DriversAndBios => views::render_drivers_page(self, ui),
                        NavPage::Profiles => views::render_profiles_page(self, ui),
                        NavPage::Settings => views::render_settings_page(self, ui),
                    }
                });

                // Subtle dissolving dark veil for buttery smooth tab cross-fade (0% GPU once settled)
                if ease < 0.995 {
                    let alpha = ((1.0 - ease) * 200.0).clamp(0.0, 200.0) as u8;
                    ui.painter().rect_filled(
                        ui.max_rect(),
                        CornerRadius::ZERO,
                        Color32::from_rgba_unmultiplied(
                            theme::BG_DEEP.r(),
                            theme::BG_DEEP.g(),
                            theme::BG_DEEP.b(),
                            alpha,
                        ),
                    );
                }
            });

        let frame_ms = frame_t0.elapsed().as_millis();
        if frame_ms >= 500 {
            crate::core::logger::warn(
                "ui",
                format!(
                    "Slow UI frame detected: {frame_ms} ms (page={:?}, minimized={minimized}, focused={focused})",
                    self.page
                ),
            );
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        crate::core::logger::info("app", "on_exit -> stopping background hardware worker & shutting down");
        self.hw_stop.store(true, Ordering::SeqCst);
        {
            let (ref lock, ref cvar) = *self.hw_wake;
            if let Ok(mut nudged) = lock.lock() {
                *nudged = true;
                cvar.notify_all();
            }
        }
        if let Some(h) = self.hw_thread.take() {
            let _ = h.join();
        }
        if self.config.cpu_cool {
            crate::core::cpu_speed::remove_limit();
        }
        if self.config.restore_fans_on_exit && self.config.enable_fan_control {
            if let Ok(mut hw) = self.hw_shared.lock() {
                hw.restore_fans_to_default();
            }
        }
        self.phone.stop();
        self.tray.shutdown();
        let _ = self.config.save_default();
        crate::core::usage::stop_network(crate::core::task_manager::NET_PAGE);
        crate::core::task_manager::close_existing();
    }
}

fn build_sleep_rgb_snapshot(
    config: &AppConfig,
    rgb: &RgbManager,
    snapshot: &HardwareSnapshot,
) -> SleepRgbSnapshot {
    let prof = config.active_profile();
    SleepRgbSnapshot {
        enable_rgb_control: config.enable_rgb_control,
        turn_off_rgb_on_sleep: config.turn_off_rgb_on_sleep,
        has_rgb_conflict: snapshot.conflicts.has_rgb_conflict(),
        motherboard_detected: rgb.status.motherboard_detected,
        motherboard_rgb: prof.motherboard_rgb.clone(),
        ram_modules: rgb.status.ram_modules_detected.clone(),
        ram_rgb: prof.ram_rgb.clone(),
        ram_sticks: prof.ram_sticks.clone(),
        ram_sync_all: prof.ram_sync_all,
    }
}

fn paint_active_sidebar_pill(painter: &egui::Painter, rect: egui::Rect) {
    painter.rect_filled(
        rect.expand(1.5),
        CornerRadius::same(11),
        Color32::from_rgba_unmultiplied(168, 85, 247, 26),
    );
    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(56, 28, 108));
    let top_sheen = egui::Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.center().y));
    painter.rect_filled(
        top_sheen,
        CornerRadius::same(10),
        Color32::from_rgba_unmultiplied(192, 132, 252, 22),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.1_f32, Color32::from_rgb(176, 108, 255)),
        egui::StrokeKind::Inside,
    );
}

impl TotalControlApp {
    fn nav_item(&mut self, ui: &mut egui::Ui, icon: IconKind, label: &str, page: NavPage, indent: f32) {
        let active = self.page == page;
        let desired = vec2(ui.available_width(), 36.0);
        let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
        if resp.clicked() {
            if self.page != page {
                self.page = page;
                if !self.config.low_gpu_mode {
                    self.page_transition_start = Some(Instant::now());
                    self.last_rendered_page = page;
                    ui.ctx().request_repaint();
                }
            }
            self.sidebar_pill_rect = Some(rect);
        }
        let painter = ui.painter();
        if active {
            if self.sidebar_pill_rect.is_none() {
                self.sidebar_pill_y = Some(rect.top());
                paint_active_sidebar_pill(painter, rect);
            }
            self.sidebar_pill_rect = Some(rect);
        } else if resp.hovered() {
            painter.rect_filled(
                rect,
                CornerRadius::same(10),
                Color32::from_rgba_unmultiplied(168, 85, 247, 18),
            );
        }

        let icon_size = if indent > 0.0 { 20.0 } else { 22.0 };
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 20.0 + indent, rect.center().y),
            vec2(icon_size, icon_size),
        );
        if let Some(tex) = self.textures.sidebar_icon(icon) {
            let tint = if active || resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgba_unmultiplied(230, 232, 246, 228)
            };
            painter.image(
                tex.id(),
                icon_rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                tint,
            );
        } else {
            let icon_col = if active {
                Color32::from_rgb(167, 139, 250)
            } else {
                theme::TEXT_SECONDARY
            };
            paint_icon(painter, icon_rect, icon, icon_col);
        }

        painter.text(
            egui::pos2(rect.left() + 39.0 + indent, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.0),
            if active { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
        );

        // Subtle amber count badge on Drivers & BIOS when official updates are available
        if page == NavPage::DriversAndBios {
            let n = self.driver_report.updates_available_count();
            if n > 0 {
                let badge = egui::Rect::from_center_size(
                    egui::pos2(rect.right() - 18.0, rect.center().y),
                    vec2(20.0, 17.0),
                );
                painter.rect_filled(
                    badge,
                    CornerRadius::same(8),
                    Color32::from_rgba_unmultiplied(245, 158, 11, 44),
                );
                painter.rect_stroke(
                    badge,
                    CornerRadius::same(8),
                    Stroke::new(1.0_f32, theme::NEON_AMBER),
                    egui::StrokeKind::Inside,
                );
                painter.text(
                    badge.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("{n}"),
                    egui::FontId::proportional(10.5),
                    theme::NEON_AMBER,
                );
            }
        }
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        self.nav_item(ui, IconKind::Home, "Dashboard", NavPage::Dashboard, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, IconKind::Fan, "Cooling (Fans)", NavPage::Cooling, 0.0);
        ui.add_space(4.0);

        // Lighting collapsible header with painted bulb + chevron icons
        let lighting_active = matches!(self.page, NavPage::LightingMotherboard | NavPage::LightingRam);
        let (hdr_rect, hdr_resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), egui::Sense::click());
        if hdr_resp.clicked() {
            self.lighting_expanded = !self.lighting_expanded;
        }
        let painter = ui.painter();
        if hdr_resp.hovered() {
            painter.rect_filled(
                hdr_rect,
                CornerRadius::same(10),
                Color32::from_rgba_unmultiplied(168, 85, 247, 22),
            );
        }
        let hdr_col = if lighting_active { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY };
        let light_rect = egui::Rect::from_center_size(
            egui::pos2(hdr_rect.left() + 20.0, hdr_rect.center().y),
            vec2(22.0, 22.0),
        );
        painter.image(
            self.textures.nav_lighting.id(),
            light_rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            if lighting_active || hdr_resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgba_unmultiplied(230, 232, 246, 228)
            },
        );
        painter.text(
            egui::pos2(hdr_rect.left() + 39.0, hdr_rect.center().y),
            egui::Align2::LEFT_CENTER,
            "Lighting",
            egui::FontId::proportional(13.0),
            hdr_col,
        );
        paint_icon(
            painter,
            egui::Rect::from_center_size(egui::pos2(hdr_rect.right() - 16.0, hdr_rect.center().y), vec2(13.0, 13.0)),
            if self.lighting_expanded { IconKind::ChevronDown } else { IconKind::ChevronRight },
            theme::TEXT_MUTED,
        );

        if self.lighting_expanded {
            self.nav_item(ui, IconKind::Motherboard, "Motherboard", NavPage::LightingMotherboard, 14.0);
            self.nav_item(ui, IconKind::Ram, "RAM (DDR5)", NavPage::LightingRam, 14.0);
        } else if lighting_active {
            self.sidebar_pill_rect = Some(hdr_rect);
        }
        ui.add_space(4.0);
        self.nav_item(ui, IconKind::Chart, "Performance", NavPage::Performance, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, IconKind::Apps, "Apps", NavPage::Apps, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, IconKind::Phone, "Phone Monitor", NavPage::PhoneMonitor, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, IconKind::Shield, "Drivers & BIOS", NavPage::DriversAndBios, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, IconKind::Profiles, "Profiles", NavPage::Profiles, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, IconKind::Settings, "Settings", NavPage::Settings, 0.0);

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.label(
                RichText::new(format!("v{} · Pure Rust", crate::core::updater::CURRENT_VERSION))
                    .size(11.0)
                    .color(theme::TEXT_MUTED),
            );
            let footer_hw = if self.snapshot.pawnio_available {
                format!("{} · PawnIO", self.snapshot.identity.short_board_label())
            } else {
                self.snapshot.identity.short_board_label()
            };
            ui.label(
                RichText::new(footer_hw)
                    .size(11.0)
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(8.0);
            let shown = crate::core::cpu_speed::Status {
                cool: self.config.cpu_cool,
                full_in_games: self.config.cpu_full_in_games,
                game: crate::core::cpu_speed::status().game,
            };
            if let Some((cool, full_in_games)) = cpu_speed_switch(ui, shown, !self.config.low_gpu_mode) {
                (self.config.cpu_cool, self.config.cpu_full_in_games) = (cool, full_in_games);
                self.mark_dirty();
            }
        });
    }
}

/// Clamps a custom Dashboard fan slider value safely (AIO pump is floored at 65% so it never stalls).
/// Paints the switch at any moment of its way: `t` runs from 0 (Cool) to 1 (Full speed).
/// `hover`: how strongly the pointer lights up each side, 0 to 1.
fn paint_speed_switch(p: &egui::Painter, track: egui::Rect, t: f32, hover: [f32; 2]) {
    use egui::{Align2, FontId, Rect, Shape, StrokeKind, pos2};
    let color = theme::lerp_color(theme::NEON_CYAN, theme::NEON_PURPLE, t);
    // Strongest halfway, gone at both ends
    let moving = (t * std::f32::consts::PI).sin().max(0.0);
    p.rect(track, CornerRadius::same(9), theme::CARD_BG, Stroke::new(1.0_f32, theme::BORDER_SUBTLE), StrokeKind::Inside);

    let half = track.width() / 2.0;
    let stretch = 9.0 * moving;
    let left = track.left() + half * t;
    let pill = Rect::from_min_max(pos2(left, track.top()), pos2(left + half, track.bottom())).shrink(3.0);
    let pill = pill.expand2(vec2(stretch, 0.0)).intersect(track.shrink(3.0));
    for (grow, strength) in [(5.0, 0.05), (3.0, 0.09), (1.5, 0.14)] {
        let glow = color.gamma_multiply(strength * (1.0 + 2.2 * moving));
        p.rect_filled(pill.expand(grow), CornerRadius::same(7 + grow as u8), glow);
    }
    let fill = theme::lerp_color(theme::CARD_BG, color, 0.26 + 0.2 * moving);
    p.rect(pill, CornerRadius::same(7), fill, Stroke::new(1.2_f32, color), StrokeKind::Inside);

    // Speed lines that trail inside the pill on its way
    if moving > 0.02 {
        let inside = p.with_clip_rect(pill.shrink(2.0));
        for (i, y) in [0.28, 0.5, 0.72].into_iter().enumerate() {
            let y = pill.top() + pill.height() * y;
            let x = pill.left() + pill.width() * (0.12 + 0.2 * i as f32 + 0.45 * t);
            let line = [pos2(x - 16.0 * moving, y), pos2(x + 6.0, y)];
            inside.add(Shape::line_segment(line, Stroke::new(1.3_f32, Color32::WHITE.gamma_multiply(0.28 * moving))));
        }
    }
    for (i, (label, chosen)) in [("Cool", 1.0 - t), ("Full speed", t)].into_iter().enumerate() {
        let at = pos2(track.left() + half * (i as f32 + 0.5), track.center().y);
        let text = theme::lerp_color(theme::TEXT_SECONDARY, theme::TEXT_PRIMARY, chosen.max(hover[i]));
        p.text(at, Align2::CENTER_CENTER, label, FontId::proportional(12.5), text);
    }
}

/// Cool or Full speed, always in view at the bottom of the sidebar. Returns the new choice.
/// `animate`: false in Lite Mode, where the switch jumps as before.
fn cpu_speed_switch(ui: &mut egui::Ui, now: crate::core::cpu_speed::Status, animate: bool) -> Option<(bool, bool)> {
    use egui::{Align2, FontId, Sense, pos2};
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 94.0), Sense::hover());
    let p = ui.painter().clone();
    let font = FontId::proportional;
    p.text(pos2(rect.left(), rect.top() + 8.0), Align2::LEFT_CENTER, "Processor speed", font(12.5), theme::TEXT_PRIMARY);

    let mut choice = None;
    let track = egui::Rect::from_min_size(pos2(rect.left(), rect.top() + 21.0), vec2(rect.width(), 32.0));
    let half = vec2(track.width() / 2.0, track.height());
    let seconds = |s: f32| if animate { s } else { 0.0 };
    let mut hover = [0.0; 2];
    let sides = [
        (true, "Top speed 4.5 GHz: much less heat and fan noise. For everyday use."),
        (false, "No limit: fastest, but hotter and louder."),
    ];
    for (i, (cool, help)) in sides.into_iter().enumerate() {
        let at = egui::Rect::from_min_size(track.min + vec2(half.x * i as f32, 0.0), half);
        let resp = ui.interact(at, ui.id().with(("cpu_speed", i)), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        hover[i] = ui.ctx().animate_bool_with_time(resp.id.with("hover"), resp.hovered(), seconds(0.12));
        if resp.clicked() && now.cool != cool {
            choice = Some((cool, now.full_in_games));
        }
        resp.on_hover_text(help);
    }
    let goal = if now.cool { 0.0 } else { 1.0 };
    let t = ui.ctx().animate_value_with_time(ui.id().with("cpu_speed_pill"), goal, seconds(0.34));
    // Starts and stops softly
    let t = t * t * (3.0 - 2.0 * t);
    paint_speed_switch(&p, track, t, hover);

    let row = egui::Rect::from_min_max(pos2(rect.left(), track.bottom() + 7.0), rect.max);
    if !now.cool {
        let color = theme::TEXT_MUTED.gamma_multiply(t);
        p.text(pos2(row.left(), row.top() + 10.0), Align2::LEFT_CENTER, "No limit", font(11.5), color);
        return choice;
    }
    let mut line = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::top_down(egui::Align::LEFT)));
    line.multiply_opacity(1.0 - t);
    line.spacing_mut().item_spacing.y = 1.0;
    let mut games = now.full_in_games;
    let text = RichText::new("Full speed in games").size(11.5).color(theme::TEXT_SECONDARY);
    if line.checkbox(&mut games, text).on_hover_text("Unlocks by itself while a game is in front (GameVault, Steam, and Windows games).").changed() {
        choice = Some((now.cool, games));
    }
    let game = line.ctx().animate_bool_with_time(line.id().with("game"), now.game, seconds(0.4));
    if game > 0.0 {
        line.multiply_opacity(game);
        line.label(RichText::new("Game on: full speed now").size(11.0).color(theme::NEON_GREEN));
    }
    choice
}

pub(crate) fn clamp_custom_fan_percent(is_pump: bool, raw_pct: f32) -> f32 {
    let min_p = if is_pump { 65.0 } else { 0.0 };
    raw_pct.clamp(min_p, 100.0).round()
}

/// Smoothly eases displayed `[CPU, RAM, GPU, VRAM]` percentages toward live targets so consumption
/// bars glide smoothly (snaps immediately in Low-GPU Lite Mode so idle GPU stays at 0%).
pub(crate) fn step_smooth_metrics(
    current: &mut [f32; 4],
    targets: [f32; 4],
    dt: f32,
    low_gpu_mode: bool,
) -> bool {
    if low_gpu_mode {
        *current = targets;
        return false;
    }
    let alpha = (dt * 7.5).clamp(0.0, 1.0);
    let mut moving = false;
    for (cur, tgt) in current.iter_mut().zip(targets.iter()) {
        let diff = *tgt - *cur;
        if diff.abs() < 0.2 {
            *cur = *tgt;
        } else {
            *cur += diff * alpha;
            if (*tgt - *cur).abs() < 0.2 {
                *cur = *tgt;
            } else {
                moving = true;
            }
        }
    }
    moving
}

/// Adaptive UI repaint cadence so minimized/hidden states (and Low-GPU Lite Mode)
/// cost near-zero GPU & CPU while visible animated pages stay smooth even before clicking inside.
#[allow(clippy::too_many_arguments)]
pub(crate) fn choose_repaint_interval(
    minimized: bool,
    _focused: bool,
    page: NavPage,
    any_fan_spinning: bool,
    rgb_animating: bool,
    ram_animating: bool,
    tab_animating: bool,
    low_gpu_mode: bool,
    pending_rgb: bool,
    checking_background: bool,
) -> Duration {
    if pending_rgb {
        return Duration::from_millis(140);
    }
    if minimized {
        return Duration::from_secs(1);
    }
    if low_gpu_mode {
        // Laptop / Low-GPU Lite Mode: strictly 1 Hz even while visible (except fast background task poll)
        return if checking_background {
            Duration::from_millis(250)
        } else {
            Duration::from_secs(1)
        };
    }
    if tab_animating || ram_animating {
        return Duration::from_millis(16);
    }
    if (matches!(page, NavPage::Dashboard | NavPage::Cooling) && any_fan_spinning)
        || (matches!(
            page,
            NavPage::Dashboard | NavPage::LightingMotherboard | NavPage::LightingRam
        ) && rgb_animating)
    {
        return Duration::from_millis(33);
    }
    if checking_background {
        return Duration::from_millis(150);
    }
    Duration::from_secs(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adaptive_repaint_drops_to_1hz_when_idle_or_minimized() {
        assert_eq!(
            choose_repaint_interval(true, false, NavPage::Dashboard, true, true, false, false, false, false, false),
            Duration::from_secs(1)
        );
        assert_eq!(
            choose_repaint_interval(true, true, NavPage::Cooling, true, true, true, true, false, false, false),
            Duration::from_secs(1)
        );
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::Settings, true, true, false, false, false, false, false),
            Duration::from_secs(1)
        );
        // Low-GPU / Lite Mode stays locked at 1 Hz even when visible on Dashboard or Lighting!
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::Dashboard, true, true, true, true, true, false, false),
            Duration::from_secs(1)
        );
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::LightingMotherboard, false, true, false, false, true, false, false),
            Duration::from_secs(1)
        );
        // Static/Off lighting page without animations drops cleanly to 1 Hz
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::LightingMotherboard, false, false, false, false, false, false, false),
            Duration::from_secs(1)
        );
    }

    #[test]
    fn adaptive_repaint_stays_smooth_when_visible_on_animated_views() {
        // Visible Dashboard/Cooling/Lighting animates smoothly both when focused AND visible unfocused
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::Dashboard, true, false, false, false, false, false, false),
            Duration::from_millis(33)
        );
        assert_eq!(
            choose_repaint_interval(false, false, NavPage::Dashboard, false, true, false, false, false, false, false),
            Duration::from_millis(33)
        );
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::LightingMotherboard, false, true, false, false, false, false, false),
            Duration::from_millis(33)
        );
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::LightingRam, false, true, false, false, false, false, false),
            Duration::from_millis(33)
        );
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::Cooling, true, false, false, false, false, false, false),
            Duration::from_millis(33)
        );
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::LightingRam, false, false, true, false, false, false, false),
            Duration::from_millis(16)
        );
        assert_eq!(
            choose_repaint_interval(false, true, NavPage::Settings, false, false, false, true, false, false, false),
            Duration::from_millis(16)
        );
        assert_eq!(
            choose_repaint_interval(false, false, NavPage::LightingRam, false, false, false, false, false, true, false),
            Duration::from_millis(140)
        );
    }

    #[test]
    fn custom_fan_clamp_protects_aio_pump() {
        assert_eq!(clamp_custom_fan_percent(true, 10.0), 65.0);
        assert_eq!(clamp_custom_fan_percent(true, 82.4), 82.0);
        assert_eq!(clamp_custom_fan_percent(true, 120.0), 100.0);
        assert_eq!(clamp_custom_fan_percent(false, 0.0), 0.0);
        assert_eq!(clamp_custom_fan_percent(false, 45.6), 46.0);
    }

    #[test]
    fn smooth_metrics_glides_and_snaps_in_lite_mode() {
        let mut cur = [10.0, 20.0, 30.0, 40.0];
        let tgt = [50.0, 60.0, 70.0, 80.0];
        assert!(step_smooth_metrics(&mut cur, tgt, 0.033, false));
        assert!(cur[0] > 10.0 && cur[0] < 50.0);
        // Low-GPU Lite mode snaps immediately without requesting extra frames
        assert!(!step_smooth_metrics(&mut cur, tgt, 0.033, true));
        assert_eq!(cur, tgt);
    }

    /// Picture of the switch in its three states: `TC_SHOTS=<folder> cargo test switch_picture -- --ignored`
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn switch_picture() {
        use crate::core::cpu_speed::Status;
        let file = std::path::PathBuf::from(std::env::var("TC_SHOTS").unwrap()).join("switch.png");
        let ctx = egui::Context::default();
        theme::apply_theme(&ctx);
        let mut textures = Default::default();
        snapshot::save(&ctx, &mut textures, &file, vec2(192.0, 340.0), 3.0, None, |ctx| {
            let frame = egui::Frame::NONE.fill(theme::BG_SIDEBAR).inner_margin(Margin::symmetric(10, 10));
            egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
                for (i, (cool, game)) in [(true, false), (true, true), (false, false)].into_iter().enumerate() {
                    ui.push_id(i, |ui| cpu_speed_switch(ui, Status { cool, full_in_games: true, game }, true));
                    ui.add_space(14.0);
                }
            });
        });
        // The glide, frame by frame
        let file = file.with_file_name("glide.png");
        snapshot::save(&ctx, &mut textures, &file, vec2(192.0, 350.0), 3.0, None, |ctx| {
            egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme::BG_SIDEBAR)).show(ctx, |ui| {
                for i in 0..8 {
                    let track = egui::Rect::from_min_size(egui::pos2(10.0, 8.0 + 42.0 * i as f32), vec2(172.0, 32.0));
                    paint_speed_switch(ui.painter(), track, i as f32 / 7.0, [0.0; 2]);
                }
            });
        });
    }
}
