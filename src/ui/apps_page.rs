//! The list of apps: one row per app, click to see its processes, close it with a confirmation.
//! Shown on the Apps page and in the Task Manager window.

use crate::core::apps::{self, AppGroup, AppSampler, CloseOutcome, PieceKind, ProcInfo};
use crate::core::usage::{PcTotals, busiest_engine};
use crate::ui::TotalControlApp;
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::theme::{
    self, BORDER_SUBTLE, CARD_BG, CARD_BG_ALT, NEON_BLUE, NEON_CYAN, NEON_RED, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY, card_frame,
};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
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
    (SortBy::Cpu, "Processor"),
    (SortBy::Memory, "Memory"),
    (SortBy::Disk, "Disk"),
    (SortBy::Network, "Network"),
    (SortBy::Graphics, "Graphics"),
];

struct Confirm {
    key: String,
    name: String,
    force: bool,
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
                    format!("{name} is still running. It may be asking you to save, or it stays in the tray. You can use Force close.")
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
    let button = Rect::from_min_max(pos2(row.right() - 108.0, row.top()), pos2(row.right() - 10.0, row.bottom()));
    let width = ((row.width() - 108.0 - 256.0) / 5.0).clamp(74.0, 112.0);
    let first = button.left() - 8.0 - width * 5.0;
    let cells = std::array::from_fn(|i| {
        let left = first + width * i as f32;
        Rect::from_min_max(pos2(left, row.top()), pos2(left + width, row.bottom()))
    });
    Columns { name_right: first - 8.0, cells, button }
}

enum RowAction {
    Toggle,
    ShowAll,
    AskEnd(Piece),
    AskClose { force: bool },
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
        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text("Search").desired_width(180.0));
    }

    /// Totals for the whole PC; a click sorts by that column.
    pub fn heading(&mut self, ui: &mut Ui, width: f32) {
        let (rect, _) = ui.allocate_exact_size(vec2(width, 46.0), Sense::hover());
        let cols = columns(rect);
        let t = &self.totals;
        let ready = self.samples >= 2;
        let percent = |p: Option<f32>| if !ready { "...".into() } else { p.map_or("–".into(), |p| format!("{p:.0}%")) };
        let mem = if t.mem_total == 0 { "...".into() } else { format!("{:.0}%", t.mem_used as f64 * 100.0 / t.mem_total as f64) };
        let net = if ready { format_network(t.net_rate) } else { "...".into() };
        let values = [percent(Some(t.cpu_pct)), mem, percent(t.disk_pct), net, percent(t.gpu_pct)];

        let apps = self.groups.iter().filter(|g| !g.background).count();
        let name = Rect::from_min_max(rect.min, pos2(cols.name_right, rect.bottom()));
        let mut clicked = None;
        let places = COLUMNS.iter().zip(cols.cells).zip(values).map(|(((by, label), cell), value)| (*by, *label, cell, value));
        for (by, label, cell, value) in std::iter::once((SortBy::Name, "Name", name, format!("{apps} apps"))).chain(places) {
            let resp = ui.interact(cell, ui.id().with(("tc_sort", label)), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.clicked() {
                clicked = Some(by);
            }
            let (x, align) = if by == SortBy::Name {
                (cell.left() + 12.0, Align2::LEFT_CENTER)
            } else {
                (cell.right() - 10.0, Align2::RIGHT_CENTER)
            };
            let size = if by == SortBy::Network { 14.0 } else { 17.0 };
            ui.painter().text(pos2(x, cell.top() + 13.0), align, value, FontId::proportional(size), TEXT_PRIMARY);
            let col = if self.sort == by { NEON_CYAN } else if resp.hovered() { TEXT_PRIMARY } else { TEXT_MUTED };
            let label_y = cell.top() + 34.0;
            ui.painter().text(pos2(x, label_y), align, label, FontId::proportional(12.0), col);
            if self.sort == by {
                ui.painter().hline(
                    if by == SortBy::Name { x..=x + 34.0 } else { cell.left() + 10.0..=x },
                    rect.bottom() - 2.0,
                    Stroke::new(2.0_f32, NEON_CYAN),
                );
            }
        }
        if let Some(by) = clicked {
            self.sort = by;
        }
    }

    pub fn rows(&mut self, ui: &mut Ui) {
        if self.groups.is_empty() {
            card_frame().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(RichText::new("Looking at your running apps...").color(TEXT_SECONDARY));
                });
            });
            return;
        }
        let page = self;
        let (mut services, mut main): (Vec<&AppGroup>, Vec<&AppGroup>) =
            page.groups.iter().filter(|g| matches_search(g, &page.search)).partition(|g| g.background);
        sort_groups(&mut main, page.sort);
        sort_groups(&mut services, page.sort);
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
                        ui.ctx().load_texture(format!("tc_app_{}", g.key), img, egui::TextureOptions::LINEAR)
                    })
                    .id()
            });
            let state = RowState {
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

        ui.spacing_mut().item_spacing.y = 1.0;
        for g in &main {
            draw(ui, g);
        }
        if main.is_empty() && services.is_empty() {
            ui.add_space(12.0);
            ui.label(RichText::new("Nothing running matches your search.").color(TEXT_SECONDARY));
        }
        if !services.is_empty() {
            ui.add_space(6.0);
            let sum: u64 = services.iter().map(|g| g.mem_bytes).sum();
            let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
            let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if resp.clicked() {
                show_background = !show_background;
            }
            let shown = show_background || searching;
            let chevron = if shown { IconKind::ChevronDown } else { IconKind::ChevronRight };
            let col = if resp.hovered() { TEXT_PRIMARY } else { TEXT_SECONDARY };
            let at = Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(13.0, 13.0));
            paint_icon(ui.painter(), at, chevron, col);
            ui.painter().text(
                pos2(rect.left() + 32.0, rect.center().y),
                Align2::LEFT_CENTER,
                format!("Background services ({}) · {}", services.len(), format_memory(sum)),
                FontId::proportional(13.0),
                col,
            );
            if shown {
                for g in &services {
                    draw(ui, g);
                }
            }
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
                RowAction::AskClose { force } => page.confirm = Some(Confirm { key, name, force, piece: None }),
                RowAction::AskEnd(p) => page.confirm = Some(Confirm { key, name, force: true, piece: Some(p) }),
            }
        }
    }

    pub fn dialogs(&mut self, ctx: &egui::Context) {
        confirm_dialog(self, ctx);
    }
}

struct RowState {
    open: bool,
    closing: bool,
    force: bool,
    ready: bool,
    mem_total: u64,
    icon: Option<egui::TextureId>,
}

fn app_row(ui: &mut Ui, g: &AppGroup, st: &RowState) -> Option<RowAction> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let mut action = resp.clicked().then_some(RowAction::Toggle);
    if !ui.is_rect_visible(rect) {
        return action;
    }
    let y = rect.center().y;
    let painter = ui.painter().clone();
    let fill = if resp.hovered() || st.open { CARD_BG_ALT } else { CARD_BG };
    painter.rect_filled(rect, CornerRadius::same(3), fill);

    let chevron = if st.open { IconKind::ChevronDown } else { IconKind::ChevronRight };
    paint_icon(&painter, Rect::from_center_size(pos2(rect.left() + 18.0, y), vec2(12.0, 12.0)), chevron, TEXT_MUTED);

    let icon_rect = Rect::from_center_size(pos2(rect.left() + 46.0, y), vec2(26.0, 26.0));
    if let Some(id) = st.icon {
        painter.image(id, icon_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    } else {
        painter.rect_filled(icon_rect, CornerRadius::same(7), theme::NAV_ACTIVE_BG);
        let letter = g.name.chars().next().unwrap_or('?').to_uppercase().to_string();
        painter.text(icon_rect.center(), Align2::CENTER_CENTER, letter, FontId::proportional(14.0), TEXT_PRIMARY);
    }

    let cols = columns(rect);
    let name_x = rect.left() + 70.0;
    let names = painter.with_clip_rect(Rect::from_min_max(pos2(name_x, rect.top()), pos2(cols.name_right, rect.bottom())));
    names.text(pos2(name_x, y - 8.0), Align2::LEFT_CENTER, &g.name, FontId::proportional(14.0), TEXT_PRIMARY);
    let (note, note_col) = if g.hung {
        ("Not responding".to_string(), NEON_RED)
    } else if g.procs.len() == 1 {
        ("1 process".to_string(), TEXT_MUTED)
    } else {
        (format!("{} processes", g.procs.len()), TEXT_MUTED)
    };
    names.text(pos2(name_x, y + 10.0), Align2::LEFT_CENTER, note, FontId::proportional(11.0), note_col);
    paint_figures(&painter, &cols, &Figures::app(g), st, 13.0);

    let button = Rect::from_center_size(cols.button.center(), vec2(98.0, 28.0));
    if st.closing {
        painter.text(button.center(), Align2::CENTER_CENTER, "Closing...", FontId::proportional(12.5), TEXT_MUTED);
    } else if g.can_close {
        let (label, col) = if st.force { ("Force close", NEON_RED) } else { ("Close app", TEXT_PRIMARY) };
        // A child of its own: `ui.put` would pull the next row up under this one
        let mut place = ui.new_child(
            egui::UiBuilder::new().max_rect(button).layout(egui::Layout::centered_and_justified(egui::Direction::TopDown)),
        );
        if place.add(egui::Button::new(RichText::new(label).size(12.5).color(col))).clicked() {
            action = Some(RowAction::AskClose { force: st.force });
        }
    } else {
        let label = if g.background { "Service" } else { "Protected" };
        painter.text(button.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), TEXT_MUTED);
    }
    action
}

/// The five measured cells; the heavier the use, the brighter the cell.
fn paint_figures(painter: &egui::Painter, cols: &Columns, f: &Figures, st: &RowState, size: f32) {
    for ((text, weight), cell) in f.cells(st.mem_total, st.ready).into_iter().zip(cols.cells) {
        let weight = weight.clamp(0.0, 1.0).sqrt();
        painter.rect_filled(cell, CornerRadius::ZERO, NEON_BLUE.gamma_multiply(0.14 + weight * 0.5));
        painter.vline(cell.left(), cell.y_range(), Stroke::new(1.0_f32, BORDER_SUBTLE.gamma_multiply(0.7)));
        let idle = text.starts_with("0 ") || text == "0%" || text == "–" || text == "...";
        let col = if idle { TEXT_MUTED } else { TEXT_PRIMARY };
        painter.text(pos2(cell.right() - 10.0, cell.center().y), Align2::RIGHT_CENTER, text, FontId::proportional(size), col);
    }
}

/// The pieces inside one app, each with its own End button.
fn process_list(ui: &mut Ui, g: &AppGroup, st: &RowState, all: bool, closing: &HashSet<String>) -> Option<RowAction> {
    // Same program many times (browser tabs) reads better with the biggest ones first and a cut-off
    const SHOWN: usize = 25;
    let shown = if all { g.procs.len() } else { SHOWN.min(g.procs.len()) };
    let mut action = None;
    for p in &g.procs[..shown] {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 27.0), Sense::hover());
        if !ui.is_rect_visible(rect) {
            continue;
        }
        if resp.contains_pointer() {
            ui.painter().rect_filled(rect, CornerRadius::same(3), CARD_BG_ALT.gamma_multiply(0.7));
        }
        if let Some(path) = &p.path {
            resp.on_hover_text(path);
        }
        let cols = columns(rect);
        let (x, y) = (rect.left() + 70.0, rect.center().y);
        let names = ui.painter().with_clip_rect(Rect::from_min_max(pos2(x, rect.top()), pos2(cols.name_right, rect.bottom())));
        let (name, id) = match p.kind.label() {
            Some(label) => (label, format!("{} · ID {}", p.exe, p.pid)),
            None => (p.exe.as_str(), format!("ID {}", p.pid)),
        };
        let col = if matches!(p.kind, PieceKind::Main) { NEON_CYAN } else { TEXT_PRIMARY };
        let name = names.text(pos2(x, y), Align2::LEFT_CENTER, name, FontId::proportional(12.5), col);
        names.text(pos2(name.right() + 10.0, y), Align2::LEFT_CENTER, id, FontId::proportional(11.0), TEXT_MUTED);
        paint_figures(ui.painter(), &cols, &Figures::process(p), st, 12.0);

        let button = Rect::from_center_size(cols.button.center(), vec2(64.0, 22.0));
        if st.closing || closing.contains(&piece_id(&g.key, p.pid)) {
            ui.painter().text(button.center(), Align2::CENTER_CENTER, "Ending...", FontId::proportional(11.5), TEXT_MUTED);
        } else if g.can_close && p.session != 0 && p.created > 0 {
            let mut place = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("tc_end", p.pid, p.created))
                    .max_rect(button)
                    .layout(egui::Layout::centered_and_justified(egui::Direction::TopDown)),
            );
            place.spacing_mut().button_padding.y = 1.0;
            if place.add(egui::Button::new(RichText::new("End").size(12.0))).clicked() {
                action = Some(RowAction::AskEnd(Piece::new(p, g)));
            }
        }
    }
    if g.procs.len() > shown {
        let rest: u64 = g.procs[shown..].iter().map(|p| p.mem_bytes).sum();
        ui.horizontal(|ui| {
            ui.add_space(70.0);
            let text = format!("Show {} smaller ones, {} together", g.procs.len() - shown, format_memory(rest));
            if ui.link(RichText::new(text).size(12.0)).clicked() {
                action = Some(RowAction::ShowAll);
            }
        });
    }
    ui.add_space(6.0);
    action
}

fn confirm_dialog(page: &mut AppsPage, ctx: &egui::Context) {
    let Some(c) = &page.confirm else { return };
    let (title, text, button) = if let Some(p) = &c.piece {
        let all = p.kind == PieceKind::Main || p.only_one;
        let title = if all { format!("End all of {}?", c.name) } else { format!("End {} of {}?", p.label, c.name) };
        (title, p.warning(&c.name), if all { "End everything" } else { "End this one" })
    } else if c.force {
        (
            format!("Force close {}?", c.name),
            "It ends immediately. Anything you have not saved in it is lost.".to_string(),
            "Force close",
        )
    } else {
        (
            format!("Close {}?", c.name),
            "All its windows are asked to close, the same as clicking X. Save your work first.".to_string(),
            "Close app",
        )
    };
    let mut answer: Option<bool> = None;
    let modal = egui::Modal::new(egui::Id::new("tc_close_app")).show(ctx, |ui| {
        ui.set_width(380.0);
        ui.label(RichText::new(title).size(17.0).strong());
        ui.add_space(6.0);
        ui.label(RichText::new(text).size(13.0).color(TEXT_SECONDARY));
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            if ui.button("Cancel").clicked() {
                answer = Some(false);
            }
            let col = if c.force { NEON_RED } else { TEXT_PRIMARY };
            if ui.button(RichText::new(button).color(col)).clicked() {
                answer = Some(true);
            }
        });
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
        for width in [760.0, 860.0, 1900.0] {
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
                    let st = RowState { open: true, closing, force, ready: true, mem_total: 1, icon: None };
                    app_row(ui, &group, &st);
                    process_list(ui, &group, &st, force, &HashSet::new());
                }
                page.heading(ui, 760.0);
                page.rows(ui);
            });
        });
    }
}
