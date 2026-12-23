//! The look of the Task Manager window: Windows 11's dark colors, fonts and icons. The Apps page
//! inside Total Control draws the same list with `Look::NEON`.

use crate::ui::theme;
use egui::text::{LayoutJob, TextFormat, TextWrapping};
use egui::{Align2, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect, Stroke};
use std::sync::Arc;

#[derive(Debug, Clone, Copy)]
pub struct Look {
    pub row_hover: Color32,
    pub row_open: Color32,
    pub line: Color32,
    /// A use column at rest and at its heaviest.
    pub cell_idle: Color32,
    pub cell_full: Color32,
    pub accent: Color32,
    pub text: Color32,
    pub text_soft: Color32,
    pub text_faint: Color32,
}

impl Look {
    pub const WINDOWS: Self = Self {
        row_hover: Color32::from_rgb(45, 45, 45),
        row_open: Color32::from_rgb(38, 38, 38),
        line: Color32::from_rgb(52, 52, 52),
        cell_idle: Color32::from_rgb(27, 32, 41),
        cell_full: Color32::from_rgb(12, 84, 178),
        accent: ACCENT,
        text: Color32::from_rgb(255, 255, 255),
        text_soft: Color32::from_rgb(205, 205, 205),
        text_faint: Color32::from_rgb(150, 150, 150),
    };
    pub const NEON: Self = Self {
        row_hover: theme::CARD_BG_ALT,
        row_open: theme::CARD_BG,
        line: theme::BORDER_SUBTLE,
        cell_idle: Color32::from_rgb(17, 26, 58),
        cell_full: Color32::from_rgb(38, 92, 200),
        accent: theme::NEON_CYAN,
        text: theme::TEXT_PRIMARY,
        text_soft: theme::TEXT_SECONDARY,
        text_faint: theme::TEXT_MUTED,
    };
}

impl Default for Look {
    fn default() -> Self {
        Self::NEON
    }
}

pub const ACCENT: Color32 = Color32::from_rgb(76, 194, 255);
pub const BG: Color32 = Color32::from_rgb(25, 25, 25);
pub const MENU: Color32 = Color32::from_rgb(32, 32, 32);
pub const SELECTED: Color32 = Color32::from_rgb(45, 45, 45);
pub const CHART_BG: Color32 = Color32::from_rgb(28, 28, 28);

pub const CPU: Color32 = crate::ui::charts::SERIES_CPU;
pub const MEMORY: Color32 = crate::ui::charts::SERIES_RAM;
pub const DISK: Color32 = Color32::from_rgb(38, 190, 176);
pub const NET: Color32 = Color32::from_rgb(222, 98, 138);
pub const NET_SEND: Color32 = Color32::from_rgb(240, 170, 90);
pub const DISK_WRITE: Color32 = Color32::from_rgb(240, 140, 80);
pub const VRAM_USE: Color32 = crate::ui::charts::SERIES_VRAM; // its memory
/// GPU activity, drawn over the memory in the small graph.
pub const GPU_BUSY: Color32 = crate::ui::charts::SERIES_GPU;

/// Characters of Windows' icon font.
pub mod glyph {
    pub const MENU: &str = "\u{E700}";
    pub const PROCESSES: &str = "\u{F246}";
    pub const PERFORMANCE: &str = "\u{E9D9}";
    pub const VRAM: &str = "\u{E950}";
    pub const RUN: &str = "\u{E710}";
    pub const SEARCH: &str = "\u{E721}";
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn icon(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

/// Windows' own fonts, read from this PC. Without them the built-in font is used.
fn fonts() -> FontDefinitions {
    let mut f = FontDefinitions::default();
    let fallback = f.families[&FontFamily::Proportional].clone();
    let folder = std::path::PathBuf::from(std::env::var("SystemRoot").unwrap_or(r"C:\Windows".into())).join("Fonts");
    let mut family = |files: &[&str], family: FontFamily| {
        let mut list = fallback.clone();
        if let Some((file, data)) = files.iter().find_map(|n| Some((*n, std::fs::read(folder.join(n)).ok()?))) {
            f.font_data.insert(file.into(), Arc::new(FontData::from_owned(data)));
            list.insert(0, file.into());
        }
        f.families.insert(family, list);
    };
    family(&["segoeui.ttf"], FontFamily::Proportional);
    family(&["seguisb.ttf", "segoeuib.ttf"], FontFamily::Name("semibold".into()));
    family(&["SegoeIcons.ttf", "segmdl2.ttf"], FontFamily::Name("icons".into()));
    f
}

pub fn apply(ctx: &egui::Context) {
    theme::apply_theme(ctx);
    ctx.set_fonts(fonts());
    let look = Look::WINDOWS;
    ctx.style_mut(|s| {
        let v = &mut s.visuals;
        v.panel_fill = BG;
        v.window_fill = Color32::from_rgb(43, 43, 43);
        v.window_stroke = Stroke::new(1.0_f32, Color32::from_rgb(70, 70, 70));
        v.window_corner_radius = CornerRadius::same(8);
        v.extreme_bg_color = Color32::from_rgb(30, 30, 30);
        v.override_text_color = Some(look.text);
        v.hyperlink_color = ACCENT;
        v.selection.bg_fill = Color32::from_rgb(0, 90, 158);
        v.selection.stroke = Stroke::new(1.0_f32, ACCENT);
        let w = &mut v.widgets;
        for (state, fill, edge) in [
            (&mut w.noninteractive, 43, 58),
            (&mut w.inactive, 51, 66),
            (&mut w.hovered, 60, 84),
            (&mut w.active, 40, 66),
            (&mut w.open, 51, 66),
        ] {
            state.bg_fill = Color32::from_gray(fill);
            state.weak_bg_fill = Color32::from_gray(fill);
            state.bg_stroke = Stroke::new(1.0_f32, Color32::from_gray(edge));
            state.fg_stroke = Stroke::new(1.0_f32, look.text);
            state.corner_radius = CornerRadius::same(4);
            state.expansion = 0.0;
        }
        // The scroll bar takes its color from here; texts have their own
        for (state, gray) in [(&mut v.widgets.inactive, 110), (&mut v.widgets.hovered, 150), (&mut v.widgets.active, 180)] {
            state.fg_stroke.color = Color32::from_gray(gray);
        }
        s.spacing.button_padding = egui::vec2(12.0, 5.0);
        s.spacing.scroll.bar_width = 5.0;
    });
}

/// One line of text that ends in "…" instead of running into its neighbor. Returns where it sits.
pub fn fit_text(p: &Painter, at: Pos2, align: Align2, text: &str, font: FontId, color: Color32, width: f32) -> Rect {
    let mut job = LayoutJob::single_section(text.to_string(), TextFormat::simple(font, color));
    job.wrap = TextWrapping { max_width: width.max(0.0), max_rows: 1, break_anywhere: true, ..Default::default() };
    let galley = p.layout_job(job);
    let rect = align.anchor_size(at, galley.size());
    p.galley(rect.min, galley, color);
    rect
}

/// A dialog with room around its content.
pub fn dialog(ctx: &egui::Context, id: &str) -> egui::Modal {
    egui::Modal::new(egui::Id::new(id)).frame(egui::Frame::popup(&ctx.style()).inner_margin(egui::Margin::same(22)))
}

/// Cancel and the main button, at the bottom right. `Some(true)` for the main one.
pub fn dialog_buttons(ui: &mut egui::Ui, look: Look, main: &str, color: Color32, ready: bool) -> Option<bool> {
    let mut answer = None;
    let size = egui::vec2(96.0, 30.0);
    let row = egui::vec2(ui.available_width(), size.y);
    ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if ui.add(egui::Button::new(egui::RichText::new("Cancel").color(look.text)).min_size(size)).clicked() {
            answer = Some(false);
        }
        let text = egui::RichText::new(main).color(Color32::from_rgb(12, 12, 12));
        if ui.add_enabled(ready, egui::Button::new(text).fill(color).min_size(size)).clicked() {
            answer = Some(true);
        }
    });
    answer
}
