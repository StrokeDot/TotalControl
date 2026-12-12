//! Apps page: one row per app, click to see its processes, close it with a confirmation.

use crate::core::apps::{self, AppGroup, AppSampler, CloseOutcome};
use crate::ui::TotalControlApp;
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::theme::{
    self, BORDER_SUBTLE, CARD_BG, CARD_BG_ALT, NEON_AMBER, NEON_CYAN, NEON_PURPLE, NEON_RED, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY, card_frame,
};
use egui::{Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

const REFRESH: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum SortBy {
    #[default]
    Memory,
    Cpu,
    Name,
}

struct Confirm {
    key: String,
    name: String,
    force: bool,
}

/// State of the Apps page. Measuring only happens while the page is being drawn.
#[derive(Default)]
pub struct AppsPage {
    groups: Vec<AppGroup>,
    sampler: Option<AppSampler>,
    samples: u32,
    sample_rx: Option<Receiver<(AppSampler, Vec<AppGroup>)>>,
    last_sample: Option<Instant>,
    sort: SortBy,
    expanded: HashSet<String>,
    show_background: bool,
    confirm: Option<Confirm>,
    closing: HashSet<String>,
    /// Apps that ignored a normal close; these get the "Force close" button.
    stubborn: HashSet<String>,
    close_rx: Vec<(String, String, Receiver<CloseOutcome>)>,
    textures: HashMap<String, egui::TextureHandle>,
}

impl AppsPage {
    /// Collects finished background work and starts the next measurement when it is due.
    fn refresh(&mut self, ctx: &egui::Context) -> Option<String> {
        let mut message = None;
        match self.sample_rx.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok((sampler, groups))) => {
                self.sampler = Some(sampler);
                self.groups = groups;
                self.samples += 1;
                self.sample_rx = None;
                let live: HashSet<&String> = self.groups.iter().map(|g| &g.key).collect();
                self.expanded.retain(|k| live.contains(k));
                self.stubborn.retain(|k| live.contains(k));
                self.textures.retain(|k, _| live.contains(k));
            }
            Some(Err(TryRecvError::Disconnected)) => self.sample_rx = None,
            _ => {}
        }

        let mut finished = Vec::new();
        self.close_rx.retain(|(key, name, rx)| match rx.try_recv() {
            Err(TryRecvError::Empty) => true,
            res => {
                finished.push((key.clone(), name.clone(), res.unwrap_or(CloseOutcome::StillRunning(0))));
                false
            }
        });
        for (key, name, outcome) in finished {
            self.closing.remove(&key);
            message = Some(match outcome {
                CloseOutcome::Closed => {
                    self.stubborn.remove(&key);
                    self.groups.retain(|g| g.key != key);
                    format!("{name} is closed.")
                }
                CloseOutcome::StillRunning(_) => {
                    self.stubborn.insert(key);
                    format!("{name} is still running. It may be asking you to save, or it stays in the tray. You can use Force close.")
                }
                CloseOutcome::Refused => format!("{name} is protected and was not closed."),
            });
        }

        // The second sample comes sooner because processor use needs two measurements
        let wait = if self.samples < 2 { Duration::from_secs(1) } else { REFRESH };
        let due = self.last_sample.is_none_or(|t| t.elapsed() >= wait);
        let minimized = ctx.input(|i| i.viewport().minimized.unwrap_or(false));
        if due && !minimized && self.sample_rx.is_none() {
            self.last_sample = Some(Instant::now());
            let mut sampler = self.sampler.take().unwrap_or_default();
            let (tx, rx) = mpsc::channel();
            self.sample_rx = Some(rx);
            let ctx = ctx.clone();
            thread::spawn(move || {
                let groups = sampler.sample();
                let _ = tx.send((sampler, groups));
                ctx.request_repaint();
            });
        }
        message
    }

    fn start_close(&mut self, ctx: &egui::Context, c: Confirm) {
        if !self.closing.insert(c.key.clone()) {
            return;
        }
        crate::core::logger::info("apps", format!("Closing {} (force={})", c.key, c.force));
        let (tx, rx) = mpsc::channel();
        self.close_rx.push((c.key.clone(), c.name, rx));
        let ctx = ctx.clone();
        thread::spawn(move || {
            let outcome = if c.force { apps::force_close_app(&c.key) } else { apps::close_app(&c.key) };
            let _ = tx.send(outcome);
            ctx.request_repaint();
        });
    }
}

fn format_memory(bytes: u64) -> String {
    let mb = bytes as f64 / (1024.0 * 1024.0);
    if mb >= 1024.0 { format!("{:.1} GB", mb / 1024.0) } else { format!("{mb:.0} MB") }
}

fn memory_color(bytes: u64) -> Color32 {
    match bytes >> 20 {
        0..=2047 => TEXT_PRIMARY,
        2048..=8191 => NEON_AMBER,
        _ => NEON_RED,
    }
}

fn sort_groups(groups: &mut [&AppGroup], by: SortBy) {
    match by {
        SortBy::Memory => groups.sort_by(|a, b| b.mem_bytes.cmp(&a.mem_bytes)),
        SortBy::Cpu => groups.sort_by(|a, b| b.cpu_pct.total_cmp(&a.cpu_pct).then(b.mem_bytes.cmp(&a.mem_bytes))),
        SortBy::Name => groups.sort_by_key(|g| g.name.to_lowercase()),
    }
}

enum RowAction {
    Toggle,
    AskClose { force: bool },
}

pub fn render_apps_page(app: &mut TotalControlApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    if let Some(msg) = app.apps.refresh(&ctx) {
        app.notify(msg);
    }
    let (used, total) = (app.snapshot.ram_used_gb, app.snapshot.ram_total_gb);
    let page = &mut app.apps;

    ui.label(RichText::new("Apps").size(22.0).strong());
    ui.label(
        RichText::new("Everything an app runs, added up in one row. Click a row to see what is inside.")
            .size(12.5)
            .color(TEXT_SECONDARY),
    );
    ui.add_space(8.0);

    if page.groups.is_empty() {
        card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(RichText::new("Looking at your running apps...").color(TEXT_SECONDARY));
            });
        });
        return;
    }

    let (mut services, mut main): (Vec<&AppGroup>, Vec<&AppGroup>) = page.groups.iter().partition(|g| g.background);
    sort_groups(&mut main, page.sort);
    sort_groups(&mut services, page.sort);
    let max_mem = page.groups.iter().map(|g| g.mem_bytes).max().unwrap_or(1).max(1);
    let cpu_ready = page.samples >= 2;
    let mut action: Option<(String, String, RowAction)> = None;
    let mut sort = page.sort;
    let mut show_background = page.show_background;

    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("{} apps", main.len())).size(15.0).strong());
            ui.label(
                RichText::new(format!("{used:.1} of {total:.0} GB memory in use")).size(12.5).color(TEXT_SECONDARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for (by, label) in [(SortBy::Name, "Name"), (SortBy::Cpu, "Processor"), (SortBy::Memory, "Memory")] {
                    if ui.selectable_label(sort == by, label).clicked() {
                        sort = by;
                    }
                }
                ui.label(RichText::new("Sort by").size(12.0).color(TEXT_MUTED));
            });
        });
    });
    ui.add_space(6.0);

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
            cpu_ready,
            max_mem,
            icon: tex,
        };
        if let Some(a) = app_row(ui, g, &state) {
            action = Some((g.key.clone(), g.name.clone(), a));
        }
        if open {
            process_list(ui, g, cpu_ready);
        }
        ui.add_space(4.0);
    };

    for g in &main {
        draw(ui, g);
    }
    if !services.is_empty() {
        ui.add_space(6.0);
        let sum: u64 = services.iter().map(|g| g.mem_bytes).sum();
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        if resp.clicked() {
            show_background = !show_background;
        }
        let chevron = if show_background { IconKind::ChevronDown } else { IconKind::ChevronRight };
        let col = if resp.hovered() { TEXT_PRIMARY } else { TEXT_SECONDARY };
        paint_icon(ui.painter(), Rect::from_center_size(pos2(rect.left() + 16.0, rect.center().y), vec2(13.0, 13.0)), chevron, col);
        ui.painter().text(
            pos2(rect.left() + 32.0, rect.center().y),
            Align2::LEFT_CENTER,
            format!("Background services ({}) · {}", services.len(), format_memory(sum)),
            FontId::proportional(13.0),
            col,
        );
        if show_background {
            for g in &services {
                draw(ui, g);
            }
        }
    }

    page.sort = sort;
    page.show_background = show_background;
    if let Some((key, name, a)) = action {
        match a {
            RowAction::Toggle => {
                if !page.expanded.remove(&key) {
                    page.expanded.insert(key);
                }
            }
            RowAction::AskClose { force } => page.confirm = Some(Confirm { key, name, force }),
        }
    }
    confirm_dialog(page, &ctx);
}

struct RowState {
    open: bool,
    closing: bool,
    force: bool,
    cpu_ready: bool,
    max_mem: u64,
    icon: Option<egui::TextureId>,
}

fn app_row(ui: &mut Ui, g: &AppGroup, st: &RowState) -> Option<RowAction> {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let mut action = resp.clicked().then_some(RowAction::Toggle);
    if !ui.is_rect_visible(rect) {
        return action;
    }
    let y = rect.center().y;
    let painter = ui.painter().clone();
    let fill = if resp.hovered() || st.open { CARD_BG_ALT } else { CARD_BG };
    let edge = if st.open { NEON_PURPLE.gamma_multiply(0.6) } else { BORDER_SUBTLE };
    painter.rect(rect, CornerRadius::same(10), fill, Stroke::new(1.0_f32, edge), StrokeKind::Inside);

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

    // Fixed columns from the right edge: button, memory, bar, processor
    let button = Rect::from_center_size(pos2(rect.right() - 62.0, y), vec2(100.0, 28.0));
    let mem_x = button.left() - 14.0;
    let bar = Rect::from_min_max(pos2(mem_x - 220.0, y - 3.0), pos2(mem_x - 76.0, y + 3.0));
    let cpu_x = bar.left() - 20.0;

    let name_x = rect.left() + 70.0;
    let names = painter.with_clip_rect(Rect::from_min_max(pos2(name_x, rect.top()), pos2(cpu_x - 60.0, rect.bottom())));
    names.text(pos2(name_x, y - 8.0), Align2::LEFT_CENTER, &g.name, FontId::proportional(14.0), TEXT_PRIMARY);
    let count = if g.procs.len() == 1 { "1 process".into() } else { format!("{} processes", g.procs.len()) };
    names.text(pos2(name_x, y + 10.0), Align2::LEFT_CENTER, count, FontId::proportional(11.0), TEXT_MUTED);

    let cpu = if st.cpu_ready { format!("{:.1}%", g.cpu_pct) } else { "...".into() };
    painter.text(pos2(cpu_x, y), Align2::RIGHT_CENTER, cpu, FontId::proportional(13.0), TEXT_SECONDARY);
    painter.rect_filled(bar, CornerRadius::same(3), theme::TRACK_BG);
    let part = (g.mem_bytes as f32 / st.max_mem as f32).clamp(0.02, 1.0);
    let filled = Rect::from_min_size(bar.min, vec2(bar.width() * part, bar.height()));
    painter.rect_filled(filled, CornerRadius::same(3), theme::lerp_color(NEON_CYAN, NEON_PURPLE, part));
    painter.text(
        pos2(mem_x, y),
        Align2::RIGHT_CENTER,
        format_memory(g.mem_bytes),
        FontId::proportional(14.0),
        memory_color(g.mem_bytes),
    );

    if st.closing {
        painter.text(button.center(), Align2::CENTER_CENTER, "Closing...", FontId::proportional(12.5), TEXT_MUTED);
    } else if g.can_close {
        let (label, col) = if st.force { ("Force close", NEON_RED) } else { ("Close app", TEXT_PRIMARY) };
        if ui.put(button, egui::Button::new(RichText::new(label).size(12.5).color(col))).clicked() {
            action = Some(RowAction::AskClose { force: st.force });
        }
    } else {
        let label = if g.background { "Service" } else { "Protected" };
        painter.text(button.center(), Align2::CENTER_CENTER, label, FontId::proportional(12.0), TEXT_MUTED);
    }
    action
}

fn process_list(ui: &mut Ui, g: &AppGroup, cpu_ready: bool) {
    // Same program many times (browser tabs) reads better with the biggest ones first and a cut-off
    const SHOWN: usize = 25;
    egui::Frame::NONE.inner_margin(egui::Margin { left: 70, right: 14, top: 4, bottom: 6 }).show(ui, |ui| {
        egui::Grid::new(("tc_app_procs", &g.key)).num_columns(4).spacing(vec2(28.0, 3.0)).show(ui, |ui| {
            let small = |s: String, c: Color32| RichText::new(s).size(12.0).color(c);
            for p in g.procs.iter().take(SHOWN) {
                let name = ui.label(small(p.exe.clone(), TEXT_SECONDARY));
                if let Some(path) = &p.path {
                    name.on_hover_text(path);
                }
                ui.label(small(format_memory(p.mem_bytes), TEXT_PRIMARY));
                ui.label(small(if cpu_ready { format!("{:.1}%", p.cpu_pct) } else { "...".into() }, TEXT_SECONDARY));
                ui.label(small(format!("ID {}", p.pid), TEXT_MUTED));
                ui.end_row();
            }
        });
        if g.procs.len() > SHOWN {
            let rest: u64 = g.procs[SHOWN..].iter().map(|p| p.mem_bytes).sum();
            ui.label(
                RichText::new(format!("and {} smaller ones, {} together", g.procs.len() - SHOWN, format_memory(rest)))
                    .size(12.0)
                    .color(TEXT_MUTED),
            );
        }
    });
}

fn confirm_dialog(page: &mut AppsPage, ctx: &egui::Context) {
    let Some(c) = &page.confirm else { return };
    let (title, text, button) = if c.force {
        (
            format!("Force close {}?", c.name),
            "It ends immediately. Anything you have not saved in it is lost.",
            "Force close",
        )
    } else {
        (
            format!("Close {}?", c.name),
            "All its windows are asked to close, the same as clicking X. Save your work first.",
            "Close app",
        )
    };
    let mut answer: Option<bool> = None;
    let modal = egui::Modal::new(egui::Id::new("tc_close_app")).show(ctx, |ui| {
        ui.set_width(340.0);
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
    }

    #[test]
    fn sorting_follows_the_chosen_column() {
        let g = |name: &str, mem: u64, cpu: f32| AppGroup { name: name.into(), mem_bytes: mem, cpu_pct: cpu, ..Default::default() };
        let all = [g("opera", 10, 1.0), g("Claude", 5, 9.0)];
        let order = |by| {
            let mut v: Vec<&AppGroup> = all.iter().collect();
            sort_groups(&mut v, by);
            v[0].name.clone()
        };
        assert_eq!(order(SortBy::Memory), "opera");
        assert_eq!(order(SortBy::Cpu), "Claude");
        assert_eq!(order(SortBy::Name), "Claude");
    }

    /// Draws the page off-screen with real row widths, at the smallest window the app allows.
    #[test]
    fn rows_draw_without_panicking() {
        let ctx = egui::Context::default();
        let group = AppGroup { key: "x".into(), name: "A very long application name ".repeat(6), can_close: true, ..Default::default() };
        let _ = ctx.run(egui::RawInput::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                ui.set_width(860.0);
                for (closing, force) in [(false, false), (true, false), (false, true)] {
                    let st = RowState { open: true, closing, force, cpu_ready: true, max_mem: 1, icon: None };
                    app_row(ui, &group, &st);
                }
                process_list(ui, &group, true);
            });
        });
    }
}
