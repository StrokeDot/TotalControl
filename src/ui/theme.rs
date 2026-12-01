//! Dark-neon visual palette matching the owner's uploaded Total Control mockup.

use egui::{Color32, CornerRadius, Margin, Shadow, Stroke, Style, Visuals};

pub const BG_DEEP: Color32 = Color32::from_rgb(8, 10, 20);
pub const BG_SIDEBAR: Color32 = Color32::from_rgb(12, 15, 29);
pub const BG_TOPBAR: Color32 = Color32::from_rgb(11, 14, 27);
pub const CARD_BG: Color32 = Color32::from_rgb(18, 22, 42);
pub const CARD_BG_ALT: Color32 = Color32::from_rgb(23, 28, 52);
pub const PHONE_BG: Color32 = Color32::from_rgb(15, 19, 38);
pub const BORDER_SUBTLE: Color32 = Color32::from_rgb(38, 45, 80);
#[allow(dead_code)]
pub const BORDER_GLOW_PURPLE: Color32 = Color32::from_rgb(124, 58, 237);
#[allow(dead_code)]
pub const BORDER_GLOW_CYAN: Color32 = Color32::from_rgb(34, 211, 238);

pub const NEON_CYAN: Color32 = Color32::from_rgb(34, 211, 238);
pub const NEON_BLUE: Color32 = Color32::from_rgb(59, 130, 246);
pub const NEON_PURPLE: Color32 = Color32::from_rgb(168, 85, 247);
pub const NEON_PINK: Color32 = Color32::from_rgb(236, 72, 153);
pub const NEON_GREEN: Color32 = Color32::from_rgb(16, 185, 129);
pub const NEON_AMBER: Color32 = Color32::from_rgb(245, 158, 11);
pub const NEON_RED: Color32 = Color32::from_rgb(244, 63, 94);

pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(241, 245, 255);
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(148, 163, 200);
pub const TEXT_MUTED: Color32 = Color32::from_rgb(100, 116, 158);

pub const NAV_ACTIVE_BG: Color32 = Color32::from_rgb(56, 36, 108);
pub const TRACK_BG: Color32 = Color32::from_rgb(31, 38, 68);

pub fn apply_theme(ctx: &egui::Context) {
    let mut visuals = Visuals::dark();
    visuals.window_fill = BG_DEEP;
    visuals.panel_fill = BG_DEEP;
    visuals.extreme_bg_color = Color32::from_rgb(10, 13, 25);
    visuals.faint_bg_color = CARD_BG;
    visuals.override_text_color = Some(TEXT_PRIMARY);

    visuals.widgets.noninteractive.bg_fill = CARD_BG;
    visuals.widgets.noninteractive.weak_bg_fill = CARD_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = CARD_BG_ALT;
    visuals.widgets.inactive.weak_bg_fill = CARD_BG_ALT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(34, 41, 74);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(34, 41, 74);
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, NEON_CYAN);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5_f32, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = NAV_ACTIVE_BG;
    visuals.widgets.active.weak_bg_fill = NAV_ACTIVE_BG;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5_f32, NEON_PURPLE);
    visuals.widgets.active.fg_stroke = Stroke::new(1.5_f32, TEXT_PRIMARY);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = Color32::from_rgba_unmultiplied(168, 85, 247, 72);
    visuals.selection.stroke = Stroke::new(1.0_f32, NEON_PURPLE);
    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.window_stroke = Stroke::new(1.0_f32, BORDER_SUBTLE);
    visuals.window_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: Color32::from_black_alpha(120),
    };

    let mut style = Style::default();
    style.visuals = visuals;
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.slider_width = 160.0;
    // Sleek non-overlapping dark thin scrollbar (never obscures card/banner right borders)
    style.spacing.scroll = egui::style::ScrollStyle {
        floating: false,
        bar_width: 6.0,
        handle_min_length: 28.0,
        bar_inner_margin: 4.0,
        bar_outer_margin: 2.0,
        floating_width: 4.0,
        floating_allocated_width: 0.0,
        foreground_color: true,
        dormant_background_opacity: 0.0,
        active_background_opacity: 0.14,
        interact_background_opacity: 0.28,
        dormant_handle_opacity: 0.18,
        active_handle_opacity: 0.42,
        interact_handle_opacity: 0.70,
    };
    ctx.set_style(style);
}

pub fn card_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(CARD_BG)
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::symmetric(13, 10))
}

pub fn phone_frame() -> egui::Frame {
    egui::Frame::NONE
        .fill(PHONE_BG)
        .stroke(Stroke::NONE)
        .corner_radius(CornerRadius::same(18))
        .inner_margin(Margin::symmetric(14, 12))
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mix = |x: u8, y: u8| -> u8 { (x as f32 + (y as f32 - x as f32) * t).round() as u8 };
    Color32::from_rgb(mix(a.r(), b.r()), mix(a.g(), b.g()), mix(a.b(), b.b()))
}

/// Continuous, seamless 4-stop periodic neon spectrum (`rainbow_at(0.0) == rainbow_at(1.0)` — zero seam!).
pub fn rainbow_at(phase: f32) -> Color32 {
    let p = phase.rem_euclid(1.0);
    if p < 0.25 {
        lerp_color(NEON_CYAN, NEON_BLUE, p / 0.25)
    } else if p < 0.50 {
        lerp_color(NEON_BLUE, NEON_PURPLE, (p - 0.25) / 0.25)
    } else if p < 0.75 {
        lerp_color(NEON_PURPLE, NEON_PINK, (p - 0.50) / 0.25)
    } else {
        lerp_color(NEON_PINK, NEON_CYAN, (p - 0.75) / 0.25)
    }
}
