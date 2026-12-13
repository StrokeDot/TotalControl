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
    card_header_title_3d, format_rpm, interactive_fan_duty_slider, interactive_ram_preview,
    neon_color_picker_row, neon_slider, neon_toggle, paint_banner_gradient_border,
    paint_fan_duty_bar, paint_gradient_bar, paint_header_ribbon, paint_lite_fan_gauge,
    paint_logo_image, paint_mini_phone_graphic, paint_motherboard_preview, paint_phone_bezel_glow,
    paint_status_dot, paint_studio_fan, paint_windows_badge, phone_feature_row_3d, status_pill,
};
use crate::ui::theme::{
    self, BORDER_SUBTLE, CARD_BG_ALT, NEON_AMBER, NEON_BLUE, NEON_CYAN, NEON_GREEN, NEON_PINK,
    NEON_PURPLE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY, card_frame, phone_frame,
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
                                    crate::core::guard::say_goodbye();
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
                        app.sync_hw_worker(true);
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
    let ts = tex.size_vec2();
    let draw_rect = if ts.x > 0.0 && ts.y > 0.0 {
        let scale = (rect.width() / ts.x).min(rect.height() / ts.y);
        egui::Rect::from_center_size(rect.center(), ts * scale)
    } else {
        rect
    };
    ui.painter().image(
        tex.id(),
        draw_rect,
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

/// Exact shared vertical bands inside the top hardware banner so every column's
/// icon/title row, live metric row, and bottom progress bar align on the exact same Y coordinates
/// and never collide with the outer border.
#[derive(Debug, Clone, Copy)]
struct BannerBandLayout {
    col_rects: [egui::Rect; 5],
    header_y: (f32, f32),
    metric_y: (f32, f32),
    footer_y: (f32, f32),
}

impl BannerBandLayout {
    const HEIGHT: f32 = 108.0;
    const PAD_X: f32 = 10.0;
    const PAD_Y: f32 = 10.0;
    const WEIGHTS: [f32; 5] = [0.185, 0.170, 0.215, 0.210, 0.220];

    fn compute(banner_rect: egui::Rect) -> Self {
        let inner = banner_rect.shrink2(vec2(Self::PAD_X, Self::PAD_Y));
        let mut col_rects = [egui::Rect::NOTHING; 5];
        let mut cur_x = inner.left();
        for (i, w_frac) in Self::WEIGHTS.iter().enumerate() {
            let next_x = if i == 4 {
                inner.right()
            } else {
                (cur_x + inner.width() * w_frac).round()
            };
            col_rects[i] =
                egui::Rect::from_min_max(pos2(cur_x, inner.top()), pos2(next_x, inner.bottom()));
            cur_x = next_x;
        }
        let top = inner.top();
        Self {
            col_rects,
            header_y: (top, top + 42.0),
            metric_y: (top + 46.0, top + 72.0),
            footer_y: (top + 76.0, top + 86.0),
        }
    }

    fn band_rect(&self, col_idx: usize, y_band: (f32, f32), pad_l: f32, pad_r: f32) -> egui::Rect {
        let c = self.col_rects[col_idx];
        egui::Rect::from_min_max(
            pos2(c.left() + pad_l, y_band.0),
            pos2(c.right() - pad_r, y_band.1),
        )
    }
}

fn paint_banner_header(
    ui: &mut Ui,
    rect: egui::Rect,
    tex: &egui::TextureHandle,
    icon_size: egui::Vec2,
    title: &str,
    title_size: f32,
    subtitle: &str,
) {
    let mut header_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    header_ui.shrink_clip_rect(rect.expand(1.0));
    header_ui.spacing_mut().item_spacing.x = 7.0;
    paint_tex_icon(&mut header_ui, tex, icon_size);
    let text_w = (rect.width() - icon_size.x - 7.0).max(40.0);
    header_ui.allocate_ui_with_layout(
        vec2(text_w, rect.height()),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(text_w);
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add_space(((rect.height() - 28.0) * 0.5).max(0.0));
            ui.add(
                egui::Label::new(
                    RichText::new(title)
                        .size(title_size)
                        .strong()
                        .color(TEXT_PRIMARY),
                )
                .truncate(),
            );
            ui.add(
                egui::Label::new(RichText::new(subtitle).size(9.3).color(TEXT_MUTED)).truncate(),
            );
        },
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

    // Allocate ONE exact banner rect sliced into 5 columns + 3 locked horizontal Y bands so
    // headers, big metrics, and bottom bars align on the exact same pixel row across all columns.
    let outer_w = (ui.available_width() - 2.0).max(740.0);
    let (banner_rect, _) =
        ui.allocate_exact_size(vec2(outer_w, BannerBandLayout::HEIGHT), egui::Sense::hover());
    ui.painter().rect_filled(banner_rect, CornerRadius::same(14), Color32::from_rgb(13, 17, 34));

    let layout = BannerBandLayout::compute(banner_rect);
    let col_rects = layout.col_rects;

    // 1. System Chassis (Glowing 3D Tower or Laptop + Name + Online + Windows version)
    {
        let c0 = egui::Rect::from_min_max(
            pos2(col_rects[0].left() + 4.0, col_rects[0].top()),
            pos2(col_rects[0].right() - 10.0, col_rects[0].bottom()),
        );
        let mut ui0 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(c0)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        ui0.spacing_mut().item_spacing.x = 9.0;
        let chassis_tex = if s.identity.chassis == crate::core::hardware::ChassisKind::Laptop {
            &app.textures.hw_laptop
        } else {
            &app.textures.hw_tower
        };
        paint_tex_icon(&mut ui0, chassis_tex, vec2(74.0, 74.0));
        ui0.vertical(|ui| {
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new(&s.identity.computer_name)
                        .size(15.5)
                        .strong()
                        .color(TEXT_PRIMARY),
                )
                .truncate(),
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
                ui.add(
                    egui::Label::new(
                        RichText::new(&s.identity.os_version)
                            .size(10.5)
                            .color(TEXT_SECONDARY),
                    )
                    .truncate(),
                );
            });
        });
    }

    // 2. CPU (Compact Blue Intel / Red AMD Chip + aligned Temp | % + Brand bar)
    {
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
        paint_banner_header(
            ui,
            layout.band_rect(1, layout.header_y, 12.0, 12.0),
            cpu_tex,
            vec2(34.0, 34.0),
            "CPU",
            13.0,
            &cpu_model,
        );
        let mut m1 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(layout.band_rect(1, layout.metric_y, 12.0, 12.0))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        m1.spacing_mut().item_spacing.x = 2.0;
        m1.label(RichText::new(&cpu_temp).size(18.5).strong().color(TEXT_PRIMARY));
        paint_inline_metric_sep(&mut m1);
        m1.label(
            RichText::new(format!("{:.0}%", s.cpu_usage_pct))
                .size(15.0)
                .strong()
                .color(cpu_accent),
        );
        let f1_rect = layout.band_rect(1, layout.footer_y, 12.0, 12.0);
        let mut f1 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(f1_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        f1.set_width(f1_rect.width());
        paint_gradient_bar(&mut f1, s.cpu_usage_pct / 100.0, 5.5, cpu_bar_l, cpu_accent);
    }

    // 3. GPU (Larger Neon Green RTX / Universal Card + aligned Temp | % + Brand bar)
    {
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
        paint_banner_header(
            ui,
            layout.band_rect(2, layout.header_y, 12.0, 12.0),
            gpu_tex,
            vec2(68.0, 40.0),
            "GPU",
            13.0,
            &gpu_short,
        );
        let mut m2 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(layout.band_rect(2, layout.metric_y, 12.0, 12.0))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        m2.spacing_mut().item_spacing.x = 2.0;
        m2.label(RichText::new(&gpu_temp).size(18.5).strong().color(TEXT_PRIMARY));
        paint_inline_metric_sep(&mut m2);
        m2.label(
            RichText::new(format!("{gpu_pct:.0}%"))
                .size(15.0)
                .strong()
                .color(gpu_accent),
        );
        let f2_rect = layout.band_rect(2, layout.footer_y, 12.0, 12.0);
        let mut f2 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(f2_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        f2.set_width(f2_rect.width());
        paint_gradient_bar(&mut f2, gpu_pct / 100.0, 5.5, gpu_bar_l, gpu_accent);
    }

    // 4. RAM (Compact Golden DDR5 Stick + aligned % | Used/Total GB + Warm Gold bar)
    {
        let ram_sub = format!("{ram_line1} · {ram_line2}");
        paint_banner_header(
            ui,
            layout.band_rect(3, layout.header_y, 12.0, 12.0),
            &app.textures.hw_ram_ddr5,
            vec2(48.0, 34.0),
            "RAM",
            13.0,
            &ram_sub,
        );
        let mut m3 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(layout.band_rect(3, layout.metric_y, 12.0, 12.0))
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        m3.spacing_mut().item_spacing.x = 2.0;
        m3.label(
            RichText::new(format!("{:.0}%", s.ram_usage_pct))
                .size(18.5)
                .strong()
                .color(TEXT_PRIMARY),
        );
        paint_inline_metric_sep(&mut m3);
        m3.label(
            RichText::new(format!("{:.1} / {:.0} GB", s.ram_used_gb, s.ram_total_gb))
                .size(11.0)
                .color(TEXT_SECONDARY),
        );
        let f3_rect = layout.band_rect(3, layout.footer_y, 12.0, 12.0);
        let mut f3 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(f3_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        f3.set_width(f3_rect.width());
        paint_gradient_bar(
            &mut f3,
            s.ram_usage_pct / 100.0,
            5.5,
            Color32::from_rgb(245, 158, 11),
            Color32::from_rgb(253, 224, 71),
        );
    }

    // 5. Motherboard & BIOS (Red MSI / Universal Board + aligned BIOS & Check + aligned status row)
    {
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

        paint_banner_header(
            ui,
            layout.band_rect(4, layout.header_y, 12.0, 6.0),
            mb_tex,
            vec2(40.0, 40.0),
            "Motherboard & BIOS",
            12.2,
            &board_model,
        );

        let m4_rect = layout.band_rect(4, layout.metric_y, 12.0, 6.0);
        let mut m4 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(m4_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        let bios_headline = if let Some(ref latest) = bios_latest {
            format!("BIOS {} -> {latest}", s.identity.bios_version)
        } else {
            format!("BIOS {}", s.identity.bios_version)
        };
        m4.label(
            RichText::new(bios_headline)
                .size(13.0)
                .strong()
                .color(if bios_latest.is_some() {
                    NEON_AMBER
                } else {
                    TEXT_PRIMARY
                }),
        );
        let bios_has_update = bios_latest.is_some();
        m4.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let btn_lbl = if bios_has_update { "Update" } else { "Check" };
            let btn = egui::Button::new(
                RichText::new(btn_lbl).size(11.0).color(if bios_has_update {
                    NEON_AMBER
                } else {
                    TEXT_PRIMARY
                }),
            )
            .fill(Color32::from_rgb(18, 23, 45))
            .stroke(Stroke::new(
                1.0_f32,
                if bios_has_update {
                    NEON_AMBER
                } else {
                    Color32::from_rgb(92, 108, 162)
                },
            ))
            .corner_radius(CornerRadius::same(12))
            .min_size(vec2(54.0, 22.0));
            if ui.add(btn).clicked() {
                check_drivers = true;
            }
        });

        let f4_rect = layout.band_rect(4, layout.footer_y, 12.0, 6.0);
        let mut f4 = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(f4_rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        f4.spacing_mut().item_spacing.x = 4.0;
        if checking_now {
            f4.label(RichText::new("Checking...").size(10.2).color(NEON_CYAN));
        } else if fw_blocked {
            f4.label(RichText::new("Allow firewall").size(10.2).color(NEON_AMBER));
        } else if bios_has_update {
            f4.label(
                RichText::new("BIOS update available")
                    .size(10.2)
                    .color(NEON_AMBER)
                    .strong(),
            );
        } else if checked_online {
            let (cr, _) = f4.allocate_exact_size(vec2(11.0, 11.0), egui::Sense::hover());
            paint_icon(f4.painter(), cr, IconKind::CheckCircle, NEON_GREEN);
            f4.label(RichText::new("Up to date").size(10.2).color(NEON_GREEN));
        } else {
            f4.label(RichText::new("Ready").size(10.2).color(TEXT_MUTED));
        }
    }

    // Outer gradient border + exact vertical dividers centered in the empty gutters between columns
    paint_banner_gradient_border(ui.painter(), banner_rect);
    for col in col_rects.iter().take(4) {
        let div_x = col.right();
        ui.painter().line_segment(
            [pos2(div_x, banner_rect.top() + 14.0), pos2(div_x, banner_rect.bottom() - 14.0)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(92, 108, 158, 76)),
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
    let mut custom_drag_update: Option<(String, String, bool, f32)> = None;
    card_frame().show(ui, |ui| {
        ui.set_min_height(322.0);
        ui.horizontal(|ui| {
            card_header_title_3d(ui, &app.textures, IconKind::Fan, NEON_CYAN, "Cooling (Fans)", 15.0);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Curves >").clicked() {
                    app.page = NavPage::Cooling;
                }
            });
        });
        ui.add_space(5.0);

        let fan_count = app.snapshot.fans.len();
        let active_mode = app.config.active_profile().cooling_mode;
        let is_custom_mode = active_mode == CoolingMode::Custom;
        let live_control_active =
            app.config.enable_fan_control && !app.snapshot.conflicts.fancontrol_running;
        ui.horizontal(|ui| {
            let (state_text, state_col) = if live_control_active && app.snapshot.emergency_cooling {
                ("Thermal 100%", theme::NEON_RED)
            } else if live_control_active && is_custom_mode {
                ("Custom", NEON_PURPLE)
            } else if live_control_active {
                ("Auto Cooling", NEON_GREEN)
            } else {
                ("Monitor Only", NEON_CYAN)
            };
            status_pill(ui, &format!("{fan_count} Fans · {state_text}"), state_col);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut mode = active_mode;
                let prev = mode;
                let combo_w = ui.available_width().clamp(118.0, 148.0);
                egui::ComboBox::from_id_salt("dash_cooling_mode")
                    .selected_text(mode.label())
                    .width(combo_w)
                    .show_ui(ui, |ui| {
                        for m in CoolingMode::ALL {
                            ui.selectable_value(&mut mode, m, m.label());
                        }
                    });
                if mode != prev {
                    app.set_cooling_mode(mode);
                }
                if ui.available_width() >= 40.0 {
                    ui.label(RichText::new("Mode").size(11.0).color(TEXT_MUTED));
                }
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
            // In Custom mode every bar becomes a live draggable slider (AIO Pump floored >=65%).
            let fans = app.snapshot.fans.clone();
            for row in fans.chunks(2) {
                ui.columns(2, |cols| {
                    for (col_idx, fan) in row.iter().enumerate() {
                        let is_pump = fan.id == "nct6687d/0";
                        let accent = if is_custom_mode {
                            Color32::from_rgb(176, 108, 255)
                        } else if fan.is_gpu {
                            NEON_BLUE
                        } else {
                            NEON_CYAN
                        };
                        let border_col = if is_custom_mode {
                            Color32::from_rgba_unmultiplied(168, 85, 247, 105)
                        } else {
                            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 72)
                        };
                        let angle = app.fan_angle(&fan.id);
                        let chan_manual = app
                            .config
                            .fan_channels
                            .iter()
                            .find(|c| c.id == fan.id && c.manual_override)
                            .map(|c| c.manual_percent);
                        let display_pct = if is_custom_mode {
                            chan_manual.unwrap_or(fan.current_percent).clamp(0.0, 100.0)
                        } else {
                            fan.current_percent.clamp(0.0, 100.0)
                        };

                        egui::Frame::NONE
                            .fill(Color32::from_rgb(16, 20, 40))
                            .stroke(Stroke::new(1.0_f32, border_col))
                            .corner_radius(CornerRadius::same(12))
                            .inner_margin(Margin::symmetric(8, 8))
                            .show(&mut cols[col_idx], |ui| {
                                ui.set_min_height(70.0);
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 6.0;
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
                                                        RichText::new(format!("{display_pct:.0}%"))
                                                            .size(11.0)
                                                            .strong()
                                                            .color(accent),
                                                    );
                                                },
                                            );
                                        });
                                        ui.add_space(2.0);
                                        if is_custom_mode && fan.controllable {
                                            let min_p = if is_pump { 65.0 } else { 0.0 };
                                            if let Some(new_pct) = interactive_fan_duty_slider(
                                                ui,
                                                display_pct,
                                                min_p,
                                                5.5,
                                                NEON_BLUE,
                                                NEON_PURPLE,
                                            ) {
                                                custom_drag_update =
                                                    Some((fan.id.clone(), fan.label.clone(), is_pump, new_pct));
                                            }
                                        } else {
                                            paint_fan_duty_bar(
                                                ui,
                                                display_pct / 100.0,
                                                5.0,
                                                accent,
                                                NEON_PURPLE,
                                            );
                                        }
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
                let footer_note = if is_custom_mode {
                    format!("Custom mode · Drag any fan bar (AIO Pump min 65%) · {cpu_t} · {gpu_t}")
                } else {
                    format!("Live hardware speed · {cpu_t} · {gpu_t}")
                };
                ui.label(RichText::new(footer_note).size(10.0).color(TEXT_MUTED));
            });
        }
    });

    if let Some((fan_id, label, is_pump, new_pct)) = custom_drag_update {
        app.set_custom_fan_duty(&fan_id, &label, is_pump, new_pct);
    }
}

fn render_motherboard_rgb_card(app: &mut TotalControlApp, ui: &mut Ui, time: f64) {
    let mut apply_needed = false;
    let mut enable_live_clicked = false;

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            card_header_title_3d(
                ui,
                &app.textures,
                IconKind::Motherboard,
                NEON_CYAN,
                "Motherboard Lighting",
                14.5,
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .small_button("Headers >")
                    .on_hover_text("Open full Motherboard RGB headers page")
                    .clicked()
                {
                    app.page = NavPage::LightingMotherboard;
                }
                let mb = &mut app.config.active_profile_mut().motherboard_rgb;
                if neon_toggle(ui, &mut mb.enabled)
                    .on_hover_text("Turn Motherboard RGB lights on or off")
                    .changed()
                {
                    apply_needed = true;
                }
            });
        });
        ui.add_space(5.0);

        ui.horizontal(|ui| {
            let preview_cfg = app.config.active_profile().motherboard_rgb.clone();
            let (rect, _) = ui.allocate_exact_size(vec2(154.0, 110.0), egui::Sense::hover());
            paint_motherboard_preview(
                ui.painter(),
                rect,
                &preview_cfg,
                time,
                &app.textures.motherboard_msi,
                &app.textures.motherboard_msi_glow,
            );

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
            card_header_title_3d(ui, &app.textures, IconKind::Ram, NEON_PURPLE, "RAM Lighting", 14.5);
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
                if neon_toggle(ui, power_ref)
                    .on_hover_text("Turn RAM RGB lights on or off")
                    .changed()
                {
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
                let sticks_mixed = editing_all
                    && !app.config.active_profile().ram_sync_all
                    && app.config.active_profile().ram_sticks.len() > 1
                    && app.config.active_profile().ram_sticks
                        .windows(2)
                        .any(|w| w[0].effect != w[1].effect || w[0].enabled != w[1].enabled);
                let mut zone_copy = if editing_all {
                    let prof = app.config.active_profile();
                    if !prof.ram_sync_all && !prof.ram_sticks.is_empty() {
                        prof.ram_sticks[0].clone()
                    } else {
                        prof.ram_rgb.clone()
                    }
                } else {
                    app.config.active_profile().ram_sticks[app.selected_ram_stick.unwrap()].clone()
                };
                let mut zone_changed = false;

                ui.horizontal(|ui| {
                    ui.label(RichText::new("Effect").size(11.0).color(TEXT_SECONDARY));
                    let prev = zone_copy.effect;
                    let selected_lbl = if sticks_mixed {
                        "Per-Stick"
                    } else {
                        zone_copy.effect.label()
                    };
                    egui::ComboBox::from_id_salt("dash_ram_effect")
                        .selected_text(selected_lbl)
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
            ui.spacing_mut().item_spacing.x = 8.0;
            let (icon_rect, _) = ui.allocate_exact_size(vec2(26.0, 26.0), egui::Sense::hover());
            ui.painter().image(
                app.textures.nav_phone.id(),
                icon_rect,
                egui::Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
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
                    ui.label(RichText::new(status_str).size(11.5).color(TEXT_PRIMARY).strong());
                });
            });
        });

        ui.add_space(6.0);
        // Title + mini glowing phone preview tucked on the right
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

        phone_feature_row_3d(ui, &app.textures, IconKind::Chart, NEON_CYAN, "Real-time system stats", running);
        ui.add_space(5.0);
        phone_feature_row_3d(ui, &app.textures, IconKind::Fan, NEON_PINK, "Temps, usage & fan speeds", running);
        ui.add_space(5.0);
        phone_feature_row_3d(ui, &app.textures, IconKind::Light, NEON_PURPLE, "Lighting & profile status", running);
        ui.add_space(5.0);
        phone_feature_row_3d(ui, &app.textures, IconKind::Shield, NEON_AMBER, "High-temp alerts", app.config.alerts.enabled);
        ui.add_space(10.0);

        let btn = egui::Button::new(
            RichText::new("Open on Phone")
                .size(12.0)
                .strong()
                .color(TEXT_PRIMARY),
        )
        .fill(Color32::from_rgb(48, 28, 94))
        .stroke(Stroke::new(1.1_f32, Color32::from_rgb(164, 108, 248)))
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
        // Header: 3D sidebar chart icon + title + focus badge + sleek time-window selector
        ui.horizontal(|ui| {
            card_header_title_3d(ui, &app.textures, IconKind::Chart, SERIES_CPU, "Live Performance", 14.5);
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
        let deck_h = 184.0_f32;
        let panel_w = (avail * 0.35).clamp(296.0, 368.0).floor();
        let chart_w = (avail - panel_w - gap).max(240.0).floor();

        let s = &app.snapshot;
        let pts = app.history_window(app.chart_window.seconds(), 90);
        let window_secs = app.chart_window.seconds();

        let [cpu_smooth, ram_smooth, gpu_smooth, vram_smooth] = app.perf_smooth;
        let cpu_pct = s.cpu_usage_pct;
        let gpu_pct = s.gpu_usage_pct.unwrap_or(0.0);
        let vram_pct = s.vram_usage_pct();

        let cpu_model = s.identity.clean_cpu_name();
        let logical_threads = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(0);
        let cpu_meta = match (s.cpu_temp_c, logical_threads) {
            (Some(t), n) if n > 0 => format!("{n}T · {t:.0}°C"),
            (Some(t), _) => format!("{t:.0}°C"),
            (None, n) if n > 0 => format!("{n} Threads"),
            _ => "Active".into(),
        };
        let ram_readout = format!("{:.1} / {:.1} GB", s.ram_used_gb, s.ram_total_gb);
        let gpu_model = s
            .gpu_name
            .as_deref()
            .filter(|g| !g.trim().is_empty())
            .unwrap_or(&s.identity.gpu_name)
            .replace("NVIDIA GeForce ", "RTX ")
            .replace("RTX RTX ", "RTX ");
        let vram_readout = match (s.vram_used_mb, s.vram_total_mb) {
            (Some(u), Some(t)) if t > 0.0 => format!("{:.1} / {:.1} GB", u / 1024.0, t / 1024.0),
            _ => format!("{vram_pct:.0}%"),
        };

        let mut clicked_series: Option<MetricSeries> = None;

        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            // Left: tall, crisp smooth-spline telemetry canvas with hover crosshair & time grid
            ui.allocate_ui(vec2(chart_w, deck_h), |ui| {
                paint_performance_chart(ui, &pts, deck_h, window_secs, app.focused_metric);
            });
            ui.add_space(gap);

            // Right: clean stacked dark-glass System Consumption card (CPU, RAM, GPU + VRAM) with smooth gliding bars
            let (panel_rect, _) = ui.allocate_exact_size(vec2(panel_w, deck_h), egui::Sense::hover());
            let p = ui.painter();
            p.rect_filled(panel_rect, CornerRadius::same(12), Color32::from_rgb(11, 15, 29));
            p.rect_stroke(
                panel_rect,
                CornerRadius::same(12),
                Stroke::new(1.0_f32, Color32::from_rgb(34, 42, 72)),
                egui::StrokeKind::Inside,
            );

            let inner = panel_rect.shrink2(vec2(12.0, 9.0));
            let mut list_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(inner)
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            list_ui.set_width(inner.width());
            list_ui.spacing_mut().item_spacing.y = 0.0;

            let paint_smooth_bar = |painter: &egui::Painter, rect: egui::Rect, pct: f32, col: Color32, dimmed: bool| {
                let r = CornerRadius::same((rect.height() * 0.5).max(2.0) as u8);
                painter.rect_filled(rect, r, Color32::from_rgb(24, 30, 52));
                let frac = (pct / 100.0).clamp(0.0, 1.0);
                if frac > 0.005 {
                    let fill_w = (rect.width() * frac).max(rect.height());
                    let fill_rect = egui::Rect::from_min_max(
                        rect.min,
                        pos2((rect.left() + fill_w).min(rect.right()), rect.bottom()),
                    );
                    let alpha = if dimmed { 70 } else { 235 };
                    painter.rect_filled(
                        fill_rect,
                        r,
                        Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha),
                    );
                }
            };

            // --- Row 1: CPU ---
            {
                let is_focused = app.focused_metric == Some(MetricSeries::Cpu);
                let is_dimmed = app.focused_metric.is_some() && !is_focused;
                let (row_rect, resp) =
                    list_ui.allocate_exact_size(vec2(inner.width(), 48.0), egui::Sense::click());
                if resp.clicked() {
                    clicked_series = Some(MetricSeries::Cpu);
                }
                let rp = list_ui.painter();
                if is_focused || resp.hovered() {
                    rp.rect_filled(
                        row_rect.expand2(vec2(5.0, 1.0)),
                        CornerRadius::same(8),
                        Color32::from_rgba_unmultiplied(SERIES_CPU.r(), SERIES_CPU.g(), SERIES_CPU.b(), if is_focused { 22 } else { 11 }),
                    );
                }
                let icon_r = egui::Rect::from_min_size(pos2(row_rect.left(), row_rect.top() + 1.0), vec2(15.0, 15.0));
                paint_icon(rp, icon_r, IconKind::Cpu, if is_dimmed { TEXT_MUTED } else { SERIES_CPU });
                rp.text(
                    pos2(row_rect.left() + 21.0, row_rect.top() + 8.5),
                    egui::Align2::LEFT_CENTER,
                    "CPU",
                    egui::FontId::proportional(12.5),
                    if is_dimmed { TEXT_SECONDARY } else { TEXT_PRIMARY },
                );
                rp.text(
                    pos2(row_rect.right(), row_rect.top() + 8.5),
                    egui::Align2::RIGHT_CENTER,
                    format!("{cpu_pct:.0}%"),
                    egui::FontId::proportional(12.5),
                    if is_dimmed { TEXT_MUTED } else { TEXT_PRIMARY },
                );
                rp.text(
                    pos2(row_rect.left(), row_rect.top() + 25.0),
                    egui::Align2::LEFT_CENTER,
                    &cpu_model,
                    egui::FontId::proportional(10.0),
                    TEXT_MUTED,
                );
                rp.text(
                    pos2(row_rect.right(), row_rect.top() + 25.0),
                    egui::Align2::RIGHT_CENTER,
                    &cpu_meta,
                    egui::FontId::proportional(10.0),
                    TEXT_SECONDARY,
                );
                let bar_r = egui::Rect::from_min_max(
                    pos2(row_rect.left(), row_rect.bottom() - 7.0),
                    pos2(row_rect.right(), row_rect.bottom() - 2.0),
                );
                paint_smooth_bar(rp, bar_r, cpu_smooth, SERIES_CPU, is_dimmed);
            }

            list_ui.add_space(6.0);

            // --- Row 2: RAM ---
            {
                let is_focused = app.focused_metric == Some(MetricSeries::Ram);
                let is_dimmed = app.focused_metric.is_some() && !is_focused;
                let (row_rect, resp) =
                    list_ui.allocate_exact_size(vec2(inner.width(), 34.0), egui::Sense::click());
                if resp.clicked() {
                    clicked_series = Some(MetricSeries::Ram);
                }
                let rp = list_ui.painter();
                if is_focused || resp.hovered() {
                    rp.rect_filled(
                        row_rect.expand2(vec2(5.0, 1.0)),
                        CornerRadius::same(8),
                        Color32::from_rgba_unmultiplied(SERIES_RAM.r(), SERIES_RAM.g(), SERIES_RAM.b(), if is_focused { 22 } else { 11 }),
                    );
                }
                let icon_r = egui::Rect::from_min_size(pos2(row_rect.left(), row_rect.top() + 2.0), vec2(15.0, 15.0));
                paint_icon(rp, icon_r, IconKind::Ram, if is_dimmed { TEXT_MUTED } else { SERIES_RAM });
                rp.text(
                    pos2(row_rect.left() + 21.0, row_rect.top() + 9.5),
                    egui::Align2::LEFT_CENTER,
                    "RAM",
                    egui::FontId::proportional(12.5),
                    if is_dimmed { TEXT_SECONDARY } else { TEXT_PRIMARY },
                );
                rp.text(
                    pos2(row_rect.right(), row_rect.top() + 9.5),
                    egui::Align2::RIGHT_CENTER,
                    &ram_readout,
                    egui::FontId::proportional(11.5),
                    if is_dimmed { TEXT_MUTED } else { TEXT_SECONDARY },
                );
                let bar_r = egui::Rect::from_min_max(
                    pos2(row_rect.left(), row_rect.bottom() - 7.0),
                    pos2(row_rect.right(), row_rect.bottom() - 2.0),
                );
                paint_smooth_bar(rp, bar_r, ram_smooth, SERIES_RAM, is_dimmed);
            }

            list_ui.add_space(6.0);

            // --- Row 3: GPU + nested smooth VRAM bar ---
            {
                let gpu_focused = app.focused_metric == Some(MetricSeries::Gpu);
                let vram_focused = app.focused_metric == Some(MetricSeries::Vram);
                let gpu_dimmed = app.focused_metric.is_some() && !gpu_focused;
                let vram_dimmed = app.focused_metric.is_some() && !vram_focused;

                let (gpu_rect, gpu_resp) =
                    list_ui.allocate_exact_size(vec2(inner.width(), 47.0), egui::Sense::click());
                if gpu_resp.clicked() {
                    clicked_series = Some(MetricSeries::Gpu);
                }
                let rp = list_ui.painter();
                if gpu_focused || gpu_resp.hovered() {
                    rp.rect_filled(
                        gpu_rect.expand2(vec2(5.0, 1.0)),
                        CornerRadius::same(8),
                        Color32::from_rgba_unmultiplied(SERIES_GPU.r(), SERIES_GPU.g(), SERIES_GPU.b(), if gpu_focused { 22 } else { 11 }),
                    );
                }
                let icon_r = egui::Rect::from_min_size(pos2(gpu_rect.left(), gpu_rect.top() + 1.0), vec2(15.0, 15.0));
                paint_icon(rp, icon_r, IconKind::Gpu, if gpu_dimmed { TEXT_MUTED } else { SERIES_GPU });
                rp.text(
                    pos2(gpu_rect.left() + 21.0, gpu_rect.top() + 8.5),
                    egui::Align2::LEFT_CENTER,
                    "GPU",
                    egui::FontId::proportional(12.5),
                    if gpu_dimmed { TEXT_SECONDARY } else { TEXT_PRIMARY },
                );
                rp.text(
                    pos2(gpu_rect.right(), gpu_rect.top() + 8.5),
                    egui::Align2::RIGHT_CENTER,
                    format!("{gpu_pct:.0}%"),
                    egui::FontId::proportional(12.5),
                    if gpu_dimmed { TEXT_MUTED } else { TEXT_PRIMARY },
                );
                rp.text(
                    pos2(gpu_rect.left(), gpu_rect.top() + 25.0),
                    egui::Align2::LEFT_CENTER,
                    &gpu_model,
                    egui::FontId::proportional(10.0),
                    TEXT_MUTED,
                );
                rp.text(
                    pos2(gpu_rect.right(), gpu_rect.top() + 25.0),
                    egui::Align2::RIGHT_CENTER,
                    &vram_readout,
                    egui::FontId::proportional(10.0),
                    TEXT_SECONDARY,
                );
                let gpu_bar = egui::Rect::from_min_max(
                    pos2(gpu_rect.left(), gpu_rect.bottom() - 7.0),
                    pos2(gpu_rect.right(), gpu_rect.bottom() - 2.0),
                );
                paint_smooth_bar(rp, gpu_bar, gpu_smooth, SERIES_GPU, gpu_dimmed);

                list_ui.add_space(4.0);

                // Slim clickable VRAM sub-bar nested cleanly beneath GPU
                let (vram_rect, vram_resp) =
                    list_ui.allocate_exact_size(vec2(inner.width(), 18.0), egui::Sense::click());
                if vram_resp.clicked() {
                    clicked_series = Some(MetricSeries::Vram);
                }
                let vp = list_ui.painter();
                if vram_focused || vram_resp.hovered() {
                    vp.rect_filled(
                        vram_rect.expand2(vec2(5.0, 0.0)),
                        CornerRadius::same(6),
                        Color32::from_rgba_unmultiplied(SERIES_VRAM.r(), SERIES_VRAM.g(), SERIES_VRAM.b(), if vram_focused { 22 } else { 11 }),
                    );
                }
                vp.text(
                    pos2(vram_rect.left(), vram_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    "VRAM",
                    egui::FontId::proportional(9.5),
                    if vram_dimmed { TEXT_MUTED } else { SERIES_VRAM },
                );
                vp.text(
                    pos2(vram_rect.right(), vram_rect.center().y),
                    egui::Align2::RIGHT_CENTER,
                    format!("{vram_pct:.0}%"),
                    egui::FontId::proportional(9.5),
                    if vram_dimmed { TEXT_MUTED } else { TEXT_SECONDARY },
                );
                let vram_bar = egui::Rect::from_min_max(
                    pos2(vram_rect.left() + 36.0, vram_rect.center().y - 2.0),
                    pos2(vram_rect.right() - 32.0, vram_rect.center().y + 2.0),
                );
                paint_smooth_bar(vp, vram_bar, vram_smooth, SERIES_VRAM, vram_dimmed);
            }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_banner_bands_align_across_all_hardware_columns_and_stay_inside_border() {
        for width in [880.0_f32, 1060.0, 1280.0, 1600.0] {
            let banner = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(width, BannerBandLayout::HEIGHT));
            let layout = BannerBandLayout::compute(banner);

            // Columns partition inner width strictly without overlap
            for i in 0..4 {
                assert!(
                    (layout.col_rects[i].right() - layout.col_rects[i + 1].left()).abs() < 0.01,
                    "column {i} and {} must meet cleanly at width={width}",
                    i + 1
                );
                assert!(layout.col_rects[i].width() >= 140.0);
            }

            // Every hardware column (CPU, GPU, RAM, MB) shares identical header/metric/footer Y bands
            let ref_h = layout.band_rect(1, layout.header_y, 12.0, 12.0);
            let ref_m = layout.band_rect(1, layout.metric_y, 12.0, 12.0);
            let ref_f = layout.band_rect(1, layout.footer_y, 12.0, 12.0);
            for col in 2..=4 {
                let pad_r = if col == 4 { 6.0 } else { 12.0 };
                assert_eq!(layout.band_rect(col, layout.header_y, 12.0, pad_r).y_range(), ref_h.y_range());
                assert_eq!(layout.band_rect(col, layout.metric_y, 12.0, pad_r).y_range(), ref_m.y_range());
                assert_eq!(layout.band_rect(col, layout.footer_y, 12.0, pad_r).y_range(), ref_f.y_range());
            }

            // Bottom progress bars & BIOS status always keep >= 10 px clearance above the outer border
            assert!(
                banner.bottom() - ref_f.bottom() >= 10.0,
                "footer band too close to outer border: gap={}",
                banner.bottom() - ref_f.bottom()
            );
            // Bands never overlap vertically
            assert!(ref_h.bottom() < ref_m.top());
            assert!(ref_m.bottom() < ref_f.top());
        }
    }

    #[test]
    fn banner_header_never_wraps_or_overflows_vertical_band() {
        let ctx = egui::Context::default();
        let tex = ctx.load_texture(
            "test_icon",
            egui::ColorImage::new([4, 4], Color32::WHITE),
            egui::TextureOptions::LINEAR,
        );
        for width in [900.0_f32, 1120.0, 1440.0] {
            let banner = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(width, BannerBandLayout::HEIGHT));
            let layout = BannerBandLayout::compute(banner);
            let mut raw = egui::RawInput::default();
            raw.screen_rect = Some(egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(width + 40.0, 200.0)));
            let _ = ctx.run(raw, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let cases = [
                        (1, vec2(34.0, 34.0), "CPU", 13.0, "Intel Core i7-14700KF"),
                        (2, vec2(68.0, 40.0), "GPU", 13.0, "GeForce RTX 4070 Ti SUPER"),
                        (3, vec2(48.0, 34.0), "RAM", 13.0, "64 GB (2 x 32 GB) · DDR5-6000"),
                        (4, vec2(40.0, 40.0), "Motherboard & BIOS", 12.2, "MSI PRO B760M-A WIFI"),
                    ];
                    for (col, icon_sz, title, title_sz, sub) in cases {
                        let pad_r = if col == 4 { 6.0 } else { 12.0 };
                        let r = layout.band_rect(col, layout.header_y, 12.0, pad_r);
                        paint_banner_header(ui, r, &tex, icon_sz, title, title_sz, sub);
                        // Header rect stays strictly inside header_y band (42 px)
                        assert!(r.height() <= 42.1);
                    }
                });
            });
        }
    }
}
