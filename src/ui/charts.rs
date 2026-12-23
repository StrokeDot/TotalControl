//! High-craft interactive Live Performance spline chart, Fan Curve visualizer, and QR code painter.

use crate::core::engine::CurvePoint;
use crate::core::hardware::TelemetryPoint;
use crate::ui::theme::{
    BORDER_SUBTLE, CARD_BG_ALT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{Color32, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

/// Four lines that cross each other: checked to stay apart on the dark background, also for color-blind eyes.
pub const SERIES_CPU: Color32 = Color32::from_rgb(34, 167, 224); // blue
pub const SERIES_GPU: Color32 = Color32::from_rgb(224, 133, 31); // orange
pub const SERIES_RAM: Color32 = Color32::from_rgb(139, 108, 240); // violet
pub const SERIES_VRAM: Color32 = Color32::from_rgb(31, 169, 122); // green
const PLOT_BG: Color32 = Color32::from_rgb(10, 14, 28);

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
            // Never above or below the two real values it connects
            let y = y_raw.clamp(p1.y.min(p2.y), p1.y.max(p2.y)).clamp(min_y, max_y);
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

/// Moves labels apart that would overlap, keeping their order. `ys` are wanted centers.
fn spread_labels(ys: &mut [f32], gap: f32, top: f32, bottom: f32) {
    let mut order: Vec<usize> = (0..ys.len()).collect();
    order.sort_by(|a, b| ys[*a].total_cmp(&ys[*b]));
    let mut least = top;
    for &i in &order {
        ys[i] = ys[i].max(least);
        least = ys[i] + gap;
    }
    let mut most = bottom;
    for &i in order.iter().rev() {
        ys[i] = ys[i].min(most);
        most = ys[i] - gap;
    }
}

/// Usage over time in percent, newest at the right. Each line is named with its value at its end;
/// resting the pointer on the graph shows every value at that moment.
/// `points`: (seconds ago, values), as `TelemetryHistory::window` gives them.
pub fn paint_performance_chart(
    ui: &mut egui::Ui,
    points: &[(f32, TelemetryPoint)],
    height: f32,
    window_secs: usize,
    focused: Option<MetricSeries>,
) {
    const NAMES: f32 = 78.0;
    let width = ui.available_width().max(260.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(10), PLOT_BG, Stroke::new(1.0_f32, Color32::from_rgb(30, 38, 66)), egui::StrokeKind::Inside);
    let plot = Rect::from_min_max(
        pos2(rect.left() + 44.0, rect.top() + 14.0),
        pos2(rect.right() - NAMES, rect.bottom() - 26.0),
    );

    let font = FontId::proportional(11.0);
    for pct in [0, 25, 50, 75, 100] {
        let y = plot.bottom() - (pct as f32 / 100.0) * plot.height();
        let alpha = if pct == 0 { 60 } else { 20 };
        painter.hline(plot.x_range(), y, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(148, 163, 184, alpha)));
        if pct % 50 == 0 || plot.height() > 110.0 {
            painter.text(pos2(plot.left() - 8.0, y), egui::Align2::RIGHT_CENTER, format!("{pct}%"), font.clone(), TEXT_MUTED);
        }
    }
    // Whole minutes for 5 and 15 minutes
    let ticks = if window_secs % 300 == 0 && window_secs < 3600 { 5 } else { 4 };
    for i in 0..=ticks {
        let t = i as f32 / ticks as f32;
        let ago = ((1.0 - t) * window_secs as f32).round() as usize;
        let (align, color) = match i {
            0 => (egui::Align2::LEFT_CENTER, TEXT_MUTED),
            _ if i == ticks => (egui::Align2::CENTER_CENTER, TEXT_SECONDARY),
            _ => (egui::Align2::CENTER_CENTER, TEXT_MUTED),
        };
        painter.text(pos2(plot.left() + t * plot.width(), rect.bottom() - 12.0), align, format_time_offset(ago), font.clone(), color);
    }

    if points.len() < 2 {
        painter.text(plot.center(), egui::Align2::CENTER_CENTER, "Measuring...", FontId::proportional(13.0), TEXT_MUTED);
        return;
    }

    // Placed by its real age: with 40 seconds of data, a 5-minute graph is only filled at the right
    let x_of = |ago: f32| plot.right() - (ago / window_secs.max(1) as f32).clamp(0.0, 1.0) * plot.width();
    let y_of = |pct: f32| plot.bottom() - (pct.clamp(0.0, 100.0) / 100.0) * plot.height();
    let shown = |s: MetricSeries| focused.is_none_or(|f| f == s);

    let mut order = [MetricSeries::Vram, MetricSeries::Ram, MetricSeries::Gpu, MetricSeries::Cpu];
    order.sort_by_key(|s| focused == Some(*s)); // the chosen one on top
    for series in order {
        let color = series.color();
        let raw: Vec<Pos2> = points.iter().map(|(ago, p)| pos2(x_of(*ago), y_of(series.extract(p)))).collect();
        let end = raw[raw.len() - 1];
        let smooth = smooth_curve_points(&raw, plot.top(), plot.bottom(), 4);
        if !shown(series) {
            painter.add(Shape::line(smooth, Stroke::new(1.2_f32, color.gamma_multiply(0.22))));
            continue;
        }
        // One filled area at most; more of them turn into mud
        if focused == Some(series) {
            painter.add(Shape::mesh(fading_area(&smooth, plot.top(), plot.bottom(), color, 0.38)));
        }
        painter.add(Shape::line(smooth, Stroke::new(2.0_f32, color)));
        painter.circle(end, 4.0, color, Stroke::new(2.0_f32, PLOT_BG));
    }

    // Names with the current value, at the end of the lines
    let now = &points[points.len() - 1].1;
    let named: Vec<MetricSeries> = MetricSeries::ALL.into_iter().filter(|s| shown(*s)).collect();
    let mut ys: Vec<f32> = named.iter().map(|s| y_of(s.extract(now))).collect();
    spread_labels(&mut ys, 15.0, plot.top(), plot.bottom());
    for (s, y) in named.iter().zip(ys) {
        let x = plot.right() + 11.0;
        painter.rect_filled(Rect::from_center_size(pos2(x, y), vec2(3.0, 11.0)), CornerRadius::same(1), s.color());
        painter.text(pos2(x + 6.0, y), egui::Align2::LEFT_CENTER, s.label(), font.clone(), TEXT_SECONDARY);
        painter.text(pos2(rect.right() - 7.0, y), egui::Align2::RIGHT_CENTER, format!("{:.0}", s.extract(now)), font.clone(), TEXT_PRIMARY);
    }

    let Some(pointer) = resp.hover_pos().filter(|p| plot.expand(4.0).contains(*p)) else { return };
    let nearest = points.iter().min_by(|a, b| (x_of(a.0) - pointer.x).abs().total_cmp(&(x_of(b.0) - pointer.x).abs()));
    let Some((ago, point)) = nearest else { return };
    let cx = x_of(*ago);
    painter.vline(cx, plot.y_range(), Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(203, 213, 225, 95)));
    for s in MetricSeries::ALL.into_iter().filter(|s| shown(*s)) {
        painter.circle(pos2(cx, y_of(s.extract(point))), 4.5, s.color(), Stroke::new(2.0_f32, PLOT_BG));
    }
    let size = vec2(136.0, 98.0);
    let left = if cx + 14.0 + size.x < plot.right() { cx + 14.0 } else { (cx - 14.0 - size.x).max(plot.left()) };
    let tip = Rect::from_min_size(pos2(left, plot.top() + 2.0), size);
    let edge = Stroke::new(1.0_f32, Color32::from_rgb(56, 68, 108));
    painter.rect(tip, CornerRadius::same(8), Color32::from_rgba_unmultiplied(16, 22, 42, 245), edge, egui::StrokeKind::Inside);
    let when = match ago.round() as usize {
        0 => "Now".to_string(),
        s if s < 60 => format!("{s} s ago"),
        s => format!("{} min {:02} s ago", s / 60, s % 60),
    };
    painter.text(tip.min + vec2(10.0, 13.0), egui::Align2::LEFT_CENTER, when, font.clone(), TEXT_MUTED);
    for (row, s) in MetricSeries::ALL.into_iter().enumerate() {
        let y = tip.top() + 32.0 + row as f32 * 16.0;
        let temp = match s {
            MetricSeries::Cpu => point.cpu_temp_c,
            MetricSeries::Gpu => point.gpu_temp_c,
            _ => 0.0,
        };
        painter.rect_filled(Rect::from_center_size(pos2(tip.left() + 12.0, y), vec2(3.0, 11.0)), CornerRadius::same(1), s.color());
        painter.text(pos2(tip.left() + 19.0, y), egui::Align2::LEFT_CENTER, s.label(), font.clone(), TEXT_SECONDARY);
        painter.text(pos2(tip.left() + 86.0, y), egui::Align2::RIGHT_CENTER, format!("{:.0}%", s.extract(point)), font.clone(), TEXT_PRIMARY);
        if temp > 0.0 {
            painter.text(pos2(tip.right() - 9.0, y), egui::Align2::RIGHT_CENTER, format!("{temp:.0} °C"), font.clone(), TEXT_MUTED);
        }
    }
}

/// The area under a line, strongest at the top of the plot and gone at its bottom.
pub fn fading_area(line: &[Pos2], top: f32, bottom: f32, color: Color32, strength: f32) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    for (i, p) in line.iter().enumerate() {
        let share = ((bottom - p.y) / (bottom - top).max(1.0)).clamp(0.0, 1.0);
        mesh.colored_vertex(*p, color.gamma_multiply(strength * (0.35 + 0.65 * share)));
        mesh.colored_vertex(pos2(p.x, bottom), color.gamma_multiply(strength * 0.12));
        if i > 0 {
            let n = i as u32 * 2;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n, n + 1);
        }
    }
    mesh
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

    #[test]
    fn labels_at_the_same_height_are_moved_apart_and_stay_inside() {
        for wanted in [[50.0, 50.0, 50.0, 50.0], [0.0, 1.0, 99.0, 100.0], [100.0, 98.0, 96.0, 10.0]] {
            let mut ys = wanted;
            spread_labels(&mut ys, 15.0, 0.0, 100.0);
            let mut sorted = ys;
            sorted.sort_by(f32::total_cmp);
            assert!(sorted.windows(2).all(|w| w[1] - w[0] >= 14.99), "{ys:?}");
            assert!(sorted[0] >= 0.0 && sorted[3] <= 100.0, "{ys:?}");
        }
    }
}
