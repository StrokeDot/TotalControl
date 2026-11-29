pub mod charts;
pub mod dashboard;
pub mod logo;
pub mod theme;
pub mod views;

use crate::core::config::AppConfig;
use crate::core::driver_checker::{self, DriverAuditReport};
use crate::core::hardware::{HardwareManager, HardwareSnapshot};
use crate::core::phone_server::PhoneServer;
use crate::core::rgb::RgbManager;
use crate::core::updater::{self, UpdateInfo};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavPage {
    Dashboard,
    Cooling,
    LightingMotherboard,
    LightingRam,
    Performance,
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
    pub hw: HardwareManager,
    pub rgb: RgbManager,
    pub phone: PhoneServer,
    pub snapshot: HardwareSnapshot,
    pub page: NavPage,
    pub lighting_expanded: bool,
    pub selected_mb_header: crate::core::rgb::msi_hid::MsiHeaderTarget,
    pub chart_window: ChartWindow,
    pub driver_report: DriverAuditReport,
    pub driver_check_rx: Option<Receiver<DriverAuditReport>>,
    pub checking_drivers: bool,
    pub app_update: Option<Result<UpdateInfo, String>>,
    pub app_update_rx: Option<Receiver<Result<UpdateInfo, String>>>,
    pub checking_app_update: bool,
    pub toast: Option<(String, Instant)>,
    pub new_profile_name: String,
    last_poll: Instant,
    config_dirty: bool,
}

impl TotalControlApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply_theme(&cc.egui_ctx);

        let config = AppConfig::load_default();
        let mut hw = HardwareManager::new();
        let rgb = RgbManager::new(hw.pawnio());
        let mut phone = PhoneServer::new(config.phone_port);
        if config.phone_server_enabled {
            if let Err(e) = phone.start() {
                phone.last_error = Some(e);
            }
        }

        let snapshot = hw.poll_and_apply(&config);
        let id = &snapshot.identity;
        let driver_report = DriverAuditReport {
            board_model: id.motherboard_model.clone(),
            bios_version: id.bios_version.clone(),
            bios_date: id.bios_date.clone(),
            items: Vec::new(),
            online_check_note: "Scanning installed motherboard & GPU drivers in background…".into(),
            last_backup_dir: None,
        };

        let mut app = Self {
            config,
            hw,
            rgb,
            phone,
            snapshot,
            page: NavPage::Dashboard,
            lighting_expanded: true,
            selected_mb_header: crate::core::rgb::msi_hid::MsiHeaderTarget::AllHeaders,
            chart_window: ChartWindow::OneMin,
            driver_report,
            driver_check_rx: None,
            checking_drivers: false,
            app_update: None,
            app_update_rx: None,
            checking_app_update: false,
            toast: None,
            new_profile_name: String::new(),
            last_poll: Instant::now(),
            config_dirty: false,
        };

        // Kick off non-blocking local driver inventory scan right away
        app.start_driver_scan(false);
        app
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.toast = Some((msg.into(), Instant::now()));
    }

    pub fn mark_dirty(&mut self) {
        self.config_dirty = true;
    }

    pub fn start_driver_scan(&mut self, check_online: bool) {
        if self.checking_drivers {
            return;
        }
        self.checking_drivers = true;
        let board = self.snapshot.identity.motherboard_model.clone();
        let bios = self.snapshot.identity.bios_version.clone();
        let bios_date = self.snapshot.identity.bios_date.clone();
        let (tx, rx) = mpsc::channel();
        self.driver_check_rx = Some(rx);
        thread::spawn(move || {
            let mut rep = driver_checker::scan_installed_drivers(&board, &bios, &bios_date);
            if check_online {
                driver_checker::check_msi_online_catalog(&mut rep);
            }
            let _ = tx.send(rep);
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
            self.notify("RGB takeover is OFF (safe mode). Enable RGB Control in Settings to write to hardware.");
            return;
        }
        if self.snapshot.conflicts.has_rgb_conflict() {
            self.notify("Warning: MSI Mystic Light / LightKeeperService is running. Stop it before writing RGB.");
            return;
        }
        let cfg = self.config.active_profile().motherboard_rgb.clone();
        match self.rgb.apply_motherboard(&cfg, self.selected_mb_header, save_to_flash) {
            Ok(()) => self.notify("Motherboard RGB updated!"),
            Err(e) => self.notify(format!("Motherboard RGB: {e}")),
        }
    }

    pub fn apply_ram_rgb(&mut self, save_to_dimm: bool) {
        if !self.config.enable_rgb_control {
            self.notify("RGB takeover is OFF (safe mode). Enable RGB Control in Settings to write to hardware.");
            return;
        }
        if self.snapshot.conflicts.has_rgb_conflict() {
            self.notify("Warning: MSI Mystic Light / LightKeeperService is running. Stop it before writing RAM RGB.");
            return;
        }
        let cfg = self.config.active_profile().ram_rgb.clone();
        match self.rgb.apply_ram(self.hw.pawnio(), &cfg, save_to_dimm) {
            Ok(()) => self.notify("G.Skill DDR5 RAM RGB updated!"),
            Err(e) => self.notify(format!("RAM RGB: {e}")),
        }
    }

    fn poll_background_tasks(&mut self) {
        if let Some(rx) = &self.driver_check_rx {
            if let Ok(rep) = rx.try_recv() {
                self.driver_report = rep;
                self.checking_drivers = false;
                self.driver_check_rx = None;
            }
        }
        if let Some(rx) = &self.app_update_rx {
            if let Ok(res) = rx.try_recv() {
                self.app_update = Some(res);
                self.checking_app_update = false;
                self.app_update_rx = None;
            }
        }
        if self.last_poll.elapsed() >= Duration::from_secs(1) {
            self.last_poll = Instant::now();
            self.snapshot = self.hw.poll_and_apply(&self.config);
            let prof = self.config.active_profile();
            self.phone.update_state(
                self.snapshot.clone(),
                prof.name.clone(),
                prof.cooling_mode.label().to_string(),
                prof.motherboard_rgb.clone(),
                prof.ram_rgb.clone(),
            );
            if self.config_dirty {
                let _ = self.config.save_default();
                self.config_dirty = false;
            }
        }
    }
}

impl eframe::App for TotalControlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_background_tasks();
        ctx.request_repaint_after(Duration::from_millis(120));

        // Top navigation bar matching the mockup
        egui::TopBottomPanel::top("tc_topbar")
            .exact_height(46.0)
            .frame(
                egui::Frame::NONE
                    .fill(theme::BG_TOPBAR)
                    .stroke(egui::Stroke::new(1.0_f32, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(16, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let (logo_rect, _) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::hover());
                    logo::paint_tc_logo(ui.painter(), logo_rect);
                    ui.label(
                        egui::RichText::new("Total Control")
                            .size(17.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(16.0);

                    for (label, target) in [
                        ("PC Control", NavPage::Dashboard),
                        ("Lighting", NavPage::LightingMotherboard),
                        ("Cooling", NavPage::Cooling),
                        ("Monitoring", NavPage::Performance),
                        ("Mobile", NavPage::PhoneMonitor),
                        ("Drivers & BIOS", NavPage::DriversAndBios),
                    ] {
                        let active = self.page == target;
                        let col = if active { theme::NEON_CYAN } else { theme::TEXT_SECONDARY };
                        if ui
                            .add(egui::Button::new(egui::RichText::new(label).size(12.5).color(col)).frame(false))
                            .clicked()
                        {
                            self.page = target;
                        }
                        ui.label(egui::RichText::new("·").color(theme::TEXT_MUTED));
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("⚙ Settings").clicked() {
                            self.page = NavPage::Settings;
                        }
                        let conflict_count = self.snapshot.conflicts.summary().len();
                        let alert_count = self.snapshot.active_alerts.len() + conflict_count;
                        let bell_text = if alert_count > 0 {
                            format!("🔔 {alert_count}")
                        } else {
                            "🔔".into()
                        };
                        let bell_col = if alert_count > 0 { theme::NEON_AMBER } else { theme::TEXT_SECONDARY };
                        if ui
                            .button(egui::RichText::new(bell_text).color(bell_col))
                            .on_hover_text("View alerts & service status")
                            .clicked()
                        {
                            self.page = NavPage::Settings;
                        }
                        if self.config.enable_fan_control {
                            logo::status_pill(ui, "Auto Cooling Active", theme::NEON_GREEN);
                        } else {
                            logo::status_pill(ui, "Safe Monitor Mode", theme::NEON_CYAN);
                        }
                    });
                });
            });

        // Left sidebar matching the mockup
        egui::SidePanel::left("tc_sidebar")
            .exact_width(188.0)
            .resizable(false)
            .frame(
                egui::Frame::NONE
                    .fill(theme::BG_SIDEBAR)
                    .stroke(egui::Stroke::new(1.0_f32, theme::BORDER_SUBTLE))
                    .inner_margin(egui::Margin::symmetric(10, 14)),
            )
            .show(ctx, |ui| {
                self.render_sidebar(ui);
            });

        // Main content area
        egui::CentralPanel::default()
            .frame(
                egui::Frame::NONE
                    .fill(theme::BG_DEEP)
                    .inner_margin(egui::Margin::same(16)),
            )
            .show(ctx, |ui| {
                // Toast notification if recent
                if let Some((ref msg, when)) = self.toast {
                    if when.elapsed() < Duration::from_secs(6) {
                        egui::Frame::NONE
                            .fill(Color32::from_rgb(28, 22, 58))
                            .stroke(egui::Stroke::new(1.0_f32, theme::NEON_PURPLE))
                            .corner_radius(egui::CornerRadius::same(10))
                            .inner_margin(egui::Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.label(egui::RichText::new(msg).color(theme::TEXT_PRIMARY).size(12.5));
                            });
                        ui.add_space(8.0);
                    }
                }

                egui::ScrollArea::vertical().show(ui, |ui| match self.page {
                    NavPage::Dashboard => dashboard::render_dashboard(self, ui),
                    NavPage::Cooling => views::render_cooling_page(self, ui),
                    NavPage::LightingMotherboard => views::render_lighting_page(self, ui, true),
                    NavPage::LightingRam => views::render_lighting_page(self, ui, false),
                    NavPage::Performance => views::render_performance_page(self, ui),
                    NavPage::PhoneMonitor => views::render_phone_page(self, ui),
                    NavPage::DriversAndBios => views::render_drivers_page(self, ui),
                    NavPage::Profiles => views::render_profiles_page(self, ui),
                    NavPage::Settings => views::render_settings_page(self, ui),
                });
            });
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if self.config.restore_fans_on_exit && self.config.enable_fan_control {
            self.hw.restore_fans_to_default();
        }
        self.phone.stop();
        let _ = self.config.save_default();
    }
}

impl TotalControlApp {
    fn nav_item(&mut self, ui: &mut egui::Ui, label: &str, page: NavPage, indent: f32) {
        let active = self.page == page;
        let desired = egui::vec2(ui.available_width(), 34.0);
        let (rect, resp) = ui.allocate_exact_size(desired, egui::Sense::click());
        if resp.clicked() {
            self.page = page;
        }
        let painter = ui.painter();
        if active {
            painter.rect_filled(rect, egui::CornerRadius::same(10), theme::NAV_ACTIVE_BG);
            painter.rect_stroke(
                rect,
                egui::CornerRadius::same(10),
                egui::Stroke::new(1.0_f32, theme::NEON_PURPLE),
                egui::StrokeKind::Inside,
            );
        } else if resp.hovered() {
            painter.rect_filled(
                rect,
                egui::CornerRadius::same(10),
                Color32::from_rgba_unmultiplied(168, 85, 247, 25),
            );
        }
        painter.text(
            egui::pos2(rect.left() + 12.0 + indent, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.0),
            if active { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY },
        );
    }

    fn render_sidebar(&mut self, ui: &mut egui::Ui) {
        self.nav_item(ui, "⌂  Dashboard", NavPage::Dashboard, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, "❋  Cooling (Fans)", NavPage::Cooling, 0.0);
        ui.add_space(4.0);

        let lighting_active = matches!(self.page, NavPage::LightingMotherboard | NavPage::LightingRam);
        let arrow = if self.lighting_expanded { "▾" } else { "▸" };
        if ui
            .add(
                egui::Button::new(
                    egui::RichText::new(format!("☀  Lighting   {arrow}"))
                        .size(13.0)
                        .color(if lighting_active { theme::TEXT_PRIMARY } else { theme::TEXT_SECONDARY }),
                )
                .frame(false),
            )
            .clicked()
        {
            self.lighting_expanded = !self.lighting_expanded;
        }
        if self.lighting_expanded {
            self.nav_item(ui, "▣  Motherboard", NavPage::LightingMotherboard, 14.0);
            self.nav_item(ui, "▤  RAM (DDR5)", NavPage::LightingRam, 14.0);
        }
        ui.add_space(4.0);
        self.nav_item(ui, "▤  Performance", NavPage::Performance, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, "📱  Phone Monitor", NavPage::PhoneMonitor, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, "🛡  Drivers & BIOS", NavPage::DriversAndBios, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, "◈  Profiles", NavPage::Profiles, 0.0);
        ui.add_space(4.0);
        self.nav_item(ui, "⚙  Settings", NavPage::Settings, 0.0);

        ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
            ui.label(
                egui::RichText::new(format!("v{} · Pure Rust", crate::core::updater::CURRENT_VERSION))
                    .size(11.0)
                    .color(theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new("MS-7D99 · PawnIO")
                    .size(11.0)
                    .color(theme::TEXT_MUTED),
            );
        });
    }
}

use egui::Color32;
