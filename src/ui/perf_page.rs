//! The Performance tab of the Task Manager window: a list of parts on the left, live graphs of the
//! chosen one on the right, like Windows' own. The graphs take exactly the room the figures leave.

use crate::core::perf::{self, Disk, ENGINES, Gpu, Net, SECONDS, Snapshot, gib, gib_of, mib, nice_top};
use crate::ui::charts::{Slide, fading_area};
use crate::ui::look::{self, CHART_BG, Look, SELECTED, fit_text, semibold};
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};

const LIST_WIDTH: f32 = 304.0;
const TITLE_HEIGHT: f32 = 48.0;
const GAP: f32 = 10.0;
/// Title above a chart.
const CAPTION: f32 = 20.0;
const LOOK: Look = Look::WINDOWS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Part {
    #[default]
    Cpu,
    Memory,
    Disk(u32),
    Net(u32),
    Gpu,
}

#[derive(Default)]
pub struct PerfPage {
    /// Oldest first; one minute, and a little more that slides out of the graph.
    history: VecDeque<Snapshot>,
    measured: u64,
    slide: Option<Slide>,
    behind: f32,
    rx: Option<Receiver<Snapshot>>,
    paused: Arc<AtomicBool>,
    part: Part,
}

type Read<'a> = &'a dyn Fn(&Snapshot) -> Option<f64>;

/// One line in a chart: its name (for the pointer), how to read it from a measurement, its color.
struct Series<'a> {
    name: &'static str,
    read: Read<'a>,
    color: Color32,
}

fn line<'a>(name: &'static str, read: Read<'a>, color: Color32) -> Series<'a> {
    Series { name, read, color }
}

struct Chart<'a> {
    title: &'a str,
    /// What the top of the chart stands for.
    right: String,
    series: &'a [Series<'a>],
    top: f64,
    show: &'a dyn Fn(f64) -> String,
}

fn disk(s: &Snapshot, number: u32) -> Option<&Disk> {
    s.disks.iter().find(|d| d.number == number)
}

/// How full the card's own memory is: the same height as in the big "Dedicated GPU memory" graph.
fn gpu_memory_pct(s: &Snapshot) -> Option<f64> {
    let g = s.gpu.as_ref()?;
    (g.dedicated_total > 0).then(|| g.dedicated as f64 * 100.0 / g.dedicated_total as f64)
}

fn net(s: &Snapshot, index: u32) -> Option<&Net> {
    s.nets.iter().find(|n| n.index == index)
}

fn bits(bytes_per_second: f64) -> String {
    let b = bytes_per_second * 8.0;
    match b {
        b if b >= 1e9 => format!("{:.1} Gbps", b / 1e9),
        b if b >= 1e6 => format!("{:.1} Mbps", b / 1e6),
        b => format!("{:.0} Kbps", b / 1e3),
    }
}

fn speed(bytes_per_second: f64) -> String {
    let kb = bytes_per_second / 1024.0;
    if kb >= 1000.0 { format!("{:.1} MB/s", kb / 1024.0) } else { format!("{kb:.0} KB/s") }
}

fn percent(v: f64) -> String {
    format!("{v:.0}%")
}

fn size(v: f64) -> String {
    gib(v as u64)
}

fn degrees(temp: Option<f32>) -> String {
    temp.map_or("–".into(), |t| format!("{t:.0} °C"))
}

fn uptime(secs: u64) -> String {
    format!("{}:{:02}:{:02}:{:02}", secs / 86400, secs / 3600 % 24, secs / 60 % 60, secs % 60)
}

fn cache(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if bytes == 0 { String::new() } else if mb < 1.0 { format!("{} KB", bytes / 1024) } else { format!("{mb:.1} MB") }
}

/// Disks are big enough for terabytes.
fn capacity(bytes: u64) -> String {
    let tb = bytes as f64 / 1024f64.powi(4);
    if tb >= 1.0 { format!("{tb:.1} TB") } else { gib(bytes) }
}

fn disk_title(d: &Disk) -> String {
    if d.letters.is_empty() { format!("Disk {}", d.number) } else { format!("Disk {} ({})", d.number, d.letters) }
}

/// Quiet frame and grid, then a fading area and a line for each series; the newest value is at the right edge.
fn paint_chart(p: &Painter, rect: Rect, history: &VecDeque<Snapshot>, series: &[Series], top: f64, rows: usize, behind: f32) {
    let round = CornerRadius::same(if rows > 0 { 6 } else { 4 });
    p.rect_filled(rect, round, CHART_BG);
    if rows > 0 {
        let grid = Stroke::new(1.0_f32, Color32::from_rgb(40, 40, 40));
        for i in 1..rows {
            p.hline(rect.x_range(), rect.top() + rect.height() * i as f32 / rows as f32, grid);
        }
        for i in 1..6 {
            p.vline(rect.left() + rect.width() * i as f32 / 6.0, rect.y_range(), grid);
        }
    }
    let inside = p.with_clip_rect(rect.intersect(p.clip_rect()));
    for s in series {
        let points: Vec<_> = history
            .iter()
            .enumerate()
            .filter_map(|(i, snap)| Some(point_at(rect, (history.len() - 1 - i) as f32 - behind, (s.read)(snap)?, top)))
            .collect();
        inside.add(Shape::mesh(fading_area(&points, rect.top(), rect.bottom(), s.color, 0.5)));
        inside.add(Shape::line(points, Stroke::new(if rows > 0 { 1.8_f32 } else { 1.3 }, s.color)));
    }
    p.rect_stroke(rect, round, Stroke::new(1.0_f32, Color32::from_rgb(58, 58, 58)), StrokeKind::Inside);
}

/// Where a measurement of that many seconds ago sits in the graph.
fn point_at(rect: Rect, ago: f32, value: f64, top: f64) -> egui::Pos2 {
    let step = rect.width() / (SECONDS - 1) as f32;
    let share = (value / top.max(1e-9)).clamp(0.0, 1.0) as f32;
    pos2(rect.right() - step * ago, rect.bottom() - 1.0 - share * (rect.height() - 2.0))
}

/// A chart with its title and current value above; resting the pointer on it shows the value at that moment.
fn chart(ui: &mut Ui, at: Rect, history: &VecDeque<Snapshot>, behind: f32, c: &Chart) {
    let font = FontId::proportional(12.0);
    let p = ui.painter();
    let y = at.top() + 8.0;
    let mut right = at.right();
    if let Some(now) = history.back() {
        for s in c.series.iter().rev() {
            let Some(v) = (s.read)(now) else { continue };
            // With two lines, each value says which one it belongs to
            let text = if c.series.len() > 1 { format!("{} {}", s.name, (c.show)(v)) } else { (c.show)(v) };
            let r = p.text(pos2(right, y), Align2::RIGHT_CENTER, text, semibold(13.0), LOOK.text);
            right = r.left() - 7.0;
            if c.series.len() > 1 {
                p.rect_filled(Rect::from_center_size(pos2(right, y), vec2(3.0, 11.0)), CornerRadius::same(1), s.color);
                right -= 16.0;
            }
        }
    }
    fit_text(p, pos2(at.left(), y), Align2::LEFT_CENTER, c.title, font, LOOK.text_soft, right - at.left() - 10.0);

    // The time line only where there is height to spare
    let foot = if at.height() > 150.0 { 17.0 } else { 0.0 };
    let area = Rect::from_min_max(pos2(at.left(), at.top() + CAPTION), pos2(at.right(), at.bottom() - foot));
    paint_chart(p, area, history, c.series, c.top, 4, behind);
    let tiny = FontId::proportional(10.5);
    if area.height() > 40.0 {
        p.text(area.min + vec2(7.0, 10.0), Align2::LEFT_CENTER, &c.right, tiny.clone(), LOOK.text_faint);
    }
    if foot > 0.0 {
        let y = at.bottom() - 6.0;
        p.text(pos2(area.left(), y), Align2::LEFT_CENTER, "60 seconds ago", tiny.clone(), LOOK.text_faint);
        p.text(pos2(area.right(), y), Align2::RIGHT_CENTER, "Now", tiny, LOOK.text_faint);
    }

    let resp = ui.interact(area, ui.id().with(("perf_chart", c.title)), Sense::hover());
    let Some(pointer) = resp.hover_pos() else { return };
    let step = area.width() / (SECONDS - 1) as f32;
    let ago = ((area.right() - pointer.x) / step + behind).round().max(behind.ceil()) as usize;
    let Some(snap) = (history.len() - 1).checked_sub(ago).map(|i| &history[i]) else { return };
    let ago = ago as f32 - behind;
    let x = area.right() - step * ago;
    ui.painter().vline(x, area.y_range(), Stroke::new(1.0_f32, LOOK.text_faint));
    for s in c.series {
        if let Some(v) = (s.read)(snap) {
            ui.painter().circle(point_at(area, ago, v, c.top), 4.5, s.color, Stroke::new(2.0_f32, CHART_BG));
        }
    }
    resp.on_hover_ui_at_pointer(|ui| {
        let when = match ago.round() as usize {
            0 => "Now".to_string(),
            1 => "1 second ago".to_string(),
            s => format!("{s} seconds ago"),
        };
        ui.label(RichText::new(when).size(11.5).color(LOOK.text_faint));
        for s in c.series {
            if let Some(v) = (s.read)(snap) {
                ui.label(RichText::new(format!("{}: {}", s.name, (c.show)(v))).size(12.5).color(LOOK.text));
            }
        }
    });
}

/// A big figure under the graphs; `mark` shows which line of the graph it belongs to.
struct Big {
    label: &'static str,
    value: String,
    mark: Option<Color32>,
}

fn big(label: &'static str, value: impl Into<String>) -> Big {
    Big { label, value: value.into(), mark: None }
}

fn marked(label: &'static str, value: impl Into<String>, color: Color32) -> Big {
    Big { mark: Some(color), ..big(label, value) }
}

/// Big figures in rows on the left, small facts on the right (or below when it gets too narrow).
/// Every column is as wide as its widest text, so nothing wraps.
struct Figures {
    rows: Vec<Vec<Big>>,
    facts: Vec<(&'static str, String)>,
}

impl Figures {
    const ROW: f32 = 50.0;
    const FACT: f32 = 20.0;
    const SPACE: f32 = 30.0;

    fn new(rows: Vec<Vec<Big>>, facts: Vec<(&'static str, String)>) -> Self {
        Self { rows, facts: facts.into_iter().filter(|(_, v)| !v.trim().is_empty()).collect() }
    }

    /// Width of each big column, then of the fact labels and fact values.
    fn widths(&self, ui: &Ui) -> (Vec<f32>, f32, f32) {
        let measure = |text: &str, font: FontId| ui.painter().layout_no_wrap(text.to_string(), font, LOOK.text).size().x;
        let mut columns = vec![0.0f32; self.rows.iter().map(Vec::len).max().unwrap_or(0)];
        for row in &self.rows {
            for (width, b) in columns.iter_mut().zip(row) {
                let mark = if b.mark.is_some() { 10.0 } else { 0.0 };
                // Rounded up, so a changing number does not make its neighbors jump
                let text = measure(b.label, FontId::proportional(12.0)).max(measure(&b.value, FontId::proportional(20.0)));
                *width = width.max(((text + mark) / 12.0).ceil() * 12.0);
            }
        }
        let widest = |of: &dyn Fn(&(&'static str, String)) -> f32| self.facts.iter().map(of).fold(0.0, f32::max);
        let labels = widest(&|f| measure(f.0, FontId::proportional(12.5)));
        let values = widest(&|f| measure(&f.1, FontId::proportional(12.5)));
        (columns, labels, values)
    }

    fn beside(&self, ui: &Ui, width: f32) -> bool {
        let (columns, labels, values) = self.widths(ui);
        columns.iter().map(|w| w + Self::SPACE).sum::<f32>() + labels + 16.0 + values <= width
    }

    fn height(&self, ui: &Ui, width: f32) -> f32 {
        let rows = self.rows.len() as f32 * Self::ROW;
        let facts = self.facts.len() as f32 * Self::FACT;
        if self.beside(ui, width) { rows.max(facts + 2.0) } else { rows + 6.0 + facts }
    }

    fn paint(&self, ui: &Ui, at: Rect) {
        let p = ui.painter();
        let (columns, labels, _) = self.widths(ui);
        for (r, row) in self.rows.iter().enumerate() {
            let (mut x, y) = (at.left(), at.top() + r as f32 * Self::ROW);
            for (b, width) in row.iter().zip(&columns) {
                let mut left = x;
                if let Some(color) = b.mark {
                    p.rect_filled(Rect::from_min_size(pos2(x, y + 3.0), vec2(3.0, 38.0)), CornerRadius::same(1), color);
                    left += 10.0;
                }
                p.text(pos2(left, y + 9.0), Align2::LEFT_CENTER, b.label, FontId::proportional(12.0), LOOK.text_soft);
                p.text(pos2(left, y + 30.0), Align2::LEFT_CENTER, &b.value, FontId::proportional(20.0), LOOK.text);
                x += width + Self::SPACE;
            }
        }
        let beside = self.beside(ui, at.width());
        let left = if beside { at.left() + columns.iter().map(|w| w + Self::SPACE).sum::<f32>() } else { at.left() };
        let top = if beside { at.top() } else { at.top() + self.rows.len() as f32 * Self::ROW + 6.0 };
        for (i, (label, value)) in self.facts.iter().enumerate() {
            let y = top + 9.0 + i as f32 * Self::FACT;
            p.text(pos2(left, y), Align2::LEFT_CENTER, label, FontId::proportional(12.5), LOOK.text_soft);
            let x = left + labels + 16.0;
            fit_text(p, pos2(x, y), Align2::LEFT_CENTER, value, FontId::proportional(12.5), LOOK.text, at.right() - x);
        }
    }
}

/// Title, room for the graphs, figures: returns where the graphs go.
fn page(ui: &mut Ui, view: Vec2, title: &str, device: &str, least_graphs: f32, figures: &Figures) -> Rect {
    let below = figures.height(ui, view.x);
    let graphs = (view.y - TITLE_HEIGHT - 12.0 - below).max(least_graphs);
    let (rect, _) = ui.allocate_exact_size(vec2(view.x, TITLE_HEIGHT + graphs + 12.0 + below), Sense::hover());
    let y = rect.top() + 20.0;
    let left = ui.painter().text(pos2(rect.left(), y), Align2::LEFT_CENTER, title, semibold(26.0), LOOK.text);
    let room = rect.right() - left.right() - 24.0;
    fit_text(ui.painter(), pos2(rect.right(), y + 3.0), Align2::RIGHT_CENTER, device, FontId::proportional(15.0), LOOK.text, room);
    figures.paint(ui, Rect::from_min_max(pos2(rect.left(), rect.bottom() - below), rect.max));
    let top = rect.top() + TITLE_HEIGHT;
    Rect::from_min_max(pos2(rect.left(), top), pos2(rect.right(), top + graphs))
}

/// Splits a place into rows with these shares of the height.
fn stack<const N: usize>(at: Rect, shares: [f32; N]) -> [Rect; N] {
    let usable = at.height() - GAP * (N as f32 - 1.0);
    let total: f32 = shares.iter().sum();
    let mut y = at.top();
    shares.map(|share| {
        let height = usable * share / total;
        let r = Rect::from_min_size(pos2(at.left(), y), vec2(at.width(), height));
        y += height + GAP;
        r
    })
}

impl PerfPage {
    pub fn latest_gpu(&self) -> Option<&Gpu> {
        self.history.back().and_then(|s| s.gpu.as_ref())
    }

    /// Takes in new measurements. Measuring starts with the first call and waits while minimized,
    /// so the graphs are already filled when the tab is opened.
    pub fn refresh(&mut self, ctx: &egui::Context) {
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        self.paused.store(minimized, Ordering::Relaxed);
        let rx = self.rx.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel();
            let ctx = ctx.clone();
            perf::start(Arc::clone(&self.paused), tx, move || ctx.request_repaint());
            rx
        });
        for s in rx.try_iter() {
            if self.history.len() >= SECONDS + 3 {
                self.history.pop_front();
            }
            self.history.push_back(s);
            self.measured += 1;
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let Some(now) = self.history.back().cloned() else {
            ui.centered_and_justified(|ui| ui.label(RichText::new("Measuring...").color(LOOK.text_soft)));
            return;
        };
        // The big graphs slide while this tab is open; the small ones in the list move once a second
        if self.measured > 0 {
            let clock = ui.input(|i| i.time);
            self.behind = self.slide.get_or_insert_with(Slide::straight).step(self.measured, clock);
            if !self.paused.load(Ordering::Relaxed) {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            }
        }
        // A USB stick or connection that is gone cannot stay selected
        let gone = match self.part {
            Part::Disk(n) => disk(&now, n).is_none(),
            Part::Net(n) => net(&now, n).is_none(),
            Part::Gpu => now.gpu.is_none(),
            Part::Cpu | Part::Memory => false,
        };
        if gone {
            self.part = Part::Cpu;
        }
        egui::SidePanel::left("perf_list")
            .exact_width(LIST_WIDTH)
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE)
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("perf_list").auto_shrink([false, false]).show(ui, |ui| self.list(ui, &now));
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 20, right: 0, top: 0, bottom: 10 }))
            .show_inside(ui, |ui| {
                let view = ui.available_size() - vec2(ui.spacing().scroll.allocated_width() + 4.0, 0.0);
                egui::ScrollArea::vertical().id_salt("perf_detail").auto_shrink([false, false]).show(ui, |ui| match self.part {
                    Part::Cpu => self.cpu(ui, view, &now),
                    Part::Memory => self.memory(ui, view, &now),
                    Part::Disk(n) => {
                        if let Some(d) = disk(&now, n) {
                            self.disk(ui, view, d);
                        }
                    }
                    Part::Net(n) => {
                        if let Some(n) = net(&now, n) {
                            self.net(ui, view, n);
                        }
                    }
                    Part::Gpu => {
                        if let Some(g) = &now.gpu {
                            self.gpu(ui, view, g, &now);
                        }
                    }
                });
            });
    }

    fn list(&mut self, ui: &mut Ui, now: &Snapshot) {
        ui.spacing_mut().item_spacing.y = 2.0;
        let mem = &now.memory;
        let warm = |t: Option<f32>| t.map_or(String::new(), |t| format!("  ({t:.0} °C)"));
        let ghz = now.cpu.ghz.map_or(String::new(), |g| format!("  {g:.2} GHz"));
        let text = [format!("{:.0}%{ghz}{}", now.cpu.pct, warm(now.cpu.temp)), String::new()];
        self.entry(ui, Part::Cpu, "CPU", text, &[line("CPU", &|s| Some(s.cpu.pct as f64), look::CPU)], 100.0);
        let share = mem.used as f64 * 100.0 / mem.total.max(1) as f64;
        let text = [format!("{} ({share:.0}%)", gib_of(mem.used, mem.total)), String::new()];
        self.entry(ui, Part::Memory, "Memory", text, &[line("", &|s| Some(s.memory.used as f64), look::MEMORY)], mem.total as f64);
        for d in &now.disks {
            let n = d.number;
            let text = [d.info.kind.to_string(), format!("{:.0}%{}", d.active_pct, warm(d.temp))];
            let read = move |s: &Snapshot| disk(s, n).map(|d| d.active_pct as f64);
            self.entry(ui, Part::Disk(n), &disk_title(d), text, &[line("", &read, look::DISK)], 100.0);
        }
        for n in &now.nets {
            let i = n.index;
            let text = [
                if n.wireless { "Wi-Fi" } else { "Ethernet" }.to_string(),
                format!("S: {}  R: {}", bits(n.sent), bits(n.received)),
            ];
            let received = move |s: &Snapshot| net(s, i).map(|n| n.received);
            let sent = move |s: &Snapshot| net(s, i).map(|n| n.sent);
            let top = self.top(&[&received, &sent], 12_500.0);
            let series = [line("", &received, look::NET), line("", &sent, look::NET_SEND)];
            self.entry(ui, Part::Net(i), &n.name, text, &series, top);
        }
        if let Some(g) = &now.gpu {
            let memory = if g.dedicated_total > 0 { format!("  {}", gib_of(g.dedicated, g.dedicated_total)) } else { String::new() };
            let text = [g.name.clone(), format!("{:.0}%{memory}{}", g.pct, warm(g.temp))];
            let busy = |s: &Snapshot| s.gpu.as_ref().map(|g| g.pct as f64);
            let series = [line("", &gpu_memory_pct, look::VRAM_USE), line("", &busy, look::GPU_BUSY)];
            self.entry(ui, Part::Gpu, "GPU 0", text, &series, 100.0)
                .on_hover_text("Violet: how full the card's memory is\nGreen: how busy the card is");
        }
    }

    /// Highest recent value of these series, rounded up to a readable number.
    fn top(&self, reads: &[Read], least: f64) -> f64 {
        let max = self.history.iter().flat_map(|s| reads.iter().filter_map(move |r| r(s))).fold(0.0, f64::max);
        nice_top(max, least)
    }

    fn entry(&mut self, ui: &mut Ui, part: Part, name: &str, lines: [String; 2], series: &[Series], top: f64) -> egui::Response {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 6.0, 64.0), Sense::click());
        if resp.clicked() {
            self.part = part;
        }
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let p = ui.painter();
        if self.part == part {
            p.rect_filled(rect, CornerRadius::same(4), SELECTED);
        } else if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(4), LOOK.row_open);
        }
        let mini = Rect::from_min_size(rect.min + vec2(10.0, 10.0), vec2(62.0, 44.0));
        paint_chart(p, mini, &self.history, series, top, 0, 0.0);
        let x = mini.right() + 12.0;
        let width = rect.right() - x - 6.0;
        fit_text(p, pos2(x, rect.top() + 17.0), Align2::LEFT_CENTER, name, FontId::proportional(15.0), LOOK.text, width);
        for (text, y) in lines.iter().zip([34.0, 49.0]) {
            fit_text(p, pos2(x, rect.top() + y), Align2::LEFT_CENTER, text, FontId::proportional(12.0), LOOK.text_soft, width);
        }
        resp
    }

    fn cpu(&self, ui: &mut Ui, view: Vec2, now: &Snapshot) {
        let (c, d) = (&now.cpu, &now.details);
        let count = |n: usize| if n > 0 { n.to_string() } else { String::new() };
        let figures = Figures::new(
            vec![
                vec![
                    big("Utilization", percent(c.pct as f64)),
                    big("Speed", c.ghz.map_or("–".into(), |g| format!("{g:.2} GHz"))),
                    big("Temperature", degrees(c.temp)),
                ],
                vec![
                    big("Processes", c.processes.to_string()),
                    big("Threads", c.threads.to_string()),
                    big("Handles", c.handles.to_string()),
                ],
                vec![big("Up time", uptime(c.uptime_secs))],
            ],
            vec![
                ("Base speed:", if d.cpu_base_ghz > 0.0 { format!("{:.2} GHz", d.cpu_base_ghz) } else { String::new() }),
                ("Sockets:", count(d.cpu_sockets)),
                ("Cores:", count(d.cpu_cores)),
                ("Logical processors:", count(d.cpu_threads)),
                ("Virtualization:", if d.virtualization { "Enabled" } else { "Disabled" }.into()),
                ("L1 cache:", cache(d.cpu_cache[0])),
                ("L2 cache:", cache(d.cpu_cache[1])),
                ("L3 cache:", cache(d.cpu_cache[2])),
            ],
        );
        let at = page(ui, view, "CPU", &d.cpu_name, 130.0, &figures);
        let series = [line("CPU", &|s| Some(s.cpu.pct as f64), look::CPU)];
        chart(ui, at, &self.history, self.behind, &Chart { title: "Utilization", right: "100%".into(), series: &series, top: 100.0, show: &percent });
    }

    fn memory(&self, ui: &mut Ui, view: Vec2, now: &Snapshot) {
        let (m, d) = (&now.memory, &now.details);
        let figures = Figures::new(
            vec![
                vec![big("In use", gib(m.used)), big("Available", gib(m.total.saturating_sub(m.used)))],
                vec![big("Committed", gib_of(m.committed, m.commit_limit)), big("Cached", gib(m.standby + m.modified))],
                vec![big("Paged pool", mib(m.paged_pool)), big("Non-paged pool", mib(m.nonpaged_pool))],
            ],
            vec![
                ("Speed:", if d.ram_speed > 0 { format!("{} MT/s", d.ram_speed) } else { String::new() }),
                ("Sticks:", if d.ram_sticks > 0 { d.ram_sticks.to_string() } else { String::new() }),
                ("Type:", d.ram_kind.clone()),
                ("Form factor:", d.ram_form.into()),
            ],
        );
        let at = page(ui, view, "Memory", &format!("{} {}", gib(m.total), d.ram_kind), 190.0, &figures);
        let bar = Rect::from_min_max(pos2(at.left(), at.bottom() - 66.0), at.max);
        let graph = Rect::from_min_max(at.min, pos2(at.right(), bar.top() - GAP));
        let series = [line("In use", &|s| Some(s.memory.used as f64), look::MEMORY)];
        chart(ui, graph, &self.history, self.behind, &Chart { title: "Memory in use", right: gib(m.total), series: &series, top: m.total as f64, show: &size });
        memory_bar(ui, bar, m);
    }

    fn disk(&self, ui: &mut Ui, view: Vec2, d: &Disk) {
        let empty = d.info.bytes == 0;
        let figures = Figures::new(
            vec![
                vec![
                    big("Active time", percent(d.active_pct as f64)),
                    big("Average response time", format!("{:.1} ms", d.response_ms)),
                    big("Temperature", degrees(d.temp)),
                ],
                vec![marked("Read speed", speed(d.read), look::DISK), marked("Write speed", speed(d.write), look::DISK_WRITE)],
            ],
            vec![
                ("Capacity:", if empty { "Nothing inserted".into() } else { capacity(d.info.bytes) }),
                ("Type:", d.info.kind.into()),
                ("System disk:", if d.letters.contains("C:") { "Yes" } else { "No" }.into()),
            ],
        );
        let at = page(ui, view, &disk_title(d), &d.info.model, 220.0, &figures);
        let n = d.number;
        let active = move |s: &Snapshot| disk(s, n).map(|d| d.active_pct as f64);
        let read = move |s: &Snapshot| disk(s, n).map(|d| d.read);
        let write = move |s: &Snapshot| disk(s, n).map(|d| d.write);
        let [upper, lower] = stack(at, [0.6, 0.4]);
        let series = [line("Active time", &active, look::DISK)];
        chart(ui, upper, &self.history, self.behind, &Chart { title: "Active time", right: "100%".into(), series: &series, top: 100.0, show: &percent });
        let top = self.top(&[&read, &write], 102_400.0);
        let series = [line("Read", &read, look::DISK), line("Write", &write, look::DISK_WRITE)];
        chart(ui, lower, &self.history, self.behind, &Chart { title: "Transfer rate", right: speed(top), series: &series, top, show: &speed });
    }

    fn net(&self, ui: &mut Ui, view: Vec2, n: &Net) {
        let figures = Figures::new(
            vec![vec![marked("Send", bits(n.sent), look::NET_SEND)], vec![marked("Receive", bits(n.received), look::NET)]],
            vec![
                ("Adapter name:", n.name.clone()),
                ("Connection type:", if n.wireless { "Wi-Fi" } else { "Ethernet" }.into()),
                ("IPv4 address:", n.ipv4.clone()),
                ("Link speed:", bits(n.link_bits as f64 / 8.0)),
            ],
        );
        let at = page(ui, view, if n.wireless { "Wi-Fi" } else { "Ethernet" }, &n.adapter, 130.0, &figures);
        let i = n.index;
        let received = move |s: &Snapshot| net(s, i).map(|n| n.received);
        let sent = move |s: &Snapshot| net(s, i).map(|n| n.sent);
        let top = self.top(&[&received, &sent], 12_500.0);
        let series = [line("Receive", &received, look::NET), line("Send", &sent, look::NET_SEND)];
        chart(ui, at, &self.history, self.behind, &Chart { title: "Throughput", right: bits(top), series: &series, top, show: &bits });
    }

    fn gpu(&self, ui: &mut Ui, view: Vec2, g: &Gpu, now: &Snapshot) {
        let total = if g.dedicated_total > 0 { g.dedicated_total } else { nice_top(g.dedicated as f64, 1e9) as u64 };
        let shared_total = if g.shared_total > 0 { g.shared_total } else { nice_top(g.shared as f64, 1e9) as u64 };
        let figures = Figures::new(
            vec![
                vec![
                    big("Utilization", percent(g.pct as f64)),
                    big("Dedicated GPU memory", gib_of(g.dedicated, total)),
                    big("Temperature", degrees(g.temp)),
                ],
                vec![
                    big("GPU Memory", gib_of(g.dedicated + g.shared, total + shared_total)),
                    big("Shared GPU memory", gib_of(g.shared, shared_total)),
                    big("Power", g.power_w.map_or("–".into(), |w| format!("{w:.0} W"))),
                ],
            ],
            vec![("Driver version:", now.details.gpu_driver.clone()), ("Driver date:", now.details.gpu_driver_date.clone())],
        );
        let at = page(ui, view, "GPU", &g.name, 330.0, &figures);
        let [first, second, dedicated_at, shared_at] = stack(at, [1.15, 0.75, 0.8, 0.6]);
        for (row, pair) in [first, second].into_iter().zip([[0, 1], [2, 3]]) {
            let width = (row.width() - GAP) / 2.0;
            for (column, i) in pair.into_iter().enumerate() {
                let left = row.left() + column as f32 * (width + GAP);
                let place = Rect::from_min_size(pos2(left, row.top()), vec2(width, row.height()));
                let read = move |s: &Snapshot| s.gpu.as_ref().map(|g| g.engines[i] as f64);
                let series = [line(ENGINES[i], &read, look::GPU_BUSY)];
                chart(ui, place, &self.history, self.behind, &Chart { title: ENGINES[i], right: "100%".into(), series: &series, top: 100.0, show: &percent });
            }
        }
        let dedicated = |s: &Snapshot| s.gpu.as_ref().map(|g| g.dedicated as f64);
        let series = [line("Dedicated", &dedicated, look::VRAM_USE)];
        chart(ui, dedicated_at, &self.history, self.behind, &Chart { title: "Dedicated GPU memory", right: gib(total), series: &series, top: total as f64, show: &size });
        let shared = |s: &Snapshot| s.gpu.as_ref().map(|g| g.shared as f64);
        let series = [line("Shared", &shared, look::VRAM_USE)];
        chart(ui, shared_at, &self.history, self.behind, &Chart { title: "Shared GPU memory", right: gib(shared_total), series: &series, top: shared_total as f64, show: &size });
    }
}

/// What the memory is used for, as one divided bar.
fn memory_bar(ui: &mut Ui, at: Rect, m: &perf::Memory) {
    let font = FontId::proportional(12.0);
    ui.painter().text(pos2(at.left(), at.top() + 8.0), Align2::LEFT_CENTER, "Memory composition", font, LOOK.text_soft);
    let bar = Rect::from_min_max(pos2(at.left(), at.top() + CAPTION), at.max);
    ui.painter().rect_filled(bar, CornerRadius::ZERO, CHART_BG);
    let edge = Stroke::new(1.0_f32, look::MEMORY.gamma_multiply(0.75));
    let parts = [
        ("In use", m.used.saturating_sub(m.modified), 0.42, "Used by programs and Windows."),
        ("Modified", m.modified, 0.28, "Must be written to disk before it can be used for something else."),
        ("Standby", m.standby, 0.12, "Recently used data, kept for speed. Given up as soon as a program needs the room."),
        ("Free", m.free, 0.0, "Not used at all."),
    ];
    let mut x = bar.left();
    for (name, bytes, strength, help) in parts {
        let right = (x + bar.width() * (bytes as f64 / m.total.max(1) as f64) as f32).min(bar.right());
        let part = Rect::from_min_max(pos2(x, bar.top()), pos2(right, bar.bottom()));
        ui.painter().rect_filled(part, CornerRadius::ZERO, look::MEMORY.gamma_multiply(strength));
        ui.painter().vline(right, bar.y_range(), edge);
        if part.width() > 60.0 {
            fit_text(ui.painter(), part.center(), Align2::CENTER_CENTER, name, FontId::proportional(12.0), LOOK.text_soft, part.width() - 8.0);
        }
        ui.interact(part, ui.id().with(("perf_memory", name)), Sense::hover())
            .on_hover_text(format!("{name}: {}\n{help}", gib(bytes)));
        x = right;
    }
    ui.painter().rect_stroke(bar, CornerRadius::ZERO, Stroke::new(1.0_f32, Color32::from_rgb(58, 58, 58)), StrokeKind::Inside);
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::core::perf::{Cpu, Memory};

    pub fn sample_page() -> PerfPage {
        let mut page = PerfPage::default();
        for i in 0..SECONDS {
            let wave = 30.0 + 25.0 * (i as f32 / 6.0).sin();
            page.history.push_back(Snapshot {
                cpu: Cpu { pct: wave, ghz: Some(4.8), temp: Some(61.0), ..Default::default() },
                memory: Memory { used: 40 << 30, total: 64 << 30, ..Default::default() },
                disks: vec![Disk { letters: "C:".into(), active_pct: wave, read: 4e6, ..Default::default() }],
                nets: vec![Net { index: 7, name: "Ethernet".into(), received: wave as f64 * 1e5, ..Default::default() }],
                gpu: Some(Gpu { name: "Card".into(), pct: wave, engines: [wave; 4], dedicated: 4 << 30, ..Default::default() }),
                ..Default::default()
            });
        }
        page
    }

    /// Real measurements of this PC, and the parts to look at one by one.
    #[cfg(windows)]
    pub fn live_page(seconds: usize) -> PerfPage {
        let mut page = PerfPage::default();
        let mut sampler = perf::Sampler::new();
        for _ in 0..seconds {
            std::thread::sleep(std::time::Duration::from_secs(1));
            page.history.push_back(sampler.sample());
        }
        page
    }

    impl PerfPage {
        pub fn select(&mut self, name: &str) {
            let now = self.history.back().unwrap();
            self.part = match name {
                "memory" => Part::Memory,
                "disk" => Part::Disk(now.disks[0].number),
                "net" => Part::Net(now.nets[0].index),
                "gpu" => Part::Gpu,
                _ => Part::Cpu,
            };
        }
    }

    #[test]
    fn every_part_draws_and_fits_without_scrolling() {
        let mut page = sample_page();
        for (size, must_fit) in [(vec2(700.0, 380.0), false), (vec2(950.0, 640.0), true), (vec2(1800.0, 1000.0), true)] {
            for part in [Part::Cpu, Part::Memory, Part::Disk(0), Part::Net(7), Part::Gpu] {
                page.part = part;
                let ctx = egui::Context::default();
                look::apply(&ctx);
                let input = || egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)), ..Default::default() };
                let mut used = 0.0;
                for _ in 0..2 {
                    let _ = ctx.run(input(), |ctx| {
                        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ctx, |ui| {
                            page.show(ui);
                            let view = vec2(size.x - LIST_WIDTH - 40.0, size.y - 10.0);
                            let mut probe = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(pos2(0.0, 0.0), view)));
                            let now = page.history.back().unwrap();
                            match part {
                                Part::Cpu => page.cpu(&mut probe, view, now),
                                Part::Memory => page.memory(&mut probe, view, now),
                                Part::Disk(_) => page.disk(&mut probe, view, &now.disks[0]),
                                Part::Net(_) => page.net(&mut probe, view, &now.nets[0]),
                                Part::Gpu => page.gpu(&mut probe, view, now.gpu.as_ref().unwrap(), now),
                            }
                            used = probe.min_rect().height() - view.y;
                        });
                    });
                }
                assert!(!must_fit || used <= 0.5, "{part:?} is {used} too tall at {size:?}");
            }
        }
        page.part = Part::Disk(9);
        let ctx = egui::Context::default();
        look::apply(&ctx);
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| page.show(ui));
        });
        assert_eq!(page.part, Part::Cpu, "an unplugged disk is not kept selected");
    }

    #[test]
    fn small_gpu_graph_follows_the_memory_not_only_the_activity() {
        let card = |dedicated, dedicated_total| Snapshot {
            gpu: Some(Gpu { pct: 1.0, dedicated, dedicated_total, ..Default::default() }),
            ..Default::default()
        };
        assert_eq!(gpu_memory_pct(&card(12 << 30, 16 << 30)), Some(75.0), "nearly idle, but the memory is in use");
        assert_eq!(gpu_memory_pct(&card(4 << 30, 16 << 30)), Some(25.0));
        assert_eq!(gpu_memory_pct(&card(4 << 30, 0)), None, "size of the card unknown");
        assert_eq!(gpu_memory_pct(&Snapshot::default()), None);
    }

    #[test]
    fn figures_read_naturally() {
        assert_eq!(bits(3_000.0), "24 Kbps");
        assert_eq!(bits(125_000_000.0), "1.0 Gbps");
        assert_eq!(speed(5.0 * 1024.0 * 1024.0), "5.0 MB/s");
        assert_eq!(uptime(260_868), "3:00:27:48");
        assert_eq!(capacity(2_000_398_934_016), "1.8 TB");
        assert_eq!((cache(0), cache(33 << 20)), (String::new(), "33.0 MB".into()));
    }
}
