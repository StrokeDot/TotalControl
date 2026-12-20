//! The list of apps: one row per app, click to see its processes, close it with a confirmation.
//! Shown on the Apps page and in the Task Manager window.

use crate::core::apps::{self, AppGroup, AppSampler, CloseOutcome, PieceKind, ProcInfo};
use crate::core::usage::{PcTotals, busiest_engine};
use crate::ui::TotalControlApp;
use crate::ui::look::{Look, dialog, dialog_buttons, fit_text};
use crate::ui::theme::{self, NEON_RED, TEXT_SECONDARY};
use egui::{Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, Ui, pos2, vec2};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

const REFRESH: Duration = Duration::from_millis(1500);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum SortBy {
    Name,
    Cpu,
    #[default]
    Memory,
    Disk,
    Network,
    Graphics,
}

/// The measured columns, left to right.
const COLUMNS: [(SortBy, &str); 5] = [
    (SortBy::Cpu, "CPU"),
    (SortBy::Memory, "Memory"),
    (SortBy::Disk, "Disk"),
    (SortBy::Network, "Network"),
    (SortBy::Graphics, "GPU"),
];

struct Confirm {
    key: String,
    name: String,
    force: bool,
    background_only: bool,
    /// Set when only this piece of the app is to be ended.
    piece: Option<Piece>,
}

#[derive(Clone)]
struct Piece {
    pid: u32,
    created: u64,
    kind: PieceKind,
    /// What the list calls it.
    label: String,
    /// How many other pieces it started.
    started: usize,
    only_one: bool,
}

impl Piece {
    fn new(p: &ProcInfo, g: &AppGroup) -> Self {
        Self {
            pid: p.pid,
            created: p.created,
            kind: p.kind,
            label: p.kind.label().unwrap_or(&p.exe).to_string(),
            started: g.procs.iter().filter(|q| q.parent == p.pid && q.pid != p.pid).count(),
            only_one: g.procs.len() == 1,
        }
    }

    /// What ending it does, in plain words.
    fn warning(&self, app: &str) -> String {
        match self.kind {
            PieceKind::Main => format!(
                "This part runs all the others, so ALL of {app} closes at once and anything you have not saved in it is lost. To close {app} normally, use Close app instead."
            ),
            PieceKind::WebMain => format!("Everything {app} shows as a web page stops. {app} may need to be restarted."),
            PieceKind::Page => format!(
                "Only this tab or page should crash; reload it to bring it back. Text you typed in it and did not send is lost. Tabs of the same website can share one piece. The rest of {app} stays open."
            ),
            PieceKind::Extension => "This extension stops until you turn it on again or restart the browser.".into(),
            PieceKind::Graphics => format!("The picture may flicker. {app} normally starts this part again by itself."),
            PieceKind::Helper(_) => format!("{app} normally starts this part again by itself. Sound, video or downloads may be interrupted."),
            PieceKind::Plain if self.only_one => format!("This is all of {app}. It ends at once and anything not saved is lost."),
            PieceKind::Plain if self.started > 0 => format!(
                "It ends at once and anything not saved in it is lost. It started {} other piece{}, which may stop too.",
                self.started,
                if self.started == 1 { "" } else { "s" }
            ),
            PieceKind::Plain => format!("It ends at once and anything not saved in it is lost. {app} may stop working properly."),
        }
    }
}

/// A close that is under way.
struct Closing {
    id: String,
    key: String,
    name: String,
    piece: Option<Piece>,
    rx: Receiver<CloseOutcome>,
}

fn piece_id(key: &str, pid: u32) -> String {
    format!("{key}|{pid}")
}

/// State of the list. Measuring only happens while it is being drawn.
#[derive(Default)]
pub struct AppsPage {
    net_session: &'static str,
    pub look: Look,
    groups: Vec<AppGroup>,
    totals: PcTotals,
    search: String,
    sampler: Option<AppSampler>,
    samples: u32,
    sample_rx: Option<Receiver<(AppSampler, Vec<AppGroup>, PcTotals)>>,
    last_sample: Option<Instant>,
    sort: SortBy,
    expanded: HashSet<String>,
    show_background: bool,
    confirm: Option<Confirm>,
    closing: HashSet<String>,
    /// Apps that ignored a normal close; these get the "Force close" button.
    stubborn: HashSet<String>,
    close_rx: Vec<Closing>,
    /// Apps whose whole list of pieces is shown, not only the biggest.
    show_all: HashSet<String>,
    textures: HashMap<String, egui::TextureHandle>,
}

impl AppsPage {
    /// `net_session`: name of the network feed this list uses (`core::task_manager::NET_*`).
    pub fn new(net_session: &'static str) -> Self {
        Self { net_session, ..Default::default() }
    }

    /// Collects finished background work and starts the next measurement when it is due.
    pub fn refresh(&mut self, ctx: &egui::Context) -> Option<String> {
        let mut message = None;
        match self.sample_rx.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok((sampler, groups, totals))) => {
                self.sampler = Some(sampler);
                self.totals = totals;
                self.groups = groups;
                self.samples += 1;
                self.sample_rx = None;
                let live: HashSet<&String> = self.groups.iter().map(|g| &g.key).collect();
                self.expanded.retain(|k| live.contains(k));
                self.stubborn.retain(|k| live.contains(k));
                self.show_all.retain(|k| live.contains(k));
                self.textures.retain(|k, _| live.contains(k));
            }
            Some(Err(TryRecvError::Disconnected)) => self.sample_rx = None,
            _ => {}
        }

        let mut finished = Vec::new();
        let mut waiting = Vec::new();
        for c in std::mem::take(&mut self.close_rx) {
            match c.rx.try_recv() {
                Err(TryRecvError::Empty) => waiting.push(c),
                res => finished.push((c, res.unwrap_or(CloseOutcome::StillRunning(0)))),
            }
        }
        self.close_rx = waiting;
        for (Closing { id, key, name, piece, .. }, outcome) in finished {
            self.closing.remove(&id);
            message = Some(match (outcome, piece) {
                (CloseOutcome::Closed, Some(p)) => {
                    if let Some(g) = self.groups.iter_mut().find(|g| g.key == key) {
                        g.procs.retain(|q| q.pid != p.pid);
                    }
                    format!("{} of {name} was ended.", p.label)
                }
                (CloseOutcome::StillRunning(_), Some(p)) => format!("Windows did not let {} of {name} be ended.", p.label),
                (CloseOutcome::Closed, None) => {
                    self.stubborn.remove(&key);
                    self.groups.retain(|g| g.key != key);
                    format!("{name} is closed.")
                }
                (CloseOutcome::StillRunning(_), None) => {
                    self.stubborn.insert(key);
                    format!("{name} is still running. A window may be asking you to save, or Windows refused to close it. You can use Force close.")
                }
                (CloseOutcome::Refused, _) => format!("{name} is protected and was not closed."),
            });
        }

        // The second sample comes sooner because most figures need two measurements
        let wait = if self.samples < 2 { Duration::from_millis(700) } else { REFRESH };
        let due = self.last_sample.is_none_or(|t| t.elapsed() >= wait);
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if due && !minimized && self.sample_rx.is_none() {
            self.last_sample = Some(Instant::now());
            let sampler = self.sampler.take();
            let session = self.net_session;
            let (tx, rx) = mpsc::channel();
            self.sample_rx = Some(rx);
            let ctx = ctx.clone();
            thread::spawn(move || {
                let mut sampler = sampler.unwrap_or_else(|| AppSampler::new(Some(session)));
                let (groups, totals) = sampler.sample();
                let _ = tx.send((sampler, groups, totals));
                ctx.request_repaint();
            });
        }
        if !minimized {
            ctx.request_repaint_after(wait);
        }
        message
    }

    fn start_close(&mut self, ctx: &egui::Context, c: Confirm) {
        let id = c.piece.as_ref().map_or_else(|| c.key.clone(), |p| piece_id(&c.key, p.pid));
        if !self.closing.insert(id.clone()) {
            return;
        }
        let what = c.piece.as_ref().map_or(String::new(), |p| format!(", only {}", p.label));
        crate::core::logger::info("apps", format!("Closing {}{what} (force={})", c.key, c.force));
        let (tx, rx) = mpsc::channel();
        let (key, force, piece) = (c.key.clone(), c.force, c.piece.clone());
        self.close_rx.push(Closing { id, key: c.key, name: c.name, piece: c.piece, rx });
        let ctx = ctx.clone();
        thread::spawn(move || {
            let outcome = match piece {
                Some(p) => apps::end_piece(&key, p.pid, p.created),
                None if force => apps::force_close_app(&key),
                None => apps::close_app(&key),
            };
            let _ = tx.send(outcome);
            ctx.request_repaint();
        });
    }
}

fn format_memory(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1024.0 { format!("{:.1} GB", mb / 1024.0) } else { format!("{mb:.0} MB") }
}

fn format_percent(pct: f32) -> String {
    if pct < 0.05 { "0%".into() } else { format!("{pct:.1}%") }
}

fn format_disk(rate: Option<f64>) -> String {
    match rate.map(|r| r / (1024.0 * 1024.0)) {
        None => "–".into(),
        Some(mb) if mb < 0.05 => "0 MB/s".into(),
        Some(mb) => format!("{mb:.1} MB/s"),
    }
}

/// Network speed in megabits, the unit Task Manager and internet providers use.
fn format_network(rate: Option<f64>) -> String {
    match rate.map(|r| r * 8.0 / 1e6) {
        None => "–".into(),
        Some(mbit) if mbit < 0.05 => "0 Mbps".into(),
        Some(mbit) if mbit < 100.0 => format!("{mbit:.1} Mbps"),
        Some(mbit) => format!("{mbit:.0} Mbps"),
    }
}

/// What one row shows in the measured columns.
struct Figures {
    cpu: f32,
    mem: u64,
    disk: Option<f64>,
    net: Option<f64>,
    gpu: f32,
}

impl Figures {
    fn app(g: &AppGroup) -> Self {
        Self { cpu: g.cpu_pct, mem: g.mem_bytes, disk: g.disk_rate, net: g.net_rate, gpu: g.gpu_pct }
    }

    fn process(p: &ProcInfo) -> Self {
        Self { cpu: p.cpu_pct, mem: p.mem_bytes, disk: p.disk_rate, net: p.net_rate, gpu: busiest_engine(p.gpu.iter()) }
    }

    fn together(groups: &[&AppGroup]) -> Self {
        // "Not available" stays so only when no app has the figure
        let add = |of: fn(&AppGroup) -> Option<f64>| groups.iter().filter_map(|g| of(g)).reduce(|a, b| a + b);
        Self {
            cpu: groups.iter().map(|g| g.cpu_pct).sum(),
            mem: groups.iter().map(|g| g.mem_bytes).sum(),
            disk: add(|g| g.disk_rate),
            net: add(|g| g.net_rate),
            gpu: groups.iter().map(|g| g.gpu_pct).sum::<f32>().min(100.0),
        }
    }

    /// Text and how heavy the use is (0 to 1), in the order of `COLUMNS`.
    fn cells(&self, mem_total: u64, ready: bool) -> [(String, f32); 5] {
        let wait = |text: String| if ready { text } else { "...".into() };
        [
            (wait(format_percent(self.cpu)), self.cpu / 60.0),
            (format_memory(self.mem), self.mem as f32 / mem_total.max(1) as f32 * 2.0),
            (wait(format_disk(self.disk)), self.disk.unwrap_or(0.0) as f32 / 100e6),
            (wait(format_network(self.net)), self.net.unwrap_or(0.0) as f32 / 12e6),
            (wait(format_percent(self.gpu)), self.gpu / 60.0),
        ]
    }
}

fn sort_groups(groups: &mut [&AppGroup], by: SortBy) {
    let value = |g: &AppGroup| match by {
        SortBy::Cpu => g.cpu_pct as f64,
        SortBy::Disk => g.disk_rate.unwrap_or(0.0),
        SortBy::Network => g.net_rate.unwrap_or(0.0),
        SortBy::Graphics => g.gpu_pct as f64,
        SortBy::Memory | SortBy::Name => 0.0,
    };
    match by {
        SortBy::Name => groups.sort_by_key(|g| g.name.to_lowercase()),
        _ => groups.sort_by(|a, b| value(b).total_cmp(&value(a)).then(b.mem_bytes.cmp(&a.mem_bytes))),
    }
}

/// Finds an app by its name or by any program inside it.
fn matches_search(g: &AppGroup, search: &str) -> bool {
    let wanted = search.trim().to_lowercase();
    wanted.is_empty()
        || g.name.to_lowercase().contains(&wanted)
        || g.procs.iter().any(|p| p.exe.to_lowercase().contains(&wanted))
}

/// Where everything sits in a row; the heading uses the same places.
struct Columns {
    name_right: f32,
    cells: [Rect; 5],
    button: Rect,
}

fn columns(row: Rect) -> Columns {
    let button = Rect::from_min_max(pos2(row.right() - 104.0, row.top()), row.max);
    let width = ((row.width() - 104.0 - 264.0) / 5.0).clamp(74.0, 104.0);
    let first = (button.left() - width * 5.0).round();
    let cells = std::array::from_fn(|i| {
        let left = first + width * i as f32;
        Rect::from_min_max(pos2(left, row.top()), pos2(left + width, row.bottom()))
    });
    Columns { name_right: first - 12.0, cells, button }
}

/// A thin arrow, like Windows draws them: down when open, right when closed.
fn chevron(p: &Painter, c: Pos2, open: bool, color: Color32) {
    let points = if open { [(-4.0, -2.0), (0.0, 2.0), (4.0, -2.0)] } else { [(-2.0, -4.0), (2.0, 0.0), (-2.0, 4.0)] };
    p.add(Shape::line(points.map(|(x, y)| c + vec2(x, y)).to_vec(), Stroke::new(1.3_f32, color)));
}

enum RowAction {
    Toggle,
    ShowAll,
    AskEnd(Piece),
    AskClose { force: bool, background_only: bool },
}

pub fn render_apps_page(app: &mut TotalControlApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    if let Some(msg) = app.apps.refresh(&ctx) {
        app.notify(msg);
    }
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new("Apps").size(22.0).strong());
            ui.label(
                RichText::new("Everything an app runs, added up in one row. Click a row to see what is inside.")
                    .size(12.5)
                    .color(TEXT_SECONDARY),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Open in its own window").clicked() {
                crate::core::task_manager::open();
            }
            app.apps.search_box(ui);
        });
    });
    ui.add_space(8.0);
    let width = ui.available_width();
    app.apps.heading(ui, width);
    app.apps.rows(ui);
    app.apps.dialogs(&ctx);
}

impl AppsPage {
    pub fn search_box(&mut self, ui: &mut Ui) {
        ui.add(
            egui::TextEdit::singleline(&mut self.search)
                .hint_text(RichText::new("Search").color(self.look.text_faint))
                .vertical_align(egui::Align::Center)
                .margin(egui::Margin::symmetric(10, 6))
                .desired_width(200.0),
        );
    }

    /// Totals for the whole PC; a click sorts by that column.
    pub fn heading(&mut self, ui: &mut Ui, width: f32) {
        let look = self.look;
        let (rect, _) = ui.allocate_exact_size(vec2(width, 54.0), Sense::hover());
        let cols = columns(rect);
        let t = &self.totals;
        let ready = self.samples >= 2;
        let percent = |p: Option<f32>| if !ready { "...".into() } else { p.map_or("–".into(), |p| format!("{p:.0}%")) };
        let mem = if t.mem_total == 0 { "...".into() } else { format!("{:.0}%", t.mem_used as f64 * 100.0 / t.mem_total as f64) };
        let net = if ready { format_network(t.net_rate) } else { "...".into() };
        let mem_label = if t.mem_total == 0 { "Memory".into() } else { format!("RAM {mem}") };
        let mem = if t.mem_total == 0 { mem } else { format_memory(t.mem_used) };
        let values = [percent(Some(t.cpu_pct)), mem, percent(t.disk_pct), net, percent(t.gpu_pct)];
        let p = ui.painter().clone();
        let mut clicked = None;

        let name = Rect::from_min_max(rect.min, pos2(cols.name_right, rect.bottom()));
        let resp = ui.interact(name, ui.id().with("tc_sort_name"), Sense::click());
        if resp.clicked() {
            clicked = Some(SortBy::Name);
        }
        let bright = resp.hovered() || self.sort == SortBy::Name;
        let col = if bright { look.text } else { look.text_soft };
        let label = p.text(pos2(name.left() + 12.0, rect.bottom() - 15.0), Align2::LEFT_CENTER, "Name", FontId::proportional(12.5), col);
        if self.sort == SortBy::Name {
            chevron(&p, pos2(label.right() + 12.0, label.center().y), true, look.accent);
        }

        for (((by, label), cell), value) in COLUMNS.iter().zip(cols.cells).zip(values) {
            let resp = ui.interact(cell, ui.id().with(("tc_sort", label)), Sense::click());
            if resp.clicked() {
                clicked = Some(*by);
            }
            let chosen = self.sort == *by;
            if resp.hovered() {
                p.rect_filled(cell, CornerRadius::ZERO, look.row_hover);
            }
            p.vline(cell.left(), cell.y_range(), Stroke::new(1.0_f32, look.line));
            if chosen {
                chevron(&p, pos2(cell.left() + 14.0, cell.top() + 19.0), true, look.accent);
            }
            let x = cell.right() - 10.0;
            let size = if matches!(by, SortBy::Network | SortBy::Memory) { 14.0 } else { 18.0 };
            p.text(pos2(x, cell.top() + 19.0), Align2::RIGHT_CENTER, value, FontId::proportional(size), look.text);
            let col = if chosen { look.text } else { look.text_soft };
            let label = if *by == SortBy::Memory { &mem_label } else { *label };
            p.text(pos2(x, rect.bottom() - 15.0), Align2::RIGHT_CENTER, label, FontId::proportional(12.5), col);
        }
        p.vline(cols.button.left(), rect.y_range(), Stroke::new(1.0_f32, look.line));
        p.hline(rect.x_range(), rect.bottom(), Stroke::new(1.0_f32, look.line));
        if let Some(by) = clicked {
            self.sort = by;
        }
    }

    pub fn rows(&mut self, ui: &mut Ui) {
        let look = self.look;
        if self.groups.is_empty() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| ui.label(RichText::new("Looking at your running apps...").color(look.text_soft)));
            return;
        }
        let page = self;
        let mut sections: [Vec<&AppGroup>; 3] = Default::default();
        for g in page.groups.iter().filter(|g| matches_search(g, &page.search)) {
            sections[section(g)].push(g);
        }
        let searching = !page.search.trim().is_empty();
        let ready = page.samples >= 2;
        let mem_total = page.totals.mem_total;
        let mut action: Option<(String, String, RowAction)> = None;
        let mut show_background = page.show_background;

        let mut draw = |ui: &mut Ui, g: &AppGroup| {
            let open = page.expanded.contains(&g.key);
            let tex = g.icon.as_ref().map(|icon| {
                page.textures
                    .entry(g.key.clone())
                    .or_insert_with(|| {
                        let img = egui::ColorImage::from_rgba_unmultiplied([icon.size, icon.size], &icon.rgba);
                        let smooth = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
                        ui.ctx().load_texture(format!("tc_app_{}", g.key), img, smooth)
                    })
                    .id()
            });
            let state = RowState {
                look,
                open,
                closing: page.closing.contains(&g.key),
                force: page.stubborn.contains(&g.key),
                ready,
                mem_total,
                icon: tex,
            };
            if let Some(a) = app_row(ui, g, &state) {
                action = Some((g.key.clone(), g.name.clone(), a));
            }
            if open {
                let all = page.show_all.contains(&g.key);
                if let Some(a) = process_list(ui, g, &state, all, &page.closing) {
                    action = Some((g.key.clone(), g.name.clone(), a));
                }
            }
        };

        // No gaps: the use columns run through from top to bottom
        ui.spacing_mut().item_spacing.y = 0.0;
        if sections.iter().all(Vec::is_empty) {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| ui.label(RichText::new("Nothing running matches your search.").color(look.text_soft)));
        }
        for (i, (groups, title)) in sections.iter_mut().zip(["Apps", "Background processes", "Services"]).enumerate() {
            if groups.is_empty() {
                continue;
            }
            sort_groups(groups, page.sort);
            let folds = i == 2;
            let shown = !folds || show_background || searching;
            if section_title(ui, look, title, groups, folds.then_some(shown), ready) {
                show_background = !show_background;
            }
            if shown {
                groups.iter().for_each(|g| draw(ui, g));
            }
        }
        if !searching {
            memory_outside_programs(ui, look, &page.totals, page.groups.iter().map(|g| g.mem_bytes).sum());
        }

        page.show_background = show_background;
        if let Some((key, name, a)) = action {
            match a {
                RowAction::Toggle => {
                    if !page.expanded.remove(&key) {
                        page.expanded.insert(key);
                    }
                }
                RowAction::ShowAll => {
                    page.show_all.insert(key);
                }
                RowAction::AskClose { force, background_only } => {
                    page.confirm = Some(Confirm { key, name, force, background_only, piece: None });
                }
                RowAction::AskEnd(p) => page.confirm = Some(Confirm { key, name, force: true, background_only: false, piece: Some(p) }),
            }
        }
    }

    pub fn dialogs(&mut self, ctx: &egui::Context) {
        confirm_dialog(self, ctx);
    }
}

/// 0: has a window. 1: runs without one. 2: runs as a Windows service.
fn section(g: &AppGroup) -> usize {
    if g.background {
        2
    } else if g.key != apps::WINDOWS_KEY && g.procs.iter().any(|p| p.has_window) {
        0
    } else {
        1
    }
}

/// "Apps (12)" and what they use together in every column. With `open`, the section folds; returns true when clicked.
fn section_title(ui: &mut Ui, look: Look, title: &str, groups: &[&AppGroup], open: Option<bool>, ready: bool) -> bool {
    let sense = if open.is_some() { Sense::click() } else { Sense::hover() };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), sense);
    let p = ui.painter();
    if open.is_some() && resp.hovered() {
        p.rect_filled(rect, CornerRadius::ZERO, look.row_hover);
    }
    let y = rect.center().y + 3.0;
    let title = p.text(pos2(rect.left() + 12.0, y), Align2::LEFT_CENTER, format!("{title} ({})", groups.len()), FontId::proportional(14.5), look.text);
    if let Some(open) = open {
        chevron(p, pos2(title.right() + 14.0, y), open, look.text_soft);
    }
    let cols = columns(rect);
    for ((text, _), cell) in Figures::together(groups).cells(1, ready).into_iter().zip(cols.cells) {
        p.text(pos2(cell.right() - 10.0, y), Align2::RIGHT_CENTER, text, FontId::proportional(14.5), look.accent);
    }
    resp.clicked()
}

/// The rest of the used memory, so the column adds up to the total in the heading.
fn memory_outside_programs(ui: &mut Ui, look: Look, t: &PcTotals, programs: u64) {
    let rest = t.mem_used.saturating_sub(programs);
    let windows = t.mem_windows.min(rest);
    let lines = [
        ("Apps, background processes and services", programs),
        ("Windows' core and drivers", windows),
        ("Shared memory and bookkeeping", rest - windows),
        ("Memory in use", t.mem_used),
    ];
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
    let title = pos2(rect.left() + 12.0, rect.center().y + 5.0);
    ui.painter().text(title, Align2::LEFT_CENTER, "Where the memory goes", FontId::proportional(14.5), look.text);
    for (i, (name, bytes)) in lines.into_iter().enumerate() {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
        let (p, cols, last) = (ui.painter(), columns(rect), i == lines.len() - 1);
        let cell = cols.cells[1];
        if last {
            p.hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, look.line));
        }
        let color = if last { look.text } else { look.text_soft };
        let (x, y) = (rect.left() + 58.0, rect.center().y);
        fit_text(p, pos2(x, y), Align2::LEFT_CENTER, name, FontId::proportional(13.0), color, cell.left() - x - 8.0);
        p.text(pos2(cell.right() - 10.0, y), Align2::RIGHT_CENTER, format_memory(bytes), FontId::proportional(13.0), color);
    }
    ui.add_space(10.0);
}

struct RowState {
    look: Look,
    open: bool,
    closing: bool,
    force: bool,
    ready: bool,
    mem_total: u64,
    icon: Option<egui::TextureId>,
}

/// A quiet button: only text until the pointer is on its row.
fn row_button(ui: &mut Ui, look: Look, rect: Rect, id: egui::Id, label: &str, color: Color32, row_hovered: bool) -> bool {
    let resp = ui.interact(rect, id, Sense::click());
    let p = ui.painter();
    if resp.hovered() || row_hovered {
        let fill = if resp.hovered() { look.accent.gamma_multiply(0.22) } else { look.line };
        let edge = if resp.hovered() { look.accent } else { look.text_faint.gamma_multiply(0.5) };
        p.rect(rect, CornerRadius::same(4), fill, Stroke::new(1.0_f32, edge), egui::StrokeKind::Inside);
    }
    p.text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), color);
    resp.clicked()
}

fn app_row(ui: &mut Ui, g: &AppGroup, st: &RowState) -> Option<RowAction> {
    let look = st.look;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::click());
    let mut action = resp.clicked().then_some(RowAction::Toggle);
    if !ui.is_rect_visible(rect) {
        return action;
    }
    let y = rect.center().y;
    let hovered = resp.contains_pointer();
    let p = ui.painter().clone();
    if hovered || st.open {
        p.rect_filled(rect, CornerRadius::ZERO, if hovered { look.row_hover } else { look.row_open });
    }
    if g.procs.len() > 1 || st.open {
        chevron(&p, pos2(rect.left() + 14.0, y), st.open, look.text_soft);
    }
    let icon = Rect::from_center_size(pos2(rect.left() + 38.0, y), vec2(20.0, 20.0));
    if let Some(id) = st.icon {
        p.image(id, icon, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        p.rect_filled(icon, CornerRadius::same(4), theme::NAV_ACTIVE_BG);
        let letter = g.name.chars().next().unwrap_or('?').to_uppercase().to_string();
        p.text(icon.center(), Align2::CENTER_CENTER, letter, FontId::proportional(12.0), look.text);
    }

    let cols = columns(rect);
    let x = rect.left() + 58.0;
    let room = cols.name_right - x;
    let note = if g.hung { "Not responding".to_string() } else if g.procs.len() > 1 { format!("({})", g.procs.len()) } else { String::new() };
    let note_font = FontId::proportional(if g.hung { 12.0 } else { 13.0 });
    let note_color = if g.hung { NEON_RED } else { look.text_faint };
    let note_width = if note.is_empty() { 0.0 } else { p.layout_no_wrap(note.clone(), note_font.clone(), note_color).size().x + 7.0 };
    let name = fit_text(&p, pos2(x, y), Align2::LEFT_CENTER, &g.name, FontId::proportional(13.0), look.text, room - note_width);
    p.text(pos2(name.right() + 7.0, y), Align2::LEFT_CENTER, note, note_font, note_color);
    paint_figures(&p, &cols, &Figures::app(g), st, 13.0);

    let button = Rect::from_center_size(cols.button.center(), vec2(88.0, 24.0));
    if st.closing {
        p.text(button.center(), Align2::CENTER_CENTER, "Closing...", FontId::proportional(12.0), look.text_faint);
    } else if g.can_close {
        let (label, color) = if st.force { ("Force close", NEON_RED) } else { ("Close app", look.text_soft) };
        let background_only = !g.procs.iter().any(|p| p.has_window);
        if row_button(ui, look, button, ui.id().with(("tc_close", &g.key)), label, color, hovered) {
            action = Some(RowAction::AskClose { force: st.force, background_only });
        }
    } else {
        let label = if g.background { "Service" } else { "Protected" };
        p.text(button.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), look.text_faint.gamma_multiply(0.7));
    }
    action
}

/// The five measured cells; the heavier the use, the brighter the cell.
fn paint_figures(p: &Painter, cols: &Columns, f: &Figures, st: &RowState, size: f32) {
    let look = st.look;
    for ((text, weight), cell) in f.cells(st.mem_total, st.ready).into_iter().zip(cols.cells) {
        let weight = weight.clamp(0.0, 1.0).sqrt();
        p.rect_filled(cell, CornerRadius::ZERO, theme::lerp_color(look.cell_idle, look.cell_full, weight));
        p.vline(cell.left(), cell.y_range(), Stroke::new(1.0_f32, look.line.gamma_multiply(0.8)));
        let idle = text.starts_with("0 ") || text == "0%" || text == "–" || text == "...";
        let color = if idle { look.text_faint } else { look.text };
        p.text(pos2(cell.right() - 10.0, cell.center().y), Align2::RIGHT_CENTER, text, FontId::proportional(size), color);
    }
}

/// The pieces inside one app, each with its own End button.
fn process_list(ui: &mut Ui, g: &AppGroup, st: &RowState, all: bool, closing: &HashSet<String>) -> Option<RowAction> {
    // Same program many times (browser tabs) reads better with the biggest ones first and a cut-off
    const SHOWN: usize = 25;
    const INDENT: f32 = 58.0;
    let look = st.look;
    let shown = if all { g.procs.len() } else { SHOWN.min(g.procs.len()) };
    let mut action = None;
    for piece in &g.procs[..shown] {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
        if !ui.is_rect_visible(rect) {
            continue;
        }
        let hovered = resp.contains_pointer();
        let p = ui.painter().clone();
        p.rect_filled(rect, CornerRadius::ZERO, if hovered { look.row_hover } else { look.row_open });
        let cols = columns(rect);
        let (x, y) = (rect.left() + INDENT, rect.center().y);
        let (name, id) = match piece.kind.label() {
            Some(label) => (label, format!("{}  ·  {}", piece.exe, piece.pid)),
            None => (piece.exe.as_str(), piece.pid.to_string()),
        };
        let color = if piece.kind == PieceKind::Main { look.accent } else { look.text };
        let name = fit_text(&p, pos2(x, y), Align2::LEFT_CENTER, name, FontId::proportional(12.5), color, cols.name_right - x);
        let after = name.right() + 12.0;
        let id_rect = fit_text(&p, pos2(after, y), Align2::LEFT_CENTER, &id, FontId::proportional(11.0), look.text_faint, cols.name_right - after);
        // Only on the file name, so it does not cover the rows while moving over the list
        if let Some(path) = &piece.path {
            ui.interact(id_rect, ui.id().with(("tc_path", piece.pid, piece.created)), Sense::hover()).on_hover_text(path);
        }
        paint_figures(&p, &cols, &Figures::process(piece), st, 12.0);

        let button = Rect::from_center_size(cols.button.center(), vec2(56.0, 21.0));
        if st.closing || closing.contains(&piece_id(&g.key, piece.pid)) {
            p.text(button.center(), Align2::CENTER_CENTER, "Ending...", FontId::proportional(11.5), look.text_faint);
        } else if g.can_close && piece.session != 0 && piece.created > 0 {
            let id = ui.id().with(("tc_end", piece.pid, piece.created));
            if row_button(ui, look, button, id, "End", look.text_soft, hovered) {
                action = Some(RowAction::AskEnd(Piece::new(piece, g)));
            }
        }
    }
    if g.procs.len() > shown {
        let rest: u64 = g.procs[shown..].iter().map(|p| p.mem_bytes).sum();
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
        let fill = if resp.hovered() { look.row_hover } else { look.row_open };
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
        let text = format!("Show {} smaller ones ({} together)", g.procs.len() - shown, format_memory(rest));
        ui.painter().text(pos2(rect.left() + INDENT, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(12.0), look.accent);
        if resp.clicked() {
            action = Some(RowAction::ShowAll);
        }
    }
    action
}

fn confirm_dialog(page: &mut AppsPage, ctx: &egui::Context) {
    let look = page.look;
    let Some(c) = &page.confirm else { return };
    let (title, text, button) = if let Some(p) = &c.piece {
        let all = p.kind == PieceKind::Main || p.only_one;
        let title = if all { format!("End all of {}?", c.name) } else { format!("End {} of {}?", p.label, c.name) };
        (title, p.warning(&c.name), if all { "End everything" } else { "End this one" })
    } else if c.force {
        (
            format!("Force close {}?", c.name),
            "It ends immediately, including any background processes. Anything you have not saved in it is lost.".to_string(),
            "Force close",
        )
    } else if c.background_only {
        (
            format!("Close {}?", c.name),
            "This app has no open window. Confirming will close all of its background processes immediately. Anything you have not saved in it is lost.".to_string(),
            "Close app",
        )
    } else {
        (
            format!("Close {}?", c.name),
            "Closes all windows of this app, including any background processes it leaves behind. Save your work first.".to_string(),
            "Close app",
        )
    };
    let mut answer: Option<bool> = None;
    let modal = dialog(ctx, "tc_close_app").show(ctx, |ui| {
        ui.set_width(400.0);
        ui.label(RichText::new(title).size(19.0).color(look.text));
        ui.add_space(8.0);
        ui.label(RichText::new(text).size(13.5).color(look.text_soft));
        ui.add_space(20.0);
        answer = dialog_buttons(ui, look, button, if c.force { NEON_RED } else { look.accent }, true);
    });
    if modal.should_close() {
        answer = answer.or(Some(false));
    }
    if let Some(yes) = answer {
        if let Some(c) = page.confirm.take().filter(|_| yes) {
            page.start_close(ctx, c);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl AppsPage {
        pub fn measure_for_pictures(&mut self) {
            let mut sampler = AppSampler::new(None);
            sampler.sample();
            thread::sleep(Duration::from_secs(1));
            (self.groups, self.totals) = sampler.sample();
            self.samples = 2;
        }

        pub fn ask_for_pictures(&mut self, key: &str) {
            let g = self.groups.iter().find(|g| g.key == key).unwrap();
            let piece = Some(Piece::new(&g.procs[0], g));
            self.confirm = Some(Confirm { key: key.into(), name: g.name.clone(), force: true, background_only: false, piece });
        }

        pub fn cancel_for_pictures(&mut self) {
            self.confirm = None;
        }

        pub fn forget_icons_for_pictures(&mut self) {
            self.textures.clear();
        }

        pub fn open_for_pictures(&mut self, key: &str) {
            self.expanded.insert(key.into());
        }
    }

    #[test]
    fn memory_reads_naturally() {
        assert_eq!(format_memory(512 << 20), "512 MB");
        assert_eq!(format_memory(21 << 30), "21.0 GB");
        assert_eq!(format_disk(Some(1.5 * 1024.0 * 1024.0)), "1.5 MB/s");
        assert_eq!(format_network(Some(1_000_000.0)), "8.0 Mbps");
        assert_eq!((format_disk(None), format_network(None)), ("–".into(), "–".into()));
        assert_eq!(format_percent(0.01), "0%");
    }

    #[test]
    fn search_finds_apps_by_name_or_program() {
        let inside = ProcInfo { exe: "node.exe".into(), ..Default::default() };
        let g = AppGroup { name: "Claude".into(), procs: vec![inside], ..Default::default() };
        assert!(matches_search(&g, "") && matches_search(&g, " clau") && matches_search(&g, "NODE"));
        assert!(!matches_search(&g, "opera"));
    }

    #[test]
    fn columns_fit_the_smallest_and_a_wide_window() {
        for width in [750.0, 860.0, 1900.0] {
            let c = columns(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 46.0)));
            assert!(c.name_right >= 240.0, "room for the name at {width}");
            assert!(c.cells.windows(2).all(|w| w[0].right() <= w[1].left() + 0.01));
            assert!(c.cells[4].right() <= c.button.left() && c.button.right() <= width);
        }
    }

    #[test]
    fn sorting_follows_the_chosen_column() {
        let g = |name: &str, mem: u64, cpu: f32| AppGroup { name: name.into(), mem_bytes: mem, cpu_pct: cpu, net_rate: Some(cpu as f64), ..Default::default() };
        let all = [g("opera", 10, 1.0), g("Claude", 5, 9.0)];
        let order = |by| {
            let mut v: Vec<&AppGroup> = all.iter().collect();
            sort_groups(&mut v, by);
            v[0].name.clone()
        };
        assert_eq!(order(SortBy::Memory), "opera");
        assert_eq!(order(SortBy::Cpu), "Claude");
        assert_eq!(order(SortBy::Name), "Claude");
        assert_eq!(order(SortBy::Network), "Claude");
        assert_eq!(order(SortBy::Disk), "opera", "ties fall back to memory");
    }

    #[test]
    fn ending_a_piece_says_what_happens_to_the_rest() {
        let p = |pid, parent, kind| ProcInfo { pid, parent, kind, exe: "opera.exe".into(), ..Default::default() };
        let g = AppGroup {
            procs: vec![p(1, 0, PieceKind::Main), p(2, 1, PieceKind::Page), p(3, 1, PieceKind::Plain)],
            ..Default::default()
        };
        let warning = |i: usize| Piece::new(&g.procs[i], &g).warning("Opera");
        assert!(warning(0).contains("ALL of Opera closes"));
        assert!(warning(1).contains("The rest of Opera stays open"));
        assert_eq!(Piece::new(&g.procs[0], &g).started, 2);
        assert_eq!(Piece::new(&g.procs[2], &g).label, "opera.exe");
    }

    /// Draws the page off-screen with real row widths, at the smallest window the app allows.
    #[test]
    fn rows_draw_without_panicking() {
        let ctx = egui::Context::default();
        let procs = vec![ProcInfo { exe: "program.exe".into(), ..Default::default() }; 30];
        let group = AppGroup {
            key: "x".into(),
            name: "A very long application name ".repeat(6),
            procs,
            can_close: true,
            hung: true,
            ..Default::default()
        };
        let mut page = AppsPage { groups: vec![group.clone()], samples: 2, ..Default::default() };
        page.expanded.insert("x".into());
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.set_width(760.0);
                for (closing, force) in [(false, false), (true, false), (false, true)] {
                    let st = RowState { open: true, closing, force, look: Look::WINDOWS, ready: true, mem_total: 1, icon: None };
                    app_row(ui, &group, &st);
                    process_list(ui, &group, &st, force, &HashSet::new());
                }
                page.heading(ui, 760.0);
                page.rows(ui);
            });
        });
    }
}
