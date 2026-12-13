//! The Performance tab of the Task Manager window: a list of parts on the left, live graphs of the
//! chosen one on the right, like Windows' own.

use crate::core::perf::{self, Disk, ENGINES, Gpu, Net, SECONDS, Snapshot, gib, mib, nice_top};
use crate::ui::theme::{
    BORDER_SUBTLE, CARD_BG, CARD_BG_ALT, NEON_AMBER, NEON_BLUE, NEON_CYAN, NEON_GREEN, NEON_PINK, NEON_PURPLE,
    TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Rect, RichText, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};

const LIST_WIDTH: f32 = 236.0;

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
    /// Oldest first; at most one minute.
    history: VecDeque<Snapshot>,
    rx: Option<Receiver<Snapshot>>,
    paused: Arc<AtomicBool>,
    part: Part,
}

/// One line in a chart: how to read its value from a measurement.
type Series<'a> = (&'a dyn Fn(&Snapshot) -> Option<f64>, Color32);

fn disk(s: &Snapshot, number: u32) -> Option<&Disk> {
    s.disks.iter().find(|d| d.number == number)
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

fn degrees(temp: Option<f32>) -> String {
    temp.map_or("–".into(), |t| format!("{t:.0} °C"))
}

fn uptime(secs: u64) -> String {
    format!("{}:{:02}:{:02}:{:02}", secs / 86400, secs / 3600 % 24, secs / 60 % 60, secs % 60)
}

fn disk_title(d: &Disk) -> String {
    if d.letters.is_empty() { format!("Disk {}", d.number) } else { format!("Disk {} ({})", d.number, d.letters) }
}

/// Grid, filled area and line for each series; the newest value is at the right edge.
fn paint_chart(p: &Painter, rect: Rect, history: &VecDeque<Snapshot>, series: &[Series], top: f64, grid: bool) {
    let edge = series.first().map_or(BORDER_SUBTLE, |s| s.1);
    p.rect_filled(rect, CornerRadius::ZERO, CARD_BG);
    if grid {
        let line = Stroke::new(1.0_f32, BORDER_SUBTLE.gamma_multiply(0.6));
        for i in 1..10 {
            let y = rect.top() + rect.height() * i as f32 / 10.0;
            p.hline(rect.x_range(), y, line);
        }
        for i in 1..6 {
            let x = rect.left() + rect.width() * i as f32 / 6.0;
            p.vline(x, rect.y_range(), line);
        }
    }
    let step = rect.width() / (SECONDS - 1) as f32;
    let first = SECONDS.saturating_sub(history.len());
    for (read, color) in series {
        let points: Vec<_> = history
            .iter()
            .enumerate()
            .filter_map(|(i, s)| {
                let share = (read(s)? / top.max(1e-9)).clamp(0.0, 1.0) as f32;
                Some(pos2(rect.left() + step * (first + i) as f32, rect.bottom() - share * rect.height()))
            })
            .collect();
        let mut area = egui::Mesh::default();
        let fill = color.gamma_multiply(0.22);
        for (i, at) in points.iter().enumerate() {
            area.colored_vertex(*at, fill);
            area.colored_vertex(pos2(at.x, rect.bottom()), fill);
            if i > 0 {
                let n = i as u32 * 2;
                area.add_triangle(n - 2, n - 1, n);
                area.add_triangle(n - 1, n, n + 1);
            }
        }
        p.add(Shape::mesh(area));
        p.add(Shape::line(points, Stroke::new(1.3_f32, *color)));
    }
    p.rect_stroke(rect, CornerRadius::ZERO, Stroke::new(1.0_f32, edge.gamma_multiply(0.7)), StrokeKind::Inside);
}

/// A chart with a title on the left and its maximum on the right.
fn chart(ui: &mut Ui, size: egui::Vec2, title: &str, right: &str, history: &VecDeque<Snapshot>, series: &[Series], top: f64) {
    ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
        let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
        let font = FontId::proportional(12.0);
        ui.painter().text(rect.left_top(), Align2::LEFT_TOP, title, font.clone(), TEXT_SECONDARY);
        ui.painter().text(rect.right_top(), Align2::RIGHT_TOP, right, font, TEXT_SECONDARY);
        let area = Rect::from_min_max(pos2(rect.left(), rect.top() + 18.0), rect.max);
        paint_chart(&ui.painter().with_clip_rect(area), area, history, series, top, true);
    });
}

/// Big figures on the left, small facts on the right.
fn figures(ui: &mut Ui, big: &[(&str, String)], facts: &[(&str, String)]) {
    ui.add_space(8.0);
    ui.horizontal_top(|ui| {
        egui::Grid::new("perf_big").num_columns(3).spacing([26.0, 12.0]).show(ui, |ui| {
            for row in big.chunks(3) {
                for (label, value) in row {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 1.0;
                        ui.label(RichText::new(*label).size(12.0).color(TEXT_SECONDARY));
                        ui.label(RichText::new(value).size(20.0).color(TEXT_PRIMARY));
                    });
                }
                ui.end_row();
            }
        });
        ui.add_space(24.0);
        egui::Grid::new("perf_facts").num_columns(2).spacing([16.0, 5.0]).show(ui, |ui| {
            for (label, value) in facts.iter().filter(|(_, v)| !v.is_empty()) {
                ui.label(RichText::new(*label).size(12.5).color(TEXT_SECONDARY));
                ui.label(RichText::new(value).size(12.5).color(TEXT_PRIMARY));
                ui.end_row();
            }
        });
    });
}

fn title(ui: &mut Ui, left: &str, right: &str) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let left = ui.painter().text(rect.left_center(), Align2::LEFT_CENTER, left, FontId::proportional(26.0), TEXT_PRIMARY);
    let room = Rect::from_min_max(pos2(left.right() + 16.0, rect.top()), rect.max);
    ui.painter().with_clip_rect(room).text(
        rect.right_center(),
        Align2::RIGHT_CENTER,
        right,
        FontId::proportional(14.5),
        TEXT_PRIMARY,
    );
}

impl PerfPage {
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
            if self.history.len() >= SECONDS {
                self.history.pop_front();
            }
            self.history.push_back(s);
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        let Some(now) = self.history.back().cloned() else {
            ui.add_space(20.0);
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Measuring...").color(TEXT_SECONDARY));
            });
            return;
        };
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
            .frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 14, right: 0, top: 4, bottom: 8 }))
            .show_inside(ui, |ui| {
                egui::ScrollArea::vertical().id_salt("perf_detail").auto_shrink([false, false]).show(ui, |ui| match self.part {
                    Part::Cpu => self.cpu(ui, &now),
                    Part::Memory => self.memory(ui, &now),
                    Part::Disk(n) => {
                        if let Some(d) = disk(&now, n) {
                            self.disk(ui, d);
                        }
                    }
                    Part::Net(n) => {
                        if let Some(n) = net(&now, n) {
                            self.net(ui, n);
                        }
                    }
                    Part::Gpu => {
                        if let Some(g) = &now.gpu {
                            self.gpu(ui, g, &now.details.gpu_driver);
                        }
                    }
                });
            });
    }

    fn list(&mut self, ui: &mut Ui, now: &Snapshot) {
        ui.spacing_mut().item_spacing.y = 3.0;
        let mem = &now.memory;
        let mem_pct = mem.used as f64 * 100.0 / mem.total.max(1) as f64;
        let warm = |t: Option<f32>| t.map_or(String::new(), |t| format!("  ({t:.0} °C)"));
        let speed_now = now.cpu.ghz.map_or(String::new(), |g| format!("  {g:.2} GHz"));
        let cpu = [format!("{:.0}%{speed_now}{}", now.cpu.pct, warm(now.cpu.temp)), String::new()];
        self.entry(ui, Part::Cpu, "CPU", cpu, &[(&|s| Some(s.cpu.pct as f64), NEON_CYAN)], 100.0);
        let total = mem.total as f64 / (1u64 << 30) as f64;
        let used = mem.used as f64 / (1u64 << 30) as f64;
        let lines = [format!("{used:.1}/{total:.1} GB ({mem_pct:.0}%)"), String::new()];
        self.entry(ui, Part::Memory, "Memory", lines, &[(&|s| Some(s.memory.used as f64), NEON_BLUE)], mem.total as f64);
        for d in &now.disks {
            let n = d.number;
            let lines = [d.info.kind.to_string(), format!("{:.0}%{}", d.active_pct, warm(d.temp))];
            let read = move |s: &Snapshot| disk(s, n).map(|d| d.active_pct as f64);
            self.entry(ui, Part::Disk(n), &disk_title(d), lines, &[(&read, NEON_GREEN)], 100.0);
        }
        for n in &now.nets {
            let i = n.index;
            let lines = [
                if n.wireless { "Wi-Fi" } else { "Ethernet" }.to_string(),
                format!("S: {}  R: {}", bits(n.sent), bits(n.received)),
            ];
            let received = move |s: &Snapshot| net(s, i).map(|n| n.received);
            let sent = move |s: &Snapshot| net(s, i).map(|n| n.sent);
            let top = self.top(&[&received, &sent], 12_500.0);
            self.entry(ui, Part::Net(i), &n.name, lines, &[(&received, NEON_PINK), (&sent, NEON_AMBER)], top);
        }
        if let Some(g) = &now.gpu {
            let lines = [g.name.clone(), format!("{:.0}%{}", g.pct, warm(g.temp))];
            let read = |s: &Snapshot| s.gpu.as_ref().map(|g| g.pct as f64);
            self.entry(ui, Part::Gpu, "GPU", lines, &[(&read, NEON_PURPLE)], 100.0);
        }
    }

    /// Highest recent value of these series, rounded up to a readable number.
    fn top(&self, reads: &[&dyn Fn(&Snapshot) -> Option<f64>], least: f64) -> f64 {
        let max = self.history.iter().flat_map(|s| reads.iter().filter_map(move |r| r(s))).fold(0.0, f64::max);
        nice_top(max, least)
    }

    fn entry(&mut self, ui: &mut Ui, part: Part, name: &str, lines: [String; 2], series: &[Series], top: f64) {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width() - 4.0, 62.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() {
            self.part = part;
        }
        if !ui.is_rect_visible(rect) {
            return;
        }
        let p = ui.painter().with_clip_rect(rect);
        if self.part == part || resp.hovered() {
            let fill = if self.part == part { CARD_BG_ALT } else { CARD_BG };
            p.rect_filled(rect, CornerRadius::same(4), fill);
        }
        let mini = Rect::from_min_size(rect.min + vec2(8.0, 8.0), vec2(64.0, 46.0));
        paint_chart(&p, mini, &self.history, series, top, false);
        let x = mini.right() + 10.0;
        p.text(pos2(x, rect.top() + 15.0), Align2::LEFT_CENTER, name, FontId::proportional(14.5), TEXT_PRIMARY);
        for (line, y) in lines.iter().zip([33.0, 48.0]) {
            p.text(pos2(x, rect.top() + y), Align2::LEFT_CENTER, line, FontId::proportional(11.5), TEXT_SECONDARY);
        }
    }

    /// Room for graphs: what the window leaves after the title and the figures below.
    fn graph_height(ui: &Ui, below: f32) -> f32 {
        (ui.clip_rect().height() - 38.0 - below).clamp(170.0, 620.0)
    }

    fn cpu(&self, ui: &mut Ui, now: &Snapshot) {
        let (c, d) = (&now.cpu, &now.details);
        title(ui, "CPU", &d.cpu_name);
        let size = vec2(ui.available_width(), Self::graph_height(ui, 190.0));
        chart(ui, size, "% Utilization, last 60 seconds", "100%", &self.history, &[(&|s| Some(s.cpu.pct as f64), NEON_CYAN)], 100.0);
        figures(
            ui,
            &[
                ("Utilization", format!("{:.0}%", c.pct)),
                ("Speed", c.ghz.map_or("–".into(), |g| format!("{g:.2} GHz"))),
                ("Temperature", degrees(c.temp)),
                ("Processes", c.processes.to_string()),
                ("Threads", c.threads.to_string()),
                ("Handles", c.handles.to_string()),
            ],
            &[("Logical processors:", d.cpu_threads.to_string()), ("Up time:", uptime(c.uptime_secs))],
        );
    }

    fn memory(&self, ui: &mut Ui, now: &Snapshot) {
        let (m, d) = (&now.memory, &now.details);
        title(ui, "Memory", &format!("{} {}", gib(m.total), d.ram_kind));
        let size = vec2(ui.available_width(), Self::graph_height(ui, 190.0));
        let series: [Series; 1] = [(&|s| Some(s.memory.used as f64), NEON_BLUE)];
        chart(ui, size, "Memory in use, last 60 seconds", &gib(m.total), &self.history, &series, m.total as f64);
        let sticks = if d.ram_sticks > 0 { d.ram_sticks.to_string() } else { String::new() };
        figures(
            ui,
            &[
                ("In use", gib(m.used)),
                ("Available", gib(m.total.saturating_sub(m.used))),
                ("Cached", gib(m.cached)),
                ("Committed", format!("{} / {}", gib(m.committed), gib(m.commit_limit))),
            ],
            &[
                ("Speed:", if d.ram_speed > 0 { format!("{} MT/s", d.ram_speed) } else { String::new() }),
                ("Sticks:", sticks),
                ("Paged pool:", mib(m.paged_pool)),
                ("Non-paged pool:", mib(m.nonpaged_pool)),
            ],
        );
    }

    fn disk(&self, ui: &mut Ui, d: &Disk) {
        title(ui, &disk_title(d), &d.info.model);
        let height = Self::graph_height(ui, 190.0);
        let n = d.number;
        let active = move |s: &Snapshot| disk(s, n).map(|d| d.active_pct as f64);
        let read = move |s: &Snapshot| disk(s, n).map(|d| d.read);
        let write = move |s: &Snapshot| disk(s, n).map(|d| d.write);
        let width = ui.available_width();
        chart(ui, vec2(width, height * 0.6), "Active time, last 60 seconds", "100%", &self.history, &[(&active, NEON_GREEN)], 100.0);
        let top = self.top(&[&read, &write], 102_400.0);
        let series: [Series; 2] = [(&read, NEON_GREEN), (&write, NEON_AMBER)];
        chart(ui, vec2(width, height * 0.4 - 8.0), "Speed: read (green), write (orange)", &speed(top), &self.history, &series, top);
        let size = if d.info.bytes == 0 { "Empty".into() } else { gib(d.info.bytes) };
        figures(
            ui,
            &[
                ("Active time", format!("{:.0}%", d.active_pct)),
                ("Response time", format!("{:.1} ms", d.response_ms)),
                ("Temperature", degrees(d.temp)),
                ("Read speed", speed(d.read)),
                ("Write speed", speed(d.write)),
            ],
            &[("Capacity:", size), ("Type:", d.info.kind.into())],
        );
    }

    fn net(&self, ui: &mut Ui, n: &Net) {
        title(ui, &n.name, &n.adapter);
        let i = n.index;
        let received = move |s: &Snapshot| net(s, i).map(|n| n.received);
        let sent = move |s: &Snapshot| net(s, i).map(|n| n.sent);
        let top = self.top(&[&received, &sent], 12_500.0);
        let size = vec2(ui.available_width(), Self::graph_height(ui, 140.0));
        let series: [Series; 2] = [(&received, NEON_PINK), (&sent, NEON_AMBER)];
        chart(ui, size, "Receive (pink), send (orange), last 60 seconds", &bits(top), &self.history, &series, top);
        figures(
            ui,
            &[("Send", bits(n.sent)), ("Receive", bits(n.received))],
            &[
                ("Connection type:", if n.wireless { "Wi-Fi" } else { "Ethernet" }.into()),
                ("IPv4 address:", n.ipv4.clone()),
                ("Link speed:", bits(n.link_bits as f64 / 8.0)),
            ],
        );
    }

    fn gpu(&self, ui: &mut Ui, g: &Gpu, driver: &str) {
        title(ui, "GPU", &g.name);
        let width = ui.available_width();
        let height = Self::graph_height(ui, 190.0);
        let half = vec2((width - 10.0) / 2.0, height * 0.31);
        for row in [[0, 1], [2, 3]] {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for i in row {
                    let read = move |s: &Snapshot| s.gpu.as_ref().map(|g| g.engines[i] as f64);
                    let now = format!("{:.0}%", g.engines[i]);
                    chart(ui, half, ENGINES[i], &now, &self.history, &[(&read, NEON_PURPLE)], 100.0);
                }
            });
        }
        let total = if g.dedicated_total > 0 { g.dedicated_total } else { nice_top(g.dedicated as f64, 1e9) as u64 };
        let low = vec2(width, (height * 0.19 - 12.0).max(44.0));
        let dedicated = |s: &Snapshot| s.gpu.as_ref().map(|g| g.dedicated as f64);
        chart(ui, low, "Dedicated GPU memory", &gib(total), &self.history, &[(&dedicated, NEON_PURPLE)], total as f64);
        let shared = |s: &Snapshot| s.gpu.as_ref().map(|g| g.shared as f64);
        chart(ui, low, "Shared GPU memory", &gib(g.shared_total), &self.history, &[(&shared, NEON_PURPLE)], g.shared_total as f64);
        figures(
            ui,
            &[
                ("Utilization", format!("{:.0}%", g.pct)),
                ("Dedicated memory", format!("{} / {}", gib(g.dedicated), gib(total))),
                ("Temperature", degrees(g.temp)),
                ("Power", g.power_w.map_or("–".into(), |w| format!("{w:.0} W"))),
                ("Shared memory", format!("{} / {}", gib(g.shared), gib(g.shared_total))),
            ],
            &[("Driver:", driver.to_string())],
        );
    }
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

    #[test]
    fn every_part_draws_at_small_and_large_sizes() {
        let mut page = sample_page();
        for size in [vec2(700.0, 380.0), vec2(1800.0, 1000.0)] {
            for part in [Part::Cpu, Part::Memory, Part::Disk(0), Part::Net(7), Part::Gpu, Part::Disk(9)] {
                page.part = part;
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)), ..Default::default() };
                let _ = egui::Context::default().run(input, |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| page.show(ui));
                });
            }
        }
        assert_eq!(page.part, Part::Cpu, "an unplugged disk is not kept selected");
    }

    #[test]
    fn figures_read_naturally() {
        assert_eq!(bits(3_000.0), "24 Kbps");
        assert_eq!(bits(125_000_000.0), "1.0 Gbps");
        assert_eq!(speed(5.0 * 1024.0 * 1024.0), "5.0 MB/s");
        assert_eq!(uptime(260_868), "3:00:27:48");
    }
}
