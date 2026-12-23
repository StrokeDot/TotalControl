//! The list of apps: one row per app, click to see its processes, close it with a confirmation.
//! Shown on the Apps page and in the Task Manager window.

use crate::core::apps::{self, AppGroup, AppSampler, CloseOutcome, PieceKind, ProcInfo, RestartOutcome};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum VramSortBy {
    Name,
    #[default]
    Vram,
    Share,
    Shared,
    Gpu,
}

const VRAM_COLUMNS: [(VramSortBy, &str); 4] = [
    (VramSortBy::Vram, "VRAM"),
    (VramSortBy::Share, "% of VRAM"),
    (VramSortBy::Shared, "Shared GPU"),
    (VramSortBy::Gpu, "GPU"),
];

const VRAM_CELL_IDLE: Color32 = Color32::from_rgb(34, 24, 46);
const VRAM_CELL_FULL: Color32 = Color32::from_rgb(112, 46, 134);

enum ConfirmAction {
    Close { force: bool },
    /// End task on Total Control itself.
    QuitSelf,
    EndPiece(Piece),
    /// Ends only the part that draws, which holds this much VRAM.
    FreeVram(Piece, u64),
    RestartApp,
    RestartExplorer,
}

struct Confirm {
    key: String,
    name: String,
    action: ConfirmAction,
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
                "This part runs all the others, so ALL of {app} closes at once and anything you have not saved in it is lost. To let {app} close by itself first, use End task instead."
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

/// From this size on, an app's part that draws gets a Free VRAM button.
const FREE_VRAM_FROM: u64 = 1536 << 20;
/// The app needs a moment to start that part again before the result means anything.
const FREE_VRAM_SETTLE: Duration = Duration::from_secs(6);

/// VRAM that is being freed; the result is told once the app has settled.
struct Freeing {
    name: String,
    pid: u32,
    /// What the whole app held before.
    before: u64,
    ended: Option<Instant>,
}

/// The part of an app that draws, when it holds a lot of VRAM and may be ended.
fn freeable(g: &AppGroup) -> Option<&ProcInfo> {
    g.procs
        .iter()
        .filter(|p| g.can_close && p.kind == PieceKind::Graphics && p.session != 0 && p.created > 0 && p.vram_bytes >= FREE_VRAM_FROM)
        .max_by_key(|p| p.vram_bytes)
}

/// `now`: what the app holds afterwards; `None` when it is no longer running.
fn freed_text(name: &str, before: u64, now: Option<u64>) -> String {
    let Some(now) = now else { return format!("{name} closed completely, so its {} of VRAM is free.", format_vram(before)) };
    let freed = before.saturating_sub(now);
    if freed < 100 << 20 {
        return format!("{name} took its VRAM back at once and uses {}, so its open pages seem to need it.", format_vram(now));
    }
    format!("{} of VRAM came free. {name} now uses {}.", format_vram(freed), format_vram(now))
}

/// A restart that is under way.
struct Restarting {
    key: String,
    name: String,
    explorer: bool,
    rx: Receiver<RestartOutcome>,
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
    vram_sort: VramSortBy,
    expanded: HashSet<String>,
    vram_expanded: HashSet<String>,
    show_background: bool,
    confirm: Option<Confirm>,
    closing: HashSet<String>,
    restarting: HashSet<String>,
    /// By app.
    freeing: HashMap<String, Freeing>,
    close_rx: Vec<Closing>,
    restart_rx: Vec<Restarting>,
    /// Apps whose whole list of pieces is shown, not only the biggest.
    show_all: HashSet<String>,
    vram_show_all: HashSet<String>,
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
                let settled: Vec<String> = self
                    .freeing
                    .iter()
                    .filter(|(_, f)| f.ended.is_some_and(|t| t.elapsed() >= FREE_VRAM_SETTLE))
                    .map(|(key, _)| key.clone())
                    .collect();
                for key in settled {
                    let Some(f) = self.freeing.remove(&key) else { continue };
                    let now = self.groups.iter().find(|g| g.key == key).map(|g| g.vram_bytes);
                    let text = freed_text(&f.name, f.before, now);
                    crate::core::logger::info("apps", format!("Free VRAM: {text}"));
                    message = Some(text);
                }
                let live: HashSet<&String> = self.groups.iter().map(|g| &g.key).collect();
                self.expanded.retain(|k| live.contains(k));
                self.vram_expanded.retain(|k| live.contains(k));
                self.show_all.retain(|k| live.contains(k));
                self.vram_show_all.retain(|k| live.contains(k));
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
            if let Some(p) = piece.as_ref().filter(|p| self.freeing.get(&key).is_some_and(|f| f.pid == p.pid)) {
                if outcome == CloseOutcome::Closed {
                    if let Some(f) = self.freeing.get_mut(&key) {
                        f.ended = Some(Instant::now());
                    }
                    if let Some(g) = self.groups.iter_mut().find(|g| g.key == key) {
                        g.procs.retain(|q| q.pid != p.pid);
                    }
                    continue;
                }
                self.freeing.remove(&key);
            }
            message = Some(match (outcome, piece) {
                (CloseOutcome::Closed, Some(p)) => {
                    if let Some(g) = self.groups.iter_mut().find(|g| g.key == key) {
                        g.procs.retain(|q| q.pid != p.pid);
                    }
                    format!("{} of {name} was ended.", p.label)
                }
                (CloseOutcome::StillRunning(_), Some(p)) => format!("Windows did not let {} of {name} be ended.", p.label),
                (CloseOutcome::Closed, None) => {
                    self.groups.retain(|g| g.key != key);
                    format!("{name} was ended.")
                }
                (CloseOutcome::StillRunning(_), None) => {
                    crate::core::logger::warn("apps", format!("{key} is still running after End task"));
                    format!("Windows did not let {name} be ended, or it starts itself again.")
                }
                (CloseOutcome::Refused, _) => format!("{name} is protected and was not closed."),
            });
        }

        let mut restarted = Vec::new();
        let mut waiting_restart = Vec::new();
        for r in std::mem::take(&mut self.restart_rx) {
            match r.rx.try_recv() {
                Err(TryRecvError::Empty) => waiting_restart.push(r),
                res => restarted.push((r, res.unwrap_or(RestartOutcome::Failed("Restart did not finish.".into())))),
            }
        }
        self.restart_rx = waiting_restart;
        for (Restarting { key, name, explorer, .. }, outcome) in restarted {
            self.restarting.remove(&key);
            let label = if explorer { "Windows Explorer" } else { name.as_str() };
            message = Some(match outcome {
                RestartOutcome::Restarted => format!("{label} was restarted."),
                RestartOutcome::StillRunning(_) => {
                    format!("{label} is still running, so it was not restarted. Save or close it first, then try again.")
                }
                RestartOutcome::Refused => format!("{label} is protected and was not restarted."),
                RestartOutcome::Failed(err) => format!("Could not restart {label}: {err}"),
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

    fn start_confirm(&mut self, ctx: &egui::Context, c: Confirm) {
        match c.action {
            ConfirmAction::Close { force } => self.start_close(ctx, c.key, c.name, force, None),
            ConfirmAction::QuitSelf => {
                crate::core::logger::info("apps", "End task: Total Control itself");
                self.start_end(ctx, c.key, c.name, None, || {
                    if crate::core::tray::end_total_control() { CloseOutcome::Closed } else { CloseOutcome::StillRunning(1) }
                });
            }
            ConfirmAction::EndPiece(p) => self.start_close(ctx, c.key, c.name, true, Some(p)),
            ConfirmAction::FreeVram(p, _) => {
                let before = self.groups.iter().find(|g| g.key == c.key).map_or(0, |g| g.vram_bytes);
                self.freeing.insert(c.key.clone(), Freeing { name: c.name.clone(), pid: p.pid, before, ended: None });
                self.start_close(ctx, c.key, c.name, true, Some(p));
            }
            ConfirmAction::RestartApp => self.start_restart(ctx, c.key, c.name, false),
            ConfirmAction::RestartExplorer => self.start_restart(ctx, c.key, c.name, true),
        }
    }

    fn start_close(&mut self, ctx: &egui::Context, key: String, name: String, force: bool, piece: Option<Piece>) {
        let what = piece.as_ref().map_or(String::new(), |p| format!(", only {}", p.label));
        crate::core::logger::info("apps", format!("End task: {key}{what} (at once={force})"));
        let (key_bg, piece_bg) = (key.clone(), piece.clone());
        self.start_end(ctx, key, name, piece, move || match piece_bg {
            Some(p) => apps::end_piece(&key_bg, p.pid, p.created),
            None if force => apps::force_close_app(&key_bg),
            None => apps::end_app(&key_bg),
        });
    }

    /// Runs `end` in the background; the row says "Ending..." until it is done.
    fn start_end(&mut self, ctx: &egui::Context, key: String, name: String, piece: Option<Piece>, end: impl FnOnce() -> CloseOutcome + Send + 'static) {
        let id = piece.as_ref().map_or_else(|| key.clone(), |p| piece_id(&key, p.pid));
        if !self.closing.insert(id.clone()) {
            return;
        }
        let (tx, rx) = mpsc::channel();
        self.close_rx.push(Closing { id, key, name, piece, rx });
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tx.send(end());
            ctx.request_repaint();
        });
    }

    fn start_restart(&mut self, ctx: &egui::Context, key: String, name: String, explorer: bool) {
        if self.closing.contains(&key) || !self.restarting.insert(key.clone()) {
            return;
        }
        crate::core::logger::info("apps", format!("Restarting {} (explorer={explorer})", key));
        let (tx, rx) = mpsc::channel();
        let key_bg = key.clone();
        self.restart_rx.push(Restarting { key, name, explorer, rx });
        let ctx = ctx.clone();
        thread::spawn(move || {
            let outcome = if explorer {
                apps::restart_explorer()
            } else {
                apps::restart_app(&key_bg)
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

fn format_vram(bytes: u64) -> String {
    if bytes == 0 {
        return "0 MB".into();
    }
    if bytes < 1024 * 1024 {
        return "< 1 MB".into();
    }
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1024.0 { format!("{:.1} GB", mb / 1024.0) } else { format!("{mb:.0} MB") }
}

fn format_share(bytes: u64, total: u64) -> String {
    if total == 0 {
        return "–".into();
    }
    let pct = bytes as f64 * 100.0 / total as f64;
    if bytes == 0 {
        "0%".into()
    } else if pct < 0.1 {
        "<0.1%".into()
    } else {
        format!("{pct:.1}%")
    }
}

struct VramColumns {
    name_right: f32,
    cells: [Rect; 4],
    button: Rect,
}

fn vram_columns(row: Rect) -> VramColumns {
    let button = Rect::from_min_max(pos2(row.right() - 104.0, row.top()), row.max);
    let width = ((row.width() - 104.0 - 264.0) / 4.0).clamp(84.0, 118.0);
    let first = (button.left() - width * 4.0).round();
    let cells = std::array::from_fn(|i| {
        let left = first + width * i as f32;
        Rect::from_min_max(pos2(left, row.top()), pos2(left + width, row.bottom()))
    });
    VramColumns { name_right: first - 12.0, cells, button }
}

fn sort_vram_groups(groups: &mut [&AppGroup], by: VramSortBy) {
    match by {
        VramSortBy::Name => groups.sort_by_key(|g| g.name.to_lowercase()),
        VramSortBy::Vram | VramSortBy::Share => {
            groups.sort_by(|a, b| {
                b.vram_bytes
                    .cmp(&a.vram_bytes)
                    .then(b.gpu_shared_bytes.cmp(&a.gpu_shared_bytes))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
        }
        VramSortBy::Shared => {
            groups.sort_by(|a, b| {
                b.gpu_shared_bytes
                    .cmp(&a.gpu_shared_bytes)
                    .then(b.vram_bytes.cmp(&a.vram_bytes))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
        }
        VramSortBy::Gpu => {
            groups.sort_by(|a, b| {
                b.gpu_pct
                    .total_cmp(&a.gpu_pct)
                    .then(b.vram_bytes.cmp(&a.vram_bytes))
                    .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
            });
        }
    }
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
    AskFreeVram(Piece, u64),
    AskEnd(Piece),
    AskClose { force: bool },
    AskQuitSelf,
    AskRestartApp,
    AskRestartExplorer,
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
                restarting: page.restarting.contains(&g.key),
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
                RowAction::AskClose { force } => {
                    page.confirm = Some(Confirm { key, name, action: ConfirmAction::Close { force } });
                }
                RowAction::AskQuitSelf => {
                    page.confirm = Some(Confirm { key, name, action: ConfirmAction::QuitSelf });
                }
                RowAction::AskFreeVram(p, held) => {
                    page.confirm = Some(Confirm { key, name, action: ConfirmAction::FreeVram(p, held) });
                }
                RowAction::AskEnd(p) => {
                    page.confirm = Some(Confirm { key, name, action: ConfirmAction::EndPiece(p) });
                }
                RowAction::AskRestartApp => {
                    page.confirm = Some(Confirm { key, name, action: ConfirmAction::RestartApp });
                }
                RowAction::AskRestartExplorer => {
                    page.confirm = Some(Confirm { key, name, action: ConfirmAction::RestartExplorer });
                }
            }
        }
    }

    pub fn dialogs(&mut self, ctx: &egui::Context) {
        confirm_dialog(self, ctx);
    }

    /// Top summary bar for the VRAM tab: card name, dedicated/shared totals, and fill bar.
    pub fn vram_summary(&self, ui: &mut Ui, width: f32, gpu: Option<&crate::core::perf::Gpu>) {
        let look = self.look;
        let (rect, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());
        let p = ui.painter();
        let apps_vram: u64 = self.groups.iter().map(|g| g.vram_bytes).sum();
        let apps_shared: u64 = self.groups.iter().map(|g| g.gpu_shared_bytes).sum();
        let (title, used, total, shared, shared_total) = match gpu {
            Some(g) => (
                if g.name.is_empty() { "GPU Memory" } else { g.name.as_str() },
                g.dedicated.max(apps_vram),
                g.dedicated_total,
                g.shared.max(apps_shared),
                g.shared_total,
            ),
            None => ("GPU Memory", apps_vram, 0, apps_shared, 0),
        };
        let ratio = if total > 0 { (used as f64 / total as f64).clamp(0.0, 1.0) as f32 } else { 0.0 };
        let pct_text = if total > 0 { format!(" ({:.0}%)", ratio * 100.0) } else { String::new() };
        let mut right = if total > 0 {
            format!("VRAM {} / {}{pct_text}", format_memory(used), format_memory(total))
        } else {
            format!("VRAM {}", format_memory(used))
        };
        if shared_total > 0 {
            right.push_str(&format!("  ·  Shared {} / {}", format_memory(shared), format_memory(shared_total)));
        } else if shared > 0 {
            right.push_str(&format!("  ·  Shared {}", format_memory(shared)));
        }
        let text_y = rect.top() + 13.0;
        let right_galley = p.layout_no_wrap(right, FontId::proportional(13.0), look.text);
        let right_x = rect.right() - 10.0 - right_galley.size().x;
        let left_room = (right_x - rect.left() - 24.0).max(60.0);
        fit_text(p, pos2(rect.left() + 12.0, text_y), Align2::LEFT_CENTER, title, FontId::proportional(13.5), look.text_soft, left_room);
        p.galley(pos2(right_x, text_y - right_galley.size().y / 2.0), right_galley, look.text);

        let bar = Rect::from_min_max(pos2(rect.left() + 12.0, rect.bottom() - 14.0), pos2(rect.right() - 10.0, rect.bottom() - 6.0));
        p.rect_filled(bar, CornerRadius::same(4), look.line);
        if ratio > 0.0 {
            let fill_color = if ratio >= 0.95 {
                NEON_RED
            } else if ratio >= 0.85 {
                theme::NEON_AMBER
            } else {
                crate::ui::look::VRAM_USE
            };
            let fill = Rect::from_min_max(bar.min, pos2(bar.left() + bar.width() * ratio, bar.bottom()));
            p.rect_filled(fill, CornerRadius::same(4), fill_color);
        }
    }

    /// Sortable column header for the VRAM tab.
    pub fn vram_heading(&mut self, ui: &mut Ui, width: f32, gpu: Option<&crate::core::perf::Gpu>) {
        let look = self.look;
        let (rect, _) = ui.allocate_exact_size(vec2(width, 54.0), Sense::hover());
        let cols = vram_columns(rect);
        let ready = self.samples >= 2;
        let apps_vram: u64 = self.groups.iter().map(|g| g.vram_bytes).sum();
        let apps_shared: u64 = self.groups.iter().map(|g| g.gpu_shared_bytes).sum();
        let dedicated = gpu.map_or(apps_vram, |g| g.dedicated.max(apps_vram));
        let dedicated_total = gpu.map_or(0, |g| g.dedicated_total);
        let shared = gpu.map_or(apps_shared, |g| g.shared.max(apps_shared));
        let gpu_pct = if !ready {
            "...".into()
        } else {
            self.totals.gpu_pct.map_or("–".into(), |v| format!("{v:.0}%"))
        };
        let values = [
            if ready { format_vram(dedicated) } else { "...".into() },
            if ready { format_share(dedicated, dedicated_total) } else { "...".into() },
            if ready { format_vram(shared) } else { "...".into() },
            gpu_pct,
        ];
        let p = ui.painter().clone();
        let mut clicked = None;

        let name = Rect::from_min_max(rect.min, pos2(cols.name_right, rect.bottom()));
        let resp = ui.interact(name, ui.id().with("tc_vram_sort_name"), Sense::click());
        if resp.clicked() {
            clicked = Some(VramSortBy::Name);
        }
        let bright = resp.hovered() || self.vram_sort == VramSortBy::Name;
        let col = if bright { look.text } else { look.text_soft };
        let label = p.text(pos2(name.left() + 12.0, rect.bottom() - 15.0), Align2::LEFT_CENTER, "Name", FontId::proportional(12.5), col);
        if self.vram_sort == VramSortBy::Name {
            chevron(&p, pos2(label.right() + 12.0, label.center().y), true, look.accent);
        }

        for (((by, label), cell), value) in VRAM_COLUMNS.iter().zip(cols.cells).zip(values) {
            let resp = ui.interact(cell, ui.id().with(("tc_vram_sort", *label)), Sense::click());
            if resp.clicked() {
                clicked = Some(*by);
            }
            let chosen = self.vram_sort == *by;
            if resp.hovered() {
                p.rect_filled(cell, CornerRadius::ZERO, look.row_hover);
            }
            p.vline(cell.left(), cell.y_range(), Stroke::new(1.0_f32, look.line));
            if chosen {
                chevron(&p, pos2(cell.left() + 14.0, cell.top() + 19.0), true, look.accent);
            }
            let x = cell.right() - 10.0;
            p.text(pos2(x, cell.top() + 19.0), Align2::RIGHT_CENTER, value, FontId::proportional(16.0), look.text);
            let col = if chosen { look.text } else { look.text_soft };
            p.text(pos2(x, rect.bottom() - 15.0), Align2::RIGHT_CENTER, *label, FontId::proportional(12.5), col);
        }
        p.vline(cols.button.left(), rect.y_range(), Stroke::new(1.0_f32, look.line));
        p.hline(rect.x_range(), rect.bottom(), Stroke::new(1.0_f32, look.line));
        if let Some(by) = clicked {
            self.vram_sort = by;
        }
    }

    /// Unified list of apps using dedicated or shared GPU memory, sorted biggest VRAM first.
    pub fn vram_rows(&mut self, ui: &mut Ui, gpu: Option<&crate::core::perf::Gpu>) {
        let look = self.look;
        if self.groups.is_empty() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| ui.label(RichText::new("Looking at your running apps...").color(look.text_soft)));
            return;
        }
        let searching = !self.search.trim().is_empty();
        let ready = self.samples >= 2;
        let dedicated_total = gpu.map_or(0, |g| g.dedicated_total);
        let shared_total = gpu.map_or(0, |g| g.shared_total);
        let mut shown: Vec<&AppGroup> = self
            .groups
            .iter()
            .filter(|g| (g.vram_bytes > 0 || g.gpu_shared_bytes > 0) && matches_search(g, &self.search))
            .collect();
        sort_vram_groups(&mut shown, self.vram_sort);

        ui.spacing_mut().item_spacing.y = 0.0;
        let mut action: Option<(String, String, RowAction)> = None;
        if shown.is_empty() {
            ui.add_space(24.0);
            let msg = if searching {
                "Nothing using GPU memory matches your search."
            } else {
                "No running apps are using GPU memory."
            };
            ui.vertical_centered(|ui| ui.label(RichText::new(msg).color(look.text_soft)));
        } else {
            vram_section_title(ui, look, &shown, dedicated_total, ready);
            for g in &shown {
                let open = self.vram_expanded.contains(&g.key);
                let tex = g.icon.as_ref().map(|icon| {
                    self.textures
                        .entry(g.key.clone())
                        .or_insert_with(|| {
                            let img = egui::ColorImage::from_rgba_unmultiplied([icon.size, icon.size], &icon.rgba);
                            let smooth = egui::TextureOptions { mipmap_mode: Some(egui::TextureFilter::Linear), ..egui::TextureOptions::LINEAR };
                            ui.ctx().load_texture(format!("tc_app_{}", g.key), img, smooth)
                        })
                        .id()
                });
                let state = VramRowState {
                    look,
                    open,
                    closing: self.closing.contains(&g.key),
                    restarting: self.restarting.contains(&g.key),
                    freeing: self.freeing.contains_key(&g.key),
                    ready,
                    dedicated_total,
                    shared_total,
                    icon: tex,
                };
                if let Some(a) = vram_app_row(ui, g, &state) {
                    action = Some((g.key.clone(), g.name.clone(), a));
                }
                if open {
                    let all = self.vram_show_all.contains(&g.key);
                    if let Some(a) = vram_process_list(ui, g, &state, all, &self.closing) {
                        action = Some((g.key.clone(), g.name.clone(), a));
                    }
                }
            }
        }
        if !searching {
            if let Some(g) = gpu.filter(|g| g.dedicated > 0 || g.dedicated_total > 0) {
                let apps_vram: u64 = self.groups.iter().map(|grp| grp.vram_bytes).sum();
                vram_outside_programs(ui, look, g, apps_vram);
            }
        }
        if let Some((key, name, a)) = action {
            match a {
                RowAction::Toggle => {
                    if !self.vram_expanded.remove(&key) {
                        self.vram_expanded.insert(key);
                    }
                }
                RowAction::ShowAll => {
                    self.vram_show_all.insert(key);
                }
                RowAction::AskClose { force } => {
                    self.confirm = Some(Confirm { key, name, action: ConfirmAction::Close { force } });
                }
                RowAction::AskQuitSelf => {
                    self.confirm = Some(Confirm { key, name, action: ConfirmAction::QuitSelf });
                }
                RowAction::AskFreeVram(p, held) => {
                    self.confirm = Some(Confirm { key, name, action: ConfirmAction::FreeVram(p, held) });
                }
                RowAction::AskEnd(p) => {
                    self.confirm = Some(Confirm { key, name, action: ConfirmAction::EndPiece(p) });
                }
                RowAction::AskRestartApp => {
                    self.confirm = Some(Confirm { key, name, action: ConfirmAction::RestartApp });
                }
                RowAction::AskRestartExplorer => {
                    self.confirm = Some(Confirm { key, name, action: ConfirmAction::RestartExplorer });
                }
            }
        }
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
    restarting: bool,
    ready: bool,
    mem_total: u64,
    icon: Option<egui::TextureId>,
}

fn app_context_menu(resp: &egui::Response, g: &AppGroup, busy: bool, action: &mut Option<RowAction>) {
    if busy {
        return;
    }
    let can_restart = apps::can_restart_app(g);
    let can_explorer = !g.can_close && apps::has_restartable_explorer(g);
    if g.is_self {
        resp.context_menu(|ui| {
            if ui.button("End task").clicked() {
                *action = Some(RowAction::AskQuitSelf);
                ui.close_menu();
            }
        });
        return;
    }
    if !g.can_close && !can_explorer {
        return;
    }
    resp.context_menu(|ui| {
        ui.set_min_width(175.0);
        if can_explorer {
            if ui.button("Restart Windows Explorer").clicked() {
                *action = Some(RowAction::AskRestartExplorer);
                ui.close_menu();
            }
        } else {
            if can_restart && ui.button("Restart app").clicked() {
                *action = Some(RowAction::AskRestartApp);
                ui.close_menu();
            }
            if ui.button("End task").clicked() {
                *action = Some(RowAction::AskClose { force: false });
                ui.close_menu();
            }
            ui.separator();
            if ui.button(RichText::new("Force close all").color(NEON_RED)).clicked() {
                *action = Some(RowAction::AskClose { force: true });
                ui.close_menu();
            }
        }
    });
}

fn process_context_menu(resp: &egui::Response, g: &AppGroup, piece: &ProcInfo, busy: bool, action: &mut Option<RowAction>) {
    if busy {
        return;
    }
    let is_explorer = apps::is_explorer_process(piece);
    let can_end = g.can_close && piece.session != 0 && piece.created > 0;
    if !is_explorer && !can_end {
        return;
    }
    let can_restart = can_end && apps::can_restart_app(g);
    resp.context_menu(|ui| {
        ui.set_min_width(175.0);
        if is_explorer {
            if ui.button("Restart Windows Explorer").clicked() {
                *action = Some(RowAction::AskRestartExplorer);
                ui.close_menu();
            }
        } else {
            if can_restart && ui.button("Restart app").clicked() {
                *action = Some(RowAction::AskRestartApp);
                ui.close_menu();
            }
            if ui.button("End process").clicked() {
                *action = Some(RowAction::AskEnd(Piece::new(piece, g)));
                ui.close_menu();
            }
            ui.separator();
            if ui.button(RichText::new("Force close all").color(NEON_RED)).clicked() {
                *action = Some(RowAction::AskClose { force: true });
                ui.close_menu();
            }
        }
    });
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
    if st.restarting {
        p.text(button.center(), Align2::CENTER_CENTER, "Restarting...", FontId::proportional(12.0), look.text_faint);
    } else if st.closing {
        p.text(button.center(), Align2::CENTER_CENTER, "Ending...", FontId::proportional(12.0), look.text_faint);
    } else if g.can_close {
        if row_button(ui, look, button, ui.id().with(("tc_close", &g.key)), "End task", look.text_soft, hovered) {
            action = Some(RowAction::AskClose { force: false });
        }
    } else if g.is_self {
        if row_button(ui, look, button, ui.id().with(("tc_close", &g.key)), "End task", look.text_soft, hovered) {
            action = Some(RowAction::AskQuitSelf);
        }
    } else {
        let label = if g.background { "Service" } else { "Protected" };
        p.text(button.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), look.text_faint.gamma_multiply(0.7));
    }
    app_context_menu(&resp, g, st.closing || st.restarting, &mut action);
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
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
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

        let busy = st.restarting || st.closing || closing.contains(&piece_id(&g.key, piece.pid));
        let button = Rect::from_center_size(cols.button.center(), vec2(56.0, 21.0));
        if st.restarting && (g.can_close || apps::is_explorer_process(piece)) {
            p.text(button.center(), Align2::CENTER_CENTER, "Restarting...", FontId::proportional(11.0), look.text_faint);
        } else if st.closing || closing.contains(&piece_id(&g.key, piece.pid)) {
            p.text(button.center(), Align2::CENTER_CENTER, "Ending...", FontId::proportional(11.5), look.text_faint);
        } else if g.can_close && piece.session != 0 && piece.created > 0 {
            let id = ui.id().with(("tc_end", piece.pid, piece.created));
            if row_button(ui, look, button, id, "End", look.text_soft, hovered) {
                action = Some(RowAction::AskEnd(Piece::new(piece, g)));
            }
        }
        process_context_menu(&resp, g, piece, busy, &mut action);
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

struct VramRowState {
    look: Look,
    open: bool,
    closing: bool,
    restarting: bool,
    freeing: bool,
    ready: bool,
    dedicated_total: u64,
    shared_total: u64,
    icon: Option<egui::TextureId>,
}

fn vram_section_title(ui: &mut Ui, look: Look, groups: &[&AppGroup], dedicated_total: u64, ready: bool) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y + 3.0;
    let label = format!("GPU memory by app ({})", groups.len());
    p.text(pos2(rect.left() + 12.0, y), Align2::LEFT_CENTER, label, FontId::proportional(14.5), look.text);
    let cols = vram_columns(rect);
    let vram_sum = groups.iter().fold(0u64, |acc, g| acc.saturating_add(g.vram_bytes));
    let shared_sum = groups.iter().fold(0u64, |acc, g| acc.saturating_add(g.gpu_shared_bytes));
    let gpu_sum = groups.iter().map(|g| g.gpu_pct).sum::<f32>().min(100.0);
    let texts = if ready {
        [
            format_vram(vram_sum),
            format_share(vram_sum, dedicated_total),
            format_vram(shared_sum),
            format_percent(gpu_sum),
        ]
    } else {
        ["...".into(), "...".into(), "...".into(), "...".into()]
    };
    for (text, cell) in texts.into_iter().zip(cols.cells) {
        p.text(pos2(cell.right() - 10.0, y), Align2::RIGHT_CENTER, text, FontId::proportional(14.5), crate::ui::look::VRAM_USE);
    }
}

fn vram_cells(vram: u64, shared: u64, gpu_pct: f32, st: &VramRowState) -> [(String, f32); 4] {
    let wait = |s: String| if st.ready { s } else { "...".into() };
    let vram_w = if st.dedicated_total > 0 { vram as f32 / st.dedicated_total as f32 } else { 0.0 };
    let shared_w = if st.shared_total > 0 { shared as f32 / st.shared_total as f32 * 2.0 } else { 0.0 };
    [
        (wait(format_vram(vram)), vram_w),
        (wait(format_share(vram, st.dedicated_total)), vram_w),
        (wait(format_vram(shared)), shared_w),
        (wait(format_percent(gpu_pct)), gpu_pct / 60.0),
    ]
}

fn paint_vram_figures(p: &Painter, cols: &VramColumns, cells: [(String, f32); 4], st: &VramRowState, size: f32) {
    let look = st.look;
    for ((text, weight), cell) in cells.into_iter().zip(cols.cells) {
        let weight = weight.clamp(0.0, 1.0).sqrt();
        p.rect_filled(cell, CornerRadius::ZERO, theme::lerp_color(VRAM_CELL_IDLE, VRAM_CELL_FULL, weight));
        p.vline(cell.left(), cell.y_range(), Stroke::new(1.0_f32, look.line.gamma_multiply(0.8)));
        let idle = text == "0 MB" || text == "0%" || text == "–" || text == "...";
        let color = if idle { look.text_faint } else { look.text };
        p.text(pos2(cell.right() - 10.0, cell.center().y), Align2::RIGHT_CENTER, text, FontId::proportional(size), color);
    }
}

fn vram_app_row(ui: &mut Ui, g: &AppGroup, st: &VramRowState) -> Option<RowAction> {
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
    let cols = vram_columns(rect);
    let x = rect.left() + 58.0;
    let mut room = cols.name_right - x;
    let big = freeable(g).filter(|_| !st.closing && !st.restarting);
    if st.freeing || big.is_some() {
        let free = Rect::from_center_size(pos2(cols.name_right - 40.0, y), vec2(80.0, 24.0));
        room = free.left() - 10.0 - x;
        if st.freeing {
            p.text(free.center(), Align2::CENTER_CENTER, "Freeing...", FontId::proportional(12.0), look.text_faint);
        } else if let Some(piece) = big {
            let color = crate::ui::look::VRAM_USE;
            p.rect_filled(free, CornerRadius::same(4), color.gamma_multiply(0.18));
            if row_button(ui, look, free, ui.id().with(("tc_free_vram", &g.key)), "Free VRAM", color, false) {
                action = Some(RowAction::AskFreeVram(Piece::new(piece, g), piece.vram_bytes));
            }
        }
    }
    let has_window = g.procs.iter().any(|p| p.has_window);
    let note = if g.procs.len() > 1 {
        format!("({})", g.procs.len())
    } else if !has_window && g.can_close {
        "Background".to_string()
    } else {
        String::new()
    };
    let note_font = FontId::proportional(if note == "Background" { 11.5 } else { 13.0 });
    let note_width = if note.is_empty() { 0.0 } else { p.layout_no_wrap(note.clone(), note_font.clone(), look.text_faint).size().x + 7.0 };
    let name = fit_text(&p, pos2(x, y), Align2::LEFT_CENTER, &g.name, FontId::proportional(13.0), look.text, room - note_width);
    if !note.is_empty() {
        p.text(pos2(name.right() + 7.0, y), Align2::LEFT_CENTER, note, note_font, look.text_faint);
    }
    paint_vram_figures(&p, &cols, vram_cells(g.vram_bytes, g.gpu_shared_bytes, g.gpu_pct, st), st, 13.0);

    let button = Rect::from_center_size(cols.button.center(), vec2(88.0, 24.0));
    if st.restarting {
        p.text(button.center(), Align2::CENTER_CENTER, "Restarting...", FontId::proportional(12.0), look.text_faint);
    } else if st.closing {
        p.text(button.center(), Align2::CENTER_CENTER, "Ending...", FontId::proportional(12.0), look.text_faint);
    } else if g.can_close {
        if row_button(ui, look, button, ui.id().with(("tc_vram_close", &g.key)), "End task", look.text_soft, hovered) {
            action = Some(RowAction::AskClose { force: false });
        }
    } else if g.is_self {
        if row_button(ui, look, button, ui.id().with(("tc_vram_close", &g.key)), "End task", look.text_soft, hovered) {
            action = Some(RowAction::AskQuitSelf);
        }
    } else {
        let label = if g.background { "Service" } else { "Protected" };
        p.text(button.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), look.text_faint.gamma_multiply(0.7));
    }
    app_context_menu(&resp, g, st.closing || st.restarting, &mut action);
    action
}

fn vram_process_list(ui: &mut Ui, g: &AppGroup, st: &VramRowState, all: bool, closing: &HashSet<String>) -> Option<RowAction> {
    const SHOWN: usize = 25;
    const INDENT: f32 = 58.0;
    let look = st.look;
    let mut ordered: Vec<&ProcInfo> = g.procs.iter().collect();
    ordered.sort_by_key(|p| (std::cmp::Reverse(p.vram_bytes), std::cmp::Reverse(p.gpu_shared_bytes), p.pid));
    let using_gpu = ordered.iter().filter(|p| p.vram_bytes > 0 || p.gpu_shared_bytes > 0).count();
    let default_count = if using_gpu > 0 { using_gpu.min(SHOWN) } else { SHOWN.min(ordered.len()) };
    let shown = if all { ordered.len() } else { default_count };
    let mut action = None;
    for piece in &ordered[..shown] {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::click());
        if !ui.is_rect_visible(rect) {
            continue;
        }
        let hovered = resp.contains_pointer();
        let p = ui.painter().clone();
        p.rect_filled(rect, CornerRadius::ZERO, if hovered { look.row_hover } else { look.row_open });
        let cols = vram_columns(rect);
        let (x, y) = (rect.left() + INDENT, rect.center().y);
        let (name, id) = match piece.kind.label() {
            Some(label) => (label, format!("{}  ·  {}", piece.exe, piece.pid)),
            None => (piece.exe.as_str(), piece.pid.to_string()),
        };
        let color = if piece.kind == PieceKind::Main { look.accent } else { look.text };
        let name = fit_text(&p, pos2(x, y), Align2::LEFT_CENTER, name, FontId::proportional(12.5), color, cols.name_right - x);
        let after = name.right() + 12.0;
        let id_rect = fit_text(&p, pos2(after, y), Align2::LEFT_CENTER, &id, FontId::proportional(11.0), look.text_faint, cols.name_right - after);
        if let Some(path) = &piece.path {
            ui.interact(id_rect, ui.id().with(("tc_vram_path", piece.pid, piece.created)), Sense::hover()).on_hover_text(path);
        }
        let gpu_pct = busiest_engine(piece.gpu.iter());
        paint_vram_figures(&p, &cols, vram_cells(piece.vram_bytes, piece.gpu_shared_bytes, gpu_pct, st), st, 12.0);

        let busy = st.restarting || st.closing || closing.contains(&piece_id(&g.key, piece.pid));
        let button = Rect::from_center_size(cols.button.center(), vec2(56.0, 21.0));
        if st.restarting && (g.can_close || apps::is_explorer_process(piece)) {
            p.text(button.center(), Align2::CENTER_CENTER, "Restarting...", FontId::proportional(11.0), look.text_faint);
        } else if st.closing || closing.contains(&piece_id(&g.key, piece.pid)) {
            p.text(button.center(), Align2::CENTER_CENTER, "Ending...", FontId::proportional(11.5), look.text_faint);
        } else if g.can_close && piece.session != 0 && piece.created > 0 {
            let id = ui.id().with(("tc_vram_end", piece.pid, piece.created));
            if row_button(ui, look, button, id, "End", look.text_soft, hovered) {
                action = Some(RowAction::AskEnd(Piece::new(piece, g)));
            }
        }
        process_context_menu(&resp, g, piece, busy, &mut action);
    }
    if ordered.len() > shown {
        let rest_count = ordered.len() - shown;
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
        let fill = if resp.hovered() { look.row_hover } else { look.row_open };
        ui.painter().rect_filled(rect, CornerRadius::ZERO, fill);
        let text = format!("Show {rest_count} other piece{}", if rest_count == 1 { "" } else { "s" });
        ui.painter().text(pos2(rect.left() + INDENT, rect.center().y), Align2::LEFT_CENTER, text, FontId::proportional(12.0), look.accent);
        if resp.clicked() {
            action = Some(RowAction::ShowAll);
        }
    }
    action
}

fn vram_outside_programs(ui: &mut Ui, look: Look, gpu: &crate::core::perf::Gpu, apps_vram: u64) {
    let other = gpu.dedicated.saturating_sub(apps_vram);
    let lines = [
        ("Apps and processes", apps_vram),
        ("Driver, Windows and display", other),
        ("Dedicated VRAM in use", gpu.dedicated),
    ];
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::hover());
    let title = pos2(rect.left() + 12.0, rect.center().y + 5.0);
    ui.painter().text(title, Align2::LEFT_CENTER, "Where the VRAM goes", FontId::proportional(14.5), look.text);
    for (i, (name, bytes)) in lines.into_iter().enumerate() {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
        let (p, cols, last) = (ui.painter(), vram_columns(rect), i == lines.len() - 1);
        if last {
            p.hline(rect.x_range(), rect.top(), Stroke::new(1.0_f32, look.line));
        }
        let color = if last { look.text } else { look.text_soft };
        let (x, y) = (rect.left() + 58.0, rect.center().y);
        fit_text(p, pos2(x, y), Align2::LEFT_CENTER, name, FontId::proportional(13.0), color, cols.cells[0].left() - x - 8.0);
        p.text(pos2(cols.cells[0].right() - 10.0, y), Align2::RIGHT_CENTER, format_vram(bytes), FontId::proportional(13.0), color);
        p.text(
            pos2(cols.cells[1].right() - 10.0, y),
            Align2::RIGHT_CENTER,
            format_share(bytes, gpu.dedicated_total),
            FontId::proportional(13.0),
            color,
        );
    }
    ui.add_space(10.0);
}

fn confirm_dialog(page: &mut AppsPage, ctx: &egui::Context) {
    let look = page.look;
    let Some(c) = &page.confirm else { return };
    let (title, text, button, danger) = match &c.action {
        ConfirmAction::EndPiece(p) => {
            let all = p.kind == PieceKind::Main || p.only_one;
            let title = if all { format!("End all of {}?", c.name) } else { format!("End {} of {}?", p.label, c.name) };
            (title, p.warning(&c.name), if all { "End everything" } else { "End this one" }, true)
        }
        ConfirmAction::FreeVram(_, held) => (
            format!("Free the VRAM of {}?", c.name),
            format!(
                "Only the part of {} that draws is ended; it holds {}. The app normally stays open and starts that part again by itself. The picture may flicker, and a video, game or 3D page may reload, so save what you are doing first. If a page really needs this memory, it fills up again.",
                c.name,
                format_vram(*held)
            ),
            "Free VRAM",
            false,
        ),
        ConfirmAction::Close { force: true } => (
            format!("Force close {}?", c.name),
            "It ends immediately, including any background processes. Anything you have not saved in it is lost.".to_string(),
            "Force close",
            true,
        ),
        ConfirmAction::Close { force: false } => (
            format!("End {}?", c.name),
            "It ends completely, with everything it runs in the background. If it does not close by itself within 3 seconds it is ended anyway, so save your work first.".to_string(),
            "End task",
            true,
        ),
        ConfirmAction::QuitSelf => (
            "End Total Control?".to_string(),
            "It quits completely, also from the tray, and this window closes with it. Fan control, lighting and the phone monitor stop until you open it again.".to_string(),
            "End task",
            true,
        ),
        ConfirmAction::RestartApp => (
            format!("Restart {}?", c.name),
            format!("Closes {} and starts it again with normal desktop rights. Save your work first.", c.name),
            "Restart",
            false,
        ),
        ConfirmAction::RestartExplorer => (
            "Restart Windows Explorer?".to_string(),
            "Your taskbar and open File Explorer windows will disappear for a moment and come back.".to_string(),
            "Restart",
            false,
        ),
    };
    let mut answer: Option<bool> = None;
    let modal = dialog(ctx, "tc_close_app").show(ctx, |ui| {
        ui.set_width(400.0);
        ui.label(RichText::new(title).size(19.0).color(look.text));
        ui.add_space(8.0);
        ui.label(RichText::new(text).size(13.5).color(look.text_soft));
        ui.add_space(20.0);
        answer = dialog_buttons(ui, look, button, if danger { NEON_RED } else { look.accent }, true);
    });
    if modal.should_close() {
        answer = answer.or(Some(false));
    }
    if let Some(yes) = answer {
        if let Some(c) = page.confirm.take().filter(|_| yes) {
            page.start_confirm(ctx, c);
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
            let piece = Piece::new(&g.procs[0], g);
            self.confirm = Some(Confirm { key: key.into(), name: g.name.clone(), action: ConfirmAction::EndPiece(piece) });
        }

        /// An app that runs right now, has a window and more than one piece.
        pub fn sample_app_for_pictures(&self) -> String {
            let fits = |g: &&AppGroup| g.can_close && g.procs.len() > 1 && g.procs.iter().any(|p| p.has_window);
            self.groups.iter().find(fits).unwrap().key.clone()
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

    #[test]
    fn vram_columns_fit_smallest_and_wide_window() {
        for width in [750.0, 860.0, 1900.0] {
            let c = vram_columns(Rect::from_min_size(pos2(0.0, 0.0), vec2(width, 46.0)));
            assert!(c.name_right >= 240.0, "room for the name at {width}");
            assert!(c.cells.windows(2).all(|w| w[0].right() <= w[1].left() + 0.01));
            assert!(c.cells[3].right() <= c.button.left() && c.button.right() <= width);
        }
    }

    #[test]
    fn vram_formatting_and_sorting() {
        assert_eq!(format_vram(0), "0 MB");
        assert_eq!(format_vram(500_000), "< 1 MB");
        assert_eq!(format_vram(381 << 20), "381 MB");
        assert_eq!(format_vram(10 * 1024 * 1024 * 1024), "10.0 GB");
        assert_eq!(format_share(0, 16 << 30), "0%");
        assert_eq!(format_share(1 << 20, 16 << 30), "<0.1%");
        assert_eq!(format_share(8 << 30, 16 << 30), "50.0%");
        assert_eq!(format_share(100, 0), "–");

        let g = |name: &str, vram: u64, shared: u64, gpu: f32| AppGroup {
            name: name.into(),
            vram_bytes: vram,
            gpu_shared_bytes: shared,
            gpu_pct: gpu,
            ..Default::default()
        };
        let all = [g("Blender", 3, 20, 5.0), g("Ollama", 10, 5, 1.0), g("Opera", 1, 1, 40.0)];
        let order = |by| {
            let mut v: Vec<&AppGroup> = all.iter().collect();
            sort_vram_groups(&mut v, by);
            v[0].name.clone()
        };
        assert_eq!(order(VramSortBy::Vram), "Ollama");
        assert_eq!(order(VramSortBy::Share), "Ollama");
        assert_eq!(order(VramSortBy::Shared), "Blender");
        assert_eq!(order(VramSortBy::Gpu), "Opera");
        assert_eq!(order(VramSortBy::Name), "Blender");
    }

    fn browser(vram: u64) -> AppGroup {
        let graphics = ProcInfo {
            pid: 11,
            created: 5,
            session: 1,
            exe: "opera.exe".into(),
            kind: PieceKind::Graphics,
            vram_bytes: vram,
            ..Default::default()
        };
        AppGroup {
            key: "opera".into(),
            name: "Opera Internet Browser".into(),
            procs: vec![ProcInfo { pid: 10, has_window: true, kind: PieceKind::Main, ..graphics.clone() }, graphics],
            vram_bytes: vram,
            can_close: true,
            ..Default::default()
        }
    }

    #[test]
    fn free_vram_is_offered_only_for_a_big_part_that_draws() {
        assert_eq!(freeable(&browser(4 << 30)).map(|p| p.pid), Some(11), "the part that draws, never the main part");
        assert!(freeable(&browser(300 << 20)).is_none());
        assert!(freeable(&AppGroup { can_close: false, ..browser(4 << 30) }).is_none());
        let mut service = browser(4 << 30);
        service.procs[1].session = 0;
        assert!(freeable(&service).is_none());
    }

    #[test]
    fn free_vram_tells_what_really_came_free() {
        let mb = |n: u64| n << 20;
        assert_eq!(freed_text("Opera", mb(4633), Some(mb(304))), "4.2 GB of VRAM came free. Opera now uses 304 MB.");
        assert!(freed_text("Opera", mb(4633), Some(mb(4600))).contains("took its VRAM back"));
        assert!(freed_text("Opera", mb(4633), None).contains("closed completely"));
    }

    /// `TC_SHOTS=<folder> cargo test free_vram_pictures -- --ignored`
    #[test]
    #[ignore]
    fn free_vram_pictures() {
        let folder = std::path::PathBuf::from(std::env::var("TC_SHOTS").unwrap());
        let long = AppGroup { key: "long".into(), name: "A very long application name ".repeat(4), ..browser(2 << 30) };
        let busy = AppGroup { key: "busy".into(), name: "Discord".into(), ..browser(2 << 30) };
        let small = AppGroup { key: "small".into(), name: "Steam".into(), ..browser(200 << 20) };
        let mut page = AppsPage { groups: vec![browser(4633 << 20), long, busy, small], samples: 2, look: Look::WINDOWS, ..Default::default() };
        page.freeing.insert("busy".into(), Freeing { name: "Discord".into(), pid: 11, before: 2 << 30, ended: None });
        let gpu = crate::core::perf::Gpu { dedicated: 12 << 30, dedicated_total: 16 << 30, ..Default::default() };
        let ctx = egui::Context::default();
        crate::ui::look::apply(&ctx);
        let mut textures = Default::default();
        for (name, width, ask) in [("rows", 1240.0, false), ("narrow", 760.0, false), ("ask", 1240.0, true)] {
            if ask {
                let piece = Piece::new(&page.groups[0].procs[1], &page.groups[0]);
                page.confirm = Some(Confirm { key: "opera".into(), name: "Opera Internet Browser".into(), action: ConfirmAction::FreeVram(piece, 4633 << 20) });
            }
            let file = folder.join(format!("free-{name}.png"));
            crate::ui::snapshot::save(&ctx, &mut textures, &file, vec2(width, 420.0), 1.5, None, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let width = ui.available_width();
                    page.vram_heading(ui, width, Some(&gpu));
                    page.vram_rows(ui, Some(&gpu));
                });
                page.dialogs(ctx);
            });
        }
    }

    #[test]
    fn vram_rows_draw_without_panicking() {
        let ctx = egui::Context::default();
        let ollama = AppGroup {
            key: "ollama".into(),
            name: "Ollama".into(),
            procs: vec![
                ProcInfo { pid: 1, exe: "llama-server.exe".into(), vram_bytes: 7 << 30, gpu_shared_bytes: 2 << 30, ..Default::default() },
                ProcInfo { pid: 2, exe: "llama-server.exe".into(), vram_bytes: 3 << 30, ..Default::default() },
                ProcInfo { pid: 3, exe: "ollama.exe".into(), ..Default::default() },
            ],
            vram_bytes: 10 << 30,
            gpu_shared_bytes: 2 << 30,
            can_close: true,
            ..Default::default()
        };
        let mut browser = AppGroup {
            key: "opera".into(),
            name: "Opera".into(),
            procs: vec![ProcInfo { pid: 10, exe: "opera.exe".into(), has_window: true, vram_bytes: 200 << 20, ..Default::default() }],
            vram_bytes: 200 << 20,
            can_close: true,
            ..Default::default()
        };
        browser.name = "A very long application name ".repeat(4);
        let idle = AppGroup { key: "idle".into(), name: "IdleApp".into(), ..Default::default() };
        let mut page = AppsPage { groups: vec![ollama, browser, idle], samples: 2, look: Look::WINDOWS, ..Default::default() };
        page.vram_expanded.insert("ollama".into());
        let gpu = crate::core::perf::Gpu {
            name: "NVIDIA GeForce RTX 4070 Ti SUPER".into(),
            dedicated: 15 << 30,
            dedicated_total: 16 << 30,
            shared: 3 << 30,
            shared_total: 48 << 30,
            ..Default::default()
        };
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.set_width(760.0);
                page.vram_summary(ui, 760.0, Some(&gpu));
                page.vram_heading(ui, 760.0, Some(&gpu));
                page.vram_rows(ui, Some(&gpu));
                page.vram_summary(ui, 760.0, None);
                page.vram_heading(ui, 760.0, None);
                page.vram_rows(ui, None);
            });
        });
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
                for (closing, all) in [(false, false), (true, false), (false, true)] {
                    let st = RowState { open: true, closing, restarting: false, look: Look::WINDOWS, ready: true, mem_total: 1, icon: None };
                    app_row(ui, &group, &st);
                    process_list(ui, &group, &st, all, &HashSet::new());
                }
                page.heading(ui, 760.0);
                page.rows(ui);
            });
        });
    }
}
