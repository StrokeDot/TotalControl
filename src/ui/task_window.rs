//! The Task Manager window (`TotalControl.exe --tasks`): only the list of apps, nothing that
//! touches fans, lights or settings.

use crate::core::{logger, task_manager, usage};
use crate::ui::apps_page::AppsPage;
use crate::ui::theme::{self, BG_DEEP, BG_TOPBAR, CARD_BG_ALT, TEXT_PRIMARY, TEXT_SECONDARY};
use egui::{Margin, RichText};
use std::process::ExitCode;
use std::time::{Duration, Instant};

const MESSAGE_TIME: Duration = Duration::from_secs(7);

struct TaskWindow {
    apps: AppsPage,
    message: Option<(String, Instant)>,
}

impl TaskWindow {
    fn draw(&mut self, ctx: &egui::Context) {
        if let Some(msg) = self.apps.refresh(ctx) {
            self.message = Some((msg, Instant::now()));
        }
        let side = Margin::symmetric(14, 0);
        egui::TopBottomPanel::top("tasks_top")
            .frame(egui::Frame::NONE.fill(BG_TOPBAR).inner_margin(Margin { left: 14, right: 14, top: 10, bottom: 6 }))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Task Manager").size(18.0).strong());
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.apps.search_box(ui));
                });
                ui.add_space(4.0);
                // The list below gives up room for its scroll bar; keep the columns lined up with it
                let width = ui.available_width() - ui.spacing().scroll.allocated_width();
                self.apps.heading(ui, width);
            });

        self.message = self.message.take().filter(|(_, at)| at.elapsed() < MESSAGE_TIME);
        if let Some((text, _)) = &self.message {
            egui::TopBottomPanel::bottom("tasks_message")
                .frame(egui::Frame::NONE.fill(CARD_BG_ALT).inner_margin(Margin::symmetric(14, 8)))
                .show(ctx, |ui| ui.label(RichText::new(text).size(13.0).color(TEXT_PRIMARY)));
        }

        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(BG_DEEP).inner_margin(side)).show(ctx, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysVisible)
                .show(ui, |ui| {
                    ui.add_space(8.0);
                    self.apps.rows(ui);
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Click an app to see what is inside it. Click a heading to sort.")
                            .size(12.0)
                            .color(TEXT_SECONDARY),
                    );
                    ui.add_space(10.0);
                });
        });
        self.apps.dialogs(ctx);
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
        .with_inner_size([1040.0, 760.0])
        .with_min_inner_size([800.0, 420.0])
        .with_icon(icon);
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    let started = eframe::run_native(
        task_manager::TITLE,
        options,
        Box::new(|cc| {
            theme::apply_theme(&cc.egui_ctx);
            Ok(Box::new(TaskWindow { apps: AppsPage::new(task_manager::NET_WINDOW), message: None }))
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
