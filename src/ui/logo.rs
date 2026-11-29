//! Embedded owner Total Control logo, glowing aurora waves, animated multi-fan turbines,
//! architectural dark-glass MSI motherboard preview, 3D angled clickable DDR5 RAM sticks,
//! custom neon sliders, and color controls closely matching the owner's mockup.

use crate::core::hardware::DetectedRamStick;
use crate::core::rgb::{RgbEffect, ZoneLightingConfig};
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::theme::{
    self, BORDER_SUBTLE, NEON_CYAN, NEON_PINK, NEON_PURPLE, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY, TRACK_BG, lerp_color, rainbow_at,
};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, Vec2, pos2, vec2};

const LOGO_PNG_BYTES: &[u8] = include_bytes!("../../assets/logo.png");

/// Decodes the owner's embedded PNG logo into a crisp 64x64 RGBA window/taskbar icon.
pub fn build_window_icon() -> egui::IconData {
    if let Ok(img) = image::load_from_memory(LOGO_PNG_BYTES) {
        let resized = img
            .resize_exact(64, 64, image::imageops::FilterType::Lanczos3)
            .to_rgba8();
        return egui::IconData {
            rgba: resized.into_raw(),
            width: 64,
            height: 64,
        };
    }
    egui::IconData {
        rgba: vec![0u8; 32 * 32 * 4],
        width: 32,
        height: 32,
    }
}

/// Loads the owner's embedded PNG logo as a smooth GPU texture for headers and icons.
pub fn load_logo_texture(ctx: &egui::Context) -> TextureHandle {
    let color_image = if let Ok(img) = image::load_from_memory(LOGO_PNG_BYTES) {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
    } else {
        egui::ColorImage::new([32, 32], Color32::TRANSPARENT)
    };
    ctx.load_texture("total_control_logo", color_image, egui::TextureOptions::LINEAR)
}

/// Paints the owner's logo texture inside `rect` with a subtle neon glow behind it.
pub fn paint_logo_image(painter: &Painter, rect: Rect, tex: &TextureHandle, with_glow: bool) {
    if with_glow {
        let c = rect.center();
        let r = rect.width().min(rect.height()) * 0.56;
        painter.circle_filled(c, r * 1.15, Color32::from_rgba_unmultiplied(168, 85, 247, 26));
        painter.circle_filled(
            c + vec2(r * 0.16, r * 0.12),
            r * 0.78,
            Color32::from_rgba_unmultiplied(34, 211, 238, 24),
        );
    }
    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

/// Paints a flowing neon aurora wave across the center-right of the hero banner,
/// matching the luminous cyan-green-purple-pink wave in the owner's mockup.
pub fn paint_header_ribbon(painter: &Painter, rect: Rect, time: f64) {
    let steps = 64usize;
    let t = (time * 0.24) as f32;
    let start_x = rect.left() + rect.width() * 0.28;
    let span_w = (rect.right() - start_x).max(60.0);

    for layer in 0..4 {
        let mut pts = Vec::with_capacity(steps + 1);
        let y_off = (layer as f32 - 1.5) * 6.5;
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = start_x + u * span_w;
            let wave = ((u * 4.2 - t * 2.0 + layer as f32 * 0.55).sin() * 14.0)
                + ((u * 1.9 + t * 1.1).cos() * 6.0);
            let y = rect.center().y + y_off + wave;
            pts.push(pos2(x, y));
        }
        for i in 0..steps {
            let u = i as f32 / steps as f32;
            let fade = (u / 0.24).clamp(0.0, 1.0) * ((1.0 - u) / 0.12).clamp(0.0, 1.0);
            let mut col = rainbow_at(u * 0.92 + t * 0.15 + layer as f32 * 0.12);
            let (base_alpha, width) = match layer {
                0 => (26.0, 22.0_f32),
                1 => (48.0, 11.0_f32),
                2 => (125.0, 3.2_f32),
                _ => (78.0, 5.5_f32),
            };
            let alpha = (base_alpha * fade) as u8;
            col = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha);
            painter.line_segment([pts[i], pts[i + 1]], Stroke::new(width, col));
        }
    }
}

/// Paints the signature soft neon aurora ribbon in the bottom-left of the sidebar (matching mockup).
pub fn paint_sidebar_aurora(painter: &Painter, rect: Rect, time: f64) {
    let steps = 32usize;
    let t = (time * 0.22) as f32;
    let base_y = rect.bottom() - 78.0;
    for layer in 0..3 {
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = rect.left() + u * rect.width();
            let diag = (1.0 - u) * 34.0;
            let wave = ((u * 3.8 + t * 1.8 + layer as f32 * 0.7).sin()) * 11.0;
            let y = base_y + diag + (layer as f32 - 1.0) * 11.0 + wave;
            pts.push(pos2(x, y));
        }
        for i in 0..steps {
            let u = i as f32 / steps as f32;
            let fade = ((1.0 - u) / 0.35).clamp(0.0, 1.0) * (0.55 + 0.45 * u);
            let col = rainbow_at(0.10 + u * 0.75 + layer as f32 * 0.18 + t * 0.1);
            let (alpha, width) = match layer {
                0 => ((26.0 * fade) as u8, 22.0_f32),
                1 => ((68.0 * fade) as u8, 7.0_f32),
                _ => ((115.0 * fade) as u8, 2.2_f32),
            };
            painter.line_segment(
                [pts[i], pts[i + 1]],
                Stroke::new(width, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha)),
            );
        }
    }
}

/// Draws an individual animated neon fan turbine spinning proportionally to its live RPM.
pub fn paint_mini_fan(
    painter: &Painter,
    rect: Rect,
    time: f64,
    rpm: u32,
    duty_pct: f32,
    accent: Color32,
) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.45;

    // Soft layered neon halo behind outer ring
    painter.circle_filled(
        c,
        r * 1.12,
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 14),
    );
    painter.circle_filled(
        c,
        r * 1.02,
        Color32::from_rgba_unmultiplied(NEON_PURPLE.r(), NEON_PURPLE.g(), NEON_PURPLE.b(), 16),
    );

    // Background dark track ring
    painter.circle_stroke(c, r, Stroke::new(3.4_f32, Color32::from_rgb(24, 30, 56)));

    // Glowing cyan-to-purple gradient ring around the outer fan shroud
    let segs = 32usize;
    let active_segs = ((duty_pct.clamp(0.0, 100.0) / 100.0) * segs as f32).round() as usize;
    let start_ang = -std::f32::consts::FRAC_PI_2;
    for i in 0..active_segs.max(2) {
        let f0 = i as f32 / segs as f32;
        let f1 = (i + 1) as f32 / segs as f32;
        let a0 = start_ang + f0 * std::f32::consts::TAU;
        let a1 = start_ang + f1 * std::f32::consts::TAU;
        let p0 = pos2(c.x + a0.cos() * r, c.y + a0.sin() * r);
        let p1 = pos2(c.x + a1.cos() * r, c.y + a1.sin() * r);
        let col = lerp_color(accent, NEON_PURPLE, f0);
        painter.line_segment(
            [p0, p1],
            Stroke::new(6.0_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 36)),
        );
        painter.line_segment([p0, p1], Stroke::new(3.2_f32, col));
    }

    // Inner dark recessed fan housing
    painter.circle_filled(c, r * 0.80, Color32::from_rgb(10, 14, 28));

    // Spinning sculpted metallic turbine blades (speed scales smoothly with real RPM)
    let speed = if rpm == 0 {
        0.0
    } else {
        1.15 + ((rpm as f32) / 560.0).clamp(0.35, 6.4)
    };
    let rot = (time as f32) * speed;
    let blade_count = 7;
    for i in 0..blade_count {
        let ang = rot + (i as f32 / blade_count as f32) * std::f32::consts::TAU;
        let base_a = pos2(c.x + ang.cos() * (r * 0.22), c.y + ang.sin() * (r * 0.22));
        let mid = pos2(
            c.x + (ang + 0.44).cos() * (r * 0.50),
            c.y + (ang + 0.44).sin() * (r * 0.50),
        );
        let tip = pos2(c.x + (ang + 0.14).cos() * (r * 0.74), c.y + (ang + 0.14).sin() * (r * 0.74));
        let col = lerp_color(
            Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 195),
            Color32::from_rgb(76, 62, 146),
            0.35 + 0.45 * (i as f32 / blade_count as f32),
        );
        painter.add(Shape::convex_polygon(vec![base_a, mid, tip], col, Stroke::NONE));
    }

    // Center brushed dark hub with crisp rim highlight
    painter.circle_filled(c, r * 0.24, Color32::from_rgb(20, 26, 48));
    painter.circle_stroke(c, r * 0.24, Stroke::new(1.3_f32, accent));
}

/// Applies a user-picked RGB color to a lighting zone, automatically switching
/// rainbow-only effects (like SpectrumCycle / RainbowWave / Off) to `Static`
/// so the chosen color is IMMEDIATELY visible on screen and on hardware.
pub fn apply_picked_color(zone: &mut ZoneLightingConfig, new_color: [u8; 3]) {
    zone.color = new_color;
    zone.enabled = true;
    if !zone.effect.uses_custom_color() {
        zone.effect = RgbEffect::Static;
    }
}

/// Evaluates the live rendered RGB color for a segment at normalized `phase` (`0.0..=1.0`).
/// Supports ALL `RgbEffect` variants faithfully (including `Flashing`, `Meteor`, `ColorWave`, `ColorShift`).
pub fn live_zone_color(cfg: &ZoneLightingConfig, phase: f32, time: f64) -> Color32 {
    if !cfg.enabled || cfg.effect == RgbEffect::Off {
        return Color32::from_rgb(36, 42, 66);
    }
    let speed = 0.35 + (cfg.speed as f32 / 100.0) * 2.4;
    let t = (time as f32) * speed;
    let primary = Color32::from_rgb(cfg.color[0], cfg.color[1], cfg.color[2]);
    let secondary = Color32::from_rgb(cfg.color2[0], cfg.color2[1], cfg.color2[2]);

    let raw = match cfg.effect {
        RgbEffect::Off => Color32::from_rgb(36, 42, 66),
        RgbEffect::Static => primary,
        RgbEffect::Breathing => {
            let pulse = 0.28 + 0.72 * (0.5 + 0.5 * (t * 2.2).sin());
            scale_c32(primary, pulse)
        }
        RgbEffect::Flashing => {
            // Crisp strobe using the user's selected color (not rainbow!)
            let wave = (t * 3.8).sin();
            let pulse = if wave >= 0.0 { 1.0 } else { 0.16 };
            scale_c32(primary, pulse)
        }
        RgbEffect::ColorWave => {
            let mix = 0.5 + 0.5 * (t * 2.0 + phase * std::f32::consts::TAU).sin();
            lerp_color(primary, secondary, mix)
        }
        RgbEffect::Meteor => {
            let head = (t * 0.75).rem_euclid(1.0);
            let dist = (phase.rem_euclid(1.0) - head).rem_euclid(1.0);
            let tail = (1.0 - dist * 2.8).clamp(0.18, 1.0);
            lerp_color(scale_c32(secondary, 0.25), primary, tail)
        }
        RgbEffect::SpectrumCycle => rainbow_at(t * 0.18),
        RgbEffect::ColorShift => {
            let pulse = 0.45 + 0.55 * (0.5 + 0.5 * (t * 1.8).sin());
            scale_c32(rainbow_at(t * 0.14), pulse)
        }
        RgbEffect::RainbowWave => rainbow_at(phase + t * 0.24),
    };

    let b = (cfg.brightness as f32 / 100.0).clamp(0.15, 1.0);
    scale_c32(raw, b)
}

fn scale_c32(c: Color32, f: f32) -> Color32 {
    let f = f.clamp(0.0, 1.0);
    Color32::from_rgb(
        (c.r() as f32 * f).round() as u8,
        (c.g() as f32 * f).round() as u8,
        (c.b() as f32 * f).round() as u8,
    )
}

/// Architectural dark-metallic MSI PRO B760M-A motherboard scene inspired directly by the mockup:
/// glowing angled VRM RGB accent strip on left, layered dark metallic shroud, glowing Total Control
/// CPU block in center, and subtle DIMM slot reflections on the right.
pub fn paint_motherboard_preview(
    painter: &Painter,
    rect: Rect,
    cfg: &ZoneLightingConfig,
    time: f64,
    logo_tex: &TextureHandle,
) {
    // Deep recessed obsidian case chamber
    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(9, 12, 24));
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, Color32::from_rgb(44, 54, 92)),
        egui::StrokeKind::Inside,
    );

    let w = rect.width();
    let h = rect.height();
    let p = |fx: f32, fy: f32| pos2(rect.left() + w * fx, rect.top() + h * fy);

    // Ambient atmospheric RGB glow behind the left VRM & center CPU block
    let vrm_glow = live_zone_color(cfg, 0.25, time);
    let cpu_glow = live_zone_color(cfg, 0.55, time);
    painter.circle_filled(
        p(0.24, 0.48),
        h * 0.42,
        Color32::from_rgba_unmultiplied(vrm_glow.r(), vrm_glow.g(), vrm_glow.b(), 26),
    );
    painter.circle_filled(
        p(0.60, 0.50),
        h * 0.36,
        Color32::from_rgba_unmultiplied(cpu_glow.r(), cpu_glow.g(), cpu_glow.b(), 22),
    );

    // Subtle vertical dark architectural PCB grooves
    for gx in [0.12, 0.38, 0.44, 0.78, 0.85, 0.91] {
        painter.line_segment(
            [p(gx, 0.08), p(gx, 0.92)],
            Stroke::new(1.5_f32, Color32::from_rgb(20, 25, 44)),
        );
    }

    // Left VRM brushed dark metallic armor plate
    let left_vrm = Rect::from_min_max(p(0.08, 0.08), p(0.36, 0.92));
    painter.rect_filled(left_vrm, CornerRadius::same(4), Color32::from_rgb(18, 22, 38));
    painter.rect_stroke(
        left_vrm,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, Color32::from_rgb(42, 52, 86)),
        egui::StrokeKind::Inside,
    );

    // Signature angled luminous VRM RGB strip (matching the diagonal neon VRM bar in the mockup!)
    let vrm_pts = [
        p(0.19, 0.14),
        p(0.19, 0.64),
        p(0.33, 0.86),
    ];
    let segs = 10usize;
    for seg in 0..segs {
        let u0 = seg as f32 / segs as f32;
        let u1 = (seg + 1) as f32 / segs as f32;
        let interp = |u: f32| -> Pos2 {
            if u < 0.62 {
                let k = u / 0.62;
                pos2(
                    vrm_pts[0].x + (vrm_pts[1].x - vrm_pts[0].x) * k,
                    vrm_pts[0].y + (vrm_pts[1].y - vrm_pts[0].y) * k,
                )
            } else {
                let k = (u - 0.62) / 0.38;
                pos2(
                    vrm_pts[1].x + (vrm_pts[2].x - vrm_pts[1].x) * k,
                    vrm_pts[1].y + (vrm_pts[2].y - vrm_pts[1].y) * k,
                )
            }
        };
        let a = interp(u0);
        let b = interp(u1);
        let col = live_zone_color(cfg, u0 * 0.8, time);
        painter.line_segment(
            [a, b],
            Stroke::new(8.5_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 44)),
        );
        painter.line_segment([a, b], Stroke::new(3.8_f32, col));
        painter.line_segment(
            [a, b],
            Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 130)),
        );
    }

    // Center dark-glass CPU cooler block with illuminated Total Control logo
    let block = Rect::from_min_max(p(0.45, 0.22), p(0.76, 0.78));
    painter.rect_filled(block, CornerRadius::same(7), Color32::from_rgb(13, 17, 34));
    painter.rect_stroke(
        block,
        CornerRadius::same(7),
        Stroke::new(1.3_f32, Color32::from_rgba_unmultiplied(cpu_glow.r(), cpu_glow.g(), cpu_glow.b(), 145)),
        egui::StrokeKind::Inside,
    );
    paint_logo_image(painter, block.shrink(5.5), logo_tex, true);

    // Subtle glowing top & bottom ARGB header accents
    let top_col = live_zone_color(cfg, 0.15, time);
    painter.line_segment(
        [p(0.42, 0.11), p(0.82, 0.11)],
        Stroke::new(2.2_f32, Color32::from_rgba_unmultiplied(top_col.r(), top_col.g(), top_col.b(), 180)),
    );
    for i in 0..6 {
        let u0 = i as f32 / 6.0;
        let u1 = (i + 1) as f32 / 6.0;
        let c = live_zone_color(cfg, 0.3 + u0 * 0.7, time);
        painter.line_segment(
            [p(0.42 + u0 * 0.50, 0.90), p(0.42 + u1 * 0.50 - 0.01, 0.90)],
            Stroke::new(2.8_f32, c),
        );
    }

    // Subtle right-side DIMM reflections
    for s in 0..2 {
        let fx = 0.84 + s as f32 * 0.065;
        let rc = live_zone_color(cfg, 0.7 + s as f32 * 0.2, time);
        painter.line_segment(
            [p(fx, 0.18), p(fx, 0.80)],
            Stroke::new(2.2_f32, Color32::from_rgba_unmultiplied(rc.r(), rc.g(), rc.b(), 120)),
        );
    }
}

/// Interactive 3D-angled glowing DDR5 RAM preview inspired directly by the owner's mockup!
/// Shows ONLY the exact sticks reported by the motherboard SMBIOS (e.g., 2 sticks: DIMMA2 & DIMMB2 —
/// never fake extra sticks or empty dummy slots). Clicking any 3D stick selects it with a glowing
/// animated border, sweeping light pulse along its top diffuser, and crisp slot badge.
/// Returns `true` if the user clicked a stick to select it.
pub fn interactive_ram_preview(
    ui: &mut egui::Ui,
    size: Vec2,
    detected_sticks: &[DetectedRamStick],
    sticks: &[ZoneLightingConfig],
    synced_cfg: &ZoneLightingConfig,
    sync_all: bool,
    selected_stick: &mut usize,
    time: f64,
) -> bool {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let painter = ui.painter();

    // Deep obsidian recessed studio bay
    painter.rect_filled(rect, CornerRadius::same(10), Color32::from_rgb(8, 11, 22));
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, Color32::from_rgb(44, 54, 92)),
        egui::StrokeKind::Inside,
    );

    let count = sticks.len().clamp(1, 4);
    if *selected_stick >= count {
        *selected_stick = 0;
    }

    let w = rect.width();
    let h = rect.height();
    let pointer_pos = ui.input(|i| i.pointer.hover_pos());

    // Build 3D isometric angled geometry for each installed stick (stacked back-to-front like the mockup!)
    // Each stick tilts diagonally upward-right (from lower-left to upper-right) with a glowing top diffuser bar
    // and dark brushed metallic heatspreader face underneath.
    struct StickGeom {
        idx: usize,
        p0: Pos2, // top-left of diffuser
        p1: Pos2, // top-right of diffuser
        body_h: f32,
        diff_w: f32,
        hit_poly: [Pos2; 4],
    }

    let mut geoms = Vec::with_capacity(count);
    let tilt_dy = -(h * 0.25); // dramatic upward-right 3D perspective angle
    let x_start_base = rect.left() + w * 0.11;
    let x_len = w * 0.74;
    let body_h = match count {
        1 => h * 0.28,
        2 => h * 0.22,
        3 => h * 0.17,
        _ => h * 0.14,
    };
    let diff_w = match count {
        1 => (h * 0.11).clamp(6.0, 12.0),
        2 => (h * 0.09).clamp(5.5, 10.5),
        _ => (h * 0.075).clamp(4.5, 8.5),
    };

    for idx in 0..count {
        let frac = if count == 1 {
            0.5
        } else {
            idx as f32 / (count - 1) as f32
        };
        // Spread back-to-front diagonally down and slightly right (matching mockup's perspective stack)
        let x0 = x_start_base + frac * (w * 0.09);
        let y_top_band = rect.top() + h * 0.34;
        let y_bot_band = rect.top() + h * 0.66;
        let y0 = if count == 1 {
            rect.top() + h * 0.52
        } else {
            y_top_band + frac * (y_bot_band - y_top_band)
        };
        let p0 = pos2(x0, y0);
        let p1 = pos2((x0 + x_len).min(rect.right() - 8.0), y0 + tilt_dy);

        let hit_poly = [
            pos2(p0.x - 4.0, p0.y - diff_w * 0.9),
            pos2(p1.x + 4.0, p1.y - diff_w * 0.9),
            pos2(p1.x + 4.0, p1.y + body_h + 3.0),
            pos2(p0.x - 4.0, p0.y + body_h + 3.0),
        ];
        geoms.push(StickGeom {
            idx,
            p0,
            p1,
            body_h,
            diff_w,
            hit_poly,
        });
    }

    // Hit-test front-to-back (so foreground stick wins overlap cleanly)
    let mut hovered_idx: Option<usize> = None;
    if let Some(pt) = pointer_pos {
        for g in geoms.iter().rev() {
            if point_in_quad(pt, &g.hit_poly) {
                hovered_idx = Some(g.idx);
                break;
            }
        }
    }

    let mut selection_changed = false;
    if resp.clicked() {
        if let Some(hidx) = hovered_idx {
            *selected_stick = hidx;
            selection_changed = true;
        }
    }
    if hovered_idx.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    // Soft ambient neon floor reflection inside the studio bay
    for g in &geoms {
        let cfg = if sync_all { synced_cfg } else { &sticks[g.idx] };
        let ambient = live_zone_color(cfg, g.idx as f32 * 0.35 + 0.4, time);
        let mid = pos2((g.p0.x + g.p1.x) * 0.5, (g.p0.y + g.p1.y) * 0.5);
        painter.circle_filled(
            mid,
            (w * 0.32).min(h * 0.48),
            Color32::from_rgba_unmultiplied(ambient.r(), ambient.g(), ambient.b(), 20),
        );
    }

    // Paint sticks back-to-front for crisp 3D depth occlusion!
    for g in &geoms {
        let cfg = if sync_all { synced_cfg } else { &sticks[g.idx] };
        let is_selected = !sync_all && *selected_stick == g.idx;
        let is_hovered = hovered_idx == Some(g.idx);
        let pulse = 0.5 + 0.5 * ((time as f32) * 5.0).sin();

        let p0 = g.p0;
        let p1 = g.p1;
        let b0 = pos2(p0.x, p0.y + g.body_h);
        let b1 = pos2(p1.x, p1.y + g.body_h);
        let end_dx = 6.5_f32;
        let end_dy = 3.0_f32;

        // 1. Selected / hovered luminous outer 3D aura
        if is_selected {
            let rim_col = lerp_color(NEON_CYAN, NEON_PINK, pulse);
            let glow_poly = vec![
                pos2(p0.x - 4.0, p0.y - g.diff_w * 0.85),
                pos2(p1.x + 4.0, p1.y - g.diff_w * 0.85),
                pos2(b1.x + 4.0, b1.y + 4.0),
                pos2(b0.x - 4.0, b0.y + 4.0),
            ];
            painter.add(Shape::convex_polygon(
                glow_poly.clone(),
                Color32::from_rgba_unmultiplied(34, 211, 238, (22.0 + pulse * 30.0) as u8),
                Stroke::new(1.8_f32, rim_col),
            ));
        } else if is_hovered {
            let hover_poly = vec![
                pos2(p0.x - 3.0, p0.y - g.diff_w * 0.7),
                pos2(p1.x + 3.0, p1.y - g.diff_w * 0.7),
                pos2(b1.x + 3.0, b1.y + 2.0),
                pos2(b0.x - 3.0, b0.y + 2.0),
            ];
            painter.add(Shape::convex_polygon(
                hover_poly,
                Color32::from_rgba_unmultiplied(168, 85, 247, 18),
                Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(200, 220, 255, 165)),
            ));
        }

        // 2. Dark metallic brushed aluminum side heatspreader face (3D beveled parallelogram)
        let left_col = live_zone_color(cfg, g.idx as f32 * 0.25 + 0.15, time);
        let right_col = live_zone_color(cfg, g.idx as f32 * 0.25 + 0.85, time);
        let side_poly = vec![p0, p1, b1, b0];
        painter.add(Shape::convex_polygon(
            side_poly,
            Color32::from_rgb(17, 22, 40),
            Stroke::new(
                1.0_f32,
                if is_selected {
                    NEON_CYAN
                } else {
                    Color32::from_rgb(54, 66, 108)
                },
            ),
        ));

        // 3D front-left thickness end-cap for authentic volumetric depth
        let cap_poly = vec![
            pos2(p0.x - end_dx, p0.y + end_dy),
            p0,
            b0,
            pos2(b0.x - end_dx, b0.y + end_dy),
        ];
        painter.add(Shape::convex_polygon(
            cap_poly,
            Color32::from_rgb(11, 14, 28),
            Stroke::new(1.0_f32, Color32::from_rgb(42, 52, 86)),
        ));

        // Sculpted T-Force / Delta geometric heatspreader bevel lines + colored metallic sheen
        let bevel_a = pos2(p0.x + (p1.x - p0.x) * 0.10, p0.y + (p1.y - p0.y) * 0.10 + g.body_h * 0.45);
        let bevel_b = pos2(p0.x + (p1.x - p0.x) * 0.88, p0.y + (p1.y - p0.y) * 0.88 + g.body_h * 0.45);
        painter.line_segment(
            [bevel_a, bevel_b],
            Stroke::new(
                1.4_f32,
                Color32::from_rgba_unmultiplied(left_col.r(), left_col.g(), left_col.b(), 85),
            ),
        );
        // Subtle metallic specular notch near center of heatspreader
        let mid_top = pos2((p0.x + p1.x) * 0.5, (p0.y + p1.y) * 0.5 + g.body_h * 0.25);
        let mid_bot = pos2(mid_top.x - 5.0, mid_top.y + g.body_h * 0.55);
        painter.line_segment(
            [mid_top, mid_bot],
            Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(right_col.r(), right_col.g(), right_col.b(), 110)),
        );

        // 3. Thick luminous 12-segment RGB diffuser bar along the entire top ridge!
        let segs = 12usize;
        for s in 0..segs {
            let u0 = s as f32 / segs as f32;
            let u1 = (s + 1) as f32 / segs as f32;
            let a = pos2(p0.x + (p1.x - p0.x) * u0, p0.y + (p1.y - p0.y) * u0);
            let b = pos2(p0.x + (p1.x - p0.x) * u1, p0.y + (p1.y - p0.y) * u1);
            let col = live_zone_color(cfg, g.idx as f32 * 0.28 + u0 * 0.72, time);

            // Outer soft neon bloom
            painter.line_segment(
                [a, b],
                Stroke::new(
                    g.diff_w * 2.3,
                    Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 34),
                ),
            );
            // Mid vivid diffuser glow
            painter.line_segment([a, b], Stroke::new(g.diff_w, col));
            // Hot bright specular core line along top edge of light bar
            let hot = lerp_color(col, Color32::WHITE, 0.52);
            painter.line_segment(
                [pos2(a.x, a.y - g.diff_w * 0.16), pos2(b.x, b.y - g.diff_w * 0.16)],
                Stroke::new((g.diff_w * 0.28).max(1.3), hot),
            );
        }

        // 4. Animated luminous traveling selection highlight along the selected stick's diffuser!
        if is_selected {
            let sweep = ((time as f32) * 0.95).rem_euclid(1.0);
            let u0 = (sweep - 0.11).clamp(0.0, 1.0);
            let u1 = (sweep + 0.11).clamp(0.0, 1.0);
            let sa = pos2(p0.x + (p1.x - p0.x) * u0, p0.y + (p1.y - p0.y) * u0);
            let sb = pos2(p0.x + (p1.x - p0.x) * u1, p0.y + (p1.y - p0.y) * u1);
            painter.line_segment(
                [sa, sb],
                Stroke::new(
                    g.diff_w * 0.85,
                    Color32::from_rgba_unmultiplied(255, 255, 255, 225),
                ),
            );
        }

        // 5. Crisp floating slot tag on the right edge of each stick (e.g., "A2", "B2")
        let slot_tag = detected_sticks
            .get(g.idx)
            .map(|d| short_badge_label(&d.slot_name, g.idx))
            .unwrap_or_else(|| format!("S{}", g.idx + 1));
        let tag_pos = pos2(b1.x - 2.0, b1.y - g.body_h * 0.35);
        painter.text(
            tag_pos,
            egui::Align2::RIGHT_CENTER,
            slot_tag,
            egui::FontId::proportional(if h > 130.0 { 11.5 } else { 9.5 }),
            if is_selected { NEON_CYAN } else { TEXT_SECONDARY },
        );
    }

    // Subtle bottom-left status caption inside the studio bay
    let caption = if sync_all {
        format!("{count} Sticks · Synced")
    } else {
        let active_slot = detected_sticks
            .get(*selected_stick)
            .map(|d| format!("{} · {} GB", d.slot_name, d.capacity_gb))
            .unwrap_or_else(|| format!("Stick {}", *selected_stick + 1));
        format!("Selected: {active_slot}")
    };
    painter.text(
        pos2(rect.left() + 8.0, rect.bottom() - 8.5),
        egui::Align2::LEFT_CENTER,
        caption,
        egui::FontId::proportional(if h > 130.0 { 11.0 } else { 9.5 }),
        if sync_all { TEXT_MUTED } else { NEON_CYAN },
    );

    selection_changed
}

fn short_badge_label(slot_name: &str, idx: usize) -> String {
    let s = slot_name.trim();
    if let Some(rest) = s.strip_prefix("DIMM") {
        if !rest.is_empty() {
            return rest.to_string();
        }
    }
    if s.is_empty() {
        format!("S{}", idx + 1)
    } else {
        s.to_string()
    }
}

fn point_in_quad(pt: Pos2, poly: &[Pos2; 4]) -> bool {
    let mut sign = 0.0_f32;
    for i in 0..4 {
        let a = poly[i];
        let b = poly[(i + 1) % 4];
        let cross = (b.x - a.x) * (pt.y - a.y) - (b.y - a.y) * (pt.x - a.x);
        if cross.abs() > 1e-4 {
            if sign == 0.0 {
                sign = cross.signum();
            } else if sign != cross.signum() {
                return false;
            }
        }
    }
    true
}

/// Sleek neon purple-to-pink slider with a glowing white circular thumb matching the mockup!
pub fn neon_slider(
    ui: &mut egui::Ui,
    value: &mut u8,
    left_col: Color32,
    right_col: Color32,
) -> egui::Response {
    let avail = (ui.available_width() - 38.0).clamp(72.0, 220.0);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(avail, 20.0), egui::Sense::click_and_drag());

    if resp.dragged() || resp.clicked() {
        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
            let t = ((pos.x - (rect.left() + 7.0)) / (rect.width() - 14.0).max(1.0)).clamp(0.0, 1.0);
            let new_val = (t * 100.0).round() as u8;
            if new_val != *value {
                *value = new_val;
                resp.mark_changed();
            }
        }
    }

    let painter = ui.painter();
    let track_h = 6.0_f32;
    let track_rect = Rect::from_min_max(
        pos2(rect.left() + 7.0, rect.center().y - track_h * 0.5),
        pos2(rect.right() - 7.0, rect.center().y + track_h * 0.5),
    );
    painter.rect_filled(track_rect, CornerRadius::same(3), TRACK_BG);

    let frac = (*value as f32 / 100.0).clamp(0.0, 1.0);
    let fill_w = track_rect.width() * frac;
    if fill_w > 1.0 {
        let segs = 10usize;
        for i in 0..segs {
            let t0 = i as f32 / segs as f32;
            let t1 = (i + 1) as f32 / segs as f32;
            let x0 = track_rect.left() + fill_w * t0;
            let x1 = track_rect.left() + fill_w * t1;
            let seg_r = Rect::from_min_max(pos2(x0, track_rect.top()), pos2(x1, track_rect.bottom()));
            let col = lerp_color(left_col, right_col, (t0 + t1) * 0.5);
            let rad = if i == 0 || i == segs - 1 {
                CornerRadius::same(3)
            } else {
                CornerRadius::ZERO
            };
            painter.rect_filled(seg_r, rad, col);
        }
    }

    // Glowing white circular thumb knob
    let knob_x = track_rect.left() + fill_w;
    let knob_c = pos2(knob_x, rect.center().y);
    let knob_r = if resp.hovered() || resp.dragged() { 7.5 } else { 6.5 };
    painter.circle_filled(
        knob_c,
        knob_r + 3.0,
        Color32::from_rgba_unmultiplied(right_col.r(), right_col.g(), right_col.b(), 65),
    );
    painter.circle_filled(knob_c, knob_r, Color32::WHITE);

    ui.label(
        egui::RichText::new(format!("{}%", *value))
            .size(11.5)
            .color(TEXT_SECONDARY),
    );

    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    resp
}

/// Compact row of 1-click neon color swatches + full RGB picker button.
/// Clicking any swatch or editing the color immediately updates `zone` (and switches
/// rainbow-only effects to `Static` so the color takes effect right away!).
pub fn neon_color_picker_row(ui: &mut egui::Ui, zone: &mut ZoneLightingConfig) -> bool {
    const SWATCHES: [(&str, [u8; 3]); 6] = [
        ("Cyan", [34, 211, 238]),
        ("Blue", [59, 130, 246]),
        ("Purple", [168, 85, 247]),
        ("Pink", [236, 72, 153]),
        ("Red", [244, 63, 94]),
        ("Emerald", [16, 185, 129]),
    ];

    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        let mut rgb = zone.color;
        if ui
            .color_edit_button_srgb(&mut rgb)
            .on_hover_text("Pick any custom RGB color")
            .changed()
        {
            apply_picked_color(zone, rgb);
            changed = true;
        }
        for (name, col) in SWATCHES {
            let (r, resp) = ui.allocate_exact_size(vec2(14.0, 14.0), egui::Sense::click());
            let c32 = Color32::from_rgb(col[0], col[1], col[2]);
            let is_match = zone.color == col && zone.effect.uses_custom_color();
            ui.painter().circle_filled(r.center(), 5.8, c32);
            if is_match || resp.hovered() {
                ui.painter().circle_stroke(
                    r.center(),
                    6.8,
                    Stroke::new(1.4_f32, Color32::WHITE),
                );
            }
            if resp.on_hover_text(name).clicked() {
                apply_picked_color(zone, col);
                changed = true;
            }
        }
    });
    changed
}

/// Draws a sleek horizontal gradient progress bar matching the mockup's CPU/GPU/RAM/Fan bars.
pub fn paint_gradient_bar(
    ui: &mut egui::Ui,
    fraction: f32,
    height: f32,
    left_col: Color32,
    right_col: Color32,
) {
    let width = ui.available_width().max(36.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), egui::Sense::hover());
    let painter = ui.painter();
    let r = CornerRadius::same((height * 0.5) as u8);
    painter.rect_filled(rect, r, TRACK_BG);

    let fill_w = (rect.width() * fraction.clamp(0.0, 1.0)).max(0.0);
    if fill_w > 1.0 {
        let segs = 12;
        for i in 0..segs {
            let t0 = i as f32 / segs as f32;
            let t1 = (i + 1) as f32 / segs as f32;
            let x0 = rect.left() + fill_w * t0;
            let x1 = rect.left() + fill_w * t1;
            let seg_rect = Rect::from_min_max(pos2(x0, rect.top()), pos2(x1, rect.bottom()));
            let col = lerp_color(left_col, right_col, (t0 + t1) * 0.5);
            let rad = if i == 0 || i == segs - 1 { r } else { CornerRadius::ZERO };
            painter.rect_filled(seg_rect, rad, col);
        }
    }
}

/// Renders a purple neon toggle pill switch like the Motherboard/RAM switches in the mockup.
pub fn neon_toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired = vec2(40.0, 22.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let painter = ui.painter();
    let bg = if *on { NEON_PURPLE } else { TRACK_BG };
    painter.rect_filled(rect, CornerRadius::same(11), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(11),
        Stroke::new(1.0_f32, if *on { NEON_PINK } else { BORDER_SUBTLE }),
        egui::StrokeKind::Inside,
    );
    let knob_x = if *on { rect.right() - 11.0 } else { rect.left() + 11.0 };
    painter.circle_filled(pos2(knob_x, rect.center().y), 8.0, TEXT_PRIMARY);
    resp
}

/// Paints a crisp status circle dot (replaces Unicode `●` so no font box ever appears).
pub fn paint_status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, 12.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.6, color);
}

/// Compact pill status badge (e.g. "Online", "Auto", "Safe Monitor Mode").
pub fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28);
    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, color))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.5).color(color).strong());
        });
}

/// Draws a crisp card header with vector icon + bold title (no Unicode boxes!).
pub fn card_header_title(ui: &mut egui::Ui, icon: IconKind, icon_col: Color32, title: &str, size: f32) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
        paint_icon(ui.painter(), r, icon, icon_col);
        ui.label(egui::RichText::new(title).size(size).strong().color(TEXT_PRIMARY));
    });
}

/// Draws a sleek feature row with a real vector green checkmark circle inside the Phone Monitoring card.
pub fn phone_feature_row(ui: &mut egui::Ui, label: &str, active: bool) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(20, 26, 48))
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(label).size(12.0).color(TEXT_SECONDARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let c = if active { theme::NEON_GREEN } else { TEXT_MUTED };
                    let (r, _) = ui.allocate_exact_size(vec2(16.0, 16.0), egui::Sense::hover());
                    paint_icon(ui.painter(), r, IconKind::CheckCircle, c);
                });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picking_color_switches_rainbow_effect_to_static_and_updates_preview() {
        let mut zone = ZoneLightingConfig {
            enabled: true,
            effect: RgbEffect::SpectrumCycle,
            speed: 60,
            brightness: 100,
            color: [168, 85, 247],
            color2: [236, 72, 153],
        };

        apply_picked_color(&mut zone, [255, 0, 80]);
        assert_eq!(zone.effect, RgbEffect::Static);
        assert_eq!(zone.color, [255, 0, 80]);
        assert_eq!(live_zone_color(&zone, 0.0, 1.0), Color32::from_rgb(255, 0, 80));

        // Flashing must use the selected custom color (NOT rainbow!)
        zone.effect = RgbEffect::Flashing;
        zone.color = [0, 220, 255];
        let c_on = live_zone_color(&zone, 0.2, 0.1);
        assert_eq!(c_on.r(), 0, "Flashing must stay pure cyan-blue, never rainbow");
        assert!(c_on.b() > c_on.r());
    }
}
