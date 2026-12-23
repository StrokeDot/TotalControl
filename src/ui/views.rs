//! Dedicated pages for Cooling (Fans), Lighting (Motherboard & Per-Stick DDR5 RAM),
//! Performance, Phone Monitor (PC Pulse), Safe Motherboard Drivers & BIOS, Profiles, and Settings/Updater.

use crate::core::config::{FanChannelConfig, Profile};
use crate::core::driver_checker::{self, DriverItem, MSI_SUPPORT_URL, UpdateKind, UpdateStatus};
use crate::core::engine::{CoolingMode, preset_cpu_curve, preset_gpu_curve};
use crate::core::rgb::RgbEffect;
use crate::core::updater::CURRENT_VERSION;
use crate::core::hardware::{HardwareSnapshot, TelemetryPoint};
use crate::ui::charts::{MetricSeries, paint_fan_curve_graph, paint_performance_chart, paint_qr_code};
use crate::ui::look::fit_text;
use crate::ui::logo::{
    format_rpm, interactive_ram_preview, neon_color_picker_row, neon_slider, neon_toggle,
    paint_fan_duty_bar, paint_lite_fan_gauge, paint_motherboard_preview, paint_studio_fan, status_pill,
};
use crate::ui::theme::{
    BORDER_SUBTLE, CARD_BG, CARD_BG_ALT, NEON_AMBER, NEON_BLUE, NEON_CYAN, NEON_GREEN,
    NEON_PURPLE, NEON_RED, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, card_frame,
};
use crate::ui::{ChartWindow, TotalControlApp};
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Ui, vec2};

pub fn render_cooling_page(app: &mut TotalControlApp, ui: &mut Ui) {
    ui.label(RichText::new("Cooling & Smart Auto Fans").size(22.0).strong());
    ui.label(
        RichText::new("Fans automatically ramp up as temperatures rise and spin down quietly as temperatures fall — AIO Pump is locked safely at >= 65%.")
            .size(12.5)
            .color(TEXT_SECONDARY),
    );
    ui.add_space(10.0);

    // Clear Live Auto Cooling status & 1-click Enable / Pause banner right at the top
    let fc_running = app.snapshot.conflicts.fancontrol_running;
    let fan_ctrl_on = app.config.enable_fan_control;
    let banner_border = if fan_ctrl_on && !fc_running {
        Color32::from_rgba_unmultiplied(34, 197, 94, 145)
    } else if fc_running {
        Color32::from_rgba_unmultiplied(245, 158, 11, 140)
    } else {
        Color32::from_rgba_unmultiplied(34, 211, 238, 145)
    };
    egui::Frame::NONE
        .fill(CARD_BG)
        .stroke(Stroke::new(1.2_f32, banner_border))
        .corner_radius(CornerRadius::same(13))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if fc_running {
                    status_pill(ui, "FanControl.Service Running", NEON_AMBER);
                    ui.label(
                        RichText::new("Stop FanControl.Service in Terminal (Admin) first so Total Control can drive your AIO Pump & fans safely.")
                            .size(12.0)
                            .color(TEXT_SECONDARY),
                    );
                } else if fan_ctrl_on {
                    status_pill(ui, "Auto Cooling Active", NEON_GREEN);
                    ui.label(
                        RichText::new("AIO Pump (>=65% safe floor), Radiator Fans & GPU Fans are tracking CPU/GPU temperatures automatically.")
                            .size(12.0)
                            .color(TEXT_SECONDARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let pause_btn = egui::Button::new(RichText::new("Pause & Restore BIOS").size(12.0).color(TEXT_PRIMARY))
                            .fill(CARD_BG_ALT)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(8));
                        if ui.add(pause_btn).clicked() {
                            app.config.enable_fan_control = false;
                            app.restore_fans_to_default();
                            app.mark_dirty();
                            app.notify("Auto Cooling paused — restored motherboard & GPU fans to default control.");
                        }
                    });
                } else {
                    status_pill(ui, "Ready for Auto Cooling", NEON_CYAN);
                    ui.label(
                        RichText::new("FanControl is stopped — click Enable Auto Cooling to take over AIO Pump & Radiator Fans.")
                            .size(12.0)
                            .color(TEXT_SECONDARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let enable_btn = egui::Button::new(
                            RichText::new("Enable Auto Cooling").size(12.5).strong().color(TEXT_PRIMARY),
                        )
                        .fill(Color32::from_rgba_unmultiplied(34, 211, 238, 60))
                        .stroke(Stroke::new(1.2_f32, NEON_CYAN))
                        .corner_radius(CornerRadius::same(8));
                        if ui.add(enable_btn).clicked() {
                            app.enable_live_fan_control_if_safe();
                        }
                    });
                }
            });
        });
    ui.add_space(10.0);

    // Mode presets: Auto (Temp-Driven) + Steady (Constant Speed — Zero Revving)
    card_frame().show(ui, |ui| {
        let mut mode = app.config.active_profile().cooling_mode;
        let prev = mode;
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Auto (Temp-Driven):").size(13.0).strong().color(TEXT_PRIMARY));
            for m in CoolingMode::AUTO_MODES {
                let active = mode == m;
                let btn = egui::Button::new(
                    RichText::new(m.label())
                        .size(12.5)
                        .strong()
                        .color(if active { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                )
                .fill(if active { Color32::from_rgb(56, 36, 108) } else { CARD_BG_ALT })
                .stroke(Stroke::new(1.0_f32, if active { NEON_PURPLE } else { BORDER_SUBTLE }))
                .corner_radius(CornerRadius::same(8));
                if ui.add(btn).clicked() {
                    mode = m;
                }
            }
        });
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Steady (No Revving):").size(13.0).strong().color(NEON_CYAN));
            for m in CoolingMode::STEADY_MODES {
                let active = mode == m;
                let btn = egui::Button::new(
                    RichText::new(m.label())
                        .size(12.5)
                        .strong()
                        .color(if active { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                )
                .fill(if active { Color32::from_rgb(20, 58, 86) } else { CARD_BG_ALT })
                .stroke(Stroke::new(1.0_f32, if active { NEON_CYAN } else { BORDER_SUBTLE }))
                .corner_radius(CornerRadius::same(8));
                if ui.add(btn).clicked() {
                    mode = m;
                }
            }
        });
        ui.add_space(5.0);
        ui.label(
            RichText::new(mode.description())
                .size(11.5)
                .color(if mode.is_steady() { NEON_CYAN } else { TEXT_SECONDARY }),
        );
        if mode != prev {
            app.set_cooling_mode(mode);
        }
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
                let wake_pulse = app.wake_pulse();
                if !app.config.fan_channels.iter().any(|c| c.id == f.id) {
                    app.config.fan_channels.push(FanChannelConfig::default_for(&f.id, &f.label));
                }
                if let Some(ch) = app.config.fan_channels.iter_mut().find(|c| c.id == f.id) {
                    ui.horizontal(|ui| {
                        let accent = if f.is_gpu { NEON_BLUE } else { NEON_CYAN };
                        let (r, _) = ui.allocate_exact_size(vec2(38.0, 38.0), egui::Sense::hover());
                        if app.config.low_gpu_mode {
                            paint_lite_fan_gauge(ui.painter(), r, f.current_percent, f.rpm, accent);
                        } else {
                            paint_studio_fan(ui.painter(), r, &app.textures, angle, wake_pulse);
                        }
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
                let (rect, _) = ui.allocate_exact_size(vec2(260.0, 224.0), egui::Sense::hover());
                paint_motherboard_preview(
                    ui.painter(),
                    rect,
                    &preview_cfg,
                    time,
                    &app.textures.motherboard_msi,
                    &app.textures.motherboard_msi_glow,
                );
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
                let p = app.pawnio_arc();
                app.rgb.probe(p.as_deref());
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
    let points = app.history_window(app.chart_window.seconds(), 180);
    performance_page(ui, &app.snapshot, &points, &mut app.chart_window, &mut app.focused_metric, app.perf_smooth, app.graph_behind);
}

/// The graph, four tiles that pick a line in it, and the remaining figures in two lists.
fn performance_page(ui: &mut Ui, s: &HardwareSnapshot, points: &[(f32, TelemetryPoint)], window: &mut ChartWindow, focused: &mut Option<MetricSeries>, bars: [f32; 4], behind: f32) {
    ui.label(RichText::new("Live System Performance").size(22.0).strong());
    ui.add_space(8.0);
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Usage over time").size(15.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for w in ChartWindow::ALL.into_iter().rev() {
                    if ui.selectable_label(*window == w, w.label()).clicked() {
                        *window = w;
                    }
                }
            });
        });
        ui.add_space(6.0);
        paint_performance_chart(ui, points, 300.0, window.seconds(), *focused, behind);
    });
    ui.add_space(10.0);

    let temp = |t: Option<f32>| t.map_or("–".to_string(), |t| format!("{t:.0} °C"));
    let gb = |mb: Option<f32>| mb.map(|m| format!("{:.1}", m / 1024.0));
    let vram = match (gb(s.vram_used_mb), gb(s.vram_total_mb)) {
        (Some(used), Some(total)) => format!("{used} / {total} GB"),
        _ => "Not available".into(),
    };
    let gpu_name = s.gpu_name.as_deref().unwrap_or(&s.identity.gpu_name).replace("NVIDIA GeForce ", "");
    let tiles = [
        (MetricSeries::Cpu, Some(s.cpu_usage_pct), temp(s.cpu_temp_c), s.identity.clean_cpu_name()),
        (MetricSeries::Gpu, s.gpu_usage_pct, temp(s.gpu_temp_c), gpu_name),
        (MetricSeries::Ram, Some(s.ram_usage_pct), String::new(), format!("{:.1} / {:.1} GB", s.ram_used_gb, s.ram_total_gb)),
        (MetricSeries::Vram, s.vram_used_mb.map(|_| s.vram_usage_pct()), String::new(), vram),
    ];
    ui.columns(4, |cols| {
        let [cpu, ram, gpu, vram] = bars;
        for ((ui, (series, pct, side, below)), bar) in cols.iter_mut().zip(tiles).zip([cpu, gpu, ram, vram]) {
            if usage_tile(ui, series, pct, bar, &side, &below, *focused == Some(series)) {
                *focused = (*focused != Some(series)).then_some(series);
            }
        }
    });
    ui.add_space(4.0);
    ui.label(RichText::new("Click a tile to see only that line. Click it again to see all four.").size(12.0).color(TEXT_MUTED));
    ui.add_space(8.0);

    let speed = |mb: f32| format!("{mb:.2} MB/s");
    ui.columns(2, |cols| {
        fact_card(&mut cols[0], "Temperatures", &[
            ("Processor", temp(s.cpu_temp_c)),
            ("Graphics card", temp(s.gpu_temp_c)),
            ("Motherboard", temp(s.motherboard_temp_c)),
            ("Power stages (VRM)", temp(s.vrm_temp_c)),
            ("Chipset", temp(s.pch_temp_c)),
        ]);
        fact_card(&mut cols[1], "Power and network", &[
            ("Graphics card power", s.gpu_power_w.map_or("–".into(), |w| format!("{w:.0} W"))),
            ("Download", speed(s.net_down_mbs)),
            ("Upload", speed(s.net_up_mbs)),
            ("Processor model", s.identity.clean_cpu_name()),
            ("Temperature read from", s.cpu_temp_source.clone()),
        ]);
    });
}

/// One big percentage with a bar. Returns true when clicked.
fn usage_tile(ui: &mut Ui, series: MetricSeries, pct: Option<f32>, shown: f32, side: &str, below: &str, chosen: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 92.0), egui::Sense::click());
    let p = ui.painter();
    let edge = if chosen { series.color() } else if resp.hovered() { TEXT_MUTED } else { BORDER_SUBTLE };
    let fill = if chosen || resp.hovered() { CARD_BG_ALT } else { CARD_BG };
    p.rect(rect, CornerRadius::same(12), fill, Stroke::new(1.0_f32, edge), egui::StrokeKind::Inside);
    let inner = rect.shrink2(vec2(14.0, 11.0));
    let small = egui::FontId::proportional(12.0);
    p.rect_filled(egui::Rect::from_min_size(inner.min + vec2(0.0, 1.0), vec2(3.0, 13.0)), CornerRadius::same(1), series.color());
    p.text(inner.min + vec2(9.0, 8.0), egui::Align2::LEFT_CENTER, series.label(), small.clone(), TEXT_SECONDARY);
    p.text(egui::pos2(inner.right(), inner.top() + 8.0), egui::Align2::RIGHT_CENTER, side, small.clone(), TEXT_SECONDARY);
    let value = pct.map_or("–".to_string(), |v| format!("{v:.0}%"));
    let value = p.text(egui::pos2(inner.left(), inner.top() + 36.0), egui::Align2::LEFT_CENTER, value, egui::FontId::proportional(26.0), TEXT_PRIMARY);
    let room = inner.right() - value.right() - 10.0;
    fit_text(p, egui::pos2(inner.right(), inner.top() + 40.0), egui::Align2::RIGHT_CENTER, below, small, TEXT_MUTED, room);
    let bar = egui::Rect::from_min_max(egui::pos2(inner.left(), inner.bottom() - 6.0), inner.max);
    p.rect_filled(bar, CornerRadius::same(3), series.color().gamma_multiply(0.18));
    let share = shown.clamp(0.0, 100.0) / 100.0;
    if share > 0.0 {
        let full = egui::Rect::from_min_size(bar.min, vec2((bar.width() * share).max(6.0), bar.height()));
        p.rect_filled(full, CornerRadius::same(3), series.color());
    }
    resp.clicked()
}

/// Names on the left, values lined up on the right.
fn fact_card(ui: &mut Ui, title: &str, facts: &[(&str, String)]) {
    card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.label(RichText::new(title).size(15.0).strong());
        ui.add_space(4.0);
        for (i, (name, value)) in facts.iter().enumerate() {
            let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), egui::Sense::hover());
            let p = ui.painter();
            if i > 0 {
                p.hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, BORDER_SUBTLE.gamma_multiply(0.6)));
            }
            let font = egui::FontId::proportional(13.0);
            let name = p.text(rect.left_center(), egui::Align2::LEFT_CENTER, *name, font.clone(), TEXT_SECONDARY);
            fit_text(p, rect.right_center(), egui::Align2::RIGHT_CENTER, value, font, TEXT_PRIMARY, rect.right() - name.right() - 12.0);
        }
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

fn paint_silver_driver_icon_well(
    ui: &mut Ui,
    tex: &egui::TextureHandle,
    box_size: egui::Vec2,
    rounding: u8,
) {
    let (icon_box, _) = ui.allocate_exact_size(box_size, egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(icon_box, CornerRadius::same(rounding), Color32::from_rgb(18, 22, 42));
    let sheen = egui::Rect::from_min_max(icon_box.min, egui::pos2(icon_box.max.x, icon_box.center().y));
    p.rect_filled(
        sheen,
        CornerRadius::same(rounding),
        Color32::from_rgba_unmultiplied(216, 226, 245, 16),
    );
    p.rect_stroke(
        icon_box,
        CornerRadius::same(rounding),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(164, 178, 206, 95)),
        egui::StrokeKind::Inside,
    );
    let inner = icon_box.shrink((box_size.x * 0.13).clamp(3.0, 5.5));
    let ts = tex.size_vec2();
    let draw_rect = if ts.x > 0.0 && ts.y > 0.0 {
        let scale = (inner.width() / ts.x).min(inner.height() / ts.y);
        egui::Rect::from_center_size(inner.center(), ts * scale)
    } else {
        inner
    };
    p.image(
        tex.id(),
        draw_rect,
        egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn driver_silver_texture(app: &TotalControlApp, kind: UpdateKind) -> &egui::TextureHandle {
    let id = &app.snapshot.identity;
    match kind {
        UpdateKind::Bios => {
            if id.vendor_brand() == "MSI" {
                &app.textures.drv_mb_msi_silver
            } else {
                &app.textures.drv_mb_generic_silver
            }
        }
        UpdateKind::Gpu => match id.gpu_vendor_from(app.snapshot.gpu_name.as_deref()) {
            crate::core::hardware::GpuVendor::Nvidia => &app.textures.drv_gpu_nvidia_silver,
            _ => &app.textures.drv_gpu_generic_silver,
        },
        UpdateKind::Wifi => &app.textures.drv_wifi,
        UpdateKind::Lan => &app.textures.drv_ethernet,
        UpdateKind::Bluetooth => &app.textures.drv_bluetooth,
        UpdateKind::Audio => &app.textures.drv_audio,
        UpdateKind::Chipset => match id.cpu_vendor() {
            crate::core::hardware::CpuVendor::Amd => &app.textures.drv_cpu_amd_silver,
            _ => &app.textures.drv_cpu_intel_silver,
        },
        UpdateKind::ManagementEngine => &app.textures.drv_me_silver,
    }
}

fn driver_status_badge(ui: &mut Ui, status: UpdateStatus, checking: bool) {
    if checking && status == UpdateStatus::NotChecked {
        status_pill(ui, "Checking...", NEON_CYAN);
        return;
    }
    match status {
        UpdateStatus::UpToDate => status_pill(ui, "Up to Date", NEON_GREEN),
        UpdateStatus::UpdateAvailable => status_pill(ui, "Update Available", NEON_AMBER),
        UpdateStatus::CheckFailed => status_pill(ui, "Offline — Retry", NEON_BLUE),
        UpdateStatus::NotChecked => status_pill(ui, "Not Checked", TEXT_MUTED),
    }
}

pub fn render_drivers_page(app: &mut TotalControlApp, ui: &mut Ui) {
    let updates_count = app.driver_report.updates_available_count();
    let up_to_date_count = app.driver_report.up_to_date_count();
    let total_items = app.driver_report.items.len();

    // 1. Clean Hero Summary Card
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            paint_silver_driver_icon_well(ui, &app.textures.drv_shield_silver, vec2(40.0, 40.0), 11);
            ui.add_space(6.0);

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Drivers & BIOS").size(20.0).strong().color(TEXT_PRIMARY));
                    ui.add_space(6.0);
                    if app.checking_drivers {
                        status_pill(ui, "Checking Official Catalogs...", NEON_CYAN);
                    } else if updates_count > 0 {
                        status_pill(
                            ui,
                            &format!("{updates_count} Update{} Available", if updates_count == 1 { "" } else { "s" }),
                            NEON_AMBER,
                        );
                        status_pill(ui, &format!("{up_to_date_count} Up to Date"), NEON_GREEN);
                    } else if app.driver_report.online_checked && total_items > 0 {
                        status_pill(ui, "All Drivers & BIOS Up to Date", NEON_GREEN);
                    }
                });
                let checked_tail = app
                    .driver_report
                    .last_checked_at
                    .as_deref()
                    .map(|t| format!(" · Checked at {t}"))
                    .unwrap_or_default();
                let vendor_tag = if app.driver_report.vendor_brand.is_empty() {
                    "Manufacturer"
                } else {
                    &app.driver_report.vendor_brand
                };
                let board_disp = if app.driver_report.is_laptop && !app.driver_report.system_model.trim().is_empty() {
                    format!("{} ({})", app.driver_report.system_model.trim(), app.driver_report.board_model)
                } else {
                    app.driver_report.board_model.clone()
                };
                ui.label(
                    RichText::new(format!(
                        "{board_disp} · Verified against official {vendor_tag}, NVIDIA & Microsoft catalogs{checked_tail}",
                    ))
                    .size(12.0)
                    .color(TEXT_SECONDARY),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let sup_lbl = if app.driver_report.support_label.is_empty() {
                    "Support Page"
                } else {
                    &app.driver_report.support_label
                };
                let sup_url = if app.driver_report.support_url.is_empty() {
                    MSI_SUPPORT_URL
                } else {
                    &app.driver_report.support_url
                };
                let sup_btn = egui::Button::new(RichText::new(sup_lbl).size(12.0).color(TEXT_PRIMARY))
                    .fill(CARD_BG_ALT)
                    .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(9));
                if ui.add(sup_btn).clicked() {
                    let _ = open::that(sup_url);
                }

                let check_lbl = if app.checking_drivers {
                    "Checking..."
                } else {
                    "Check for Updates"
                };
                let check_btn = egui::Button::new(RichText::new(check_lbl).size(12.0).strong().color(TEXT_PRIMARY))
                    .fill(Color32::from_rgba_unmultiplied(34, 211, 238, 46))
                    .stroke(Stroke::new(1.1_f32, NEON_CYAN))
                    .corner_radius(CornerRadius::same(9));
                if ui.add_enabled(!app.checking_drivers, check_btn).clicked() {
                    app.start_driver_scan(true);
                }
            });
        });

        if app.driver_report.firewall_blocked {
            ui.add_space(8.0);
            egui::Frame::NONE
                .fill(Color32::from_rgba_unmultiplied(245, 158, 11, 24))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(245, 158, 11, 140)))
                .corner_radius(CornerRadius::same(9))
                .inner_margin(Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("Firewall blocked internet access for TotalControl.exe (likely simplewall). Allow TotalControl.exe in your firewall, then click 'Check for Updates' above.")
                            .size(12.0)
                            .color(NEON_AMBER),
                    );
                });
        }
        if let Some(dir) = &app.driver_report.last_backup_dir {
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("Rollback backup saved to: {}", dir.display()))
                    .size(11.5)
                    .color(NEON_GREEN),
            );
        }
    });

    ui.add_space(10.0);

    let items = app.driver_report.items.clone();
    if items.is_empty() {
        card_frame().show(ui, |ui| {
            ui.label(
                RichText::new("Reading installed BIOS & driver versions and checking official catalogs...")
                    .size(13.0)
                    .color(NEON_CYAN),
            );
        });
        return;
    }

    // 2. Spotlight Card: Motherboard BIOS (kept clearly separate from Windows drivers)
    if let Some(bios) = items.iter().find(|i| i.kind == UpdateKind::Bios) {
        let bios_update = bios.status == UpdateStatus::UpdateAvailable;
        let border_col = if bios_update {
            Color32::from_rgba_unmultiplied(245, 158, 11, 150)
        } else if bios.status == UpdateStatus::UpToDate {
            Color32::from_rgba_unmultiplied(34, 197, 94, 115)
        } else {
            BORDER_SUBTLE
        };

        egui::Frame::NONE
            .fill(CARD_BG)
            .stroke(Stroke::new(1.2_f32, border_col))
            .corner_radius(CornerRadius::same(14))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                // Header row
                ui.horizontal(|ui| {
                    paint_silver_driver_icon_well(
                        ui,
                        driver_silver_texture(app, UpdateKind::Bios),
                        vec2(34.0, 34.0),
                        9,
                    );
                    ui.add_space(4.0);
                    ui.label(RichText::new("Motherboard BIOS").size(16.0).strong().color(TEXT_PRIMARY));
                    ui.label(
                        RichText::new(format!("· {}", bios.device_name))
                            .size(12.5)
                            .color(TEXT_SECONDARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        driver_status_badge(ui, bios.status, app.checking_drivers);
                    });
                });

                ui.add_space(4.0);
                ui.label(
                    RichText::new(bios.kind.plain_description())
                        .size(12.0)
                        .color(TEXT_SECONDARY),
                );
                ui.add_space(10.0);

                // Side-by-side Installed vs Latest Official BIOS boxes (explicit top-down layout!)
                let avail_w = ui.available_width();
                let gap = 10.0;
                let col_w = ((avail_w - gap) * 0.5).max(160.0);
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;

                    ui.allocate_ui_with_layout(
                        vec2(col_w, 60.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::Frame::NONE
                                .fill(CARD_BG_ALT)
                                .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.set_width((col_w - 26.0).max(120.0));
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new("INSTALLED ON YOUR PC").size(10.0).color(TEXT_MUTED));
                                        ui.add_space(2.0);
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("BIOS {}", bios.installed_version))
                                                    .size(16.0)
                                                    .strong()
                                                    .color(TEXT_PRIMARY),
                                            );
                                            ui.label(
                                                RichText::new(format!("· Released {}", bios.installed_date))
                                                    .size(11.5)
                                                    .color(TEXT_SECONDARY),
                                            );
                                        });
                                    });
                                });
                        },
                    );

                    ui.add_space(gap);

                    ui.allocate_ui_with_layout(
                        vec2(col_w, 60.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            let latest_border = if bios_update {
                                Color32::from_rgba_unmultiplied(245, 158, 11, 130)
                            } else if bios.status == UpdateStatus::UpToDate {
                                Color32::from_rgba_unmultiplied(34, 197, 94, 110)
                            } else {
                                BORDER_SUBTLE
                            };
                            egui::Frame::NONE
                                .fill(CARD_BG_ALT)
                                .stroke(Stroke::new(1.0_f32, latest_border))
                                .corner_radius(CornerRadius::same(10))
                                .inner_margin(Margin::symmetric(12, 8))
                                .show(ui, |ui| {
                                    ui.set_width((col_w - 26.0).max(120.0));
                                    ui.vertical(|ui| {
                                        ui.label(RichText::new("LATEST OFFICIAL (MSI)").size(10.0).color(TEXT_MUTED));
                                        ui.add_space(2.0);
                                        ui.horizontal(|ui| {
                                            let latest_ver_txt = bios
                                                .latest_version
                                                .as_deref()
                                                .map(|v| format!("BIOS {v}"))
                                                .unwrap_or_else(|| {
                                                    if app.checking_drivers {
                                                        "Checking...".into()
                                                    } else {
                                                        "Click Check for Updates".into()
                                                    }
                                                });
                                            let ver_col = if bios_update {
                                                NEON_AMBER
                                            } else if bios.status == UpdateStatus::UpToDate {
                                                NEON_GREEN
                                            } else {
                                                TEXT_SECONDARY
                                            };
                                            ui.label(RichText::new(latest_ver_txt).size(16.0).strong().color(ver_col));
                                            if let Some(dt) = &bios.latest_date {
                                                let size_txt = bios
                                                    .latest_size_mb
                                                    .map(|mb| format!(" · {mb:.1} MB"))
                                                    .unwrap_or_default();
                                                ui.label(
                                                    RichText::new(format!("· {dt}{size_txt}"))
                                                        .size(11.5)
                                                        .color(TEXT_SECONDARY),
                                                );
                                            }
                                        });
                                    });
                                });
                        },
                    );
                });

                if let Some(notes) = &bios.release_notes {
                    ui.add_space(7.0);
                    ui.label(
                        RichText::new(notes)
                            .size(11.5)
                            .color(if bios_update { NEON_AMBER } else { TEXT_SECONDARY }),
                    );
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if let Some(url) = &bios.download_url {
                        let lbl = if bios_update {
                            format!(
                                "Download BIOS {} (Official MSI ZIP)",
                                bios.latest_version.as_deref().unwrap_or("Latest")
                            )
                        } else {
                            "Download Official BIOS ZIP".into()
                        };
                        let dl_btn = egui::Button::new(RichText::new(lbl).size(12.0).strong().color(TEXT_PRIMARY))
                            .fill(if bios_update {
                                Color32::from_rgba_unmultiplied(245, 158, 11, 56)
                            } else {
                                CARD_BG_ALT
                            })
                            .stroke(Stroke::new(
                                1.1_f32,
                                if bios_update { NEON_AMBER } else { BORDER_SUBTLE },
                            ))
                            .corner_radius(CornerRadius::same(8));
                        if ui.add(dl_btn).clicked() {
                            let _ = open::that(url);
                        }
                    }

                    let guide_lbl = if app.show_bios_guide {
                        "Hide USB Update Guide"
                    } else {
                        "How to Update Safely (USB)"
                    };
                    let guide_btn = egui::Button::new(RichText::new(guide_lbl).size(12.0).color(NEON_CYAN))
                        .fill(CARD_BG_ALT)
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(34, 211, 238, 110)))
                        .corner_radius(CornerRadius::same(8));
                    if ui.add(guide_btn).clicked() {
                        app.show_bios_guide = !app.show_bios_guide;
                    }
                });

                if app.show_bios_guide {
                    ui.add_space(8.0);
                    egui::Frame::NONE
                        .fill(Color32::from_rgb(13, 18, 36))
                        .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(34, 211, 238, 95)))
                        .corner_radius(CornerRadius::same(10))
                        .inner_margin(Margin::same(10))
                        .show(ui, |ui| {
                            ui.label(
                                RichText::new("Safe MSI M-Flash Steps (Never flash BIOS inside Windows)")
                                    .size(12.5)
                                    .strong()
                                    .color(NEON_CYAN),
                            );
                            ui.add_space(4.0);
                            for step in [
                                "1. Download the official MSI BIOS ZIP above and extract the BIOS file (e.g. E7D99IMS.AH0) onto a FAT32 USB drive.",
                                "2. Restart your PC and tap Delete repeatedly until the MSI BIOS screen opens.",
                                "3. Click M-Flash -> Yes to reboot into Flash Mode, then select the extracted file on your USB drive.",
                                "4. Do not turn off power while it updates (~2-3 minutes). Your PC will restart automatically when done.",
                            ] {
                                ui.label(RichText::new(step).size(11.5).color(TEXT_SECONDARY));
                            }
                        });
                }
            });
    }

    ui.add_space(12.0);

    // 3. Hardware Drivers Section (2-column modern cards, updates sorted first!)
    ui.horizontal(|ui| {
        ui.label(RichText::new("Hardware Drivers").size(16.0).strong().color(TEXT_PRIMARY));
        ui.add_space(6.0);
        ui.label(
            RichText::new("Updates appear first · Back up any current driver in 1 click before updating")
                .size(11.5)
                .color(TEXT_MUTED),
        );
    });
    ui.add_space(6.0);

    let mut drivers: Vec<DriverItem> = items
        .into_iter()
        .filter(|i| i.kind != UpdateKind::Bios)
        .collect();
    // Sort: Updates Available first, then Up to Date, then others
    drivers.sort_by_key(|d| match d.status {
        UpdateStatus::UpdateAvailable => 0u8,
        UpdateStatus::UpToDate => 1u8,
        UpdateStatus::CheckFailed => 2u8,
        UpdateStatus::NotChecked => 3u8,
    });

    let avail_w = ui.available_width();
    let gap = 10.0;
    let card_w = ((avail_w - gap) * 0.5).max(260.0);

    for pair in drivers.chunks(2) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for (col_idx, item) in pair.iter().enumerate() {
                if col_idx == 1 {
                    ui.add_space(gap);
                }
                ui.allocate_ui_with_layout(
                    vec2(card_w, 10.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        render_single_driver_card(app, ui, item, card_w);
                    },
                );
            }
        });
        ui.add_space(10.0);
    }
}

fn render_single_driver_card(app: &mut TotalControlApp, ui: &mut Ui, item: &DriverItem, card_w: f32) {
    let is_update = item.status == UpdateStatus::UpdateAvailable;
    let border_col = if is_update {
        Color32::from_rgba_unmultiplied(245, 158, 11, 145)
    } else if item.status == UpdateStatus::UpToDate {
        Color32::from_rgba_unmultiplied(64, 86, 140, 110)
    } else {
        BORDER_SUBTLE
    };

    egui::Frame::NONE
        .fill(CARD_BG)
        .stroke(Stroke::new(1.1_f32, border_col))
        .corner_radius(CornerRadius::same(13))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width((card_w - 26.0).max(220.0));
            ui.vertical(|ui| {
                // Row 1: Brushed-Silver 3D Icon + Plain-English Name + Status Pill
                ui.horizontal(|ui| {
                    let icon_w = if item.kind == UpdateKind::Gpu { 44.0 } else { 32.0 };
                    paint_silver_driver_icon_well(
                        ui,
                        driver_silver_texture(app, item.kind),
                        vec2(icon_w, 32.0),
                        8,
                    );
                    ui.add_space(5.0);
                    ui.label(RichText::new(item.kind.label()).size(14.0).strong().color(TEXT_PRIMARY));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        driver_status_badge(ui, item.status, app.checking_drivers);
                    });
                });

                ui.add_space(5.0);
                // Row 2: Plain-English description + actual hardware model
                ui.label(
                    RichText::new(item.kind.plain_description())
                        .size(11.5)
                        .color(TEXT_SECONDARY),
                );
                ui.label(
                    RichText::new(&item.device_name)
                        .size(10.5)
                        .color(TEXT_MUTED),
                );

                ui.add_space(8.0);
                // Row 3: Clear side-by-side Installed vs Latest comparison box
                egui::Frame::NONE
                    .fill(CARD_BG_ALT)
                    .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(64, 80, 128, 70)))
                    .corner_radius(CornerRadius::same(9))
                    .inner_margin(Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        let inner_w = ui.available_width();
                        let half = ((inner_w - 8.0) * 0.5).max(95.0);
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.allocate_ui_with_layout(
                                vec2(half, 42.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.label(RichText::new("INSTALLED").size(9.5).color(TEXT_MUTED));
                                    ui.label(
                                        RichText::new(&item.installed_version)
                                            .size(12.5)
                                            .strong()
                                            .color(TEXT_PRIMARY),
                                    );
                                    ui.label(RichText::new(&item.installed_date).size(10.5).color(TEXT_SECONDARY));
                                },
                            );

                            ui.add_space(8.0);

                            ui.allocate_ui_with_layout(
                                vec2(half, 42.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.label(
                                        RichText::new(format!("LATEST ({})", item.source_name.to_uppercase()))
                                            .size(9.5)
                                            .color(TEXT_MUTED),
                                    );
                                    let latest_ver = item.latest_version.as_deref().unwrap_or(if app.checking_drivers {
                                        "Checking..."
                                    } else {
                                        "—"
                                    });
                                    let ver_col = if is_update {
                                        NEON_AMBER
                                    } else if item.status == UpdateStatus::UpToDate {
                                        NEON_GREEN
                                    } else {
                                        TEXT_SECONDARY
                                    };
                                    ui.label(RichText::new(latest_ver).size(12.5).strong().color(ver_col));
                                    let latest_dt = item.latest_date.as_deref().unwrap_or(if item.status == UpdateStatus::UpToDate {
                                        "Current"
                                    } else {
                                        "—"
                                    });
                                    ui.label(RichText::new(latest_dt).size(10.5).color(TEXT_SECONDARY));
                                },
                            );
                        });
                    });

                ui.add_space(8.0);
                // Row 4: Clean actions (one-click managed Update Now + rollback backup + optional link)
                ui.horizontal(|ui| {
                    let is_installing_this = app.installing_driver == Some(item.kind);
                    let any_installing = app.installing_driver.is_some();
                    let can_auto_install = is_update
                        && (item.catalog_update_id.is_some()
                            || (item.kind == UpdateKind::Gpu
                                && item
                                    .download_url
                                    .as_deref()
                                    .map(|u| u.to_ascii_lowercase().ends_with(".exe"))
                                    .unwrap_or(false)));

                    if can_auto_install {
                        let lbl = if is_installing_this {
                            "Updating..."
                        } else {
                            "Update Now"
                        };
                        let upd_btn = egui::Button::new(
                            RichText::new(lbl).size(11.5).strong().color(TEXT_PRIMARY),
                        )
                        .fill(Color32::from_rgba_unmultiplied(245, 158, 11, 68))
                        .stroke(Stroke::new(1.1_f32, NEON_AMBER))
                        .corner_radius(CornerRadius::same(7));
                        if ui
                            .add_enabled(!any_installing, upd_btn)
                            .on_hover_text(
                                "Automatically backs up your current driver, downloads the official signed update, and installs it",
                            )
                            .clicked()
                        {
                            app.start_driver_install(item.clone());
                        }
                    }

                    if let Some(url) = &item.download_url {
                        let btn_txt = if can_auto_install {
                            "Catalog"
                        } else if is_update {
                            "Get Update"
                        } else {
                            "Official Link"
                        };
                        let highlight = is_update && !can_auto_install;
                        let btn = egui::Button::new(
                            RichText::new(btn_txt)
                                .size(11.5)
                                .color(if highlight { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                        )
                        .fill(if highlight {
                            Color32::from_rgba_unmultiplied(245, 158, 11, 52)
                        } else {
                            CARD_BG_ALT
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if highlight { NEON_AMBER } else { BORDER_SUBTLE },
                        ))
                        .corner_radius(CornerRadius::same(7));
                        if ui.add(btn).clicked() {
                            let _ = open::that(url);
                        }
                    }

                    if let Some(inf) = &item.inf_name {
                        let bk_btn = egui::Button::new(RichText::new("Backup Current").size(11.5).color(TEXT_SECONDARY))
                            .fill(CARD_BG_ALT)
                            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .corner_radius(CornerRadius::same(7));
                        if ui
                            .add(bk_btn)
                            .on_hover_text("Saves a rollback copy of your current working driver before you update")
                            .clicked()
                        {
                            match driver_checker::backup_driver_before_update(inf) {
                                Ok(path) => {
                                    app.driver_report.last_backup_dir = Some(path.clone());
                                    app.notify(format!("Saved backup of {} to {}", item.kind.label(), path.display()));
                                }
                                Err(e) => app.notify(format!("Backup needs Run as Administrator: {e}")),
                            }
                        }
                    }
                });
            });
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
                    app.restore_fans_to_default();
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
        if ui
            .checkbox(
                &mut app.config.turn_off_rgb_on_sleep,
                "Turn off DDR5 RAM & Motherboard RGB when PC goes to Sleep (auto-restores on Wake)",
            )
            .changed()
        {
            dirty = true;
        }
        if dirty {
            app.mark_dirty();
        }
    });

    ui.add_space(10.0);

    // 2. Startup & System Tray
    card_frame().show(ui, |ui| {
        ui.label(RichText::new("System Tray & Windows Startup").size(15.0).strong());
        ui.label(
            RichText::new("Keep Total Control running quietly in the System Tray so fans, RGB, and Phone Monitor never stop.")
                .size(12.0)
                .color(TEXT_SECONDARY),
        );
        ui.add_space(8.0);

        ui.horizontal(|ui| {
            let mut start_win = app.config.start_with_windows;
            if neon_toggle(ui, &mut start_win).changed() {
                let res = std::env::current_exe()
                    .map_err(|e| format!("current_exe: {e}"))
                    .and_then(|exe| crate::core::autostart::set_autostart(start_win, &exe));
                match res {
                    Ok(()) => {
                        app.config.start_with_windows = start_win;
                        app.mark_dirty();
                        if start_win {
                            app.notify("Start with Windows ENABLED (starts minimized to System Tray, elevated, no UAC prompt).");
                        } else {
                            app.notify("Start with Windows DISABLED (scheduled logon task removed).");
                        }
                    }
                    Err(e) => {
                        app.notify(e);
                    }
                }
            }
            ui.label(
                RichText::new("Start with Windows (minimized to System Tray, elevated — no UAC prompt)")
                    .strong(),
            );
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if neon_toggle(ui, &mut app.config.minimize_to_tray).changed() {
                app.mark_dirty();
                if app.config.minimize_to_tray {
                    app.notify("Close button [X] now hides Total Control to the System Tray.");
                } else {
                    app.notify("Close button [X] will now completely exit Total Control.");
                }
            }
            ui.label(RichText::new("Hide to System Tray when clicking Close [X] (use tray right-click -> Quit to exit)").strong());
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if neon_toggle(ui, &mut app.config.low_gpu_mode).changed() {
                app.mark_dirty();
                if app.config.low_gpu_mode {
                    app.notify("Low-GPU / Lite Mode ENABLED — fans now use a static 1 Hz radial gauge (~0% GPU).");
                } else {
                    app.notify("Low-GPU / Lite Mode DISABLED — full rotating fans & smooth tab transitions active.");
                }
            }
            ui.label(
                RichText::new("Low-GPU / Lite Mode (static radial fan gauge, 1 Hz UI — ideal for older laptops)")
                    .strong(),
            );
        });
        ui.label(
            RichText::new("Auto-Sleep is always active: animations pause automatically to ~0% GPU whenever minimized, hidden to tray, or unfocused.")
                .size(11.5)
                .color(TEXT_MUTED),
        );

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            let quit_btn = egui::Button::new(RichText::new("Quit Total Control Completely").size(12.0).color(NEON_RED))
                .fill(Color32::from_rgba_unmultiplied(239, 68, 68, 22))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(239, 68, 68, 120)))
                .corner_radius(CornerRadius::same(8));
            if ui.add(quit_btn).clicked() {
                app.request_full_quit(ui.ctx());
            }
            ui.label(
                RichText::new("Right-clicking the System Tray icon also lets you switch Cooling modes or Quit.")
                    .size(11.5)
                    .color(TEXT_MUTED),
            );
        });
    });

    ui.add_space(10.0);

    // 3. Built-in In-App Updater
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
            if ui.button("Open Error Log").clicked() {
                let log_path = crate::core::logger::default_log_path();
                if log_path.exists() {
                    let _ = open::that(&log_path);
                } else if let Some(dir) = log_path.parent() {
                    let _ = std::fs::create_dir_all(dir);
                    let _ = open::that(dir);
                }
            }
        });
        ui.label(
            RichText::new(format!("Error & diagnostics log: {}", crate::core::logger::default_log_path().display()))
                .size(11.0)
                .color(TEXT_MUTED),
        );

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

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> (HardwareSnapshot, Vec<(f32, TelemetryPoint)>) {
        let s = HardwareSnapshot {
            cpu_usage_pct: 31.0,
            cpu_temp_c: Some(62.0),
            ram_usage_pct: 70.0,
            ram_used_gb: 44.6,
            ram_total_gb: 63.8,
            gpu_name: Some("NVIDIA GeForce RTX 4070 Ti SUPER".into()),
            gpu_usage_pct: Some(48.0),
            gpu_temp_c: Some(55.0),
            gpu_power_w: Some(141.0),
            vram_used_mb: Some(7400.0),
            vram_total_mb: Some(16376.0),
            ..Default::default()
        };
        let points = (0..200).rev().map(|ago| {
            let t = ago as f32;
            let point = TelemetryPoint {
                cpu_pct: 31.0 + 14.0 * (t / 5.0).sin() + if ago % 47 == 9 { 45.0 } else { 0.0 },
                gpu_pct: 48.0 + 22.0 * (t / 17.0).sin(),
                ram_pct: 70.0 - t * 0.03,
                vram_pct: 45.0 - (t / 40.0).floor() * 4.0,
                cpu_temp_c: 62.0,
                gpu_temp_c: 55.0,
            };
            (t, point)
        });
        (s, points.collect())
    }

    #[test]
    fn performance_page_draws_with_and_without_data() {
        let (snapshot, points) = sample();
        let ctx = egui::Context::default();
        for (s, p, mut focus) in [(&snapshot, &points[..], None), (&snapshot, &points[..], Some(MetricSeries::Vram)), (&HardwareSnapshot::default(), &[][..], None)] {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| performance_page(ui, s, p, &mut ChartWindow::OneMin, &mut focus, [31.0, 70.0, 48.0, 45.0], 1.6));
            });
        }
    }

    /// `TC_SHOTS=<folder> cargo test live_page_pictures -- --ignored`
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn live_page_pictures() {
        let folder = std::path::PathBuf::from(std::env::var("TC_SHOTS").unwrap());
        let (s, points) = sample();
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        let mut textures = Default::default();
        for (name, mut focus, pointer) in [("live", None, Some(egui::pos2(760.0, 200.0))), ("live-one", Some(MetricSeries::Gpu), None)] {
            crate::ui::snapshot::save(&ctx, &mut textures, &folder.join(format!("{name}.png")), vec2(1100.0, 740.0), 1.5, pointer, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| performance_page(ui, &s, &points, &mut ChartWindow::OneMin, &mut focus, [31.0, 70.0, 48.0, 45.0], 1.6));
            });
        }
        // The sizes the Dashboard uses, smallest and usual window
        for (name, width) in [("dash", 700.0), ("dash-small", 440.0)] {
            crate::ui::snapshot::save(&ctx, &mut textures, &folder.join(format!("{name}.png")), vec2(width + 16.0, 200.0), 1.5, None, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| paint_performance_chart(ui, &points, 184.0, 60, None, 1.6));
            });
        }
    }
}
