//! High-craft interactive Live Performance spline chart, Fan Curve visualizer, and QR code painter.

use crate::core::engine::CurvePoint;
use crate::core::hardware::TelemetryPoint;
use crate::ui::theme::{
    BORDER_SUBTLE, CARD_BG_ALT, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::epaint::PathStroke;
use egui::{Color32, CornerRadius, FontId, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};

/// One color per part, the same everywhere in the app: the strip at the top of the Dashboard, the
/// graphs, the bars and the Task Manager. Checked to stay apart, also for color-blind eyes.
pub const SERIES_CPU: Color32 = Color32::from_rgb(56, 189, 248); // blue
pub const SERIES_GPU: Color32 = Color32::from_rgb(63, 174, 58); // green
pub const SERIES_RAM: Color32 = Color32::from_rgb(252, 208, 52); // gold
pub const SERIES_VRAM: Color32 = Color32::from_rgb(169, 112, 255); // violet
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

/// Moves a graph steadily to the left between two measurements, instead of one jump per second.
/// The graph runs a moment behind, so the piece that comes into view is always already known.
#[derive(Debug, Clone)]
pub struct Slide {
    /// How far behind the newest measurement the graph is when the next one arrives.
    rest: f64,
    shown: f64,
    pushed: u64,
    every: f64,
    /// Measurements per second.
    speed: f64,
    arrived: f64,
    last: f64,
}

impl Slide {
    /// For curved lines: the shape of a piece depends on the measurement after it.
    pub fn curved() -> Self {
        Self::new(1.15)
    }

    pub fn straight() -> Self {
        Self::new(0.15)
    }

    fn new(rest: f64) -> Self {
        Self { rest, shown: 0.0, pushed: 0, every: 1.0, speed: 1.0, arrived: 0.0, last: 0.0 }
    }

    /// `pushed`: how many measurements there were ever; `now`: seconds on any steady clock.
    /// Returns how many measurements the right edge of the graph is behind the newest one.
    pub fn step(&mut self, pushed: u64, now: f64) -> f32 {
        let passed = (now - self.last).max(0.0);
        self.last = now;
        self.shown += passed * self.speed;
        if pushed != self.pushed {
            let first = self.pushed == 0;
            if !first && pushed == self.pushed + 1 {
                self.every += ((now - self.arrived).clamp(0.5, 2.0) - self.every) * 0.2;
            }
            self.pushed = pushed;
            self.arrived = now;
            let behind = pushed as f64 - self.shown;
            if first || !(self.rest - 0.15..self.rest + 3.0).contains(&behind) {
                // Just opened, or it was hidden for a while: start in place
                self.shown = pushed as f64 - self.rest - 1.0;
                self.speed = 1.0 / self.every;
            } else {
                // Half way to the exact speed, so an uneven measurement is not seen as a jerk
                self.speed += ((behind - self.rest).max(0.0) / self.every - self.speed) * 0.5;
            }
        }
        self.shown = self.shown.min(self.pushed as f64 - self.rest + 0.15);
        (self.pushed as f64 - self.shown) as f32
    }
}

/// Glides values to their targets with a soft start and a soft stop. True while something moves.
pub fn glide<const N: usize>(shown: &mut [f32; N], speed: &mut [f32; N], targets: [f32; N], dt: f32) -> bool {
    const PULL: f32 = 5.0; // about a second to arrive
    let fade = (-PULL * dt).exp();
    let mut moving = false;
    for ((x, v), target) in shown.iter_mut().zip(speed.iter_mut()).zip(targets) {
        let away = *x - target;
        if away.abs() < 0.05 && v.abs() < 0.2 {
            (*x, *v) = (target, 0.0);
            continue;
        }
        let part = (*v + PULL * away) * dt;
        *v = (*v - PULL * part) * fade;
        *x = target + (away + part) * fade;
        moving = true;
    }
    moving
}

/// A soft line through all points that never goes above or below the two values it connects.
pub fn smooth_curve_points(raw: &[Pos2]) -> Vec<Pos2> {
    let n = raw.len();
    if n < 3 {
        return raw.to_vec();
    }
    let slope = |i: usize| (raw[i + 1].y - raw[i].y) / (raw[i + 1].x - raw[i].x).max(1e-3);
    let tangent = |i: usize| {
        if i == 0 || i == n - 1 {
            return 0.0;
        }
        let (a, b) = (slope(i - 1), slope(i));
        // Level at every peak and valley
        if a * b <= 0.0 { 0.0 } else { 2.0 * a * b / (a + b) }
    };
    let mut out = Vec::with_capacity(n * 6);
    for i in 0..n - 1 {
        let (p, q) = (raw[i], raw[i + 1]);
        let (from, to, dx) = (tangent(i), tangent(i + 1), q.x - p.x);
        out.push(p);
        let steps = (dx / 1.5).clamp(1.0, 12.0) as usize;
        for s in 1..steps {
            let t = s as f32 / steps as f32;
            let (t2, t3) = (t * t, t * t * t);
            let y = p.y * (2.0 * t3 - 3.0 * t2 + 1.0) + q.y * (3.0 * t2 - 2.0 * t3) + dx * (from * (t3 - 2.0 * t2 + t) + to * (t3 - t2));
            out.push(pos2(p.x + dx * t, y));
        }
    }
    out.push(raw[n - 1]);
    out
}

/// Height of a line at `x`.
fn height_at(line: &[Pos2], x: f32) -> Option<f32> {
    let i = line.partition_point(|p| p.x < x);
    let (a, b) = (line.get(i.checked_sub(1)?)?, line.get(i)?);
    Some(a.y + (b.y - a.y) * (x - a.x) / (b.x - a.x).max(1e-3))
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
/// `points`: (seconds ago, values), as `TelemetryHistory::window` gives them. `behind`: see `Slide`.
pub fn paint_performance_chart(
    ui: &mut egui::Ui,
    points: &[(f32, TelemetryPoint)],
    height: f32,
    window_secs: usize,
    focused: Option<MetricSeries>,
    behind: f32,
) {
    let width = ui.available_width().max(260.0);
    // Room for large values beside the graph, unless it is a narrow one
    let roomy = width >= 420.0 && height >= 160.0;
    let names = if roomy { 116.0 } else { 78.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(rect, CornerRadius::same(10), PLOT_BG, Stroke::new(1.0_f32, Color32::from_rgb(30, 38, 66)), egui::StrokeKind::Inside);
    let plot = Rect::from_min_max(
        pos2(rect.left() + 44.0, rect.top() + 14.0),
        pos2(rect.right() - names, rect.bottom() - 26.0),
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

    if points.iter().filter(|(ago, _)| *ago >= behind).count() < 2 {
        painter.text(plot.center(), egui::Align2::CENTER_CENTER, "Measuring...", FontId::proportional(13.0), TEXT_MUTED);
        return;
    }

    // Placed by its real age: with 40 seconds of data, a 5-minute graph is only filled at the right
    let x_of = |ago: f32| plot.right() - (ago - behind) / window_secs.max(1) as f32 * plot.width();
    let y_of = |pct: f32| plot.bottom() - (pct.clamp(0.0, 100.0) / 100.0) * plot.height();
    let shown = |s: MetricSeries| focused.is_none_or(|f| f == s);

    // The lines slide in at the right edge and out at the left one
    let window = Rect::from_x_y_ranges(plot.x_range(), plot.top() - 2.0..=plot.bottom() + 2.0);
    let inside = painter.with_clip_rect(window.intersect(painter.clip_rect()));
    // 0 = the graph stands still (Low-GPU mode), so the live end does too
    let (live, time) = (behind > 0.0, ui.input(|i| i.time));
    let mut ends = [plot.bottom(); 4];
    let mut order = [MetricSeries::Vram, MetricSeries::Ram, MetricSeries::Gpu, MetricSeries::Cpu];
    order.sort_by_key(|s| focused == Some(*s)); // the chosen one on top
    for series in order {
        let color = series.color();
        let raw: Vec<Pos2> = points.iter().map(|(ago, p)| pos2(x_of(*ago), y_of(series.extract(p)))).collect();
        let smooth = smooth_curve_points(&raw);
        let end = pos2(plot.right(), height_at(&smooth, plot.right()).unwrap_or(raw[raw.len() - 1].y));
        ends[series as usize] = end.y;
        if !shown(series) {
            inside.add(Shape::line(smooth, Stroke::new(1.2_f32, color.gamma_multiply(0.22))));
            continue;
        }
        // Faint while all four are shown; stronger ones on top of each other turn into mud
        let (body, thick) = match series {
            _ if focused == Some(series) => (0.42, 2.6_f32),
            MetricSeries::Cpu => (0.26, 2.4_f32),
            _ => (0.14, 2.4_f32),
        };
        inside.add(Shape::mesh(body_under(&smooth, plot.bottom(), color, body)));
        inside.add(Shape::mesh(glow_along(&smooth, 7.0, color, 0.34)));
        let (left, wide) = (plot.left(), plot.width().max(1.0));
        let aging = PathStroke::new_uv(thick, move |_, at| color.gamma_multiply(brightness((at.x - left) / wide)));
        inside.add(Shape::line(smooth, aging));
        if live {
            // A ring leaves the live end every two seconds
            let t = (time / 2.0).fract() as f32;
            painter.circle_filled(end, 5.0 + 9.0 * t, color.gamma_multiply(0.3 * (1.0 - t)));
        }
        painter.circle(end, 4.0, Color32::WHITE, Stroke::new(2.0_f32, color));
    }

    // Names with the current value, at the end of the lines
    let now = &points[points.len() - 1].1;
    let named: Vec<MetricSeries> = MetricSeries::ALL.into_iter().filter(|s| shown(*s)).collect();
    let mut ys: Vec<f32> = named.iter().map(|s| ends[*s as usize]).collect();
    let (gap, edge) = if roomy { (34.0, 9.0) } else { (15.0, 0.0) };
    spread_labels(&mut ys, gap, plot.top() + edge, plot.bottom() - edge);
    for (s, y) in named.iter().zip(ys) {
        let x = plot.right() + if roomy { 19.0 } else { 11.0 };
        // Names change places softly when two lines cross
        let y = ui.ctx().animate_value_with_time(resp.id.with(s.label()), y, 0.3);
        let (mark, name, value, text) = if roomy {
            (22.0, 12.0, 19.0, format!("{:.0}%", s.extract(now)))
        } else {
            (11.0, 11.0, 11.0, format!("{:.0}", s.extract(now)))
        };
        painter.rect_filled(Rect::from_center_size(pos2(x, y), vec2(3.0, mark)), CornerRadius::same(1), s.color());
        painter.text(pos2(x + 7.0, y), egui::Align2::LEFT_CENTER, s.label(), FontId::proportional(name), TEXT_SECONDARY);
        painter.text(pos2(rect.right() - 8.0, y), egui::Align2::RIGHT_CENTER, text, FontId::proportional(value), TEXT_PRIMARY);
    }

    let Some(pointer) = resp.hover_pos().filter(|p| plot.expand(4.0).contains(*p)) else { return };
    let nearest = points.iter().filter(|(ago, _)| *ago >= behind).min_by(|a, b| (x_of(a.0) - pointer.x).abs().total_cmp(&(x_of(b.0) - pointer.x).abs()));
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
    let when = match (ago - behind).round() as usize {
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

/// How bright a line is along the graph: 0 = oldest, 1 = now.
fn brightness(share: f32) -> f32 {
    0.35 + 0.65 * (share / 0.7).clamp(0.0, 1.0)
}

/// Color under a line, strongest at its highest point and gone at the bottom.
fn body_under(line: &[Pos2], bottom: f32, color: Color32, strength: f32) -> egui::Mesh {
    let top = line.iter().fold(bottom, |top, p| top.min(p.y));
    let mut mesh = egui::Mesh::default();
    for (i, p) in line.iter().enumerate() {
        let share = ((bottom - p.y) / (bottom - top).max(1.0)).clamp(0.0, 1.0);
        mesh.colored_vertex(*p, color.gamma_multiply(strength * share));
        mesh.colored_vertex(pos2(p.x, bottom), Color32::TRANSPARENT);
        if i > 0 {
            let n = i as u32 * 2;
            mesh.add_triangle(n - 2, n - 1, n);
            mesh.add_triangle(n - 1, n, n + 1);
        }
    }
    mesh
}

/// A soft glow on both sides of a line. One mesh, much cheaper than several wide lines.
fn glow_along(line: &[Pos2], reach: f32, color: Color32, strength: f32) -> egui::Mesh {
    let mut mesh = egui::Mesh::default();
    let core = color.gamma_multiply(strength);
    for (i, p) in line.iter().enumerate() {
        let (before, after) = (line[i.saturating_sub(1)], line[(i + 1).min(line.len() - 1)]);
        let side = (after - before).normalized().rot90() * reach;
        mesh.colored_vertex(*p + side, Color32::TRANSPARENT);
        mesh.colored_vertex(*p, core);
        mesh.colored_vertex(*p - side, Color32::TRANSPARENT);
        if i > 0 {
            let n = i as u32 * 3;
            for k in [0, 1] {
                mesh.add_triangle(n - 3 + k, n - 2 + k, n + k);
                mesh.add_triangle(n - 2 + k, n + k, n + 1 + k);
            }
        }
    }
    mesh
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
        let smoothed = smooth_curve_points(&raw);
        assert_eq!(smoothed.first().copied(), Some(raw[0]));
        assert_eq!(smoothed.last().copied(), Some(raw[3]));
        assert!(smoothed.iter().all(|p| p.y >= 0.0 && p.y <= 100.0));
        assert_eq!(format_time_offset(0), "Now");
        assert_eq!(format_time_offset(45), "-45s");
        assert_eq!(format_time_offset(300), "-5m");
    }

    /// Uneven measurements, 60 pictures a second: the graph never stops, jumps or runs backwards.
    #[test]
    fn the_graph_slides_evenly_between_measurements() {
        for (mut slide, least) in [(Slide::curved(), 1.0), (Slide::straight(), 0.0)] {
            let (mut pushed, mut next, mut before) = (1u64, 1.0, None);
            for frame in 0..60 * 60 {
                let now = frame as f64 / 60.0;
                if now >= next {
                    pushed += 1;
                    next += 1.04 + 0.06 * (pushed as f64 * 2.3).sin();
                }
                let behind = slide.step(pushed, now);
                assert!(behind >= least - 0.001 && behind < least + 1.6, "{behind} behind at {now}");
                let place = pushed as f64 - behind as f64;
                if let Some(before) = before.replace(place).filter(|_| now > 6.0) {
                    let speed = (place - before) * 60.0;
                    assert!((0.75..1.2).contains(&speed), "speed {speed} at {now}");
                }
            }
            // Back from the tray after five minutes: in place at once
            assert!(slide.step(pushed + 300, 360.0) < least as f32 + 1.2);
        }
    }

    #[test]
    fn bars_glide_without_a_jerk_and_arrive() {
        let (mut shown, mut speed) = ([10.0], [0.0]);
        let mut steps = Vec::new();
        for _ in 0..120 {
            let before = shown[0];
            glide(&mut shown, &mut speed, [70.0], 1.0 / 60.0);
            steps.push(shown[0] - before);
        }
        assert!(steps[0] < 1.0, "soft start, not a jump: {}", steps[0]);
        assert!(steps.iter().all(|s| (-0.01..2.0).contains(s)), "{steps:?}");
        assert!((shown[0] - 70.0).abs() < 0.3, "{shown:?}");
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
