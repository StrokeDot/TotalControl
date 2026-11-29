//! Main Total Control Dashboard matching the owner's dark-neon aesthetic:
//! real logo, glowing PANDORA tower, 4 simultaneously animated fans, detailed motherboard RGB,
//! clickable per-stick animated 2x32 GB DDR5 RAM RGB, Phone Monitor, and Live Performance.

use crate::core::engine::CoolingMode;
use crate::core::rgb::RgbEffect;
use crate::ui::charts::paint_performance_chart;
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::logo::{
    card_header_title, interactive_ram_preview, neon_toggle, paint_gradient_bar,
    paint_header_ribbon, paint_logo_image, paint_mini_fan, paint_motherboard_preview,
    paint_status_dot, phone_feature_row, status_pill,
};
use crate::ui::theme::{
    self, BORDER_GLOW_CYAN, BORDER_GLOW_PURPLE, BORDER_SUBTLE, CARD_BG, CARD_BG_ALT, NEON_AMBER,
    NEON_BLUE, NEON_CYAN, NEON_GREEN, NEON_PINK, NEON_PURPLE, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY, card_frame, phone_frame,
};
use crate::ui::{ChartWindow, NavPage, TotalControlApp};
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Ui, vec2};

pub fn render_dashboard(app: &mut TotalControlApp, ui: &mut Ui) {
    let time = ui.input(|i| i.time);

    // 1. Hero banner with owner's real logo, flowing rainbow wave (right side), and Active Profile
    render_hero_banner(app, ui, time);
    ui.add_space(9.0);

    // Elevation banner when running non-elevated
    if !app.snapshot.is_elevated {
        egui::Frame::NONE
            .fill(Color32::from_rgb(38, 28, 16))
            .stroke(Stroke::new(1.0_f32, NEON_AMBER))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 7))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Standard Mode: CPU temp, motherboard fans (NCT6687D), and DDR5 RAM RGB need Administrator access for PawnIO.")
                            .size(12.0)
                            .color(NEON_AMBER),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Relaunch as Administrator").clicked() {
                            match crate::core::hardware::win_sys::relaunch_as_admin() {
                                Ok(()) => std::process::exit(0),
                                Err(e) => app.notify(e),
                            }
                        }
                    });
                });
            });
        ui.add_space(9.0);
    }

    // 2. Top system summary strip: PANDORA | CPU | GPU | RAM | MB & BIOS (NO Storage)
    render_top_metrics_strip(app, ui);
    ui.add_space(10.0);

    // 3. Main middle grid: Left (4 Animated Fans) | Center (Motherboard + Interactive RAM RGB) | Right (Phone Monitor)
    let avail = ui.available_width();
    let phone_w = (avail * 0.235).clamp(225.0, 275.0);
    let remaining = (avail - phone_w - 20.0).max(520.0);
    let left_w = remaining * 0.49;
    let center_w = remaining - left_w;

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            vec2(left_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| render_cooling_card(app, ui, time),
        );
        ui.add_space(10.0);

        ui.allocate_ui_with_layout(
            vec2(center_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                render_motherboard_rgb_card(app, ui, time);
                ui.add_space(10.0);
                render_ram_rgb_card(app, ui, time);
            },
        );
        ui.add_space(10.0);

        ui.allocate_ui_with_layout(
            vec2(phone_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| render_phone_card(app, ui),
        );
    });

    ui.add_space(10.0);

    // 4. Bottom full-width Live Performance graph + 4 glowing stat tiles (CPU, GPU, RAM, VRAM)
    render_live_performance_card(app, ui);
}

fn render_hero_banner(app: &mut TotalControlApp, ui: &mut Ui, time: f64) {
    let width = ui.available_width();
    let (banner_rect, _) = ui.allocate_exact_size(vec2(width, 68.0), egui::Sense::hover());

    let painter = ui.painter();
    painter.rect_filled(banner_rect, CornerRadius::same(16), Color32::from_rgb(13, 16, 33));
    painter.rect_stroke(
        banner_rect,
        CornerRadius::same(16),
        Stroke::new(1.0_f32, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
    paint_header_ribbon(painter, banner_rect.shrink(4.0), time);

    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(banner_rect.shrink2(vec2(16.0, 8.0)))
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );

    let (logo_rect, _) = child.allocate_exact_size(vec2(48.0, 48.0), egui::Sense::hover());
    paint_logo_image(child.painter(), logo_rect, &app.logo_tex, true);
    child.add_space(10.0);

    child.vertical(|ui| {
        ui.label(RichText::new("Total Control").size(22.0).strong().color(TEXT_PRIMARY));
        ui.label(
            RichText::new("Your PC. Lights. Cooling. Performance. All in one place.")
                .size(12.0)
                .color(TEXT_SECONDARY),
        );
    });

    child.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        egui::Frame::NONE
            .fill(Color32::from_rgba_unmultiplied(15, 19, 38, 232))
            .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.vertical(|ui| {
                    ui.label(RichText::new("Active Profile").size(10.5).color(TEXT_MUTED));
                    ui.horizontal(|ui| {
                        let current = app.config.active_profile.clone();
                        let names: Vec<String> =
                            app.config.profiles.iter().map(|p| p.name.clone()).collect();
                        let mut selected = current.clone();
                        egui::ComboBox::from_id_salt("hero_profile_combo")
                            .selected_text(RichText::new(&selected).strong())
                            .width(150.0)
                            .show_ui(ui, |ui| {
                                for n in &names {
                                    ui.selectable_value(&mut selected, n.clone(), n);
                                }
                            });
                        if selected != current {
                            app.config.active_profile = selected;
                            app.mark_dirty();
                            if app.config.enable_rgb_control && !app.snapshot.conflicts.has_rgb_conflict() {
                                app.apply_motherboard_rgb(false);
                                app.apply_ram_rgb(false);
                            }
                        }
                        if ui.button("+").on_hover_text("Manage profiles").clicked() {
                            app.page = NavPage::Profiles;
                        }
                    });
                });
            });
    });
}

fn render_top_metrics_strip(app: &mut TotalControlApp, ui: &mut Ui) {
    let s = &app.snapshot;
    let cpu_temp = s.cpu_temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "--°C".into());
    let gpu_temp = s.gpu_temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "--°C".into());
    let gpu_pct = s.gpu_usage_pct.unwrap_or(0.0);
    let mut check_drivers = false;

    card_frame().show(ui, |ui| {
        ui.columns(5, |cols| {
            // 1. PANDORA PC Card with custom gaming tower illustration
            cols[0].horizontal(|ui| {
                let (tower_rect, _) = ui.allocate_exact_size(vec2(46.0, 50.0), egui::Sense::hover());
                paint_icon(ui.painter(), tower_rect, IconKind::PcTower, NEON_CYAN);
                ui.add_space(4.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(&s.identity.computer_name).size(15.0).strong().color(TEXT_PRIMARY));
                    ui.horizontal(|ui| {
                        paint_status_dot(ui, NEON_GREEN);
                        ui.label(RichText::new("Online").size(12.0).color(NEON_GREEN).strong());
                    });
                    ui.label(RichText::new("MS-7D99 · i7-14700KF").size(10.5).color(TEXT_MUTED));
                });
            });

            // 2. CPU
            cols[1].vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("CPU").size(12.0).color(TEXT_SECONDARY).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{:.0}%", s.cpu_usage_pct)).size(12.0).color(NEON_CYAN));
                    });
                });
                ui.label(RichText::new(cpu_temp).size(22.0).strong().color(TEXT_PRIMARY));
                paint_gradient_bar(ui, s.cpu_usage_pct / 100.0, 6.0, NEON_CYAN, NEON_BLUE);
            });

            // 3. GPU
            cols[2].vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("GPU").size(12.0).color(TEXT_SECONDARY).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{gpu_pct:.0}%")).size(12.0).color(NEON_BLUE));
                    });
                });
                ui.label(RichText::new(gpu_temp).size(22.0).strong().color(TEXT_PRIMARY));
                paint_gradient_bar(ui, gpu_pct / 100.0, 6.0, NEON_BLUE, NEON_PURPLE);
            });

            // 4. RAM (2x32 GB)
            cols[3].vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("RAM").size(12.0).color(TEXT_SECONDARY).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(format!("{:.1} / {:.0} GB", s.ram_used_gb, s.ram_total_gb))
                                .size(11.0)
                                .color(TEXT_MUTED),
                        );
                    });
                });
                ui.label(
                    RichText::new(format!("{:.0}%", s.ram_usage_pct))
                        .size(22.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                paint_gradient_bar(ui, s.ram_usage_pct / 100.0, 6.0, NEON_PURPLE, NEON_PINK);
            });

            // 5. Motherboard & BIOS Updates (Storage excluded per owner preference)
            cols[4].vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("MB & BIOS").size(12.0).color(TEXT_SECONDARY).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Check").clicked() {
                            check_drivers = true;
                        }
                    });
                });
                ui.label(
                    RichText::new(format!("BIOS {}", s.identity.bios_version))
                        .size(18.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new("PRO B760M-A · 2x32 GB DDR5")
                        .size(10.5)
                        .color(NEON_CYAN),
                );
            });
        });
    });

    if check_drivers {
        app.page = NavPage::DriversAndBios;
        app.start_driver_scan(true);
    }
}

fn render_cooling_card(app: &mut TotalControlApp, ui: &mut Ui, time: f64) {
    card_frame().show(ui, |ui| {
        // Card title row
        ui.horizontal(|ui| {
            card_header_title(ui, IconKind::Fan, NEON_CYAN, "Cooling (Fans)", 15.5);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Curves >").clicked() {
                    app.page = NavPage::Cooling;
                }
            });
        });
        ui.add_space(6.0);

        // Compact status + Auto Mode row
        let fan_count = app.snapshot.fans.len();
        ui.horizontal(|ui| {
            let (state_text, state_col) = if app.snapshot.emergency_cooling {
                ("Thermal Boost 100%", theme::NEON_RED)
            } else if app.config.enable_fan_control && !app.snapshot.conflicts.fancontrol_running {
                ("Auto In Control", NEON_GREEN)
            } else {
                ("Monitor Only (Safe)", NEON_CYAN)
            };
            status_pill(ui, &format!("{fan_count} Fans · {state_text}"), state_col);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut mode = app.config.active_profile().cooling_mode;
                let prev = mode;
                egui::ComboBox::from_id_salt("dash_cooling_mode")
                    .selected_text(mode.label())
                    .width(136.0)
                    .show_ui(ui, |ui| {
                        for m in CoolingMode::ALL {
                            ui.selectable_value(&mut mode, m, m.label());
                        }
                    });
                if mode != prev {
                    app.config.active_profile_mut().cooling_mode = mode;
                    app.mark_dirty();
                }
                ui.label(RichText::new("Mode").size(11.0).color(TEXT_MUTED));
            });
        });

        if app.snapshot.conflicts.fancontrol_running {
            ui.add_space(5.0);
            ui.label(
                RichText::new("Note: FanControl.Service is active — showing live targets safely without conflicting.")
                    .size(11.0)
                    .color(NEON_AMBER),
            );
        }

        ui.add_space(8.0);

        if app.snapshot.fans.is_empty() {
            ui.label(
                RichText::new("Probing NCT6687D & RTX 4070 Ti SUPER fans (run elevated for motherboard fans).")
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
        } else {
            // 2-column grid showing ALL detected fans animated simultaneously!
            let avail_w = ui.available_width();
            let tile_w = ((avail_w - 8.0) * 0.5).max(165.0);

            egui::Grid::new("dash_animated_fans_grid")
                .num_columns(2)
                .spacing(vec2(8.0, 8.0))
                .show(ui, |ui| {
                    for (idx, fan) in app.snapshot.fans.iter().enumerate() {
                        let accent = if fan.is_gpu { NEON_BLUE } else { NEON_CYAN };
                        let border_col = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 85);

                        egui::Frame::NONE
                            .fill(CARD_BG_ALT)
                            .stroke(Stroke::new(1.0_f32, border_col))
                            .corner_radius(CornerRadius::same(11))
                            .inner_margin(Margin::symmetric(9, 8))
                            .show(ui, |ui| {
                                ui.set_width((tile_w - 20.0).max(140.0));
                                ui.horizontal(|ui| {
                                    let (wheel_rect, _) =
                                        ui.allocate_exact_size(vec2(48.0, 48.0), egui::Sense::hover());
                                    paint_mini_fan(
                                        ui.painter(),
                                        wheel_rect,
                                        time,
                                        fan.rpm,
                                        fan.target_percent,
                                        accent,
                                    );
                                    ui.add_space(4.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(&fan.label)
                                                .size(12.5)
                                                .strong()
                                                .color(TEXT_PRIMARY),
                                        );
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!("{} RPM", fan.rpm))
                                                    .size(11.5)
                                                    .color(TEXT_SECONDARY),
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(format!("{:.0}%", fan.target_percent))
                                                            .size(12.0)
                                                            .strong()
                                                            .color(accent),
                                                    );
                                                },
                                            );
                                        });
                                        ui.add_space(3.0);
                                        paint_gradient_bar(
                                            ui,
                                            fan.target_percent / 100.0,
                                            5.5,
                                            accent,
                                            NEON_PURPLE,
                                        );
                                    });
                                });
                            });

                        if idx % 2 == 1 {
                            ui.end_row();
                        }
                    }
                });
        }
    });
}

fn render_motherboard_rgb_card(app: &mut TotalControlApp, ui: &mut Ui, time: f64) {
    let mut apply_needed = false;
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            card_header_title(ui, IconKind::Motherboard, NEON_CYAN, "Motherboard Lighting", 15.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mb = &mut app.config.active_profile_mut().motherboard_rgb;
                if neon_toggle(ui, &mut mb.enabled).changed() {
                    apply_needed = true;
                }
                if ui.small_button("Headers >").clicked() {
                    app.page = NavPage::LightingMotherboard;
                }
            });
        });
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let preview_cfg = app.config.active_profile().motherboard_rgb.clone();
            let (rect, _) = ui.allocate_exact_size(vec2(126.0, 86.0), egui::Sense::hover());
            paint_motherboard_preview(ui.painter(), rect, &preview_cfg, time, &app.logo_tex);

            ui.add_space(8.0);
            ui.vertical(|ui| {
                let mb = &mut app.config.active_profile_mut().motherboard_rgb;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Effect").size(11.5).color(TEXT_SECONDARY));
                    let prev = mb.effect;
                    egui::ComboBox::from_id_salt("dash_mb_effect")
                        .selected_text(mb.effect.label())
                        .width(116.0)
                        .show_ui(ui, |ui| {
                            for e in RgbEffect::ALL {
                                ui.selectable_value(&mut mb.effect, e, e.label());
                            }
                        });
                    if mb.effect != prev {
                        apply_needed = true;
                    }
                    if ui.color_edit_button_srgb(&mut mb.color).on_hover_text("Primary color").changed() {
                        apply_needed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Speed").size(11.5).color(TEXT_SECONDARY));
                    if ui.add(egui::Slider::new(&mut mb.speed, 0..=100).suffix("%")).changed() {
                        apply_needed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Bright").size(11.5).color(TEXT_SECONDARY));
                    if ui.add(egui::Slider::new(&mut mb.brightness, 0..=100).suffix("%")).changed() {
                        apply_needed = true;
                    }
                });
            });
        });
    });

    if apply_needed {
        app.mark_dirty();
        if app.config.enable_rgb_control {
            app.apply_motherboard_rgb(false);
        }
    }
}

fn render_ram_rgb_card(app: &mut TotalControlApp, ui: &mut Ui, time: f64) {
    app.config.active_profile_mut().ensure_ram_sticks(2);

    let mut apply_needed = false;
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            card_header_title(ui, IconKind::Ram, NEON_PURPLE, "RAM Lighting (2x32 GB)", 15.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Full >").on_hover_text("Open full RAM RGB page").clicked() {
                    app.page = NavPage::LightingRam;
                }
                let prof = app.config.active_profile_mut();
                let sync_all = prof.ram_sync_all;
                let selected = app.selected_ram_stick.min(prof.ram_sticks.len().saturating_sub(1));
                let power_ref = if sync_all {
                    &mut prof.ram_rgb.enabled
                } else {
                    &mut prof.ram_sticks[selected].enabled
                };
                if neon_toggle(ui, power_ref).changed() {
                    apply_needed = true;
                }
                if ui.checkbox(&mut prof.ram_sync_all, "Sync").on_hover_text("Sync all sticks or color each stick individually").changed() {
                    apply_needed = true;
                }
            });
        });
        ui.add_space(6.0);

        let sticks_snapshot = app.config.active_profile().ram_sticks.clone();
        let synced_snapshot = app.config.active_profile().ram_rgb.clone();
        let sync_all = app.config.active_profile().ram_sync_all;

        ui.horizontal(|ui| {
            // Interactive clickable 4-slot DDR5 bay with 2x32 GB sticks & selection animation!
            if interactive_ram_preview(
                ui,
                vec2(126.0, 96.0),
                &sticks_snapshot,
                &synced_snapshot,
                sync_all,
                &mut app.selected_ram_stick,
                time,
            ) && app.config.active_profile().ram_sync_all
            {
                app.config.active_profile_mut().ram_sync_all = false;
                app.mark_dirty();
            }

            ui.add_space(8.0);
            ui.vertical(|ui| {
                let prof = app.config.active_profile_mut();
                let stick_count = prof.ram_sticks.len().max(1);
                if app.selected_ram_stick >= stick_count {
                    app.selected_ram_stick = 0;
                }

                // Quick per-stick selector pills right next to the animated sticks
                ui.horizontal(|ui| {
                    if prof.ram_sync_all {
                        ui.label(RichText::new("All Sticks Synced").size(11.5).strong().color(NEON_PURPLE));
                    } else {
                        for i in 0..stick_count {
                            let active = app.selected_ram_stick == i;
                            let slot_lbl = match (stick_count, i) {
                                (2, 0) => "Stick 1 (A2)",
                                (2, 1) => "Stick 2 (B2)",
                                _ => match i {
                                    0 => "S1",
                                    1 => "S2",
                                    2 => "S3",
                                    _ => "S4",
                                },
                            };
                            let btn = egui::Button::new(
                                RichText::new(slot_lbl)
                                    .size(11.0)
                                    .color(if active { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                            )
                            .fill(if active { Color32::from_rgb(38, 30, 82) } else { CARD_BG_ALT })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if active { NEON_CYAN } else { BORDER_SUBTLE },
                            ))
                            .corner_radius(CornerRadius::same(7));
                            if ui.add(btn).clicked() {
                                app.selected_ram_stick = i;
                            }
                        }
                    }
                });

                let target_zone = if prof.ram_sync_all {
                    &mut prof.ram_rgb
                } else {
                    &mut prof.ram_sticks[app.selected_ram_stick]
                };

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Effect").size(11.5).color(TEXT_SECONDARY));
                    let prev = target_zone.effect;
                    egui::ComboBox::from_id_salt("dash_ram_effect")
                        .selected_text(target_zone.effect.label())
                        .width(110.0)
                        .show_ui(ui, |ui| {
                            for e in RgbEffect::ALL {
                                ui.selectable_value(&mut target_zone.effect, e, e.label());
                            }
                        });
                    if target_zone.effect != prev {
                        apply_needed = true;
                    }
                    if ui
                        .color_edit_button_srgb(&mut target_zone.color)
                        .on_hover_text("Pick color for selected RAM stick")
                        .changed()
                    {
                        apply_needed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Speed").size(11.5).color(TEXT_SECONDARY));
                    if ui.add(egui::Slider::new(&mut target_zone.speed, 0..=100).suffix("%")).changed() {
                        apply_needed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Bright").size(11.5).color(TEXT_SECONDARY));
                    if ui.add(egui::Slider::new(&mut target_zone.brightness, 0..=100).suffix("%")).changed() {
                        apply_needed = true;
                    }
                });
            });
        });
    });

    if apply_needed {
        app.mark_dirty();
        if app.config.enable_rgb_control {
            app.apply_ram_rgb(false);
        }
    }
}

fn render_phone_card(app: &mut TotalControlApp, ui: &mut Ui) {
    let connected = app.phone.is_phone_connected();
    let running = app.phone.is_running();

    phone_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
            paint_icon(ui.painter(), icon_rect, IconKind::Phone, NEON_CYAN);
            ui.vertical(|ui| {
                ui.label(RichText::new("Connected Phone").size(11.0).color(TEXT_MUTED));
                let (status_str, col) = if connected {
                    ("My Phone (Android)", NEON_GREEN)
                } else if running {
                    ("Ready on Port 8574", NEON_CYAN)
                } else {
                    ("Server Stopped", NEON_AMBER)
                };
                ui.horizontal(|ui| {
                    paint_status_dot(ui, col);
                    ui.label(RichText::new(status_str).size(12.0).color(col).strong());
                });
            });
        });

        ui.add_space(8.0);
        ui.label(RichText::new("Phone Monitoring").size(15.5).strong().color(TEXT_PRIMARY));
        ui.label(
            RichText::new("Live PC performance on your PC Pulse Android app.")
                .size(11.5)
                .color(TEXT_SECONDARY),
        );
        ui.add_space(8.0);

        phone_feature_row(ui, "Real-time system stats", running);
        ui.add_space(5.0);
        phone_feature_row(ui, "Temps, usage & fan speeds", running);
        ui.add_space(5.0);
        phone_feature_row(ui, "Lighting & profile status", running);
        ui.add_space(5.0);
        phone_feature_row(ui, "High-temp alerts", app.config.alerts.enabled);
        ui.add_space(10.0);

        let btn = egui::Button::new(
            RichText::new("Open Phone Pairing & QR")
                .size(12.0)
                .strong()
                .color(TEXT_PRIMARY),
        )
        .fill(Color32::from_rgb(35, 45, 88))
        .stroke(Stroke::new(1.0_f32, BORDER_GLOW_CYAN))
        .corner_radius(CornerRadius::same(10))
        .min_size(vec2(ui.available_width(), 32.0));

        if ui.add(btn).clicked() {
            app.page = NavPage::PhoneMonitor;
        }
    });
}

fn render_live_performance_card(app: &mut TotalControlApp, ui: &mut Ui) {
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            card_header_title(ui, IconKind::Chart, NEON_CYAN, "Live Performance", 15.5);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for w in ChartWindow::ALL.into_iter().rev() {
                    let active = app.chart_window == w;
                    let btn = egui::Button::new(
                        RichText::new(w.label())
                            .size(11.5)
                            .color(if active { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                    )
                    .fill(if active { theme::NAV_ACTIVE_BG } else { CARD_BG_ALT })
                    .stroke(Stroke::new(1.0_f32, if active { NEON_PURPLE } else { BORDER_SUBTLE }))
                    .corner_radius(CornerRadius::same(8));
                    if ui.add(btn).clicked() {
                        app.chart_window = w;
                    }
                }
            });
        });

        ui.add_space(6.0);
        let avail = ui.available_width();
        let tiles_w = 270.0_f32.min(avail * 0.33);
        let chart_w = (avail - tiles_w - 14.0).max(240.0);

        let s = &app.snapshot;
        let pts = app.hw.history.window(app.chart_window.seconds(), 90);

        ui.horizontal_top(|ui| {
            ui.allocate_ui(vec2(chart_w, 108.0), |ui| {
                paint_performance_chart(ui, &pts, 104.0);
            });
            ui.add_space(10.0);

            ui.allocate_ui(vec2(tiles_w, 108.0), |ui| {
                let tile = |ui: &mut Ui, title: &str, value: String, border: Color32| {
                    egui::Frame::NONE
                        .fill(CARD_BG)
                        .stroke(Stroke::new(1.3_f32, border))
                        .corner_radius(CornerRadius::same(11))
                        .inner_margin(Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_min_size(vec2(52.0, 40.0));
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(title).size(10.5).color(border).strong());
                                ui.label(RichText::new(value).size(16.5).strong().color(TEXT_PRIMARY));
                            });
                        });
                };

                egui::Grid::new("live_perf_tiles")
                    .num_columns(2)
                    .spacing(vec2(8.0, 8.0))
                    .show(ui, |ui| {
                        tile(ui, "CPU", format!("{:.0}%", s.cpu_usage_pct), NEON_CYAN);
                        tile(ui, "GPU", format!("{:.0}%", s.gpu_usage_pct.unwrap_or(0.0)), NEON_BLUE);
                        ui.end_row();
                        tile(ui, "RAM", format!("{:.0}%", s.ram_usage_pct), NEON_PURPLE);
                        tile(ui, "VRAM", format!("{:.0}%", s.vram_usage_pct()), NEON_PINK);
                        ui.end_row();
                    });
            });
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            status_pill(
                ui,
                &format!("Down {:.2} MB/s · Up {:.2} MB/s", s.net_down_mbs, s.net_up_mbs),
                NEON_CYAN,
            );
            if let Some(pw) = s.gpu_power_w {
                status_pill(ui, &format!("GPU {pw:.0} W"), BORDER_GLOW_PURPLE);
            }
            if let Some(vrm) = s.vrm_temp_c {
                status_pill(ui, &format!("VRM {vrm:.0}°C"), NEON_BLUE);
            }
        });
    });
}
