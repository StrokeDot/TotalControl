//! Dedicated pages for Cooling (Fans), Lighting (Motherboard & Per-Stick DDR5 RAM),
//! Performance, Phone Monitor (PC Pulse), Safe Motherboard Drivers & BIOS, Profiles, and Settings/Updater.

use crate::core::config::{FanChannelConfig, Profile};
use crate::core::driver_checker::{self, MSI_SUPPORT_URL, UpdateKind, UpdateStatus};
use crate::core::engine::{CoolingMode, preset_cpu_curve, preset_gpu_curve};
use crate::core::rgb::RgbEffect;
use crate::core::updater::CURRENT_VERSION;
use crate::ui::charts::{paint_fan_curve_graph, paint_performance_chart, paint_qr_code};
use crate::ui::logo::{
    format_rpm, interactive_ram_preview, neon_color_picker_row, neon_slider, neon_toggle,
    paint_fan_duty_bar, paint_motherboard_preview, paint_studio_fan, status_pill,
};
use crate::ui::theme::{
    BORDER_SUBTLE, CARD_BG_ALT, NEON_AMBER, NEON_BLUE, NEON_CYAN, NEON_GREEN, NEON_PURPLE,
    NEON_RED, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, card_frame,
};
use crate::ui::{ChartWindow, TotalControlApp};
use egui::{Color32, CornerRadius, RichText, Stroke, Ui, vec2};

pub fn render_cooling_page(app: &mut TotalControlApp, ui: &mut Ui) {
    ui.label(RichText::new("Cooling & Smart Auto Fans").size(22.0).strong());
    ui.label(
        RichText::new("Fans automatically ramp up as temperatures rise and spin down quietly as temperatures fall — zero manual setup required.")
            .size(12.5)
            .color(TEXT_SECONDARY),
    );
    ui.add_space(10.0);

    // Mode presets
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Auto Cooling Preset:").size(14.0).strong());
            let mut mode = app.config.active_profile().cooling_mode;
            let prev = mode;
            for m in CoolingMode::ALL {
                let active = mode == m;
                let btn = egui::Button::new(RichText::new(m.label()).strong())
                    .fill(if active { Color32::from_rgb(56, 36, 108) } else { CARD_BG_ALT });
                if ui.add(btn).clicked() {
                    mode = m;
                }
            }
            if mode != prev {
                app.config.active_profile_mut().cooling_mode = mode;
                app.mark_dirty();
            }
        });
    });

    ui.add_space(10.0);

    // Side-by-side live CPU & GPU curve graphs
    let mode = app.config.active_profile().cooling_mode;
    let cpu_curve = if mode == CoolingMode::Custom {
        app.config.active_profile().custom_curve.cpu_points.clone()
    } else {
        preset_cpu_curve(mode)
    };
    let gpu_curve = if mode == CoolingMode::Custom {
        app.config.active_profile().custom_curve.gpu_points.clone()
    } else {
        preset_gpu_curve(mode)
    };
    let cpu_duty = app
        .snapshot
        .fans
        .iter()
        .find(|f| !f.is_gpu)
        .map(|f| f.target_percent)
        .unwrap_or(40.0);
    let gpu_duty = app
        .snapshot
        .fans
        .iter()
        .find(|f| f.is_gpu)
        .map(|f| f.target_percent)
        .unwrap_or(35.0);

    ui.columns(2, |cols| {
        card_frame().show(&mut cols[0], |ui| {
            ui.label(RichText::new("CPU / Pump / Case Auto Curve").size(14.0).strong().color(NEON_CYAN));
            paint_fan_curve_graph(ui, &cpu_curve, app.snapshot.cpu_temp_c, cpu_duty, NEON_CYAN, 180.0);
        });
        card_frame().show(&mut cols[1], |ui| {
            ui.label(RichText::new("GPU Auto Curve (RTX 4070 Ti SUPER)").size(14.0).strong().color(NEON_PURPLE));
            paint_fan_curve_graph(ui, &gpu_curve, app.snapshot.gpu_temp_c, gpu_duty, NEON_PURPLE, 180.0);
        });
    });

    ui.add_space(10.0);

    // Per-fan channels with animated mini wheels + optional manual override
    card_frame().show(ui, |ui| {
        ui.label(RichText::new("Detected Fan Channels").size(15.0).strong());
        ui.add_space(6.0);
        let fans_snapshot = app.snapshot.fans.clone();
        if fans_snapshot.is_empty() {
            ui.label(RichText::new("No active fan readings yet (check PawnIO / NVML in Settings).").color(TEXT_MUTED));
        } else {
            for f in &fans_snapshot {
                let mut dirty = false;
                let angle = app.fan_angle(&f.id);
                if !app.config.fan_channels.iter().any(|c| c.id == f.id) {
                    app.config.fan_channels.push(FanChannelConfig::default_for(&f.id, &f.label));
                }
                if let Some(ch) = app.config.fan_channels.iter_mut().find(|c| c.id == f.id) {
                    ui.horizontal(|ui| {
                        let accent = if f.is_gpu { NEON_BLUE } else { NEON_CYAN };
                        let (r, _) = ui.allocate_exact_size(vec2(38.0, 38.0), egui::Sense::hover());
                        paint_studio_fan(ui.painter(), r, &app.textures, angle);
                        ui.allocate_ui(vec2(110.0, 20.0), |ui| {
                            ui.label(RichText::new(&ch.label).strong());
                        });
                        ui.allocate_ui(vec2(88.0, 20.0), |ui| {
                            ui.label(RichText::new(format_rpm(f.rpm)).color(TEXT_SECONDARY));
                        });
                        if ui.checkbox(&mut ch.manual_override, "Manual").changed() {
                            dirty = true;
                        }
                        if ch.manual_override {
                            if ui
                                .add(egui::Slider::new(&mut ch.manual_percent, 0.0..=100.0).suffix("%"))
                                .changed()
                            {
                                dirty = true;
                            }
                        } else {
                            let live_pct = f.current_percent.clamp(0.0, 100.0);
                            ui.label(
                                RichText::new(format!("Live {live_pct:.0}% (Target {:.0}%)", f.target_percent))
                                    .color(accent),
                            );
                            paint_fan_duty_bar(ui, live_pct / 100.0, 6.5, accent, NEON_PURPLE);
                        }
                    });
                    ui.add_space(5.0);
                }
                if dirty {
                    app.mark_dirty();
                }
            }
        }
    });
}

pub fn render_lighting_page(app: &mut TotalControlApp, ui: &mut Ui, is_motherboard: bool) {
    let time = ui.input(|i| i.time);
    let detected_sticks = app.snapshot.identity.ram_sticks.clone();
    let ram_kit = app.snapshot.identity.ram_kit_summary();
    let ram_brand = app.snapshot.identity.ram_brand_summary();

    let title = if is_motherboard {
        format!("Motherboard Lighting — {}", app.snapshot.identity.motherboard_model)
    } else {
        format!("RAM Lighting — {ram_brand} ({ram_kit})")
    };
    ui.label(RichText::new(title).size(22.0).strong());
    let hw_info = if is_motherboard {
        app.rgb.status.motherboard_detail.clone()
    } else {
        app.rgb.status.ram_detail.clone()
    };
    ui.label(RichText::new(hw_info).size(12.5).color(TEXT_SECONDARY));
    ui.add_space(10.0);

    if app.snapshot.conflicts.has_rgb_conflict() {
        card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("Notice: MSI Mystic_Light_Service / LightKeeperService is currently running. Stop those services before enabling Live RGB Control so both apps don't fight over the RAM SMBus.")
                    .color(NEON_AMBER),
            );
        });
        ui.add_space(10.0);
    } else if !app.config.enable_rgb_control {
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("Preview Mode is ON — real hardware lights are not being written yet.")
                        .color(NEON_CYAN),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Enable Live RGB Control Now").clicked() && app.enable_live_rgb_if_safe() {
                        if is_motherboard {
                            app.apply_motherboard_rgb(false);
                        } else {
                            app.apply_ram_rgb(false);
                        }
                    }
                });
            });
        });
        ui.add_space(10.0);
    }

    if !is_motherboard {
        let detected_count = app.detected_ram_count();
        app.config.active_profile_mut().sync_ram_stick_count(detected_count);
        if let Some(sel) = app.selected_ram_stick {
            if sel >= detected_count {
                app.selected_ram_stick = None;
            }
        }
    }

    let mut changed = false;
    card_frame().show(ui, |ui| {
        ui.horizontal_top(|ui| {
            if is_motherboard {
                let preview_cfg = app.config.active_profile().motherboard_rgb.clone();
                let (rect, _) = ui.allocate_exact_size(vec2(260.0, 180.0), egui::Sense::hover());
                paint_motherboard_preview(ui.painter(), rect, &preview_cfg, time, &app.textures.logo);
            } else {
                let sticks_snapshot = app.config.active_profile().ram_sticks.clone();
                let synced_snapshot = app.config.active_profile().ram_rgb.clone();
                let sync_all = app.config.active_profile().ram_sync_all;
                let lifts = app.ram_stick_lifts;
                let ev = interactive_ram_preview(
                    ui,
                    vec2(276.0, 194.0),
                    &app.textures,
                    &detected_sticks,
                    &sticks_snapshot,
                    &synced_snapshot,
                    sync_all,
                    app.selected_ram_stick,
                    &lifts,
                    time,
                );
                app.handle_ram_preview_event(ev);
            }

            ui.add_space(16.0);
            ui.vertical(|ui| {
                if !is_motherboard {
                    let stick_count = app.config.active_profile().ram_sticks.len().max(1);

                    ui.horizontal(|ui| {
                        let sync_ref = &mut app.config.active_profile_mut().ram_sync_all;
                        if ui
                            .checkbox(sync_ref, "Sync All Sticks")
                            .on_hover_text("Uncheck or click a stick to highlight & color each stick individually")
                            .changed()
                        {
                            if *sync_ref {
                                app.selected_ram_stick = None;
                            }
                            changed = true;
                        }
                        ui.add_space(8.0);
                        status_pill(
                            ui,
                            &format!("{stick_count} Stick(s) Detected by Motherboard"),
                            NEON_CYAN,
                        );
                    });
                    ui.add_space(6.0);

                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Focus:").size(12.5).color(TEXT_SECONDARY));
                        let is_normal = app.config.active_profile().ram_sync_all || app.selected_ram_stick.is_none();
                        let all_btn = egui::Button::new(
                            RichText::new("All (Normal)")
                                .size(12.0)
                                .color(if is_normal { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                        )
                        .fill(if is_normal { Color32::from_rgb(46, 32, 92) } else { CARD_BG_ALT })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if is_normal { NEON_PURPLE } else { BORDER_SUBTLE },
                        ))
                        .corner_radius(CornerRadius::same(8));
                        if ui.add(all_btn).clicked() {
                            app.selected_ram_stick = None;
                        }

                        for i in 0..stick_count {
                            let active = !app.config.active_profile().ram_sync_all && app.selected_ram_stick == Some(i);
                            let label = detected_sticks
                                .get(i)
                                .map(|d| format!("Stick {} · {} ({} GB)", i + 1, d.slot_name, d.capacity_gb))
                                .unwrap_or_else(|| format!("Stick {}", i + 1));
                            let btn = egui::Button::new(
                                RichText::new(label)
                                    .size(12.0)
                                    .color(if active { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                            )
                            .fill(if active { Color32::from_rgb(30, 44, 88) } else { CARD_BG_ALT })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if active { NEON_CYAN } else { BORDER_SUBTLE },
                            ))
                            .corner_radius(CornerRadius::same(8));
                            if ui.add(btn).clicked() {
                                if active {
                                    app.selected_ram_stick = None;
                                } else {
                                    app.selected_ram_stick = Some(i);
                                    if app.config.active_profile().ram_sync_all {
                                        app.config.active_profile_mut().ram_sync_all = false;
                                        changed = true;
                                    }
                                }
                            }
                        }
                    });
                    ui.add_space(6.0);
                }

                let editing_all_ram = !is_motherboard
                    && (app.config.active_profile().ram_sync_all || app.selected_ram_stick.is_none());
                let mut zone_copy = if is_motherboard {
                    app.config.active_profile().motherboard_rgb.clone()
                } else if editing_all_ram {
                    app.config.active_profile().ram_rgb.clone()
                } else {
                    let idx = app.selected_ram_stick.unwrap_or(0);
                    app.config.active_profile().ram_sticks[idx].clone()
                };
                let mut zone_changed = false;

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Power").size(13.5).strong());
                    if neon_toggle(ui, &mut zone_copy.enabled).changed() {
                        zone_changed = true;
                    }
                });
                ui.add_space(6.0);

                if is_motherboard {
                    ui.horizontal(|ui| {
                        ui.label("Header:");
                        egui::ComboBox::from_id_salt("rgb_mb_header_target")
                            .selected_text(app.selected_mb_header.label())
                            .width(265.0)
                            .show_ui(ui, |ui| {
                                for h in crate::core::rgb::msi_hid::MsiHeaderTarget::ALL {
                                    ui.selectable_value(&mut app.selected_mb_header, h, h.label());
                                }
                            });
                    });
                    ui.add_space(4.0);
                }

                ui.horizontal(|ui| {
                    ui.label("Effect:");
                    let prev = zone_copy.effect;
                    egui::ComboBox::from_id_salt("rgb_page_effect")
                        .selected_text(zone_copy.effect.label())
                        .width(180.0)
                        .show_ui(ui, |ui| {
                            for e in RgbEffect::ALL {
                                ui.selectable_value(&mut zone_copy.effect, e, e.label());
                            }
                        });
                    if zone_copy.effect != prev {
                        zone_changed = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Primary Color:");
                    if neon_color_picker_row(ui, &mut zone_copy) {
                        zone_changed = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Secondary:");
                    if ui.color_edit_button_srgb(&mut zone_copy.color2).changed() {
                        zone_changed = true;
                    }
                });

                ui.horizontal(|ui| {
                    ui.label("Speed:");
                    if neon_slider(ui, &mut zone_copy.speed, NEON_PURPLE, crate::ui::theme::NEON_PINK).changed() {
                        zone_changed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label("Brightness:");
                    if neon_slider(ui, &mut zone_copy.brightness, NEON_CYAN, NEON_PURPLE).changed() {
                        zone_changed = true;
                    }
                });

                if zone_changed {
                    let prof = app.config.active_profile_mut();
                    if is_motherboard {
                        prof.motherboard_rgb = zone_copy;
                    } else if editing_all_ram {
                        prof.ram_rgb = zone_copy.clone();
                        for s in &mut prof.ram_sticks {
                            *s = zone_copy.clone();
                        }
                    } else if let Some(idx) = app.selected_ram_stick {
                        if idx < prof.ram_sticks.len() {
                            prof.ram_sticks[idx] = zone_copy;
                        }
                    }
                    changed = true;
                }
            });
        });

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            if ui.button("Apply Now").clicked() {
                if is_motherboard {
                    app.apply_motherboard_rgb(false);
                } else {
                    app.apply_ram_rgb(false);
                }
            }
            if ui.button("Apply & Save to Hardware Memory").clicked() {
                if is_motherboard {
                    app.apply_motherboard_rgb(true);
                } else {
                    app.apply_ram_rgb(true);
                }
            }
            if ui.button("Re-probe RGB Hardware").clicked() {
                app.rgb.probe(app.hw.pawnio());
                app.notify(if is_motherboard {
                    app.rgb.status.motherboard_detail.clone()
                } else {
                    app.rgb.status.ram_detail.clone()
                });
            }
        });
    });

    if changed {
        app.mark_dirty();
        if app.config.enable_rgb_control {
            if is_motherboard {
                app.apply_motherboard_rgb_throttled();
            } else {
                app.apply_ram_rgb_throttled();
            }
        }
    }
}

pub fn render_performance_page(app: &mut TotalControlApp, ui: &mut Ui) {
    ui.label(RichText::new("Live System Performance").size(22.0).strong());
    ui.add_space(8.0);

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Telemetry History").size(15.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for w in ChartWindow::ALL.into_iter().rev() {
                    if ui.selectable_label(app.chart_window == w, w.label()).clicked() {
                        app.chart_window = w;
                    }
                }
            });
        });
        ui.add_space(8.0);
        let pts = app.hw.history.window(app.chart_window.seconds(), 140);
        paint_performance_chart(ui, &pts, 220.0);
    });

    ui.add_space(10.0);
    let s = &app.snapshot;
    ui.columns(2, |cols| {
        card_frame().show(&mut cols[0], |ui| {
            ui.label(RichText::new("Processor & Memory").size(15.0).strong().color(NEON_CYAN));
            ui.label(format!("CPU: {}", s.identity.cpu_name));
            ui.label(format!("CPU Usage: {:.1}%", s.cpu_usage_pct));
            ui.label(format!(
                "CPU Package Temp: {} ({})",
                s.cpu_temp_c.map(|t| format!("{t:.1}°C")).unwrap_or_else(|| "--".into()),
                s.cpu_temp_source
            ));
            ui.label(format!(
                "Motherboard Temp: {}",
                s.motherboard_temp_c.map(|t| format!("{t:.1}°C")).unwrap_or_else(|| "--".into())
            ));
            ui.label(format!(
                "VRM / MOS Temp: {}",
                s.vrm_temp_c.map(|t| format!("{t:.1}°C")).unwrap_or_else(|| "--".into())
            ));
            ui.label(format!(
                "Chipset (PCH) Temp: {}",
                s.pch_temp_c.map(|t| format!("{t:.1}°C")).unwrap_or_else(|| "--".into())
            ));
            ui.label(format!("RAM: {:.2} / {:.2} GB ({:.1}%)", s.ram_used_gb, s.ram_total_gb, s.ram_usage_pct));
        });
        card_frame().show(&mut cols[1], |ui| {
            ui.label(RichText::new("Graphics & Network").size(15.0).strong().color(NEON_PURPLE));
            ui.label(format!("GPU: {}", s.gpu_name.as_deref().unwrap_or(&s.identity.gpu_name)));
            ui.label(format!("GPU Usage: {:.1}%", s.gpu_usage_pct.unwrap_or(0.0)));
            ui.label(format!(
                "GPU Temp: {}",
                s.gpu_temp_c.map(|t| format!("{t:.1}°C")).unwrap_or_else(|| "--".into())
            ));
            ui.label(format!(
                "GPU Power: {}",
                s.gpu_power_w.map(|w| format!("{w:.1} W")).unwrap_or_else(|| "--".into())
            ));
            ui.label(format!(
                "VRAM: {:.0} / {:.0} MB ({:.1}%)",
                s.vram_used_mb.unwrap_or(0.0),
                s.vram_total_mb.unwrap_or(0.0),
                s.vram_usage_pct()
            ));
            ui.label(format!("Network: Down {:.2} MB/s · Up {:.2} MB/s", s.net_down_mbs, s.net_up_mbs));
        });
    });
}

pub fn render_phone_page(app: &mut TotalControlApp, ui: &mut Ui) {
    ui.label(RichText::new("Phone Monitor (PC Pulse Compatible)").size(22.0).strong());
    ui.label(
        RichText::new("Reuses port 8574 and %LOCALAPPDATA%\\PCPulse\\pairing-token.txt so your existing PC Pulse Android app connects with zero re-pairing.")
            .size(12.5)
            .color(TEXT_SECONDARY),
    );
    ui.add_space(10.0);

    let url = app.phone.pairing_url();
    card_frame().show(ui, |ui| {
        ui.horizontal_top(|ui| {
            paint_qr_code(ui, &url, 172.0);
            ui.add_space(16.0);
            ui.vertical(|ui| {
                let running = app.phone.is_running();
                let connected = app.phone.is_phone_connected();
                ui.horizontal(|ui| {
                    status_pill(
                        ui,
                        if connected { "Phone Connected" } else if running { "Listening on LAN" } else { "Stopped" },
                        if connected { NEON_GREEN } else if running { NEON_CYAN } else { NEON_AMBER },
                    );
                    if running {
                        if ui.button("Stop Server").clicked() {
                            app.phone.stop();
                            app.config.phone_server_enabled = false;
                            app.mark_dirty();
                        }
                    } else if ui.button("Start Server").clicked() {
                        match app.phone.start() {
                            Ok(()) => {
                                app.config.phone_server_enabled = true;
                                app.mark_dirty();
                                app.notify("Phone Monitor server started on port 8574.");
                            }
                            Err(e) => {
                                app.phone.last_error = Some(e.clone());
                                app.notify(e);
                            }
                        }
                    }
                });
                if let Some(err) = &app.phone.last_error {
                    ui.label(RichText::new(err).color(NEON_AMBER).size(12.0));
                }

                ui.add_space(8.0);
                ui.label(RichText::new("Pairing Link (paste into PC Pulse Android app or scan QR):").color(TEXT_SECONDARY));
                ui.horizontal(|ui| {
                    let mut display_url = url.clone();
                    ui.add(egui::TextEdit::singleline(&mut display_url).desired_width(360.0));
                    if ui.button("Copy Link").clicked() {
                        ui.ctx().copy_text(url.clone());
                        app.notify("Pairing link copied to clipboard!");
                    }
                });

                ui.add_space(12.0);
                ui.label(RichText::new("High Temperature Alerts").size(14.0).strong());
                let mut dirty = false;
                if ui.checkbox(&mut app.config.alerts.enabled, "Enable high-temperature alerts on PC & Phone").changed() {
                    dirty = true;
                }
                if ui.add(egui::Slider::new(&mut app.config.alerts.cpu_high_temp_c, 65.0..=100.0).text("CPU Alert °C")).changed() {
                    dirty = true;
                }
                if ui.add(egui::Slider::new(&mut app.config.alerts.gpu_high_temp_c, 65.0..=95.0).text("GPU Alert °C")).changed() {
                    dirty = true;
                }
                if dirty {
                    app.mark_dirty();
                }
            });
        });
    });
}

pub fn render_drivers_page(app: &mut TotalControlApp, ui: &mut Ui) {
    ui.label(RichText::new("Motherboard Drivers & BIOS — Safe Update Checker").size(22.0).strong());
    ui.label(
        RichText::new(format!(
            "Board: {} · Installed BIOS: {} ({}) · On-demand checks only — no background daemon.",
            app.driver_report.board_model, app.driver_report.bios_version, app.driver_report.bios_date
        ))
        .size(12.5)
        .color(TEXT_SECONDARY),
    );
    ui.add_space(8.0);

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            let btn_lbl = if app.checking_drivers { "Checking..." } else { "Check MSI Updates" };
            if ui.add_enabled(!app.checking_drivers, egui::Button::new(btn_lbl)).clicked() {
                app.start_driver_scan(true);
            }
            if ui.button("Open Official MSI Support Page").clicked() {
                let _ = open::that(MSI_SUPPORT_URL);
            }
            if ui.button("Refresh Installed Versions").clicked() {
                app.start_driver_scan(false);
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new(&app.driver_report.online_check_note).size(12.0).color(NEON_CYAN));
        if let Some(dir) = &app.driver_report.last_backup_dir {
            ui.label(
                RichText::new(format!("Last driver backup saved to: {}", dir.display()))
                    .size(11.5)
                    .color(NEON_GREEN),
            );
        }
    });

    ui.add_space(10.0);

    card_frame().show(ui, |ui| {
        ui.label(RichText::new("Installed Motherboard, Chipset, Audio, Network & GPU Drivers").size(15.0).strong());
        ui.add_space(8.0);

        let items = app.driver_report.items.clone();
        if items.is_empty() {
            ui.label(RichText::new("Scanning installed Windows drivers...").color(TEXT_MUTED));
        } else {
            egui::Grid::new("drivers_grid")
                .striped(true)
                .spacing(vec2(14.0, 8.0))
                .show(ui, |ui| {
                    ui.label(RichText::new("Component").strong().color(TEXT_SECONDARY));
                    ui.label(RichText::new("Installed").strong().color(TEXT_SECONDARY));
                    ui.label(RichText::new("Date").strong().color(TEXT_SECONDARY));
                    ui.label(RichText::new("Status").strong().color(TEXT_SECONDARY));
                    ui.label(RichText::new("Safe Actions").strong().color(TEXT_SECONDARY));
                    ui.end_row();

                    for item in &items {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(item.kind.label()).strong());
                            ui.label(RichText::new(&item.device_name).size(11.0).color(TEXT_MUTED));
                        });
                        ui.label(&item.installed_version);
                        ui.label(&item.installed_date);

                        match item.status {
                            UpdateStatus::UpToDate => status_pill(ui, "Up to date", NEON_GREEN),
                            UpdateStatus::UpdateAvailable => status_pill(
                                ui,
                                &format!("New: {}", item.latest_version.as_deref().unwrap_or("Available")),
                                NEON_AMBER,
                            ),
                            UpdateStatus::CheckBlocked => status_pill(ui, "Compare on MSI", NEON_BLUE),
                            UpdateStatus::InstalledOnly => status_pill(ui, "Installed", NEON_CYAN),
                        }

                        ui.horizontal(|ui| {
                            if item.kind == UpdateKind::Bios {
                                if ui.small_button("M-Flash Guide").clicked() {
                                    app.notify("BIOS Safety: Format a USB drive as FAT32, extract the official MSI BIOS file, reboot into BIOS -> M-Flash. Never flash BIOS from Windows.");
                                }
                            } else if let Some(inf) = &item.inf_name {
                                if ui.small_button("Backup INF").clicked() {
                                    match driver_checker::backup_driver_before_update(inf) {
                                        Ok(path) => {
                                            app.driver_report.last_backup_dir = Some(path.clone());
                                            app.notify(format!("Driver {inf} backed up to {}", path.display()));
                                        }
                                        Err(e) => app.notify(format!("Backup needs admin rights: {e}")),
                                    }
                                }
                            }
                            if let Some(url) = &item.download_url {
                                if ui.small_button("Official Link").clicked() {
                                    let _ = open::that(url);
                                }
                            }
                        });
                        ui.end_row();
                    }
                });
        }
    });
}

pub fn render_profiles_page(app: &mut TotalControlApp, ui: &mut Ui) {
    ui.label(RichText::new("Profiles (Cooling + RGB)").size(22.0).strong());
    ui.add_space(10.0);

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label("New Profile Name:");
            ui.text_edit_singleline(&mut app.new_profile_name);
            if ui.button("Clone Current Profile").clicked() {
                let name = app.new_profile_name.trim().to_string();
                if !name.is_empty() && !app.config.profiles.iter().any(|p| p.name == name) {
                    let mut cloned: Profile = app.config.active_profile().clone();
                    cloned.name = name.clone();
                    app.config.profiles.push(cloned);
                    app.config.active_profile = name;
                    app.new_profile_name.clear();
                    app.mark_dirty();
                    app.notify("Profile created!");
                }
            }
        });
    });

    ui.add_space(10.0);
    let mut activate: Option<String> = None;
    let mut delete_idx: Option<usize> = None;
    let can_delete = app.config.profiles.len() > 1;

    for (idx, p) in app.config.profiles.iter().enumerate() {
        let is_active = p.name == app.config.active_profile;
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&p.name).size(16.0).strong());
                        if is_active {
                            status_pill(ui, "Active", NEON_GREEN);
                        }
                    });
                    let ram_desc = if p.ram_sync_all {
                        format!(
                            "Synced {} ({}%)",
                            if p.ram_rgb.enabled { p.ram_rgb.effect.label() } else { "Off" },
                            p.ram_rgb.brightness
                        )
                    } else {
                        format!("Per-Stick ({} sticks)", p.ram_sticks.len())
                    };
                    ui.label(
                        RichText::new(format!(
                            "Cooling: {} · MB RGB: {} ({}%) · RAM RGB: {}",
                            p.cooling_mode.label(),
                            if p.motherboard_rgb.enabled { p.motherboard_rgb.effect.label() } else { "Off" },
                            p.motherboard_rgb.brightness,
                            ram_desc,
                        ))
                        .size(12.0)
                        .color(TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if can_delete && !is_active && ui.button("Delete").clicked() {
                        delete_idx = Some(idx);
                    }
                    if !is_active && ui.button("Activate").clicked() {
                        activate = Some(p.name.clone());
                    }
                });
            });
        });
        ui.add_space(6.0);
    }

    if let Some(name) = activate {
        app.config.active_profile = name;
        app.mark_dirty();
        if app.config.enable_rgb_control && !app.snapshot.conflicts.has_rgb_conflict() {
            app.apply_motherboard_rgb(false);
            app.apply_ram_rgb(false);
        }
    }
    if let Some(idx) = delete_idx {
        app.config.profiles.remove(idx);
        app.mark_dirty();
    }
}

pub fn render_settings_page(app: &mut TotalControlApp, ui: &mut Ui) {
    ui.label(RichText::new("Settings, Safety Takeover & In-App Updater").size(22.0).strong());
    ui.add_space(10.0);

    // 1. Hardware & Service Conflict Status
    card_frame().show(ui, |ui| {
        ui.label(RichText::new("Hardware Backends & Service Conflict Guard").size(15.0).strong());
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let pawn_lbl = if app.snapshot.pawnio_available {
                format!("PawnIO v0x{:X}: Ready", app.snapshot.pawnio_version)
            } else {
                "PawnIO: Missing".into()
            };
            status_pill(
                ui,
                &pawn_lbl,
                if app.snapshot.pawnio_available { NEON_GREEN } else { NEON_AMBER },
            );
            status_pill(
                ui,
                if app.snapshot.is_elevated { "Admin: Elevated" } else { "Admin: Standard" },
                if app.snapshot.is_elevated { NEON_GREEN } else { NEON_AMBER },
            );
            status_pill(
                ui,
                if app.snapshot.nct6687d_available { "NCT6687D: Ready" } else { "NCT6687D: Needs Admin" },
                if app.snapshot.nct6687d_available { NEON_GREEN } else { NEON_AMBER },
            );
            status_pill(
                ui,
                if app.snapshot.nvml_available { "NVIDIA NVML: Ready" } else { "NVIDIA NVML: Unavailable" },
                if app.snapshot.nvml_available { NEON_GREEN } else { NEON_AMBER },
            );
        });

        let conflicts = app.snapshot.conflicts.summary();
        if !conflicts.is_empty() {
            ui.add_space(8.0);
            for c in conflicts {
                ui.label(RichText::new(format!("Warning: {c}")).color(NEON_AMBER).size(12.5));
            }
        } else {
            ui.add_space(6.0);
            ui.label(RichText::new("OK: No conflicting fan or RGB background services detected.").color(NEON_GREEN));
        }

        ui.add_space(10.0);
        let mut dirty = false;
        ui.horizontal(|ui| {
            if neon_toggle(ui, &mut app.config.enable_fan_control).changed() {
                if !app.config.enable_fan_control && app.config.restore_fans_on_exit {
                    app.hw.restore_fans_to_default();
                    app.notify("Live Fan Control turned OFF — restored default BIOS/GPU fan control.");
                }
                dirty = true;
            }
            ui.label(RichText::new("Enable Live Fan Control (writes PWM to NCT6687D & RTX 4070 Ti SUPER)").strong());
        });
        ui.horizontal(|ui| {
            if neon_toggle(ui, &mut app.config.enable_rgb_control).changed() {
                dirty = true;
            }
            ui.label(RichText::new("Enable Live RGB Control (writes to MS-7D99 HID & ENE SMBus RAM)").strong());
        });
        ui.add_space(6.0);
        if ui.checkbox(&mut app.config.restore_fans_on_exit, "Restore default BIOS/GPU fan control cleanly when Total Control exits").changed() {
            dirty = true;
        }
        if ui.checkbox(&mut app.config.apply_rgb_on_startup, "Re-apply saved RGB profile automatically on startup").changed() {
            dirty = true;
        }
        if dirty {
            app.mark_dirty();
        }
    });

    ui.add_space(10.0);

    // 2. Built-in In-App Updater
    card_frame().show(ui, |ui| {
        ui.label(RichText::new("In-App Updater").size(15.0).strong());
        ui.label(
            RichText::new(format!("Current version: v{CURRENT_VERSION} · Safe backup-before-replace updates."))
                .size(12.0)
                .color(TEXT_SECONDARY),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui
                .add_enabled(!app.checking_app_update, egui::Button::new("Check for App Updates"))
                .clicked()
            {
                app.start_app_update_check();
            }
            if ui.button("Open Config Folder").clicked() {
                if let Some(dir) = crate::core::config::AppConfig::config_path().parent() {
                    let _ = open::that(dir);
                }
            }
        });

        if let Some(res) = app.app_update.clone() {
            ui.add_space(6.0);
            match res {
                Ok(info) if info.is_newer => {
                    ui.label(
                        RichText::new(format!("New version available: {}", info.latest_version))
                            .color(NEON_GREEN)
                            .strong(),
                    );
                    ui.horizontal(|ui| {
                        if let Some(asset_url) = &info.asset_url {
                            if ui.button("Download & Stage Update (with Backup)").clicked() {
                                match crate::core::updater::download_and_stage_update(asset_url) {
                                    Ok((bak, staged)) => app.notify(format!(
                                        "Backup saved ({}); staged update at {}",
                                        bak.display(),
                                        staged.display()
                                    )),
                                    Err(e) => app.notify(format!("Update download failed: {e}")),
                                }
                            }
                        }
                        if ui.button("Open Release Page").clicked() {
                            let _ = open::that(&info.release_url);
                        }
                    });
                }
                Ok(_) => {
                    ui.label(RichText::new("OK: Total Control is up to date.").color(NEON_GREEN));
                }
                Err(e) => {
                    ui.label(RichText::new(format!("Updater note: {e}")).color(NEON_RED).size(12.0));
                }
            }
        }
    });
}
