//! Neon multi-series Live Performance chart, interactive Fan Curve graph, and QR code painter.

use crate::core::engine::CurvePoint;
use crate::core::hardware::TelemetryPoint;
use crate::ui::theme::{
    BORDER_SUBTLE, CARD_BG_ALT, NEON_BLUE, NEON_CYAN, NEON_PINK, NEON_PURPLE, TEXT_MUTED,
    TEXT_PRIMARY,
};
use egui::{Color32, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

/// Multi-series neon performance graph matching the bottom panel of the owner's mockup.
pub fn paint_performance_chart(ui: &mut egui::Ui, points: &[TelemetryPoint], height: f32) {
    let width = ui.available_width().max(240.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(13, 17, 34));
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );

    let plot = Rect::from_min_max(
        pos2(rect.left() + 36.0, rect.top() + 10.0),
        pos2(rect.right() - 10.0, rect.bottom() - 10.0),
    );

    // Horizontal percentage grid lines (0, 25, 50, 75, 100)
    for pct in [0, 25, 50, 75, 100] {
        let y = plot.bottom() - (pct as f32 / 100.0) * plot.height();
        painter.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(100, 116, 158, 35)),
        );
        painter.text(
            pos2(rect.left() + 6.0, y),
            egui::Align2::LEFT_CENTER,
            format!("{pct}%"),
            FontId::proportional(10.0),
            TEXT_MUTED,
        );
    }

    if points.len() < 2 {
        painter.text(
            plot.center(),
            egui::Align2::CENTER_CENTER,
            "Collecting live telemetry…",
            FontId::proportional(12.0),
            TEXT_MUTED,
        );
        return;
    }

    let draw_series = |extractor: fn(&TelemetryPoint) -> f32, color: Color32| {
        let n = points.len();
        let mut line = Vec::with_capacity(n);
        for (i, pt) in points.iter().enumerate() {
            let x = plot.left() + (i as f32 / (n - 1) as f32) * plot.width();
            let v = extractor(pt).clamp(0.0, 100.0);
            let y = plot.bottom() - (v / 100.0) * plot.height();
            line.push(pos2(x, y));
        }
        // Translucent neon gradient area fill under each series curve (matching mockup)
        let mut mesh = egui::Mesh::default();
        let top_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 34);
        let bot_col = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 2);
        for i in 0..n.saturating_sub(1) {
            let base = mesh.vertices.len() as u32;
            let p0 = line[i];
            let p1 = line[i + 1];
            let b0 = pos2(p0.x, plot.bottom());
            let b1 = pos2(p1.x, plot.bottom());
            mesh.colored_vertex(p0, top_col);
            mesh.colored_vertex(p1, top_col);
            mesh.colored_vertex(b1, bot_col);
            mesh.colored_vertex(b0, bot_col);
            mesh.add_triangle(base, base + 1, base + 2);
            mesh.add_triangle(base, base + 2, base + 3);
        }
        painter.add(Shape::mesh(mesh));

        // Soft neon glow stroke behind crisp main line
        painter.add(Shape::line(
            line.clone(),
            Stroke::new(4.5_f32, Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 40)),
        ));
        painter.add(Shape::line(line, Stroke::new(1.8_f32, color)));
    };

    draw_series(|p| p.cpu_pct, NEON_CYAN);
    draw_series(|p| p.gpu_pct, NEON_BLUE);
    draw_series(|p| p.ram_pct, NEON_PURPLE);
    draw_series(|p| p.vram_pct, NEON_PINK);
}

/// Interactive fan curve visualizer showing temperature vs duty % and live operating dot.
pub fn paint_fan_curve_graph(
    ui: &mut egui::Ui,
    points: &[CurvePoint],
    live_temp: Option<f32>,
    live_duty: f32,
    accent: Color32,
    height: f32,
) {
    let width = ui.available_width().max(220.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(13, 17, 34));
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );

    let plot = Rect::from_min_max(
        pos2(rect.left() + 38.0, rect.top() + 14.0),
        pos2(rect.right() - 16.0, rect.bottom() - 24.0),
    );
    let min_t = 20.0_f32;
    let max_t = 100.0_f32;

    let to_screen = |t_c: f32, pct: f32| -> Pos2 {
        let tx = ((t_c - min_t) / (max_t - min_t)).clamp(0.0, 1.0);
        let py = (pct / 100.0).clamp(0.0, 1.0);
        pos2(plot.left() + tx * plot.width(), plot.bottom() - py * plot.height())
    };

    for pct in [0, 25, 50, 75, 100] {
        let y = plot.bottom() - (pct as f32 / 100.0) * plot.height();
        painter.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(100, 116, 158, 32)),
        );
        painter.text(
            pos2(rect.left() + 6.0, y),
            egui::Align2::LEFT_CENTER,
            format!("{pct}%"),
            FontId::proportional(10.0),
            TEXT_MUTED,
        );
    }

    for temp in [20, 40, 60, 80, 100] {
        let x = plot.left() + ((temp as f32 - min_t) / (max_t - min_t)) * plot.width();
        painter.line_segment(
            [pos2(x, plot.top()), pos2(x, plot.bottom())],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(100, 116, 158, 25)),
        );
        painter.text(
            pos2(x, rect.bottom() - 10.0),
            egui::Align2::CENTER_CENTER,
            format!("{temp}°C"),
            FontId::proportional(10.0),
            TEXT_MUTED,
        );
    }

    if !points.is_empty() {
        let mut line = Vec::with_capacity(points.len() + 2);
        line.push(to_screen(min_t, points[0].percent));
        for pt in points {
            line.push(to_screen(pt.temp_c, pt.percent));
        }
        line.push(to_screen(max_t, points[points.len() - 1].percent));

        painter.add(Shape::line(
            line.clone(),
            Stroke::new(5.0_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 40)),
        ));
        painter.add(Shape::line(line, Stroke::new(2.2_f32, accent)));

        for pt in points {
            let p = to_screen(pt.temp_c, pt.percent);
            painter.circle_filled(p, 4.5, CARD_BG_ALT);
            painter.circle_stroke(p, 4.5, Stroke::new(2.0_f32, accent));
        }
    }

    // Live temperature crosshair & glowing operating dot
    if let Some(t) = live_temp {
        let p = to_screen(t, live_duty);
        painter.line_segment(
            [pos2(p.x, plot.top()), pos2(p.x, plot.bottom())],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(34, 211, 238, 90)),
        );
        painter.circle_filled(p, 7.5, Color32::from_rgba_unmultiplied(16, 185, 129, 65));
        painter.circle_filled(p, 4.5, Color32::from_rgb(16, 185, 129));
        painter.circle_stroke(p, 4.5, Stroke::new(1.5_f32, TEXT_PRIMARY));
    }
}

/// Renders a crisp scannable QR code directly inside egui for PC Pulse Android / phone pairing.
pub fn paint_qr_code(ui: &mut egui::Ui, payload: &str, size: f32) {
    let Ok(code) = qrcode::QrCode::new(payload.as_bytes()) else {
        ui.label("Unable to generate QR code");
        return;
    };
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(10), Color32::WHITE);

    let dim = code.width();
    let pad = 10.0;
    let cell = (size - pad * 2.0) / dim as f32;
    for y in 0..dim {
        for x in 0..dim {
            if code[(x, y)] == qrcode::Color::Dark {
                let r = Rect::from_min_size(
                    pos2(rect.left() + pad + x as f32 * cell, rect.top() + pad + y as f32 * cell),
                    vec2(cell.ceil(), cell.ceil()),
                );
                painter.rect_filled(r, CornerRadius::ZERO, Color32::from_rgb(9, 11, 22));
            }
        }
    }
}
