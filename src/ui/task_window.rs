//! The Task Manager window (`TotalControl.exe --tasks`): running apps, performance and
//! "Run new task". Nothing here touches fans, lights or settings.

use crate::core::{logger, run_task, task_manager, usage};
use crate::ui::apps_page::AppsPage;
use crate::ui::look::{self, ACCENT, BG, Look, MENU, SELECTED, glyph};
use crate::ui::perf_page::PerfPage;
use crate::ui::theme::{NEON_AMBER, NEON_RED};
use egui::{Align2, CornerRadius, FontId, Margin, Rect, RichText, Sense, Ui, pos2, vec2};
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::{Duration, Instant};

const LOOK: Look = Look::WINDOWS;
const MESSAGE_TIME: Duration = Duration::from_secs(7);

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Tab {
    #[default]
    Processes,
    Performance,
    Vram,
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
        let modal = look::dialog(ctx, "tc_run_task").show(ctx, |ui| {
            ui.set_width(440.0);
            ui.label(RichText::new("Run new task").size(19.0).color(LOOK.text));
            ui.add_space(6.0);
            let help = "Type the name of a program, folder, document or web address, and Windows will open it.";
            ui.label(RichText::new(help).size(13.5).color(LOOK.text_soft));
            ui.add_space(12.0);
            let edit = egui::TextEdit::singleline(&mut self.command)
                .hint_text(RichText::new("For example: notepad").color(LOOK.text_faint))
                .margin(Margin::symmetric(10, 7))
                .desired_width(f32::INFINITY);
            let field = ui.add(edit);
            if std::mem::take(&mut self.focus) {
                field.request_focus();
            }
            go |= field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            ui.add_space(6.0);
            ui.checkbox(&mut self.as_admin, "Run as administrator");
            if self.as_admin {
                let warning = "It will be able to change anything on this PC. Only for commands you trust.";
                ui.label(RichText::new(warning).size(12.5).color(NEON_AMBER));
            }
            if let Some(e) = &self.error {
                ui.add_space(4.0);
                ui.label(RichText::new(e).size(13.0).color(NEON_RED));
            }
            ui.add_space(18.0);
            let ready = !self.command.trim().is_empty() && self.started.is_none();
            match look::dialog_buttons(ui, LOOK, "Run", ACCENT, ready) {
                Some(true) => go = true,
                Some(false) => self.open = false,
                None => {}
            }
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
    /// This window was ended with End task: Total Control goes too.
    end_all: Arc<AtomicBool>,
}

/// One line of the menu on the left. The button that folds the menu has no name.
fn menu_item(ui: &mut Ui, name: &str, small: bool, active: bool, icon: &str) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    let p = ui.painter();
    if active || resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(4), if active { SELECTED } else { LOOK.row_open });
    }
    if active {
        let mark = Rect::from_min_size(pos2(rect.left(), rect.center().y - 8.0), vec2(3.0, 16.0));
        p.rect_filled(mark, CornerRadius::same(2), ACCENT);
    }
    p.text(pos2(rect.left() + 20.0, rect.center().y), Align2::CENTER_CENTER, icon, look::icon(16.0), LOOK.text);
    if !small {
        p.text(pos2(rect.left() + 42.0, rect.center().y), Align2::LEFT_CENTER, name, FontId::proportional(14.0), LOOK.text);
    }
    let clicked = resp.clicked();
    if small && !name.is_empty() {
        resp.on_hover_text(name);
    }
    clicked
}

/// Icon and text without a frame until the pointer is on it, like Windows' command bar.
fn command_button(ui: &mut Ui, icon: &str, label: &str) -> bool {
    let text = ui.painter().layout_no_wrap(label.into(), FontId::proportional(13.5), LOOK.text);
    let (rect, resp) = ui.allocate_exact_size(vec2(text.size().x + 48.0, 32.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, CornerRadius::same(4), SELECTED);
    }
    p.text(pos2(rect.left() + 18.0, rect.center().y), Align2::CENTER_CENTER, icon, look::icon(15.0), LOOK.text);
    p.galley(pos2(rect.left() + 34.0, rect.center().y - text.size().y / 2.0), text, LOOK.text);
    resp.clicked()
}

impl TaskWindow {
    fn new() -> Self {
        let mut apps = AppsPage::new(task_manager::NET_WINDOW);
        apps.look = LOOK;
        Self { apps, ..Default::default() }
    }

    fn update_figures(&mut self, ctx: &egui::Context) {
        self.perf.refresh(ctx);
        // The app list is only measured while it is on screen
        if matches!(self.tab, Tab::Processes | Tab::Vram) {
            if let Some(msg) = self.apps.refresh(ctx) {
                self.message = Some((msg, Instant::now()));
            }
        }
    }

    fn draw(&mut self, ctx: &egui::Context) {
        self.menu(ctx);

        egui::TopBottomPanel::top("tasks_top")
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(BG).inner_margin(Margin { left: 12, right: 12, top: 8, bottom: 0 }))
            .show(ctx, |ui| {
                let has_list = matches!(self.tab, Tab::Processes | Tab::Vram);
                // A fixed height first, so the title, search and button share one center line
                let row = vec2(ui.available_width(), 32.0);
                ui.allocate_ui_with_layout(row, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.set_min_height(row.y);
                    ui.add_space(4.0);
                    let name = match self.tab {
                        Tab::Processes => "Processes",
                        Tab::Performance => "Performance",
                        Tab::Vram => "VRAM",
                    };
                    ui.label(RichText::new(name).font(look::semibold(15.0)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if command_button(ui, glyph::RUN, "Run new task") {
                            self.run.show_box();
                        }
                        if has_list {
                            self.apps.search_box(ui);
                            ui.label(RichText::new(glyph::SEARCH).font(look::icon(14.0)).color(LOOK.text_faint));
                        }
                    });
                });
                match self.tab {
                    Tab::Processes => {
                        ui.add_space(2.0);
                        // The list below gives up room for its scroll bar; keep the columns lined up with it
                        let width = ui.available_width() - ui.spacing().scroll.allocated_width();
                        self.apps.heading(ui, width);
                    }
                    Tab::Vram => {
                        ui.add_space(4.0);
                        let width = ui.available_width() - ui.spacing().scroll.allocated_width();
                        let gpu = self.perf.latest_gpu().cloned();
                        self.apps.vram_summary(ui, width, gpu.as_ref());
                        ui.add_space(4.0);
                        self.apps.vram_heading(ui, width, gpu.as_ref());
                    }
                    Tab::Performance => {
                        let y = ui.min_rect().bottom() + 6.0;
                        ui.painter().hline(ui.clip_rect().x_range(), y, egui::Stroke::new(1.0_f32, LOOK.line));
                        ui.add_space(8.0);
                    }
                }
            });

        self.message = self.message.take().filter(|(_, at)| at.elapsed() < MESSAGE_TIME);
        if let Some((text, _)) = &self.message {
            egui::TopBottomPanel::bottom("tasks_message")
                .frame(egui::Frame::NONE.fill(SELECTED).inner_margin(Margin::symmetric(14, 8)))
                .show(ctx, |ui| ui.label(RichText::new(text).size(13.0).color(LOOK.text)));
        }

        let frame = egui::Frame::NONE.fill(BG).inner_margin(Margin::symmetric(12, 0));
        egui::CentralPanel::default().frame(frame).show(ctx, |ui| match self.tab {
            Tab::Processes => self.processes(ui),
            Tab::Vram => self.vram(ui),
            Tab::Performance => {
                ui.add_space(4.0);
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
            .exact_width(if small { 52.0 } else { 188.0 })
            .resizable(false)
            .show_separator_line(false)
            .frame(egui::Frame::NONE.fill(MENU).inner_margin(Margin::symmetric(6, 8)))
            .show(ctx, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                if menu_item(ui, "", small, false, glyph::MENU) {
                    self.menu_small = !small;
                }
                let tabs = [
                    (Tab::Processes, "Processes", glyph::PROCESSES),
                    (Tab::Performance, "Performance", glyph::PERFORMANCE),
                    (Tab::Vram, "VRAM", glyph::VRAM),
                ];
                for (tab, name, icon) in tabs {
                    if menu_item(ui, name, small, self.tab == tab, icon) {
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
                self.apps.rows(ui);
                ui.add_space(8.0);
                let help = "Click an app to see the pieces inside it and end just one. Click a heading to sort.";
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new(help).size(12.0).color(LOOK.text_faint));
                });
                ui.add_space(10.0);
            });
    }

    fn vram(&mut self, ui: &mut Ui) {
        let gpu = self.perf.latest_gpu().cloned();
        egui::ScrollArea::vertical()
            .id_salt("tasks_vram_scroll")
            .auto_shrink([false, false])
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
            .show(ui, |ui| {
                self.apps.vram_rows(ui, gpu.as_ref());
                ui.add_space(8.0);
                let help = "Click an app to see which pieces hold VRAM and end just one. Click a heading to sort.";
                ui.horizontal(|ui| {
                    ui.add_space(12.0);
                    ui.label(RichText::new(help).size(12.0).color(LOOK.text_faint));
                });
                ui.add_space(10.0);
            });
    }
}

impl eframe::App for TaskWindow {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        BG.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested()) && crate::core::tray::close_is_end_task() {
            self.end_all.store(true, Ordering::SeqCst);
        }
        self.update_figures(ctx);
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
        .with_inner_size([1240.0, 800.0])
        .with_min_inner_size([1000.0, 520.0])
        .with_icon(icon);
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        #[cfg(windows)]
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::windows::EventLoopBuilderExtWindows;
            builder.with_msg_hook(|msg| {
                crate::core::tray::watch_posted_message(msg);
                false // the window still gets the message
            });
        })),
        ..Default::default()
    };
    let end_all = Arc::new(AtomicBool::new(false));
    let asked = Arc::clone(&end_all);
    let started = eframe::run_native(
        task_manager::TITLE,
        options,
        Box::new(|cc| {
            look::apply(&cc.egui_ctx);
            Ok(Box::new(TaskWindow { end_all: Arc::clone(&asked), ..TaskWindow::new() }))
        }),
    );
    // [X] closes only this window; End task on it ends Total Control too, icon by the clock included
    if end_all.load(Ordering::SeqCst) {
        logger::info("tasks", "End task on the Task Manager window -> ending Total Control");
        crate::core::tray::end_total_control();
    }
    match started {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            logger::error("tasks", format!("The Task Manager window could not open: {e}"));
            ExitCode::from(task_manager::COULD_NOT_OPEN)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_draws_at_its_smallest_size() {
        let mut w = TaskWindow { perf: crate::ui::perf_page::tests::sample_page(), ..TaskWindow::new() };
        w.run.show_box();
        w.run.as_admin = true;
        w.run.error = Some("Windows cannot find it.".into());
        let ctx = egui::Context::default();
        look::apply(&ctx);
        for (small, tab) in [(false, Tab::Processes), (true, Tab::Performance), (false, Tab::Vram), (true, Tab::Vram)] {
            (w.menu_small, w.tab) = (small, tab);
            let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 520.0));
            let _ = ctx.run(egui::RawInput { screen_rect: Some(screen), ..Default::default() }, |ctx| w.draw(ctx));
        }
        assert!(w.run.open && w.run.started.is_none());
    }

    /// Pictures of the window with this PC's real figures, without opening it:
    /// `TC_SHOTS=<folder> cargo test window_pictures -- --ignored`
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn window_pictures() {
        let folder = std::path::PathBuf::from(std::env::var("TC_SHOTS").unwrap());
        let mut w = TaskWindow { perf: crate::ui::perf_page::tests::live_page(25), ..TaskWindow::new() };
        w.apps.measure_for_pictures();
        let ctx = egui::Context::default();
        look::apply(&ctx);
        let mut textures = Default::default();
        let mut shot = |w: &mut TaskWindow, name: &str, size: egui::Vec2, pointer| {
            crate::ui::snapshot::save(&ctx, &mut textures, &folder.join(format!("{name}.png")), size, 1.5, pointer, |ctx| w.draw(ctx));
        };
        let normal = vec2(1240.0, 800.0);
        shot(&mut w, "processes", normal, Some(pos2(500.0, 160.0)));
        shot(&mut w, "all", vec2(1000.0, 2100.0), None);
        let sample = w.apps.sample_app_for_pictures();
        w.apps.open_for_pictures(&sample);
        shot(&mut w, "pieces", normal, Some(pos2(500.0, 260.0)));
        w.run.show_box();
        w.run.as_admin = true;
        shot(&mut w, "run", normal, None);
        w.run.open = false;
        w.apps.ask_for_pictures(&sample);
        shot(&mut w, "ask", normal, None);
        w.apps.cancel_for_pictures();
        w.tab = Tab::Performance;
        for part in ["cpu", "memory", "disk", "net", "gpu"] {
            w.perf.select(part);
            shot(&mut w, part, normal, None);
        }
        shot(&mut w, "gpu-small", vec2(1000.0, 520.0), None);
        shot(&mut w, "gpu-large", vec2(1700.0, 1000.0), None);
        // The same list inside Total Control, with its own colors
        let ctx = egui::Context::default();
        crate::ui::theme::apply_theme(&ctx);
        w.apps.look = Look::NEON;
        w.apps.forget_icons_for_pictures();
        let file = folder.join("inside.png");
        crate::ui::snapshot::save(&ctx, &mut Default::default(), &file, vec2(1000.0, 500.0), 1.5, None, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                let width = ui.available_width();
                w.apps.heading(ui, width);
                w.apps.rows(ui);
            });
        });
    }
}
