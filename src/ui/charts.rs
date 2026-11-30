//! High-craft interactive Live Performance spline chart, Fan Curve visualizer, and QR code painter.

use crate::core::engine::CurvePoint;
use crate::core::hardware::TelemetryPoint;
use crate::ui::theme::{
    BORDER_SUBTLE, CARD_BG_ALT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{Color32, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

/// Refined, harmonious telemetry series palette (clean contrast without harsh neon mud).
pub const SERIES_CPU: Color32 = Color32::from_rgb(56, 189, 248);  // Ice cyan-blue
pub const SERIES_GPU: Color32 = Color32::from_rgb(99, 132, 255);  // Electric indigo-blue
pub const SERIES_RAM: Color32 = Color32::from_rgb(167, 139, 250); // Architectural violet
pub const SERIES_VRAM: Color32 = Color32::from_rgb(244, 114, 182); // Refined rose-orchid

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetricSeries {
    Cpu,
    Gpu,
    Ram,
    Vram,
}

impl MetricSeries {
    pub const ALL: [MetricSeries; 4] = [
        MetricSeries::Cpu,
        MetricSeries::Gpu,
        MetricSeries::Ram,
        MetricSeries::Vram,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MetricSeries::Cpu => "CPU",
            MetricSeries::Gpu => "GPU",
            MetricSeries::Ram => "RAM",
            MetricSeries::Vram => "VRAM",
        }
    }

    pub fn color(self) -> Color32 {
        match self {
            MetricSeries::Cpu => SERIES_CPU,
            MetricSeries::Gpu => SERIES_GPU,
            MetricSeries::Ram => SERIES_RAM,
            MetricSeries::Vram => SERIES_VRAM,
        }
    }

    pub fn extract(self, pt: &TelemetryPoint) -> f32 {
        match self {
            MetricSeries::Cpu => pt.cpu_pct,
            MetricSeries::Gpu => pt.gpu_pct,
            MetricSeries::Ram => pt.ram_pct,
            MetricSeries::Vram => pt.vram_pct,
        }
    }
}

/// Smooth Catmull-Rom spline sampler clamped safely inside the plot vertical bounds (zero overshoot).
pub fn smooth_curve_points(raw: &[Pos2], min_y: f32, max_y: f32, subdivisions: usize) -> Vec<Pos2> {
    let n = raw.len();
    if n < 3 || subdivisions <= 1 {
        return raw.to_vec();
    }
    let mut out = Vec::with_capacity((n - 1) * subdivisions + 1);
    for i in 0..(n - 1) {
        let p0 = raw[i.saturating_sub(1)];
        let p1 = raw[i];
        let p2 = raw[i + 1];
        let p3 = raw[(i + 2).min(n - 1)];

        out.push(p1);
        for s in 1..subdivisions {
            let t = s as f32 / subdivisions as f32;
            let t2 = t * t;
            let t3 = t2 * t;
            let x = p1.x + (p2.x - p1.x) * t;
            let y_raw = 0.5
                * ((2.0 * p1.y)
                    + (-p0.y + p2.y) * t
                    + (2.0 * p0.y - 5.0 * p1.y + 4.0 * p2.y - p3.y) * t2
                    + (-p0.y + 3.0 * p1.y - 3.0 * p2.y + p3.y) * t3);
            let y = y_raw.clamp(min_y, max_y);
            out.push(pos2(x, y));
        }
    }
    out.push(raw[n - 1]);
    out
}

fn format_time_offset(secs_ago: usize) -> String {
    if secs_ago == 0 {
        "Now".into()
    } else if secs_ago < 60 {
        format!("-{secs_ago}s")
    } else if secs_ago % 60 == 0 {
        format!("-{}m", secs_ago / 60)
    } else {
        format!("-{}m{}s", secs_ago / 60, secs_ago % 60)
    }
}

/// Pro-grade smooth multi-series telemetry chart with time grid, single-layer gradient clarity,
/// clickable metric focus support, live endpoint beacons, and interactive hover crosshair tooltip.
pub fn paint_performance_chart(
    ui: &mut egui::Ui,
    points: &[TelemetryPoint],
    height: f32,
    window_secs: usize,
    focused: Option<MetricSeries>,
) {
    let width = ui.available_width().max(260.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();

    // Recessed dark-glass telemetry surface with subtle top sheen
    painter.rect_filled(rect, CornerRadius::same(12), Color32::from_rgb(10, 14, 28));
    let top_glow = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.top() + rect.height() * 0.35));
    painter.rect_filled(
        top_glow,
        CornerRadius::same(12),
        Color32::from_rgba_unmultiplied(124, 92, 240, 8),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(12),
        Stroke::new(1.0_f32, Color32::from_rgb(30, 38, 66)),
        egui::StrokeKind::Inside,
    );

    let plot = Rect::from_min_max(
        pos2(rect.left() + 40.0, rect.top() + 14.0),
        pos2(rect.right() - 14.0, rect.bottom() - 24.0),
    );

    // Clean horizontal percentage grid lines (0, 25, 50, 75, 100)
    for pct in [0, 25, 50, 75, 100] {
        let y = plot.bottom() - (pct as f32 / 100.0) * plot.height();
        let line_alpha = if pct == 0 { 52 } else { 22 };
        painter.line_segment(
            [pos2(plot.left(), y), pos2(plot.right(), y)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(148, 163, 184, line_alpha)),
        );
        painter.text(
            pos2(plot.left() - 6.0, y),
            egui::Align2::RIGHT_CENTER,
            format!("{pct}%"),
            FontId::proportional(9.5),
            Color32::from_rgb(112, 124, 154),
        );
    }

    // Subtle vertical time-axis grid & labels
    let ticks = 4usize;
    for i in 0..=ticks {
        let t = i as f32 / ticks as f32;
        let x = plot.left() + t * plot.width();
        if i > 0 && i < ticks {
            painter.line_segment(
                [pos2(x, plot.top()), pos2(x, plot.bottom())],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(148, 163, 184, 14)),
            );
        }
        let secs_ago = ((1.0 - t) * window_secs as f32).round() as usize;
        let align = if i == 0 {
            egui::Align2::LEFT_CENTER
        } else if i == ticks {
            egui::Align2::RIGHT_CENTER
        } else {
            egui::Align2::CENTER_CENTER
        };
        painter.text(
            pos2(x, rect.bottom() - 10.0),
            align,
            format_time_offset(secs_ago),
            FontId::proportional(9.5),
            if i == ticks { TEXT_SECONDARY } else { Color32::from_rgb(102, 114, 142) },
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

    let n = points.len();
    let sample_x = |idx: usize| -> f32 { plot.left() + (idx as f32 / (n - 1) as f32) * plot.width() };
    let sample_y = |pct: f32| -> f32 { plot.bottom() - (pct.clamp(0.0, 100.0) / 100.0) * plot.height() };

    let draw_series = |series: MetricSeries, is_spotlight: bool, is_dimmed: bool, with_area_fill: bool| {
        let base_col = series.color();
        let line_col = if is_dimmed {
            Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), 46)
        } else {
            base_col
        };

        let raw: Vec<Pos2> = points
            .iter()
            .enumerate()
            .map(|(i, pt)| pos2(sample_x(i), sample_y(series.extract(pt))))
            .collect();
        let smooth = smooth_curve_points(&raw, plot.top(), plot.bottom(), 4);

        // Clean single-layer vertical gradient fill ONLY for the spotlight/primary series (zero muddy overlap!)
        if with_area_fill && !is_dimmed {
            let mut mesh = egui::Mesh::default();
            let top_alpha = if is_spotlight { 68 } else { 32 };
            let top_col = Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), top_alpha);
            let bot_col = Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), 0);
            for w in smooth.windows(2) {
                let base = mesh.vertices.len() as u32;
                let p0 = w[0];
                let p1 = w[1];
                mesh.colored_vertex(p0, top_col);
                mesh.colored_vertex(p1, top_col);
                mesh.colored_vertex(pos2(p1.x, plot.bottom()), bot_col);
                mesh.colored_vertex(pos2(p0.x, plot.bottom()), bot_col);
                mesh.add_triangle(base, base + 1, base + 2);
                mesh.add_triangle(base, base + 2, base + 3);
            }
            painter.add(Shape::mesh(mesh));
        }

        // Subtle optical glow only for active spotlight series
        if is_spotlight {
            painter.add(Shape::line(
                smooth.clone(),
                Stroke::new(5.5_f32, Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), 36)),
            ));
        }

        let stroke_w = if is_spotlight {
            2.3_f32
        } else if is_dimmed {
            1.1_f32
        } else {
            1.75_f32
        };
        painter.add(Shape::line(smooth, Stroke::new(stroke_w, line_col)));

        // Live endpoint beacon on the right ("Now") for active series
        if !is_dimmed {
            if let Some(&end) = raw.last() {
                painter.circle_filled(
                    end,
                    if is_spotlight { 5.2 } else { 3.8 },
                    Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), 55),
                );
                painter.circle_filled(end, if is_spotlight { 2.8 } else { 2.2 }, base_col);
            }
        }
    };

    // Paint background/non-spotlight series first, then spotlight series cleanly on top
    match focused {
        Some(focus) => {
            for s in MetricSeries::ALL {
                if s != focus {
                    draw_series(s, false, true, false);
                }
            }
            draw_series(focus, true, false, true);
        }
        None => {
            // Crisp readable stack: subtle area tint ONLY under CPU & GPU (RAM/VRAM stay crisp lines!)
            draw_series(MetricSeries::Ram, false, false, false);
            draw_series(MetricSeries::Vram, false, false, false);
            draw_series(MetricSeries::Gpu, false, false, true);
            draw_series(MetricSeries::Cpu, false, false, true);
        }
    }

    // Interactive hover crosshair + glass tooltip showing exact values at hovered timestamp
    if let Some(hover_pos) = resp.hover_pos() {
        if plot.contains(hover_pos) {
            let t = ((hover_pos.x - plot.left()) / plot.width()).clamp(0.0, 1.0);
            let idx = (t * (n - 1) as f32).round() as usize;
            let pt = &points[idx.min(n - 1)];
            let cx = sample_x(idx.min(n - 1));

            painter.line_segment(
                [pos2(cx, plot.top()), pos2(cx, plot.bottom())],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(203, 213, 225, 95)),
            );

            for s in MetricSeries::ALL {
                let dimmed = focused.is_some_and(|f| f != s);
                if dimmed {
                    continue;
                }
                let cy = sample_y(s.extract(pt));
                let col = s.color();
                painter.circle_filled(pos2(cx, cy), 4.6, Color32::from_rgb(10, 14, 28));
                painter.circle_filled(pos2(cx, cy), 3.0, col);
                painter.circle_stroke(pos2(cx, cy), 4.6, Stroke::new(1.2_f32, col));
            }

            // Floating dark-glass readout pill (auto-flips left when near right edge)
            let tip_w = 112.0;
            let tip_h = 68.0;
            let tip_x = if cx + 12.0 + tip_w < plot.right() {
                cx + 12.0
            } else {
                (cx - 12.0 - tip_w).max(plot.left() + 4.0)
            };
            let tip_y = (plot.top() + 4.0).min(plot.bottom() - tip_h - 2.0);
            let tip_rect = Rect::from_min_size(pos2(tip_x, tip_y), vec2(tip_w, tip_h));
            painter.rect_filled(tip_rect, CornerRadius::same(8), Color32::from_rgba_unmultiplied(11, 16, 32, 236));
            painter.rect_stroke(
                tip_rect,
                CornerRadius::same(8),
                Stroke::new(1.0_f32, Color32::from_rgb(56, 68, 108)),
                egui::StrokeKind::Inside,
            );
            for (row, s) in MetricSeries::ALL.iter().enumerate() {
                let ry = tip_rect.top() + 11.0 + (row as f32) * 14.5;
                let col = s.color();
                painter.circle_filled(pos2(tip_rect.left() + 10.0, ry), 2.8, col);
                painter.text(
                    pos2(tip_rect.left() + 18.0, ry),
                    egui::Align2::LEFT_CENTER,
                    s.label(),
                    FontId::proportional(10.0),
                    TEXT_SECONDARY,
                );
                painter.text(
                    pos2(tip_rect.right() - 9.0, ry),
                    egui::Align2::RIGHT_CENTER,
                    format!("{:.0}%", s.extract(pt)),
                    FontId::proportional(10.5),
                    TEXT_PRIMARY,
                );
            }
        }
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spline_interpolation_preserves_endpoints_and_clamps_bounds() {
        let raw = vec![pos2(0.0, 100.0), pos2(10.0, 0.0), pos2(20.0, 100.0), pos2(30.0, 50.0)];
        let smoothed = smooth_curve_points(&raw, 0.0, 100.0, 4);
        assert_eq!(smoothed.first().copied(), Some(raw[0]));
        assert_eq!(smoothed.last().copied(), Some(raw[3]));
        assert!(smoothed.iter().all(|p| p.y >= 0.0 && p.y <= 100.0));
        assert_eq!(format_time_offset(0), "Now");
        assert_eq!(format_time_offset(45), "-45s");
        assert_eq!(format_time_offset(300), "-5m");
    }
}
