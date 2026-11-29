//! Embedded owner Total Control logo, glowing banner wave, animated multi-fan wheels,
//! detailed MSI PRO B760M-A motherboard preview, and clickable animated DDR5 RAM sticks.

use crate::core::rgb::{RgbEffect, ZoneLightingConfig};
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::theme::{
    self, BORDER_SUBTLE, CARD_BG_ALT, NEON_CYAN, NEON_PINK, NEON_PURPLE, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY, TRACK_BG, lerp_color, rainbow_at,
};
use egui::{Color32, CornerRadius, Painter, Rect, Shape, Stroke, TextureHandle, Vec2, pos2, vec2};

const LOGO_PNG_BYTES: &[u8] = include_bytes!("../../assets/logo.png");

/// Decodes the owner's embedded PNG logo into a crisp 64x64 RGBA window/taskbar icon.
pub fn build_window_icon() -> egui::IconData {
    if let Ok(img) = image::load_from_memory(LOGO_PNG_BYTES) {
        let resized = img
            .resize_exact(64, 64, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        return egui::IconData {
            rgba: resized.into_raw(),
            width: 64,
            height: 64,
        };
    }
    egui::IconData {
        rgba: vec![0u8; 32 * 32 * 4],
        width: 32,
        height: 32,
    }
}

/// Loads the owner's embedded PNG logo as a smooth GPU texture for headers and icons.
pub fn load_logo_texture(ctx: &egui::Context) -> TextureHandle {
    let color_image = if let Ok(img) = image::load_from_memory(LOGO_PNG_BYTES) {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
    } else {
        egui::ColorImage::new([32, 32], Color32::TRANSPARENT)
    };
    ctx.load_texture("total_control_logo", color_image, egui::TextureOptions::LINEAR)
}

/// Paints the owner's logo texture inside `rect` with a subtle neon glow behind it.
pub fn paint_logo_image(painter: &Painter, rect: Rect, tex: &TextureHandle, with_glow: bool) {
    if with_glow {
        let c = rect.center();
        let r = rect.width().min(rect.height()) * 0.54;
        painter.circle_filled(c, r, Color32::from_rgba_unmultiplied(168, 85, 247, 26));
        painter.circle_filled(
            c + vec2(r * 0.16, r * 0.12),
            r * 0.72,
            Color32::from_rgba_unmultiplied(34, 211, 238, 22),
        );
    }
    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

/// Paints a flowing neon rainbow wave across the right portion of the hero banner,
/// fading cleanly so the "Total Control" title on the left stays crisp and legible.
pub fn paint_header_ribbon(painter: &Painter, rect: Rect, time: f64) {
    let steps = 56usize;
    let t = (time * 0.28) as f32;
    let start_x = rect.left() + rect.width() * 0.24;
    let span_w = (rect.right() - start_x).max(40.0);

    for layer in 0..3 {
        let mut pts = Vec::with_capacity(steps + 1);
        let y_off = (layer as f32 - 1.0) * 8.0;
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = start_x + u * span_w;
            let wave = ((u * 4.8 - t * 2.2 + layer as f32 * 0.65).sin() * 11.0)
                + ((u * 2.1 + t * 1.1).cos() * 5.0);
            let y = rect.center().y + y_off + wave;
            pts.push(pos2(x, y));
        }
        for i in 0..steps {
            let u = i as f32 / steps as f32;
            // Smooth fade-in on left edge and gentle taper on right edge
            let fade = (u / 0.22).clamp(0.0, 1.0) * ((1.0 - u) / 0.15).clamp(0.0, 1.0);
            let mut col = rainbow_at(u * 0.85 + t * 0.18 + layer as f32 * 0.14);
            let base_alpha = match layer {
                0 => 38.0,
                1 => 115.0,
                _ => 62.0,
            };
            let alpha = (base_alpha * fade) as u8;
            let width = match layer {
                0 => 13.0_f32,
                1 => 3.5_f32,
                _ => 7.0_f32,
            };
            col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha);
            painter.line_segment([pts[i], pts[i + 1]], Stroke::new(width, col));
        }
    }
}

/// Draws an individual animated neon fan wheel spinning proportionally to its live RPM.
pub fn paint_mini_fan(
    painter: &Painter,
    rect: Rect,
    time: f64,
    rpm: u32,
    duty_pct: f32,
    accent: Color32,
) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.45;

    // Subtle neon halo behind the ring
    painter.circle_filled(
        c,
        r * 1.06,
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 18),
    );

    // Background track ring
    painter.circle_stroke(c, r, Stroke::new(3.2_f32, Color32::from_rgb(28, 34, 62)));

    // Glowing duty-arc around the outer ring
    let segs = 28usize;
    let active_segs = ((duty_pct.clamp(0.0, 100.0) / 100.0) * segs as f32).round() as usize;
    let start_ang = -std::f32::consts::FRAC_PI_2;
    for i in 0..active_segs.max(1) {
        let f0 = i as f32 / segs as f32;
        let f1 = (i + 1) as f32 / segs as f32;
        let a0 = start_ang + f0 * std::f32::consts::TAU;
        let a1 = start_ang + f1 * std::f32::consts::TAU;
        let p0 = pos2(c.x + a0.cos() * r, c.y + a0.sin() * r);
        let p1 = pos2(c.x + a1.cos() * r, c.y + a1.sin() * r);
        let col = lerp_color(accent, NEON_PURPLE, f0);
        painter.line_segment([p0, p1], Stroke::new(3.4_f32, col));
    }

    // Inner dark shroud
    painter.circle_filled(c, r * 0.80, Color32::from_rgb(12, 16, 32));

    // Spinning curved blades (speed scales smoothly with real RPM)
    let speed = if rpm == 0 {
        0.0
    } else {
        1.1 + ((rpm as f32) / 600.0).clamp(0.3, 6.0)
    };
    let rot = (time as f32) * speed;
    let blade_count = 7;
    for i in 0..blade_count {
        let ang = rot + (i as f32 / blade_count as f32) * std::f32::consts::TAU;
        let tip = pos2(c.x + ang.cos() * (r * 0.72), c.y + ang.sin() * (r * 0.72));
        let mid = pos2(
            c.x + (ang + 0.42).cos() * (r * 0.46),
            c.y + (ang + 0.42).sin() * (r * 0.46),
        );
        let base = pos2(c.x + ang.cos() * (r * 0.22), c.y + ang.sin() * (r * 0.22));
        let col = lerp_color(
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 200),
            Color32::from_rgb(112, 68, 195),
            i as f32 / blade_count as f32,
        );
        painter.add(Shape::convex_polygon(vec![base, mid, tip], col, Stroke::NONE));
    }

    // Center metallic hub
    painter.circle_filled(c, r * 0.24, Color32::from_rgb(24, 30, 56));
    painter.circle_stroke(c, r * 0.24, Stroke::new(1.3_f32, accent));
}

pub fn live_zone_color(cfg: &ZoneLightingConfig, phase: f32, time: f64) -> Color32 {
    if !cfg.enabled || cfg.effect == RgbEffect::Off {
        return Color32::from_rgb(38, 44, 68);
    }
    let speed = 0.3 + (cfg.speed as f32 / 100.0) * 2.2;
    let t = (time as f32) * speed;
    let raw = match cfg.effect {
        RgbEffect::Static => Color32::from_rgb(cfg.color[0], cfg.color[1], cfg.color[2]),
        RgbEffect::Breathing => {
            let pulse = 0.35 + 0.65 * (0.5 + 0.5 * (t * 2.0).sin());
            let c = Color32::from_rgb(cfg.color[0], cfg.color[1], cfg.color[2]);
            Color32::from_rgb(
                (c.r() as f32 * pulse) as u8,
                (c.g() as f32 * pulse) as u8,
                (c.b() as f32 * pulse) as u8,
            )
        }
        RgbEffect::ColorWave | RgbEffect::Meteor => {
            let a = Color32::from_rgb(cfg.color[0], cfg.color[1], cfg.color[2]);
            let b = Color32::from_rgb(cfg.color2[0], cfg.color2[1], cfg.color2[2]);
            lerp_color(a, b, 0.5 + 0.5 * (t + phase * 4.0).sin())
        }
        _ => rainbow_at(phase + t * 0.22),
    };
    let b = (cfg.brightness as f32 / 100.0).clamp(0.18, 1.0);
    Color32::from_rgb(
        (raw.r() as f32 * b) as u8,
        (raw.g() as f32 * b) as u8,
        (raw.b() as f32 * b) as u8,
    )
}

/// Detailed MSI PRO B760M-A WIFI stylized motherboard preview with VRM heatsinks,
/// CPU socket + Total Control logo, DIMM slot silhouettes, PCIe steel slot, and RGB headers.
pub fn paint_motherboard_preview(
    painter: &Painter,
    rect: Rect,
    cfg: &ZoneLightingConfig,
    time: f64,
    logo_tex: &TextureHandle,
) {
    // Dark matte PCB board
    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(12, 16, 30));
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.1_f32, Color32::from_rgb(48, 58, 96)),
        egui::StrokeKind::Inside,
    );

    let w = rect.width();
    let h = rect.height();
    let p = |fx: f32, fy: f32| pos2(rect.left() + w * fx, rect.top() + h * fy);

    // Subtle PCB copper trace accents
    let trace_col = Color32::from_rgba_unmultiplied(64, 80, 128, 65);
    painter.line_segment([p(0.24, 0.16), p(0.68, 0.16)], Stroke::new(1.0_f32, trace_col));
    painter.line_segment([p(0.68, 0.16), p(0.74, 0.24)], Stroke::new(1.0_f32, trace_col));
    painter.line_segment([p(0.24, 0.72), p(0.84, 0.72)], Stroke::new(1.0_f32, trace_col));

    // Left I/O & VRM brushed aluminum heatsink with glowing vertical light bar
    let left_vrm = Rect::from_min_max(p(0.06, 0.10), p(0.22, 0.70));
    painter.rect_filled(left_vrm, CornerRadius::same(4), Color32::from_rgb(24, 30, 52));
    painter.rect_stroke(
        left_vrm,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, Color32::from_rgb(56, 68, 110)),
        egui::StrokeKind::Inside,
    );
    for i in 0..5 {
        let u0 = i as f32 / 5.0;
        let u1 = (i + 1) as f32 / 5.0;
        let y0 = left_vrm.top() + 4.0 + u0 * (left_vrm.height() - 8.0);
        let y1 = left_vrm.top() + 4.0 + u1 * (left_vrm.height() - 8.0);
        let col = live_zone_color(cfg, u0 * 0.55, time);
        painter.line_segment(
            [pos2(left_vrm.center().x, y0), pos2(left_vrm.center().x, y1)],
            Stroke::new(3.2_f32, col),
        );
    }

    // Top VRM heatsink bar
    let top_vrm = Rect::from_min_max(p(0.26, 0.08), p(0.66, 0.19));
    painter.rect_filled(top_vrm, CornerRadius::same(3), Color32::from_rgb(24, 30, 52));
    let top_col = live_zone_color(cfg, 0.25, time);
    painter.line_segment(
        [
            pos2(top_vrm.left() + 4.0, top_vrm.center().y),
            pos2(top_vrm.right() - 4.0, top_vrm.center().y),
        ],
        Stroke::new(2.2_f32, top_col),
    );

    // Center LGA1700 CPU socket + glowing frame + real Total Control logo
    let sock = Rect::from_min_max(p(0.29, 0.24), p(0.63, 0.64));
    let sock_col = live_zone_color(cfg, 0.5, time);
    painter.rect_filled(sock.expand(2.5), CornerRadius::same(7), Color32::from_rgba_unmultiplied(sock_col.r(), sock_col.g(), sock_col.b(), 28));
    painter.rect_filled(sock, CornerRadius::same(6), CARD_BG_ALT);
    painter.rect_stroke(sock, CornerRadius::same(6), Stroke::new(1.5_f32, sock_col), egui::StrokeKind::Inside);
    paint_logo_image(painter, sock.shrink(5.0), logo_tex, false);

    // 4 mini DDR5 DIMM slot outlines on the right
    for s in 0..4 {
        let fx = 0.72 + s as f32 * 0.062;
        let active_slot = s == 1 || s == 3;
        let col = if active_slot {
            Color32::from_rgba_unmultiplied(168, 85, 247, 170)
        } else {
            Color32::from_rgb(38, 46, 74)
        };
        painter.line_segment([p(fx, 0.14), p(fx, 0.62)], Stroke::new(2.2_f32, col));
    }

    // Steel-reinforced PCIe x16 slot + M.2 shield
    let pcie = Rect::from_min_max(p(0.24, 0.74), p(0.76, 0.81));
    painter.rect_filled(pcie, CornerRadius::same(2), Color32::from_rgb(50, 60, 88));
    painter.rect_stroke(pcie, CornerRadius::same(2), Stroke::new(1.0_f32, Color32::from_rgb(100, 118, 160)), egui::StrokeKind::Inside);

    // Bottom edge glowing JARGB_V2 + JRGB1 addressable strip
    let segs = 10usize;
    for i in 0..segs {
        let u0 = i as f32 / segs as f32;
        let u1 = (i + 1) as f32 / segs as f32;
        let x0 = rect.left() + 10.0 + u0 * (w - 20.0);
        let x1 = rect.left() + 10.0 + u1 * (w - 20.0) - 2.0;
        let col = live_zone_color(cfg, u0, time);
        painter.line_segment(
            [pos2(x0, rect.bottom() - 7.0), pos2(x1.max(x0), rect.bottom() - 7.0)],
            Stroke::new(3.4_f32, col),
        );
    }
}

/// Interactive DDR5 RAM stick selector showing all 4 motherboard DIMM slots (A1, A2, B1, B2)
/// with the owner's installed sticks (default 2×32 GB in A2 & B2) individually clickable.
/// Clicking a stick selects it and triggers an animated selection glow, upward shimmer & chevron pointer!
/// Returns `true` if the user clicked to change the selected stick.
pub fn interactive_ram_preview(
    ui: &mut egui::Ui,
    size: Vec2,
    sticks: &[ZoneLightingConfig],
    synced_cfg: &ZoneLightingConfig,
    sync_all: bool,
    selected_stick: &mut usize,
    time: f64,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let painter = ui.painter();

    // Dark recessed DIMM bay background
    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(11, 15, 28));
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.1_f32, Color32::from_rgb(46, 56, 94)),
        egui::StrokeKind::Inside,
    );

    let installed_count = sticks.len().clamp(1, 4);
    if *selected_stick >= installed_count {
        *selected_stick = 0;
    }

    // Standard MSI dual-channel DDR5 slot mapping:
    // 2 sticks -> slots A2 (idx 1) and B2 (idx 3) are populated; A1 & B1 are empty.
    // 4 sticks -> all 4 slots populated.
    let slot_names = ["A1", "A2", "B1", "B2"];
    let slot_to_stick: [Option<usize>; 4] = match installed_count {
        1 => [None, Some(0), None, None],
        2 => [None, Some(0), None, Some(1)],
        3 => [Some(0), Some(1), None, Some(2)],
        _ => [Some(0), Some(1), Some(2), Some(3)],
    };

    let pad_x = (rect.width() * 0.13).clamp(16.0, 32.0);
    let usable_w = (rect.width() - pad_x * 2.0).max(40.0);
    let stick_w = (usable_w / 5.4).clamp(11.0, 22.0);
    let top_y = rect.top() + 18.0;
    let bot_y = rect.bottom() - 18.0;

    let pointer_pos = ui.input(|i| i.pointer.hover_pos());
    let mut selection_changed = false;
    let mut hovered_populated = false;

    for slot_idx in 0..4 {
        let cx = rect.left() + pad_x + (slot_idx as f32 / 3.0) * usable_w;
        let hit_rect = Rect::from_min_max(
            pos2(cx - stick_w * 0.95, rect.top() + 4.0),
            pos2(cx + stick_w * 0.95, rect.bottom() - 4.0),
        );
        let body = Rect::from_min_max(
            pos2(cx - stick_w * 0.5, top_y),
            pos2(cx + stick_w * 0.5, bot_y),
        );

        match slot_to_stick[slot_idx] {
            None => {
                // Empty DDR5 motherboard slot silhouette
                let slot_track = Rect::from_min_max(
                    pos2(cx - 2.6, top_y + 4.0),
                    pos2(cx + 2.6, bot_y - 4.0),
                );
                painter.rect_filled(slot_track, CornerRadius::same(2), Color32::from_rgb(20, 24, 42));
                painter.rect_stroke(
                    slot_track,
                    CornerRadius::same(2),
                    Stroke::new(1.0_f32, Color32::from_rgb(38, 45, 72)),
                    egui::StrokeKind::Inside,
                );
                // Top & bottom DIMM latches
                painter.rect_filled(
                    Rect::from_center_size(pos2(cx, top_y + 2.0), vec2(7.0, 3.0)),
                    CornerRadius::same(1),
                    Color32::from_rgb(44, 52, 82),
                );
                painter.rect_filled(
                    Rect::from_center_size(pos2(cx, bot_y - 2.0), vec2(7.0, 3.0)),
                    CornerRadius::same(1),
                    Color32::from_rgb(44, 52, 82),
                );
                painter.text(
                    pos2(cx, rect.bottom() - 8.5),
                    egui::Align2::CENTER_CENTER,
                    slot_names[slot_idx],
                    egui::FontId::proportional(9.5),
                    Color32::from_rgb(72, 80, 114),
                );
            }
            Some(stick_idx) => {
                let is_hovered = pointer_pos.is_some_and(|p| hit_rect.contains(p));
                if is_hovered {
                    hovered_populated = true;
                }
                if resp.clicked() && is_hovered {
                    *selected_stick = stick_idx;
                    selection_changed = true;
                }

                let is_selected = !sync_all && *selected_stick == stick_idx;
                let stick_cfg = if sync_all {
                    synced_cfg
                } else {
                    sticks.get(stick_idx).unwrap_or(synced_cfg)
                };

                // Animated selection pulse + glowing halo + bouncing top chevron!
                if is_selected {
                    let pulse = 0.5 + 0.5 * ((time as f32) * 5.2).sin();
                    let glow_alpha = (34.0 + pulse * 48.0) as u8;
                    let glow_rect = body.expand(4.5 + pulse * 2.0);
                    painter.rect_filled(
                        glow_rect,
                        CornerRadius::same(6),
                        Color32::from_rgba_unmultiplied(34, 211, 238, glow_alpha),
                    );
                    painter.rect_stroke(
                        body.expand(2.5),
                        CornerRadius::same(5),
                        Stroke::new(
                            1.8_f32,
                            lerp_color(NEON_CYAN, NEON_PINK, pulse),
                        ),
                        egui::StrokeKind::Outside,
                    );

                    // Animated downward pointer chevron bouncing gently above the selected stick
                    let bounce = ((time as f32) * 5.5).sin() * 2.0;
                    let tip_y = top_y - 4.5 + bounce;
                    let arrow = vec![
                        pos2(cx - 4.5, tip_y - 5.0),
                        pos2(cx + 4.5, tip_y - 5.0),
                        pos2(cx, tip_y),
                    ];
                    painter.add(Shape::convex_polygon(arrow, NEON_CYAN, Stroke::NONE));
                } else if is_hovered {
                    painter.rect_stroke(
                        body.expand(2.0),
                        CornerRadius::same(5),
                        Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(168, 85, 247, 190)),
                        egui::StrokeKind::Outside,
                    );
                }

                // Brushed dark Trident Z5 aluminum heatspreader casing
                painter.rect_filled(body, CornerRadius::same(4), Color32::from_rgb(26, 32, 56));
                painter.rect_stroke(
                    body,
                    CornerRadius::same(4),
                    Stroke::new(
                        1.0_f32,
                        if is_selected {
                            NEON_CYAN
                        } else {
                            Color32::from_rgb(64, 76, 118)
                        },
                    ),
                    egui::StrokeKind::Inside,
                );

                // 8-zone glowing RGB light diffuser bar inside the stick
                let segs = 8usize;
                let bar_w = (stick_w * 0.48).clamp(4.0, 9.0);
                let inner_h = (body.height() - 8.0).max(10.0);
                for seg in 0..segs {
                    let f0 = seg as f32 / segs as f32;
                    let f1 = (seg + 1) as f32 / segs as f32;
                    let y0 = body.top() + 4.0 + f0 * inner_h;
                    let y1 = body.top() + 4.0 + f1 * inner_h;
                    let col = live_zone_color(stick_cfg, (stick_idx as f32 * 0.25) + f0 * 0.65, time);
                    painter.line_segment([pos2(cx, y0), pos2(cx, y1)], Stroke::new(bar_w, col));
                }

                // Upward traveling luminous selection shimmer bar on the selected stick
                if is_selected {
                    let sweep = 1.0 - (((time as f32) * 1.35) % 1.0);
                    let sy = body.top() + 5.0 + sweep * (inner_h - 4.0);
                    painter.line_segment(
                        [pos2(cx - bar_w * 0.6, sy), pos2(cx + bar_w * 0.6, sy)],
                        Stroke::new(3.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 195)),
                    );
                }

                // Slot + stick label underneath
                let label = format!("S{}", stick_idx + 1);
                painter.text(
                    pos2(cx, rect.bottom() - 8.5),
                    egui::Align2::CENTER_CENTER,
                    label,
                    egui::FontId::proportional(10.5),
                    if is_selected { NEON_CYAN } else { TEXT_PRIMARY },
                );
            }
        }
    }

    if hovered_populated {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    selection_changed
}

/// Draws a sleek horizontal gradient progress bar matching the mockup's CPU/GPU/RAM/Fan bars.
pub fn paint_gradient_bar(
    ui: &mut egui::Ui,
    fraction: f32,
    height: f32,
    left_col: Color32,
    right_col: Color32,
) {
    let width = ui.available_width().max(36.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();
    let r = CornerRadius::same((height * 0.5) as u8);
    painter.rect_filled(rect, r, TRACK_BG);

    let fill_w = (rect.width() * fraction.clamp(0.0, 1.0)).max(0.0);
    if fill_w > 1.0 {
        let segs = 12;
        for i in 0..segs {
            let t0 = i as f32 / segs as f32;
            let t1 = (i + 1) as f32 / segs as f32;
            let x0 = rect.left() + fill_w * t0;
            let x1 = rect.left() + fill_w * t1;
            let seg_rect = Rect::from_min_max(pos2(x0, rect.top()), pos2(x1, rect.bottom()));
            let col = lerp_color(left_col, right_col, (t0 + t1) * 0.5);
            let rad = if i == 0 || i == segs - 1 { r } else { CornerRadius::ZERO };
            painter.rect_filled(seg_rect, rad, col);
        }
    }
}

/// Renders a purple neon toggle pill switch like the Motherboard/RAM switches in the mockup.
pub fn neon_toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired = vec2(40.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let painter = ui.painter();
    let bg = if *on { NEON_PURPLE } else { TRACK_BG };
    painter.rect_filled(rect, CornerRadius::same(11), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(1.0_f32, if *on { NEON_PINK } else { BORDER_SUBTLE }),
        egui::StrokeKind::Inside,
    );
    let knob_x = if *on { rect.right() - 11.0 } else { rect.left() + 11.0 };
    painter.circle_filled(pos2(knob_x, rect.center().y), 8.0, TEXT_PRIMARY);
    resp
}

/// Paints a crisp status circle dot (replaces Unicode `●` so no font box ever appears).
pub fn paint_status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, 12.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.6, color);
}

/// Compact pill status badge (e.g. "Online", "Auto", "Safe Monitor Mode").
pub fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, color))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).color(color).strong());
        });
}

/// Draws a crisp card header with vector icon + bold title (no Unicode boxes!).
pub fn card_header_title(ui: &mut egui::Ui, icon: IconKind, icon_col: Color32, title: &str, size: f32) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
        paint_icon(ui.painter(), r, icon, icon_col);
        ui.label(egui::RichText::new(title).size(size).strong().color(TEXT_PRIMARY));
    });
}

/// Draws a sleek feature row with a real vector green checkmark circle inside the Phone Monitoring card.
pub fn phone_feature_row(ui: &mut egui::Ui, label: &str, active: bool) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(20, 26, 48))
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(label).size(12.0).color(TEXT_SECONDARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let c = if active { theme::NEON_GREEN } else { TEXT_MUTED };
                    let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                    paint_icon(ui.painter(), r, IconKind::CheckCircle, c);
                });
            });
        });
}
