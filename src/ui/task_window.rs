//! The Task Manager window (`TotalControl.exe --tasks`): running apps, performance and
//! "Run new task". Nothing here touches fans, lights or settings.

use crate::core::{logger, run_task, task_manager, usage};
use crate::ui::apps_page::AppsPage;
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::perf_page::PerfPage;
use crate::ui::theme::{
    self, BG_DEEP, BG_SIDEBAR, BG_TOPBAR, CARD_BG_ALT, NEON_AMBER, NEON_BLUE, NEON_RED, TEXT_PRIMARY, TEXT_SECONDARY,
};
use egui::{Align2, Color32, CornerRadius, FontId, Margin, Painter, Rect, RichText, Sense, Stroke, Ui, pos2, vec2};
use std::process::ExitCode;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

const MESSAGE_TIME: Duration = Duration::from_secs(7);

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Processes,
    Performance,
}

/// The "Run new task" box.
#[derive(Default)]
struct RunBox {
    open: bool,
    focus: bool,
    command: String,
    as_admin: bool,
    error: Option<String>,
    started: Option<Receiver<Result<(), String>>>,
}

impl RunBox {
    fn show_box(&mut self) {
        // The administrator tick never carries over from the last time
        *self = Self { open: true, focus: true, command: std::mem::take(&mut self.command), ..Default::default() };
    }

    fn start(&mut self, ctx: &egui::Context) {
        if self.command.trim().is_empty() || self.started.is_some() {
            return;
        }
        logger::info("tasks", format!("Run new task (administrator={})", self.as_admin));
        self.error = None;
        let (tx, rx) = mpsc::channel();
        self.started = Some(rx);
        let (ctx, command, as_admin) = (ctx.clone(), self.command.clone(), self.as_admin);
        std::thread::spawn(move || {
            let _ = tx.send(run_task::run(&command, as_admin));
            ctx.request_repaint();
        });
    }

    /// True once, when the task has started.
    fn finished(&mut self) -> bool {
        let result = match self.started.as_ref().map(|rx| rx.try_recv()) {
            Some(Ok(result)) => result,
            Some(Err(TryRecvError::Disconnected)) => Err("It could not be started.".into()),
            _ => return false,
        };
        self.started = None;
        match result {
            Ok(()) => {
                self.open = false;
                true
            }
            Err(e) => {
                self.error = Some(e);
                false
            }
        }
    }

    fn draw(&mut self, ctx: &egui::Context) -> bool {
        let done = self.finished();
        if !self.open {
            return done;
        }
        let mut go = false;
        let modal = egui::Modal::new(egui::Id::new("tc_run_task")).show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(RichText::new("Run new task").size(17.0).strong());
            ui.add_space(4.0);
            let help = "Type the name of a program, folder, document or web address, and Windows will open it.";
            ui.label(RichText::new(help).size(13.0).color(TEXT_SECONDARY));
            ui.add_space(8.0);
            let edit = egui::TextEdit::singleline(&mut self.command).hint_text("For example: notepad").desired_width(f32::INFINITY);
            let field = ui.add(edit);
            if std::mem::take(&mut self.focus) {
                field.request_focus();
            }
            go |= field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.add_space(4.0);
            ui.checkbox(&mut self.as_admin, "Run as administrator");
            if self.as_admin {
                let warning = "It will be able to change anything on this PC. Only for commands you trust.";
                ui.label(RichText::new(warning).size(12.0).color(NEON_AMBER));
            }
            if let Some(e) = &self.error {
                ui.add_space(4.0);
                ui.label(RichText::new(e).size(12.5).color(NEON_RED));
            }
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    self.open = false;
                }
                let ready = !self.command.trim().is_empty() && self.started.is_none();
                go |= ui.add_enabled(ready, egui::Button::new("Run")).clicked();
            });
        });
        if go {
            self.start(ctx);
        } else if modal.should_close() {
            self.open = false;
        }
        done
    }
}

#[derive(Default)]
struct TaskWindow {
    apps: AppsPage,
    perf: PerfPage,
    tab: Tab,
    menu_small: bool,
    run: RunBox,
    message: Option<(String, Instant)>,
}

/// One line of the menu on the left. The button that folds the menu has no name.
fn menu_item(ui: &mut Ui, name: &str, small: bool, active: bool, icon: impl Fn(&Painter, Rect, Color32)) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    let bright = active || resp.hovered();
    if bright {
        p.rect_filled(rect, CornerRadius::same(4), CARD_BG_ALT);
    }
    if active {
        let mark = Rect::from_min_size(pos2(rect.left() + 1.0, rect.center().y - 8.0), vec2(3.0, 16.0));
        p.rect_filled(mark, CornerRadius::same(2), NEON_BLUE);
    }
    let col = if bright { TEXT_PRIMARY } else { TEXT_SECONDARY };
    icon(p, Rect::from_center_size(pos2(rect.left() + 20.0, rect.center().y), vec2(17.0, 17.0)), col);
    if !small {
        p.text(pos2(rect.left() + 42.0, rect.center().y), Align2::LEFT_CENTER, name, FontId::proportional(14.0), col);
    }
    let clicked = resp.clicked();
    if small && !name.is_empty() {
        resp.on_hover_text(name);
    }
    clicked
}

impl TaskWindow {
    fn draw(&mut self, ctx: &egui::Context) {
        self.perf.refresh(ctx);
        // The app list is only measured while it is on screen
        if self.tab == Tab::Processes {
            if let Some(msg) = self.apps.refresh(ctx) {
                self.message = Some((msg, Instant::now()));
            }
        }
        self.menu(ctx);

        egui::TopBottomPanel::top("tasks_top")
            .frame(egui::Frame::NONE.fill(BG_TOPBAR).inner_margin(Margin { left: 14, right: 14, top: 10, bottom: 6 }))
            .show(ctx, |ui| {
                let processes = self.tab == Tab::Processes;
                ui.horizontal(|ui| {
                    ui.label(RichText::new(if processes { "Processes" } else { "Performance" }).size(18.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button("Run new task").clicked() {
                            self.run.show_box();
                        }
                        if processes {
                            self.apps.search_box(ui);
                        }
                    });
                });
                if processes {
                    ui.add_space(4.0);
                    // The list below gives up room for its scroll bar; keep the columns lined up with it
                    let width = ui.available_width() - ui.spacing().scroll.allocated_width();
                    self.apps.heading(ui, width);
                }
            });

        self.message = self.message.take().filter(|(_, at)| at.elapsed() < MESSAGE_TIME);
        if let Some((text, _)) = &self.message {
            egui::TopBottomPanel::bottom("tasks_message")
                .frame(egui::Frame::NONE.fill(CARD_BG_ALT).inner_margin(Margin::symmetric(14, 8)))
                .show(ctx, |ui| ui.label(RichText::new(text).size(13.0).color(TEXT_PRIMARY)));
        }

        let frame = egui::Frame::NONE.fill(BG_DEEP).inner_margin(Margin::symmetric(14, 0));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| match self.tab {
            Tab::Processes => self.processes(ui),
            Tab::Performance => {
                ui.add_space(8.0);
                self.perf.show(ui);
            }
        });
        self.apps.dialogs(ctx);
        if self.run.draw(ctx) {
            self.message = Some(("Started.".into(), Instant::now()));
        }
    }

    fn menu(&mut self, ctx: &egui::Context) {
        let small = self.menu_small;
        egui::SidePanel::left("tasks_menu")
            .exact_width(if small { 56.0 } else { 172.0 })
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(BG_SIDEBAR).inner_margin(Margin::symmetric(8, 8)))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                let bars = |p: &Painter, r: Rect, col: Color32| {
                    for y in [-5.0, 0.0, 5.0] {
                        p.hline(r.left() + 1.0..=r.right() - 1.0, r.center().y + y, Stroke::new(1.5_f32, col));
                    }
                };
                if menu_item(ui, "", small, false, bars) {
                    self.menu_small = !small;
                }
                let tabs = [(Tab::Processes, "Processes", IconKind::Apps), (Tab::Performance, "Performance", IconKind::Chart)];
                for (tab, name, icon) in tabs {
                    if menu_item(ui, name, small, self.tab == tab, |p, r, col| paint_icon(p, r, icon, col)) {
                        self.tab = tab;
                    }
                }
            });
    }

    fn processes(&mut self, ui: &mut Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
                ui.add_space(4.0);
                self.apps.rows(ui);
                ui.add_space(8.0);
                let help = "Click an app to see the pieces inside it and end just one. Click a heading to sort.";
                ui.label(RichText::new(help).size(12.0).color(TEXT_SECONDARY));
                ui.add_space(10.0);
            });
    }
}

impl eframe::App for TaskWindow {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        BG_DEEP.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.draw(ctx);
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        usage::stop_network(task_manager::NET_WINDOW);
        logger::info("tasks", "Task Manager window closed");
    }
}

pub fn run() -> ExitCode {
    if !task_manager::claim_window() {
        return ExitCode::SUCCESS; // the open one was brought to the front
    }
    logger::info("tasks", "Opening the Task Manager window");
    const ICON: usize = 64;
    let icon = egui::IconData { rgba: task_manager::icon_rgba(ICON), width: ICON as u32, height: ICON as u32 };
    let viewport = egui::ViewportBuilder::default()
        .with_title(task_manager::TITLE)
        .with_inner_size([1200.0, 780.0])
        .with_min_inner_size([990.0, 480.0])
        .with_icon(icon);
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    let started = eframe::run_native(
        task_manager::TITLE,
        options,
        Box::new(|cc| {
            theme::apply_theme(&cc.egui_ctx);
            Ok(Box::new(TaskWindow { apps: AppsPage::new(task_manager::NET_WINDOW), ..Default::default() }))
        }),
    );
    match started {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            logger::error("tasks", format!("The Task Manager window could not open: {e}"));
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Draws both tabs and the run box off-screen at the smallest size. Nothing is started or measured.
    #[test]
    fn the_window_draws_at_its_smallest_size() {
        let mut w = TaskWindow { perf: crate::ui::perf_page::tests::sample_page(), ..Default::default() };
        w.run.show_box();
        w.run.as_admin = true;
        w.run.error = Some("Windows cannot find it.".into());
        let ctx = egui::Context::default();
        theme::apply_theme(&ctx);
        for small in [false, true] {
            w.menu_small = small;
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(990.0, 480.0));
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                w.menu(ctx);
                egui::CentralPanel::default().show(ctx, |ui| {
                    let width = ui.available_width();
                    assert!(width >= 760.0, "the list needs 760 points, got {width}");
                    w.apps.heading(ui, width);
                    w.processes(ui);
                    w.perf.show(ui);
                });
                w.run.draw(ctx);
            });
        }
        assert!(w.run.open && w.run.started.is_none());
    }
}
