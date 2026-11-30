//! Main Total Control Dashboard closely matching the owner's dark-neon mockup:
//! single-screen zero-scroll proportions, real logo + silky aurora wave, top status strip with
//! icons & vertical dividers, perfectly aligned 4 animated fans, studio-lit Motherboard & 3D
//! angled clickable DDR5 RAM sticks (SMBIOS auto-detected), glowing gradient Phone bezel,
//! and area-filled Live Performance chart with 4 horizontal glowing stat tiles.

use crate::core::engine::CoolingMode;
use crate::core::rgb::RgbEffect;
use crate::ui::charts::paint_performance_chart;
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::logo::{
    card_header_title, format_rpm, interactive_ram_preview, neon_color_picker_row, neon_slider,
    neon_toggle, paint_banner_gradient_border, paint_fan_duty_bar, paint_gradient_bar,
    paint_header_ribbon, paint_lite_fan_gauge, paint_logo_image, paint_mini_phone_graphic,
    paint_motherboard_preview, paint_phone_bezel_glow, paint_status_dot, paint_studio_fan,
    paint_windows_badge, phone_feature_row, status_pill,
};
use crate::ui::theme::{
    self, BORDER_GLOW_CYAN, BORDER_SUBTLE, CARD_BG_ALT, NEON_AMBER, NEON_BLUE,
    NEON_CYAN, NEON_GREEN, NEON_PINK, NEON_PURPLE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
    card_frame, phone_frame,
};
use crate::ui::{ChartWindow, NavPage, TotalControlApp};
use egui::{Color32, CornerRadius, Margin, RichText, Stroke, Ui, pos2, vec2};

pub fn render_dashboard(app: &mut TotalControlApp, ui: &mut Ui) {
    let time = ui.input(|i| i.time);

    // 1. Seamless hero banner with owner's real logo, silky aurora wave, and Active Profile box
    render_hero_banner(app, ui, time);
    ui.add_space(7.0);

    // Elevation banner when running non-elevated
    if !app.snapshot.is_elevated {
        egui::Frame::NONE
            .fill(Color32::from_rgb(38, 28, 16))
            .stroke(Stroke::new(1.0_f32, NEON_AMBER))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("Standard Mode: CPU temp, motherboard fans (NCT6687D), and SMBus RAM RGB need Administrator access for PawnIO.")
                            .size(11.5)
                            .color(NEON_AMBER),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Relaunch as Administrator").clicked() {
                            match crate::core::hardware::win_sys::relaunch_as_admin() {
                                Ok(()) => {
                                    app.tray.shutdown();
                                    std::process::exit(0);
                                }
                                Err(e) => app.notify(e),
                            }
                        }
                    });
                });
            });
        ui.add_space(7.0);
    }

    // 2. Top system summary strip: PANDORA | CPU | GPU | RAM | MB & BIOS (with icons + dividers)
    render_top_metrics_strip(app, ui);
    ui.add_space(8.0);

    // 3. Main middle grid: Left (Cooling 4 Fans) | Center (Motherboard + 3D RAM) | Right (Phone Bezel)
    // Set item_spacing.x = 0 so ONLY explicit gaps are consumed -> exact fit, ZERO right-edge overflow!
    let avail = (ui.available_width() - 2.0).max(740.0);
    let gap = 10.0_f32;
    let phone_w = (avail * 0.232).clamp(218.0, 260.0);
    let remaining = (avail - phone_w - gap * 2.0).max(500.0);
    let left_w = (remaining * 0.475).floor();
    let center_w = (remaining - left_w).floor();

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.allocate_ui_with_layout(
            vec2(left_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                render_cooling_card(app, ui, time);
            },
        );
        ui.add_space(gap);

        ui.allocate_ui_with_layout(
            vec2(center_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                render_motherboard_rgb_card(app, ui, time);
                ui.add_space(8.0);
                render_ram_rgb_card(app, ui, time);
            },
        );
        ui.add_space(gap);

        ui.allocate_ui_with_layout(
            vec2(phone_w, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                render_phone_card(app, ui);
            },
        );
    });

    ui.add_space(8.0);

    // 4. Bottom full-width Live Performance graph + 4 horizontal glowing neon tiles (CPU, GPU, RAM, VRAM)
    render_live_performance_card(app, ui);
}

fn render_hero_banner(app: &mut TotalControlApp, ui: &mut Ui, time: f64) {
    let width = (ui.available_width() - 2.0).max(740.0);
    let (banner_rect, _) = ui.allocate_exact_size(vec2(width, 60.0), egui::Sense::hover());

    let painter = ui.painter();
    painter.rect_filled(banner_rect, CornerRadius::same(12), Color32::from_rgb(9, 12, 24));
    paint_header_ribbon(painter, banner_rect, time);

    let inner = banner_rect.shrink2(vec2(12.0, 5.0));
    let profile_box_w = 226.0_f32;
    let left_rect = egui::Rect::from_min_max(
        inner.min,
        pos2((inner.right() - profile_box_w - 12.0).max(inner.left() + 260.0), inner.bottom()),
    );
    let mut left_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(left_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );

    let (logo_rect, _) = left_ui.allocate_exact_size(vec2(44.0, 44.0), egui::Sense::hover());
    paint_logo_image(left_ui.painter(), logo_rect, &app.textures.logo, true);
    left_ui.add_space(10.0);

    left_ui.vertical(|ui| {
        ui.label(RichText::new("Total Control").size(22.0).strong().color(TEXT_PRIMARY));
        ui.label(
            RichText::new("Your PC. Lights. Cooling. Performance. All in one place.")
                .size(11.5)
                .color(TEXT_SECONDARY),
        );
    });

    // Crisp compact Active Profile pill anchored cleanly to the right (never stretches across the banner)
    let right_rect = egui::Rect::from_min_max(
        pos2(inner.right() - profile_box_w, inner.top()),
        inner.max,
    );
    let mut right_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(right_rect)
            .layout(egui::Layout::centered_and_justified(egui::Direction::TopDown)),
    );
    egui::Frame::NONE
        .fill(Color32::from_rgba_unmultiplied(15, 19, 38, 240))
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(11))
        .inner_margin(Margin::symmetric(10, 4))
        .show(&mut right_ui, |ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Active Profile").size(10.0).color(TEXT_MUTED));
                ui.horizontal(|ui| {
                    let current = app.config.active_profile.clone();
                    let names: Vec<String> =
                        app.config.profiles.iter().map(|p| p.name.clone()).collect();
                    let mut selected = current.clone();
                    egui::ComboBox::from_id_salt("hero_profile_combo")
                        .selected_text(RichText::new(&selected).strong())
                        .width(156.0)
                        .show_ui(ui, |ui| {
                            for n in &names {
                                ui.selectable_value(&mut selected, n.clone(), n);
                            }
                        });
                    if selected != current {
                        app.config.active_profile = selected;
                        app.mark_dirty();
                        app.hw.notify_cooling_mode_changed();
                        app.snapshot = app.hw.poll_and_apply(&app.config);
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
}

fn paint_tex_icon(ui: &mut Ui, tex: &egui::TextureHandle, size: egui::Vec2) {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    ui.painter().image(
        tex.id(),
        rect,
        egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

fn paint_inline_metric_sep(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(10.0, 18.0), egui::Sense::hover());
    ui.painter().line_segment(
        [pos2(r.center().x, r.top() + 2.0), pos2(r.center().x, r.bottom() - 2.0)],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(108, 122, 168, 110)),
    );
}

fn render_top_metrics_strip(app: &mut TotalControlApp, ui: &mut Ui) {
    let s = &app.snapshot;
    let cpu_temp = s.cpu_temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "--°C".into());
    let gpu_temp = s.gpu_temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "--°C".into());
    let gpu_pct = s.gpu_usage_pct.unwrap_or(0.0);
    let (ram_line1, ram_line2) = s.identity.ram_kit_banner_lines();
    let cpu_model = s.identity.clean_cpu_name();
    let gpu_model = s
        .gpu_name
        .as_deref()
        .filter(|g| !g.trim().is_empty())
        .unwrap_or(&s.identity.gpu_name)
        .trim()
        .to_string();
    let board_model = s.identity.clean_board_display();
    let mut check_drivers = false;

    // Exact width fit so the banner aligns flush with the cards below and NEVER clips on the right!
    let outer_w = (ui.available_width() - 2.0).max(740.0);
    let pad_x = 12.0_f32;
    let inner_w = (outer_w - pad_x * 2.0).max(700.0);
    // Proportional column weights so Motherboard & BIOS has generous room while every column stays balanced
    let weights = [0.205_f32, 0.180, 0.195, 0.200, 0.220];
    let col_widths: [f32; 5] = [
        (inner_w * weights[0]).floor(),
        (inner_w * weights[1]).floor(),
        (inner_w * weights[2]).floor(),
        (inner_w * weights[3]).floor(),
        (inner_w
            - (inner_w * weights[0]).floor()
            - (inner_w * weights[1]).floor()
            - (inner_w * weights[2]).floor()
            - (inner_w * weights[3]).floor())
        .max(150.0),
    ];

    let banner_frame = egui::Frame::NONE
        .fill(Color32::from_rgb(13, 17, 34))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(pad_x as i8, 11));

    let frame_resp = banner_frame.show(ui, |ui| {
        ui.set_width(inner_w);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            // 1. System Chassis (Sleek Cyan Tower or Silver Laptop + Name + Online + Windows version)
            ui.allocate_ui_with_layout(
                vec2(col_widths[0], 0.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let chassis_tex =
                        if s.identity.chassis == crate::core::hardware::ChassisKind::Laptop {
                            &app.textures.hw_laptop
                        } else {
                            &app.textures.hw_tower
                        };
                    paint_tex_icon(ui, chassis_tex, vec2(68.0, 68.0));
                    ui.vertical(|ui| {
                        ui.add_space(2.0);
                        ui.label(
                            RichText::new(&s.identity.computer_name)
                                .size(15.5)
                                .strong()
                                .color(TEXT_PRIMARY),
                        );
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            paint_status_dot(ui, NEON_GREEN);
                            ui.label(RichText::new("Online").size(11.5).color(NEON_GREEN).strong());
                        });
                        ui.add_space(3.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 5.0;
                            let (wr, _) = ui.allocate_exact_size(vec2(12.0, 12.0), egui::Sense::hover());
                            paint_windows_badge(ui.painter(), wr);
                            ui.label(
                                RichText::new(&s.identity.os_version)
                                    .size(10.5)
                                    .color(TEXT_SECONDARY),
                            );
                        });
                    });
                },
            );

            // 2. CPU (100% Front Intel Blue / AMD Red Chip + Temp | % + Brand-authentic bar)
            let cpu_vendor = s.identity.cpu_vendor();
            let cpu_tex = match cpu_vendor {
                crate::core::hardware::CpuVendor::Amd => &app.textures.hw_cpu_amd,
                _ => &app.textures.hw_cpu_intel,
            };
            let (cpu_bar_l, cpu_accent) = match cpu_vendor {
                crate::core::hardware::CpuVendor::Amd => (
                    Color32::from_rgb(237, 28, 36),
                    Color32::from_rgb(249, 115, 22),
                ),
                _ => (
                    Color32::from_rgb(0, 120, 215),
                    Color32::from_rgb(56, 189, 248),
                ),
            };
            ui.allocate_ui_with_layout(
                vec2(col_widths[1], 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.set_width((col_widths[1] - 20.0).max(80.0));
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 7.0;
                                paint_tex_icon(ui, cpu_tex, vec2(40.0, 40.0));
                                ui.vertical(|ui| {
                                    ui.add_space(2.0);
                                    ui.label(RichText::new("CPU").size(13.0).strong().color(TEXT_PRIMARY));
                                    ui.label(RichText::new(&cpu_model).size(9.8).color(TEXT_MUTED));
                                });
                            });
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                ui.label(RichText::new(&cpu_temp).size(18.5).strong().color(TEXT_PRIMARY));
                                paint_inline_metric_sep(ui);
                                ui.label(
                                    RichText::new(format!("{:.0}%", s.cpu_usage_pct))
                                        .size(15.0)
                                        .strong()
                                        .color(cpu_accent),
                                );
                            });
                            ui.add_space(3.0);
                            paint_gradient_bar(ui, s.cpu_usage_pct / 100.0, 5.5, cpu_bar_l, cpu_accent);
                        });
                    });
                },
            );

            // 3. GPU (100% Front NVIDIA Green / Universal Card + Temp | % + NVIDIA Green bar)
            let gpu_vendor = s.identity.gpu_vendor_from(s.gpu_name.as_deref());
            let gpu_tex = match gpu_vendor {
                crate::core::hardware::GpuVendor::Nvidia => &app.textures.hw_gpu_nvidia,
                _ => &app.textures.hw_gpu_generic,
            };
            let (gpu_bar_l, gpu_accent) = match gpu_vendor {
                crate::core::hardware::GpuVendor::Nvidia => (
                    Color32::from_rgb(16, 185, 129),
                    Color32::from_rgb(118, 214, 72),
                ),
                crate::core::hardware::GpuVendor::Amd => (
                    Color32::from_rgb(220, 38, 38),
                    Color32::from_rgb(248, 113, 113),
                ),
                _ => (NEON_CYAN, NEON_BLUE),
            };
            let gpu_short = gpu_model
                .replace("NVIDIA GeForce ", "GeForce ")
                .replace("AMD Radeon ", "Radeon ");
            ui.allocate_ui_with_layout(
                vec2(col_widths[2], 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.set_width((col_widths[2] - 20.0).max(80.0));
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 7.0;
                                paint_tex_icon(ui, gpu_tex, vec2(48.0, 36.0));
                                ui.vertical(|ui| {
                                    ui.add_space(1.0);
                                    ui.label(RichText::new("GPU").size(13.0).strong().color(TEXT_PRIMARY));
                                    ui.label(RichText::new(&gpu_short).size(9.8).color(TEXT_MUTED));
                                });
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                ui.label(RichText::new(&gpu_temp).size(18.5).strong().color(TEXT_PRIMARY));
                                paint_inline_metric_sep(ui);
                                ui.label(
                                    RichText::new(format!("{gpu_pct:.0}%"))
                                        .size(15.0)
                                        .strong()
                                        .color(gpu_accent),
                                );
                            });
                            ui.add_space(3.0);
                            paint_gradient_bar(ui, gpu_pct / 100.0, 5.5, gpu_bar_l, gpu_accent);
                        });
                    });
                },
            );

            // 4. RAM (100% Front Black & White DDR5 Stick + % | Used/Total GB + Silver-White->Ice bar)
            ui.allocate_ui_with_layout(
                vec2(col_widths[3], 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.set_width((col_widths[3] - 20.0).max(80.0));
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 7.0;
                                paint_tex_icon(ui, &app.textures.hw_ram_ddr5, vec2(48.0, 36.0));
                                ui.vertical(|ui| {
                                    ui.add_space(1.0);
                                    ui.label(RichText::new("RAM").size(13.0).strong().color(TEXT_PRIMARY));
                                    ui.label(
                                        RichText::new(format!("{ram_line1} · {ram_line2}"))
                                            .size(9.5)
                                            .color(TEXT_MUTED),
                                    );
                                });
                            });
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 2.0;
                                ui.label(
                                    RichText::new(format!("{:.0}%", s.ram_usage_pct))
                                        .size(18.5)
                                        .strong()
                                        .color(TEXT_PRIMARY),
                                );
                                paint_inline_metric_sep(ui);
                                ui.label(
                                    RichText::new(format!("{:.1} / {:.0} GB", s.ram_used_gb, s.ram_total_gb))
                                        .size(11.0)
                                        .color(TEXT_SECONDARY),
                                );
                            });
                            ui.add_space(3.0);
                            paint_gradient_bar(
                                ui,
                                s.ram_usage_pct / 100.0,
                                5.5,
                                Color32::from_rgb(198, 210, 228),
                                Color32::from_rgb(56, 189, 248),
                            );
                        });
                    });
                },
            );

            // 5. Motherboard & BIOS (100% Front MSI Red / Universal Board + BIOS + Check pill)
            let updates_n = app.driver_report.updates_available_count();
            let bios_latest = app
                .driver_report
                .bios_item()
                .filter(|b| b.status == crate::core::driver_checker::UpdateStatus::UpdateAvailable)
                .and_then(|b| b.latest_version.clone());
            let checked_online = app.driver_report.online_checked;
            let fw_blocked = app.driver_report.firewall_blocked;
            let checking_now = app.checking_drivers;
            let mb_tex = if s.identity.vendor_brand() == "MSI" {
                &app.textures.hw_mb_msi
            } else {
                &app.textures.hw_mb_generic
            };

            ui.allocate_ui_with_layout(
                vec2(col_widths[4], 0.0),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.horizontal(|ui| {
                        ui.add_space(10.0);
                        ui.vertical(|ui| {
                            ui.set_width((col_widths[4] - 14.0).max(120.0));
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 7.0;
                                paint_tex_icon(ui, mb_tex, vec2(40.0, 40.0));
                                ui.vertical(|ui| {
                                    ui.add_space(1.0);
                                    ui.label(
                                        RichText::new("Motherboard & BIOS")
                                            .size(12.0)
                                            .strong()
                                            .color(TEXT_PRIMARY),
                                    );
                                    ui.label(RichText::new(&board_model).size(9.5).color(TEXT_MUTED));
                                });
                            });
                            ui.add_space(5.0);
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    let bios_headline = if let Some(ref latest) = bios_latest {
                                        format!("BIOS {} -> {latest}", s.identity.bios_version)
                                    } else {
                                        format!("BIOS {}", s.identity.bios_version)
                                    };
                                    ui.label(
                                        RichText::new(bios_headline)
                                            .size(12.5)
                                            .strong()
                                            .color(if bios_latest.is_some() {
                                                NEON_AMBER
                                            } else {
                                                TEXT_PRIMARY
                                            }),
                                    );
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        if checking_now {
                                            ui.label(
                                                RichText::new("Checking...")
                                                    .size(10.2)
                                                    .color(NEON_CYAN),
                                            );
                                        } else if fw_blocked {
                                            ui.label(
                                                RichText::new("Allow firewall")
                                                    .size(10.2)
                                                    .color(NEON_AMBER),
                                            );
                                        } else if updates_n > 0 {
                                            ui.label(
                                                RichText::new(format!(
                                                    "{updates_n} update{}",
                                                    if updates_n == 1 { "" } else { "s" }
                                                ))
                                                .size(10.2)
                                                .color(NEON_AMBER)
                                                .strong(),
                                            );
                                        } else if checked_online {
                                            let (cr, _) = ui.allocate_exact_size(
                                                vec2(11.5, 11.5),
                                                egui::Sense::hover(),
                                            );
                                            paint_icon(
                                                ui.painter(),
                                                cr,
                                                IconKind::CheckCircle,
                                                NEON_GREEN,
                                            );
                                            ui.label(
                                                RichText::new("Up to date")
                                                    .size(10.2)
                                                    .color(NEON_GREEN),
                                            );
                                        } else {
                                            ui.label(
                                                RichText::new("Ready")
                                                    .size(10.2)
                                                    .color(TEXT_MUTED),
                                            );
                                        }
                                    });
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let btn_lbl = if updates_n > 0 { "Updates" } else { "Check" };
                                        let btn = egui::Button::new(
                                            RichText::new(btn_lbl).size(11.0).color(
                                                if updates_n > 0 {
                                                    NEON_AMBER
                                                } else {
                                                    TEXT_PRIMARY
                                                },
                                            ),
                                        )
                                        .fill(Color32::from_rgb(18, 23, 45))
                                        .stroke(Stroke::new(
                                            1.0_f32,
                                            if updates_n > 0 {
                                                NEON_AMBER
                                            } else {
                                                Color32::from_rgb(92, 108, 162)
                                            },
                                        ))
                                        .corner_radius(CornerRadius::same(12))
                                        .min_size(vec2(52.0, 24.0));
                                        if ui.add(btn).clicked() {
                                            check_drivers = true;
                                        }
                                    },
                                );
                            });
                        });
                    });
                },
            );
        });
    });

    // Sleek ice-cyan -> steel-blue outer border + exact column dividers aligned to column widths
    let r = frame_resp.response.rect;
    paint_banner_gradient_border(ui.painter(), r);
    let mut div_x = r.left() + pad_x;
    for cw in col_widths.iter().take(4) {
        div_x += *cw;
        ui.painter().line_segment(
            [pos2(div_x, r.top() + 14.0), pos2(div_x, r.bottom() - 14.0)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(92, 108, 158, 70)),
        );
    }

    if check_drivers {
        app.page = NavPage::DriversAndBios;
        if !app.driver_report.online_checked {
            app.start_driver_scan(true);
        }
    }
}

fn render_cooling_card(app: &mut TotalControlApp, ui: &mut Ui, _time: f64) {
    card_frame().show(ui, |ui| {
        ui.set_min_height(322.0);
        ui.horizontal(|ui| {
            card_header_title(ui, IconKind::Fan, NEON_CYAN, "Cooling (Fans)", 15.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Curves >").clicked() {
                    app.page = NavPage::Cooling;
                }
            });
        });
        ui.add_space(5.0);

        let fan_count = app.snapshot.fans.len();
        let live_control_active =
            app.config.enable_fan_control && !app.snapshot.conflicts.fancontrol_running;
        ui.horizontal(|ui| {
            let (state_text, state_col) = if live_control_active && app.snapshot.emergency_cooling {
                ("Thermal Boost 100%", theme::NEON_RED)
            } else if live_control_active {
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
                    .width(152.0)
                    .show_ui(ui, |ui| {
                        for m in CoolingMode::ALL {
                            ui.selectable_value(&mut mode, m, m.label());
                        }
                    });
                if mode != prev {
                    app.set_cooling_mode(mode);
                }
                ui.label(RichText::new("Mode").size(11.0).color(TEXT_MUTED));
            });
        });

        if app.snapshot.conflicts.fancontrol_running {
            ui.add_space(4.0);
            ui.label(
                RichText::new("FanControl.Service active — stop it to let Total Control drive fans automatically.")
                    .size(10.5)
                    .color(NEON_AMBER),
            );
        } else if !app.config.enable_fan_control {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("FanControl is stopped — ready for automatic temperature-driven cooling.")
                        .size(10.5)
                        .color(NEON_GREEN),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(RichText::new("Enable Auto Cooling").color(NEON_CYAN).strong())
                        .clicked()
                    {
                        app.enable_live_fan_control_if_safe();
                    }
                });
            });
        } else if let Some(ref err) = app.snapshot.last_fan_error {
            ui.add_space(4.0);
            ui.label(RichText::new(format!("Fan write warning: {err}")).size(10.5).color(NEON_AMBER));
        }

        ui.add_space(8.0);

        if app.snapshot.fans.is_empty() {
            ui.label(
                RichText::new("Probing NCT6687D & RTX 4070 Ti SUPER fans (run elevated for motherboard fans).")
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
        } else {
            // Perfectly aligned 2-column rows of LARGE 60 FPS GPU-rotated studio mockup fans!
            // Always displays each fan's REAL live hardware PWM % (`current_percent`) and RPM!
            let fans = app.snapshot.fans.clone();
            for row in fans.chunks(2) {
                ui.columns(2, |cols| {
                    for (col_idx, fan) in row.iter().enumerate() {
                        let accent = if fan.is_gpu { NEON_BLUE } else { NEON_CYAN };
                        let border_col = Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 75);
                        let angle = app.fan_angle(&fan.id);
                        // Real hardware PWM duty % (moves live with actual fan effort, never frozen at unapplied target!)
                        let live_pct = fan.current_percent.clamp(0.0, 100.0);

                        egui::Frame::NONE
                            .fill(Color32::from_rgb(16, 20, 40))
                            .stroke(Stroke::new(1.0_f32, border_col))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::symmetric(8, 8))
                            .show(&mut cols[col_idx], |ui| {
                                ui.set_min_height(70.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
                                    // Studio 60 FPS rotating fan OR crisp 1 Hz radial gauge in Low-GPU / Lite Mode
                                    let (wheel_rect, _) =
                                        ui.allocate_exact_size(vec2(50.0, 50.0), egui::Sense::hover());
                                    if app.config.low_gpu_mode {
                                        let gauge_col = if fan.is_gpu { NEON_BLUE } else { NEON_CYAN };
                                        paint_lite_fan_gauge(
                                            ui.painter(),
                                            wheel_rect,
                                            fan.current_percent,
                                            fan.rpm,
                                            gauge_col,
                                        );
                                    } else {
                                        paint_studio_fan(
                                            ui.painter(),
                                            wheel_rect,
                                            &app.textures,
                                            angle,
                                            app.wake_pulse(),
                                        );
                                    }

                                    ui.vertical(|ui| {
                                        ui.add_space(1.0);
                                        ui.label(
                                            RichText::new(&fan.label)
                                                .size(12.0)
                                                .strong()
                                                .color(TEXT_PRIMARY),
                                        );
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            ui.label(
                                                RichText::new(format_rpm(fan.rpm))
                                                    .size(10.0)
                                                    .color(TEXT_SECONDARY),
                                            );
                                            ui.add_space(4.0);
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(format!("{live_pct:.0}%"))
                                                            .size(11.0)
                                                            .strong()
                                                            .color(accent),
                                                    );
                                                },
                                            );
                                        });
                                        ui.add_space(3.0);
                                        paint_fan_duty_bar(
                                            ui,
                                            live_pct / 100.0,
                                            5.0,
                                            accent,
                                            NEON_PURPLE,
                                        );
                                    });
                                });
                            });
                    }
                });
                ui.add_space(8.0);
            }

            ui.add_space(2.0);
            ui.horizontal(|ui| {
                let cpu_t = app
                    .snapshot
                    .cpu_temp_c
                    .map(|t| format!("CPU {t:.0}°C ({})", app.snapshot.cpu_temp_source))
                    .unwrap_or_else(|| "CPU --".into());
                let gpu_t = app
                    .snapshot
                    .gpu_temp_c
                    .map(|t| format!("GPU {t:.0}°C"))
                    .unwrap_or_else(|| "GPU --".into());
                ui.label(
                    RichText::new(format!("Live hardware speed · {cpu_t} · {gpu_t}"))
                        .size(10.0)
                        .color(TEXT_MUTED),
                );
            });
        }
    });
}

fn render_motherboard_rgb_card(app: &mut TotalControlApp, ui: &mut Ui, time: f64) {
    let mut apply_needed = false;
    let mut enable_live_clicked = false;

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            card_header_title(ui, IconKind::Motherboard, NEON_CYAN, "Motherboard Lighting", 14.5);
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
        ui.add_space(5.0);

        ui.horizontal(|ui| {
            let preview_cfg = app.config.active_profile().motherboard_rgb.clone();
            let (rect, _) = ui.allocate_exact_size(vec2(148.0, 106.0), egui::Sense::hover());
            paint_motherboard_preview(ui.painter(), rect, &preview_cfg, time, &app.textures.motherboard_msi);

            ui.add_space(8.0);
            ui.vertical(|ui| {
                let mb = &mut app.config.active_profile_mut().motherboard_rgb;
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Effect").size(11.0).color(TEXT_SECONDARY));
                    let prev = mb.effect;
                    egui::ComboBox::from_id_salt("dash_mb_effect")
                        .selected_text(mb.effect.label())
                        .width(120.0)
                        .show_ui(ui, |ui| {
                            for e in RgbEffect::ALL {
                                ui.selectable_value(&mut mb.effect, e, e.label());
                            }
                        });
                    if mb.effect != prev {
                        apply_needed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Color").size(11.0).color(TEXT_SECONDARY));
                    if neon_color_picker_row(ui, mb) {
                        apply_needed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Speed").size(11.0).color(TEXT_SECONDARY));
                    if neon_slider(ui, &mut mb.speed, NEON_PURPLE, NEON_PINK).changed() {
                        apply_needed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Bright").size(11.0).color(TEXT_SECONDARY));
                    if neon_slider(ui, &mut mb.brightness, NEON_BLUE, NEON_PURPLE).changed() {
                        apply_needed = true;
                    }
                });
            });
        });

        if !app.config.enable_rgb_control {
            ui.add_space(3.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Preview only (Safe Monitor Mode)").size(10.0).color(TEXT_MUTED));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(RichText::new("Enable Live RGB").color(NEON_CYAN))
                        .clicked()
                    {
                        enable_live_clicked = true;
                    }
                });
            });
        }
    });

    if enable_live_clicked && app.enable_live_rgb_if_safe() {
        app.apply_motherboard_rgb(false);
    } else if apply_needed {
        app.mark_dirty();
        if app.config.enable_rgb_control {
            app.apply_motherboard_rgb_throttled();
        }
    }
}

fn render_ram_rgb_card(app: &mut TotalControlApp, ui: &mut Ui, time: f64) {
    let detected_count = app.detected_ram_count();
    app.config.active_profile_mut().sync_ram_stick_count(detected_count);
    if let Some(sel) = app.selected_ram_stick {
        if sel >= detected_count {
            app.selected_ram_stick = None;
        }
    }

    let detected_sticks = app.snapshot.identity.ram_sticks.clone();
    let kit_summary = app.snapshot.identity.ram_kit_summary();
    let brand_summary = app.snapshot.identity.ram_brand_summary();

    let mut apply_needed = false;
    let mut enable_live_clicked = false;

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            card_header_title(ui, IconKind::Ram, NEON_PURPLE, "RAM Lighting", 14.5);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Full >").on_hover_text("Open full RAM RGB page").clicked() {
                    app.page = NavPage::LightingRam;
                }
                let prof = app.config.active_profile_mut();
                let sync_all = prof.ram_sync_all;
                let power_ref = match (sync_all, app.selected_ram_stick) {
                    (false, Some(idx)) => &mut prof.ram_sticks[idx].enabled,
                    _ => &mut prof.ram_rgb.enabled,
                };
                let prev_power = *power_ref;
                if neon_toggle(ui, power_ref).changed() {
                    let new_power = !prev_power;
                    if sync_all || app.selected_ram_stick.is_none() {
                        prof.ram_rgb.enabled = new_power;
                        for s in &mut prof.ram_sticks {
                            s.enabled = new_power;
                        }
                    }
                    apply_needed = true;
                }
                if ui
                    .checkbox(&mut prof.ram_sync_all, "Sync")
                    .on_hover_text("Sync all installed sticks or click a stick to edit individually")
                    .changed()
                {
                    if prof.ram_sync_all {
                        app.selected_ram_stick = None;
                    }
                    apply_needed = true;
                }
            });
        });
        ui.add_space(5.0);

        let sticks_snapshot = app.config.active_profile().ram_sticks.clone();
        let synced_snapshot = app.config.active_profile().ram_rgb.clone();
        let sync_all = app.config.active_profile().ram_sync_all;
        let lifts = app.ram_stick_lifts;

        ui.horizontal(|ui| {
            // Crisp SVG-look 3D DDR5 RAM sticks: click one to highlight, click again to return to normal!
            let ev = interactive_ram_preview(
                ui,
                vec2(154.0, 112.0),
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

            ui.add_space(8.0);
            ui.vertical(|ui| {
                let stick_count = app.config.active_profile().ram_sticks.len().max(1);

                // Clean "All" (Normal) + per-stick toggle pills synced with clicking the 3D SVG sticks!
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let is_normal = app.config.active_profile().ram_sync_all || app.selected_ram_stick.is_none();
                    let all_btn = egui::Button::new(
                        RichText::new("All")
                            .size(10.5)
                            .color(if is_normal { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                    )
                    .fill(if is_normal { Color32::from_rgb(46, 32, 92) } else { CARD_BG_ALT })
                    .stroke(Stroke::new(
                        1.0_f32,
                        if is_normal { NEON_PURPLE } else { BORDER_SUBTLE },
                    ))
                    .corner_radius(CornerRadius::same(7));
                    if ui.add(all_btn).on_hover_text("Return both sticks to normal view").clicked() {
                        app.selected_ram_stick = None;
                    }

                    for i in 0..stick_count {
                        let active = !app.config.active_profile().ram_sync_all && app.selected_ram_stick == Some(i);
                        let slot_lbl = detected_sticks
                            .get(i)
                            .map(|d| d.slot_name.clone())
                            .unwrap_or_else(|| format!("Stick {}", i + 1));
                        let btn = egui::Button::new(
                            RichText::new(slot_lbl)
                                .size(10.5)
                                .color(if active { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                        )
                        .fill(if active { Color32::from_rgb(30, 44, 88) } else { CARD_BG_ALT })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if active { NEON_CYAN } else { BORDER_SUBTLE },
                        ))
                        .corner_radius(CornerRadius::same(7));
                        if ui.add(btn).clicked() {
                            if active {
                                app.selected_ram_stick = None;
                            } else {
                                app.selected_ram_stick = Some(i);
                                if app.config.active_profile().ram_sync_all {
                                    app.config.active_profile_mut().ram_sync_all = false;
                                    app.mark_dirty();
                                }
                            }
                        }
                    }
                });

                // Edit the highlighted stick, OR edit all sticks cleanly when in Normal ("All") state
                let editing_all = app.config.active_profile().ram_sync_all || app.selected_ram_stick.is_none();
                let mut zone_copy = if editing_all {
                    app.config.active_profile().ram_rgb.clone()
                } else {
                    app.config.active_profile().ram_sticks[app.selected_ram_stick.unwrap()].clone()
                };
                let mut zone_changed = false;

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Effect").size(11.0).color(TEXT_SECONDARY));
                    let prev = zone_copy.effect;
                    egui::ComboBox::from_id_salt("dash_ram_effect")
                        .selected_text(zone_copy.effect.label())
                        .width(120.0)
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
                    ui.label(RichText::new("Color").size(11.0).color(TEXT_SECONDARY));
                    if neon_color_picker_row(ui, &mut zone_copy) {
                        zone_changed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Speed").size(11.0).color(TEXT_SECONDARY));
                    if neon_slider(ui, &mut zone_copy.speed, NEON_PURPLE, NEON_PINK).changed() {
                        zone_changed = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Bright").size(11.0).color(TEXT_SECONDARY));
                    if neon_slider(ui, &mut zone_copy.brightness, NEON_CYAN, NEON_PURPLE).changed() {
                        zone_changed = true;
                    }
                });

                if zone_changed {
                    let prof = app.config.active_profile_mut();
                    if editing_all {
                        prof.ram_rgb = zone_copy.clone();
                        for s in &mut prof.ram_sticks {
                            *s = zone_copy.clone();
                        }
                    } else if let Some(idx) = app.selected_ram_stick {
                        if idx < prof.ram_sticks.len() {
                            prof.ram_sticks[idx] = zone_copy;
                        }
                    }
                    apply_needed = true;
                }
            });
        });

        ui.add_space(4.0);
        ui.horizontal(|ui| {
            if app.config.enable_rgb_control {
                let ene_n = app.rgb.status.ram_modules_detected.len();
                let (txt, col) = if ene_n > 0 {
                    (format!("{brand_summary} · {kit_summary} · Live RGB ({ene_n} linked)"), NEON_GREEN)
                } else {
                    (format!("{brand_summary} · {kit_summary} · Live RGB ON"), NEON_AMBER)
                };
                paint_status_dot(ui, col);
                ui.label(RichText::new(txt).size(10.0).color(col));
            } else {
                ui.label(
                    RichText::new(format!("{brand_summary} · {kit_summary}"))
                        .size(10.0)
                        .color(TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(RichText::new("Enable Live RGB").color(NEON_CYAN))
                        .clicked()
                    {
                        enable_live_clicked = true;
                    }
                });
            }
        });
    });

    if enable_live_clicked && app.enable_live_rgb_if_safe() {
        app.apply_ram_rgb(false);
    } else if apply_needed {
        app.mark_dirty();
        if app.config.enable_rgb_control {
            app.apply_ram_rgb_throttled();
        }
    }
}

fn render_phone_card(app: &mut TotalControlApp, ui: &mut Ui) {
    let connected = app.phone.is_phone_connected();
    let running = app.phone.is_running();

    let resp = phone_frame().show(ui, |ui| {
        ui.set_min_height(314.0);
        // Subtle smartphone top speaker pill
        ui.vertical_centered(|ui| {
            let (notch_r, _) = ui.allocate_exact_size(vec2(52.0, 4.5), egui::Sense::hover());
            ui.painter().rect_filled(
                notch_r,
                CornerRadius::same(3),
                Color32::from_rgb(38, 46, 82),
            );
        });
        ui.add_space(6.0);

        ui.horizontal(|ui| {
            let (icon_rect, _) = ui.allocate_exact_size(vec2(24.0, 24.0), egui::Sense::hover());
            paint_icon(ui.painter(), icon_rect, IconKind::Phone, NEON_CYAN);
            ui.vertical(|ui| {
                ui.label(RichText::new("Connected Phone").size(10.5).color(TEXT_MUTED));
                let (status_str, col) = if connected {
                    ("My Phone (Android)", NEON_GREEN)
                } else if running {
                    ("Ready on Port 8574", NEON_CYAN)
                } else {
                    ("Server Stopped", NEON_AMBER)
                };
                ui.horizontal(|ui| {
                    paint_status_dot(ui, col);
                    ui.label(RichText::new(status_str).size(11.5).color(col).strong());
                });
            });
        });

        ui.add_space(6.0);
        // Title + mini glowing phone preview tucked on the right (matching mockup!)
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(RichText::new("Phone Monitoring").size(15.0).strong().color(TEXT_PRIMARY));
                ui.label(
                    RichText::new("Live PC performance\non your phone")
                        .size(11.0)
                        .color(TEXT_SECONDARY),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (mr, _) = ui.allocate_exact_size(vec2(42.0, 50.0), egui::Sense::hover());
                paint_mini_phone_graphic(ui.painter(), mr);
            });
        });
        ui.add_space(8.0);

        phone_feature_row(ui, IconKind::Chart, NEON_CYAN, "Real-time system stats", running);
        ui.add_space(5.0);
        phone_feature_row(ui, IconKind::Fan, NEON_PINK, "Temps, usage & fan speeds", running);
        ui.add_space(5.0);
        phone_feature_row(ui, IconKind::Light, NEON_PURPLE, "Lighting & profile status", running);
        ui.add_space(5.0);
        phone_feature_row(ui, IconKind::Bell, NEON_AMBER, "High-temp alerts", app.config.alerts.enabled);
        ui.add_space(10.0);

        let btn = egui::Button::new(
            RichText::new("Open on Phone")
                .size(12.0)
                .strong()
                .color(TEXT_PRIMARY),
        )
        .fill(Color32::from_rgb(28, 38, 78))
        .stroke(Stroke::new(1.1_f32, BORDER_GLOW_CYAN))
        .corner_radius(CornerRadius::same(10))
        .min_size(vec2(ui.available_width(), 32.0));

        if ui.add(btn).clicked() {
            app.page = NavPage::PhoneMonitor;
        }
    });

    // Smooth cyan-to-purple-to-pink glowing neon smartphone bezel!
    paint_phone_bezel_glow(ui.painter(), resp.response.rect);
}

fn render_live_performance_card(app: &mut TotalControlApp, ui: &mut Ui) {
    use crate::ui::charts::{MetricSeries, SERIES_CPU, SERIES_GPU, SERIES_RAM, SERIES_VRAM};

    card_frame().show(ui, |ui| {
        // Header: title + focus badge + sleek segmented time-window selector
        ui.horizontal(|ui| {
            card_header_title(ui, IconKind::Chart, SERIES_CPU, "Live Performance", 14.5);
            ui.add_space(10.0);
            if let Some(focus) = app.focused_metric {
                let clear_btn = egui::Button::new(
                    RichText::new(format!("Focused: {}  ×", focus.label()))
                        .size(10.5)
                        .color(focus.color()),
                )
                .fill(Color32::from_rgba_unmultiplied(focus.color().r(), focus.color().g(), focus.color().b(), 22))
                .stroke(Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(focus.color().r(), focus.color().g(), focus.color().b(), 110)))
                .corner_radius(CornerRadius::same(7));
                if ui.add(clear_btn).clicked() {
                    app.focused_metric = None;
                }
            } else {
                // Compact legend dots so all 4 traces are instantly identifiable at a glance
                for m in MetricSeries::ALL {
                    let (dr, _) = ui.allocate_exact_size(vec2(8.0, 10.0), egui::Sense::hover());
                    ui.painter().circle_filled(dr.center(), 3.0, m.color());
                    ui.label(RichText::new(m.label()).size(10.5).color(TEXT_MUTED));
                    ui.add_space(4.0);
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for w in ChartWindow::ALL.into_iter().rev() {
                    let active = app.chart_window == w;
                    let btn = egui::Button::new(
                        RichText::new(w.label())
                            .size(11.0)
                            .color(if active { TEXT_PRIMARY } else { TEXT_SECONDARY }),
                    )
                    .fill(if active { theme::NAV_ACTIVE_BG } else { CARD_BG_ALT })
                    .stroke(Stroke::new(1.0_f32, if active { NEON_PURPLE } else { BORDER_SUBTLE }))
                    .corner_radius(CornerRadius::same(7));
                    if ui.add(btn).clicked() {
                        app.chart_window = w;
                    }
                }
            });
        });

        ui.add_space(8.0);
        let avail = (ui.available_width() - 2.0).max(520.0);
        let gap = 12.0_f32;
        let deck_h = 164.0_f32;
        let tiles_w = (avail * 0.34).clamp(286.0, 356.0).floor();
        let chart_w = (avail - tiles_w - gap).max(240.0).floor();

        let s = &app.snapshot;
        let pts = app.hw.history.window(app.chart_window.seconds(), 90);
        let window_secs = app.chart_window.seconds();

        let cpu_pct = s.cpu_usage_pct;
        let gpu_pct = s.gpu_usage_pct.unwrap_or(0.0);
        let ram_pct = s.ram_usage_pct;
        let vram_pct = s.vram_usage_pct();

        let cpu_sub = s.cpu_temp_c.map(|t| format!("{t:.0}°C")).unwrap_or_else(|| "Active".into());
        let gpu_sub = match (s.gpu_temp_c, s.gpu_power_w) {
            (Some(t), Some(w)) => format!("{t:.0}°C · {w:.0} W"),
            (Some(t), None) => format!("{t:.0}°C"),
            _ => "Active".into(),
        };
        let ram_sub = format!("{:.1} / {:.0} GB", s.ram_used_gb, s.ram_total_gb);
        let vram_sub = match (s.vram_used_mb, s.vram_total_mb) {
            (Some(u), Some(t)) if t > 0.0 => format!("{:.1} / {:.0} GB", u / 1024.0, t / 1024.0),
            _ => "Dedicated".into(),
        };

        let mut clicked_series: Option<MetricSeries> = None;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            // Left: tall, crisp smooth-spline telemetry canvas with hover crosshair & time grid
            ui.allocate_ui(vec2(chart_w, deck_h), |ui| {
                paint_performance_chart(ui, &pts, deck_h, window_secs, app.focused_metric);
            });
            ui.add_space(gap);

            // Right: refined 2x2 interactive glass metric deck (click any card to solo/focus its curve!)
            ui.allocate_ui_with_layout(
                vec2(tiles_w, deck_h),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    let row_gap = 8.0_f32;
                    let col_gap = 8.0_f32;
                    let tile_h = (deck_h - row_gap) * 0.5;
                    let tile_w = (tiles_w - col_gap) * 0.5;

                    let cards: [[(MetricSeries, f32, String, Color32); 2]; 2] = [
                        [
                            (MetricSeries::Cpu, cpu_pct, cpu_sub, SERIES_CPU),
                            (MetricSeries::Gpu, gpu_pct, gpu_sub, SERIES_GPU),
                        ],
                        [
                            (MetricSeries::Ram, ram_pct, ram_sub, SERIES_RAM),
                            (MetricSeries::Vram, vram_pct, vram_sub, SERIES_VRAM),
                        ],
                    ];

                    for (r_idx, row) in cards.iter().enumerate() {
                        if r_idx > 0 {
                            ui.add_space(row_gap);
                        }
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = col_gap;
                            for (series, pct, sub, accent) in row {
                                let is_focused = app.focused_metric == Some(*series);
                                let is_dimmed = app.focused_metric.is_some() && !is_focused;
                                let (rect, resp) = ui.allocate_exact_size(vec2(tile_w, tile_h), egui::Sense::click());
                                if resp.clicked() {
                                    clicked_series = Some(*series);
                                }

                                let p = ui.painter();
                                let bg = if is_focused {
                                    Color32::from_rgb(20, 24, 48)
                                } else if resp.hovered() {
                                    Color32::from_rgb(16, 21, 41)
                                } else {
                                    Color32::from_rgb(12, 16, 32)
                                };
                                let border_col = if is_focused {
                                    *accent
                                } else if resp.hovered() {
                                    Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 130)
                                } else {
                                    Color32::from_rgb(32, 40, 68)
                                };
                                p.rect_filled(rect, CornerRadius::same(10), bg);
                                p.rect_stroke(
                                    rect,
                                    CornerRadius::same(10),
                                    Stroke::new(if is_focused { 1.35_f32 } else { 1.0_f32 }, border_col),
                                    egui::StrokeKind::Inside,
                                );

                                // Subtle top precision accent rail
                                let bar_alpha = if is_dimmed { 65 } else { 220 };
                                p.line_segment(
                                    [pos2(rect.left() + 10.0, rect.top() + 1.4), pos2(rect.right() - 10.0, rect.top() + 1.4)],
                                    Stroke::new(2.0_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), bar_alpha)),
                                );

                                // Label (top-left) + live sub-stat (top-right)
                                p.text(
                                    pos2(rect.left() + 10.0, rect.top() + 15.0),
                                    egui::Align2::LEFT_CENTER,
                                    series.label(),
                                    egui::FontId::proportional(11.0),
                                    if is_dimmed { TEXT_MUTED } else { *accent },
                                );
                                p.text(
                                    pos2(rect.right() - 10.0, rect.top() + 15.0),
                                    egui::Align2::RIGHT_CENTER,
                                    sub,
                                    egui::FontId::proportional(9.8),
                                    TEXT_MUTED,
                                );

                                // Crisp primary percentage readout
                                p.text(
                                    pos2(rect.left() + 10.0, rect.center().y + 5.0),
                                    egui::Align2::LEFT_CENTER,
                                    format!("{pct:.0}%"),
                                    egui::FontId::proportional(20.0),
                                    if is_dimmed { TEXT_SECONDARY } else { TEXT_PRIMARY },
                                );

                                // Sleek bottom mini usage rail
                                let track = egui::Rect::from_min_max(
                                    pos2(rect.left() + 10.0, rect.bottom() - 11.0),
                                    pos2(rect.right() - 10.0, rect.bottom() - 7.5),
                                );
                                p.rect_filled(track, CornerRadius::same(2), Color32::from_rgb(24, 30, 52));
                                let frac = (pct / 100.0).clamp(0.0, 1.0);
                                if frac > 0.01 {
                                    let fill = egui::Rect::from_min_max(
                                        track.min,
                                        pos2(track.left() + (track.width() * frac).max(3.0), track.max.y),
                                    );
                                    p.rect_filled(
                                        fill,
                                        CornerRadius::same(2),
                                        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), bar_alpha),
                                    );
                                }
                            }
                        });
                    }
                },
            );
        });

        if let Some(sel) = clicked_series {
            app.focused_metric = if app.focused_metric == Some(sel) {
                None
            } else {
                Some(sel)
            };
        }

        // Clean integrated telemetry footer strip (subtle slate typography, zero neon pill clutter)
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!(
                    "Network  ↓ {:.2} MB/s   ↑ {:.2} MB/s",
                    s.net_down_mbs, s.net_up_mbs
                ))
                .size(11.0)
                .color(TEXT_SECONDARY),
            );
            if let Some(pw) = s.gpu_power_w {
                ui.label(RichText::new("  ·  ").size(11.0).color(TEXT_MUTED));
                ui.label(RichText::new(format!("GPU Power  {pw:.0} W")).size(11.0).color(TEXT_SECONDARY));
            }
            if let Some(vrm) = s.vrm_temp_c {
                ui.label(RichText::new("  ·  ").size(11.0).color(TEXT_MUTED));
                ui.label(RichText::new(format!("VRM  {vrm:.0}°C")).size(11.0).color(TEXT_SECONDARY));
            }
            if let Some(mb) = s.motherboard_temp_c {
                ui.label(RichText::new("  ·  ").size(11.0).color(TEXT_MUTED));
                ui.label(RichText::new(format!("Board  {mb:.0}°C")).size(11.0).color(TEXT_SECONDARY));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    RichText::new("Click any tile to focus · Hover chart to inspect")
                        .size(10.0)
                        .color(TEXT_MUTED),
                );
            });
        });
    });
}
