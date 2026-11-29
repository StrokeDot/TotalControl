//! Custom vector geometric `TC` monogram logo, neon rainbow banner wave, glowing fan ring,
//! and animated Motherboard / DDR5 RAM visual previews matching the owner's uploaded mockup.

use crate::core::rgb::{RgbEffect, ZoneLightingConfig};
use crate::ui::theme::{
    self, BORDER_SUBTLE, CARD_BG_ALT, NEON_BLUE, NEON_CYAN, NEON_PINK, NEON_PURPLE, TEXT_PRIMARY,
    TEXT_SECONDARY, TRACK_BG, lerp_color, rainbow_at,
};
use egui::{Color32, CornerRadius, Painter, Rect, Shape, Stroke, Vec2, pos2, vec2};

/// Draws the angular cyan-to-purple `TC` neon emblem from the owner's mockup.
pub fn paint_tc_logo(painter: &Painter, rect: Rect) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let pt = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);

    // Subtle neon outer halo
    painter.circle_filled(
        c,
        s * 0.46,
        Color32::from_rgba_unmultiplied(34, 211, 238, 18),
    );
    painter.circle_filled(
        c + vec2(s * 0.08, s * 0.06),
        s * 0.36,
        Color32::from_rgba_unmultiplied(168, 85, 247, 22),
    );

    // Top-left bold cyan 'T' wing + angled stem
    let t_bar = vec![
        pt(-0.44, -0.34),
        pt(0.42, -0.34),
        pt(0.32, -0.15),
        pt(-0.34, -0.15),
    ];
    painter.add(Shape::convex_polygon(t_bar, NEON_CYAN, Stroke::NONE));

    let t_stem = vec![
        pt(-0.18, -0.18),
        pt(0.05, -0.18),
        pt(-0.08, 0.42),
        pt(-0.26, 0.28),
    ];
    painter.add(Shape::convex_polygon(
        t_stem,
        lerp_color(NEON_CYAN, NEON_BLUE, 0.45),
        Stroke::NONE,
    ));

    // Interlocking right electric-purple/pink geometric 'C' / chevron wing
    let c_top = vec![
        pt(0.06, -0.05),
        pt(0.40, -0.05),
        pt(0.31, 0.11),
        pt(0.02, 0.11),
    ];
    painter.add(Shape::convex_polygon(c_top, NEON_PURPLE, Stroke::NONE));

    let c_bottom = vec![
        pt(0.00, 0.14),
        pt(0.28, 0.14),
        pt(0.14, 0.38),
        pt(-0.05, 0.28),
    ];
    painter.add(Shape::convex_polygon(
        c_bottom,
        lerp_color(NEON_PURPLE, NEON_PINK, 0.55),
        Stroke::NONE,
    ));
}

/// Generates a 32x32 RGBA window/taskbar icon matching the cyan/purple TC logo.
pub fn build_window_icon() -> egui::IconData {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];

    let set = |buf: &mut [u8], x: usize, y: usize, r: u8, g: u8, b: u8, a: u8| {
        if x < size && y < size {
            let idx = (y * size + x) * 4;
            buf[idx] = r;
            buf[idx + 1] = g;
            buf[idx + 2] = b;
            buf[idx + 3] = a;
        }
    };

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let dist = (dx * dx + dy * dy).sqrt();
            if dist <= 15.0 {
                set(&mut rgba, x, y, 11, 14, 27, 255);
            }
            // Top bar of T (cyan)
            if (6..=11).contains(&y) && (5..=26).contains(&x) {
                set(&mut rgba, x, y, 34, 211, 238, 255);
            }
            // Stem of T (cyan -> blue)
            if (11..=26).contains(&y) && (11..=16).contains(&x) {
                let t = (y - 11) as f32 / 15.0;
                let c = lerp_color(NEON_CYAN, NEON_BLUE, t);
                set(&mut rgba, x, y, c.r(), c.g(), c.b(), 255);
            }
            // Right geometric wing (purple -> pink)
            if (14..=18).contains(&y) && (17..=26).contains(&x) {
                set(&mut rgba, x, y, 168, 85, 247, 255);
            }
            if (19..=24).contains(&y) && (17..=23).contains(&x) {
                set(&mut rgba, x, y, 236, 72, 153, 255);
            }
        }
    }

    egui::IconData {
        rgba,
        width: size as u32,
        height: size as u32,
    }
}

/// Paints the flowing neon rainbow wave across the `Total Control` hero banner.
pub fn paint_header_ribbon(painter: &Painter, rect: Rect, time: f64) {
    let steps = 48usize;
    let t = (time * 0.25) as f32;
    for layer in 0..3 {
        let mut pts = Vec::with_capacity(steps + 1);
        let y_off = (layer as f32 - 1.0) * 9.0;
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = rect.left() + u * rect.width();
            let wave = ((u * 5.2 - t * 2.0 + layer as f32 * 0.6).sin() * 14.0)
                + ((u * 2.4 + t).cos() * 7.0);
            let y = rect.center().y + y_off + wave;
            pts.push(pos2(x, y));
        }
        for i in 0..steps {
            let u = i as f32 / steps as f32;
            let mut col = rainbow_at(u + t * 0.2 + layer as f32 * 0.12);
            let alpha = match layer {
                0 => 45,
                1 => 120,
                _ => 70,
            };
            let width = match layer {
                0 => 14.0,
                1 => 4.0_f32,
                _ => 8.0,
            };
            col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha);
            painter.line_segment([pts[i], pts[i + 1]], Stroke::new(width, col));
        }
    }
}

/// Draws the glowing cyan-to-purple fan ring dial from the mockup's Cooling card.
pub fn paint_fan_dial(painter: &Painter, rect: Rect, time: f64, avg_duty: f32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.44;

    // Outer neon gradient ring segments
    let segs = 36;
    for i in 0..segs {
        let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let p0 = pos2(c.x + a0.cos() * r, c.y + a0.sin() * r);
        let p1 = pos2(c.x + a1.cos() * r, c.y + a1.sin() * r);
        let col = rainbow_at(i as f32 / segs as f32);
        painter.line_segment([p0, p1], Stroke::new(4.5_f32, col));
    }

    // Inner dark hub circle
    painter.circle_filled(c, r * 0.84, Color32::from_rgb(13, 18, 35));

    // Spinning stylized blades
    let speed = 0.8 + (avg_duty / 100.0) * 3.5;
    let rot = (time as f32) * speed;
    let blade_count = 7;
    for i in 0..blade_count {
        let ang = rot + (i as f32 / blade_count as f32) * std::f32::consts::TAU;
        let tip = pos2(c.x + ang.cos() * (r * 0.70), c.y + ang.sin() * (r * 0.70));
        let side = pos2(
            c.x + (ang + 0.36).cos() * (r * 0.48),
            c.y + (ang + 0.36).sin() * (r * 0.48),
        );
        let base = pos2(c.x + ang.cos() * (r * 0.22), c.y + ang.sin() * (r * 0.22));
        let col = lerp_color(
            Color32::from_rgb(35, 92, 128),
            Color32::from_rgb(90, 56, 155),
            i as f32 / blade_count as f32,
        );
        painter.add(Shape::convex_polygon(vec![base, side, tip], col, Stroke::NONE));
    }

    painter.circle_filled(c, r * 0.24, Color32::from_rgb(24, 31, 58));
    painter.circle_stroke(c, r * 0.24, Stroke::new(1.5_f32, NEON_CYAN));
}

fn live_zone_color(cfg: &ZoneLightingConfig, phase: f32, time: f64) -> Color32 {
    if !cfg.enabled || cfg.effect == RgbEffect::Off {
        return Color32::from_rgb(42, 48, 72);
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
    let b = (cfg.brightness as f32 / 100.0).clamp(0.15, 1.0);
    Color32::from_rgb(
        (raw.r() as f32 * b) as u8,
        (raw.g() as f32 * b) as u8,
        (raw.b() as f32 * b) as u8,
    )
}

/// Live stylized motherboard RGB preview card matching the mockup's Motherboard Lighting thumbnail.
pub fn paint_motherboard_preview(painter: &Painter, rect: Rect, cfg: &ZoneLightingConfig, time: f64) {
    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(12, 15, 28));
    painter.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);

    // Glowing VRM / I/O shroud strips
    for i in 0..5 {
        let frac = i as f32 / 4.0;
        let x = rect.left() + 14.0 + i as f32 * 8.0;
        let col = live_zone_color(cfg, frac * 0.4, time);
        painter.line_segment(
            [pos2(x, rect.top() + 12.0), pos2(x, rect.bottom() - 12.0)],
            Stroke::new(3.0_f32, col),
        );
    }

    // Center socket & mini TC emblem
    let sock = Rect::from_center_size(rect.center() + vec2(12.0, 0.0), vec2(44.0, 44.0));
    painter.rect_filled(sock, CornerRadius::same(6), CARD_BG_ALT);
    let ring_col = live_zone_color(cfg, 0.5, time);
    painter.rect_stroke(sock, CornerRadius::same(6), Stroke::new(1.5_f32, ring_col), egui::StrokeKind::Inside);
    paint_tc_logo(painter, sock.shrink(10.0));

    // Bottom edge JARGB_V2 strip
    for i in 0..8 {
        let u = i as f32 / 8.0;
        let x0 = rect.left() + 12.0 + u * (rect.width() - 24.0);
        let x1 = x0 + (rect.width() - 24.0) / 9.0;
        let col = live_zone_color(cfg, u, time);
        painter.line_segment(
            [pos2(x0, rect.bottom() - 7.0), pos2(x1, rect.bottom() - 7.0)],
            Stroke::new(3.0_f32, col),
        );
    }
}

/// Live stylized DDR5 Trident Z5 RGB stick preview matching the mockup's RAM Lighting thumbnail.
pub fn paint_ram_preview(painter: &Painter, rect: Rect, cfg: &ZoneLightingConfig, time: f64) {
    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(12, 15, 28));
    painter.rect_stroke(rect, CornerRadius::same(10), Stroke::new(1.0_f32, BORDER_SUBTLE), egui::StrokeKind::Inside);

    // 4 angled DDR5 DIMM light bars
    for stick in 0..4 {
        let x = rect.left() + 26.0 + stick as f32 * ((rect.width() - 52.0) / 3.0);
        let body = Rect::from_min_max(
            pos2(x - 6.0, rect.top() + 14.0),
            pos2(x + 6.0, rect.bottom() - 12.0),
        );
        painter.rect_filled(body, CornerRadius::same(3), Color32::from_rgb(24, 29, 52));
        for seg in 0..5 {
            let f = seg as f32 / 5.0;
            let y0 = body.top() + 3.0 + f * (body.height() - 6.0);
            let y1 = y0 + (body.height() - 8.0) / 5.0;
            let col = live_zone_color(cfg, (stick as f32 * 0.18) + f * 0.5, time);
            painter.line_segment([pos2(x, y0), pos2(x, y1)], Stroke::new(5.0_f32, col));
        }
    }
}

/// Draws a sleek horizontal gradient progress bar matching the mockup's CPU/GPU/RAM/Fan bars.
pub fn paint_gradient_bar(
    ui: &mut egui::Ui,
    fraction: f32,
    height: f32,
    left_col: Color32,
    right_col: Color32,
) {
    let width = ui.available_width().max(40.0);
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

/// Compact pill status badge (e.g. "Online", "Auto", "Safe Read-Only").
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

/// Draws a tiny green circle checkmark row used inside the Phone Monitoring card.
pub fn phone_feature_row(ui: &mut egui::Ui, label: &str, active: bool) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(20, 26, 48))
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(label).size(12.0).color(TEXT_SECONDARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let c = if active { theme::NEON_GREEN } else { theme::TEXT_MUTED };
                    ui.label(egui::RichText::new(if active { "●" } else { "○" }).color(c).strong());
                });
            });
        });
}
