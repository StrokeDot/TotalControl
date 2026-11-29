//! Embedded owner Total Control logo, silky mesh aurora waves, animated multi-fan turbines,
//! studio-lit dark-glass MSI motherboard preview, 3D vertex-shaded clickable DDR5 RAM sticks,
//! glowing phone bezel, custom neon sliders, and color controls matching the owner's mockup.

use crate::core::hardware::DetectedRamStick;
use crate::core::rgb::{RgbEffect, ZoneLightingConfig};
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::theme::{
    self, BORDER_SUBTLE, NEON_BLUE, NEON_CYAN, NEON_GREEN, NEON_PINK, NEON_PURPLE, TEXT_MUTED,
    TEXT_PRIMARY, TEXT_SECONDARY, TRACK_BG, lerp_color, rainbow_at,
};
use egui::{Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, Vec2, pos2, vec2};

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

/// Paints the owner's logo texture inside `rect` with a soft neon halo behind it.
pub fn paint_logo_image(painter: &Painter, rect: Rect, tex: &TextureHandle, with_glow: bool) {
    if with_glow {
        let c = rect.center();
        let r = rect.width().min(rect.height()) * 0.56;
        painter.circle_filled(c, r * 1.15, Color32::from_rgba_unmultiplied(168, 85, 247, 22));
        painter.circle_filled(
            c + vec2(r * 0.14, r * 0.10),
            r * 0.78,
            Color32::from_rgba_unmultiplied(34, 211, 238, 20),
        );
    }
    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

/// Paints a smooth, feathered translucent gradient ribbon along `pts` using a vertex-colored `Mesh`.
/// Centerline has `colors[i]`; top and bottom edges taper smoothly to alpha 0 (zero jagged lines!).
fn paint_feathered_ribbon(
    painter: &Painter,
    pts: &[Pos2],
    half_widths: &[f32],
    colors: &[Color32],
) {
    let n = pts.len();
    if n < 2 || half_widths.len() != n || colors.len() != n {
        return;
    }
    let mut mesh = Mesh::default();
    for i in 0..n {
        let dir = if i == 0 {
            pts[1] - pts[0]
        } else if i + 1 == n {
            pts[i] - pts[i - 1]
        } else {
            pts[i + 1] - pts[i - 1]
        };
        let len = dir.length().max(1e-3);
        let normal = vec2(-dir.y / len, dir.x / len);
        let hw = half_widths[i];
        let c = colors[i];
        let edge = Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), 0);
        mesh.colored_vertex(pts[i] - normal * hw, edge);
        mesh.colored_vertex(pts[i], c);
        mesh.colored_vertex(pts[i] + normal * hw, edge);
    }
    for i in 0..(n - 1) {
        let a = (i * 3) as u32;
        let b = ((i + 1) * 3) as u32;
        // Top half strip
        mesh.add_triangle(a, a + 1, b + 1);
        mesh.add_triangle(a, b + 1, b);
        // Bottom half strip
        mesh.add_triangle(a + 1, a + 2, b + 2);
        mesh.add_triangle(a + 1, b + 2, b + 1);
    }
    painter.add(Shape::mesh(mesh));
}

/// Helper for 4-corner smooth vertex-shaded quad (`tl, tr, br, bl`).
fn paint_shaded_quad(
    painter: &Painter,
    tl: Pos2,
    tr: Pos2,
    br: Pos2,
    bl: Pos2,
    c_tl: Color32,
    c_tr: Color32,
    c_br: Color32,
    c_bl: Color32,
) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(tl, c_tl);
    mesh.colored_vertex(tr, c_tr);
    mesh.colored_vertex(br, c_br);
    mesh.colored_vertex(bl, c_bl);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));
}

fn aurora_palette(t: f32) -> Color32 {
    let p = t.rem_euclid(1.0);
    if p < 0.25 {
        lerp_color(NEON_GREEN, NEON_CYAN, p / 0.25)
    } else if p < 0.52 {
        lerp_color(NEON_CYAN, NEON_BLUE, (p - 0.25) / 0.27)
    } else if p < 0.78 {
        lerp_color(NEON_BLUE, NEON_PURPLE, (p - 0.52) / 0.26)
    } else {
        lerp_color(NEON_PURPLE, NEON_PINK, (p - 0.78) / 0.22)
    }
}

/// Paints a silky multi-layer neon aurora wave sweeping across the center-right of the hero banner,
/// strictly clipped inside `rect` — matching the luminous emerald-cyan-blue-purple-pink wave in the mockup.
pub fn paint_header_ribbon(painter: &Painter, rect: Rect, time: f64) {
    let clipped = painter.with_clip_rect(rect);
    let steps = 48usize;
    let t = (time * 0.22) as f32;
    let start_x = rect.left() + rect.width() * 0.30;
    let span_w = (rect.right() - start_x).max(60.0);

    let layers: [(f32, f32, f32, f32); 3] = [
        (-8.0, 26.0, 58.0, 0.0),
        (2.0, 14.0, 96.0, 0.22),
        (7.0, 7.0, 128.0, 0.45),
    ];

    for (l_idx, &(y_off, max_hw, max_alpha, phase_off)) in layers.iter().enumerate() {
        let mut pts = Vec::with_capacity(steps + 1);
        let mut hws = Vec::with_capacity(steps + 1);
        let mut cols = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = start_x + u * span_w;
            let wave = ((u * 3.8 - t * 1.9 + l_idx as f32 * 0.65).sin() * 13.0)
                + ((u * 1.7 + t * 0.9).cos() * 5.0);
            let y = rect.center().y + y_off + wave;
            let envelope = (u / 0.26).clamp(0.0, 1.0) * ((1.0 - u) / 0.16).clamp(0.0, 1.0);
            let c = aurora_palette(u * 0.90 + phase_off + t * 0.12);
            pts.push(pos2(x, y));
            hws.push(max_hw * (0.45 + 0.55 * envelope));
            cols.push(Color32::from_rgba_unmultiplied(
                c.r(),
                c.g(),
                c.b(),
                (max_alpha * envelope) as u8,
            ));
        }
        paint_feathered_ribbon(&clipped, &pts, &hws, &cols);
    }
}

/// Paints the silky translucent neon aurora wave in the bottom-left corner of the sidebar,
/// fading smoothly behind the footer without overlapping text harshly.
pub fn paint_sidebar_aurora(painter: &Painter, rect: Rect, time: f64) {
    let clipped = painter.with_clip_rect(rect);
    let steps = 32usize;
    let t = (time * 0.18) as f32;
    let base_y = rect.bottom() - 88.0;

    let layers: [(f32, f32, f32, f32); 3] = [
        (-12.0, 34.0, 44.0, 0.12),
        (2.0, 18.0, 74.0, 0.42),
        (10.0, 7.5, 108.0, 0.72),
    ];

    for (l_idx, &(y_off, max_hw, max_alpha, phase_off)) in layers.iter().enumerate() {
        let mut pts = Vec::with_capacity(steps + 1);
        let mut hws = Vec::with_capacity(steps + 1);
        let mut cols = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = rect.left() - 10.0 + u * (rect.width() + 20.0);
            let curve = (1.0 - u) * 34.0 - (u * u) * 18.0;
            let wave = ((u * 2.8 + t * 1.4 + l_idx as f32 * 0.8).sin()) * 9.0;
            let y = base_y + y_off + curve + wave;
            let fade = ((1.0 - u) / 0.42).clamp(0.0, 1.0);
            let c = aurora_palette(0.18 + u * 0.65 + phase_off + t * 0.08);
            pts.push(pos2(x, y));
            hws.push(max_hw * (0.4 + 0.6 * fade));
            cols.push(Color32::from_rgba_unmultiplied(
                c.r(),
                c.g(),
                c.b(),
                (max_alpha * fade) as u8,
            ));
        }
        paint_feathered_ribbon(&clipped, &pts, &hws, &cols);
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
    let r = rect.width().min(rect.height()) * 0.44;

    // Soft layered neon halo behind outer ring
    painter.circle_filled(
        c,
        r * 1.10,
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 14),
    );
    painter.circle_filled(
        c,
        r * 1.00,
        Color32::from_rgba_unmultiplied(NEON_PURPLE.r(), NEON_PURPLE.g(), NEON_PURPLE.b(), 14),
    );

    // Background dark track ring
    painter.circle_stroke(c, r, Stroke::new(3.2_f32, Color32::from_rgb(24, 30, 56)));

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
            Stroke::new(5.6_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 34)),
        );
        painter.line_segment([p0, p1], Stroke::new(3.0_f32, col));
    }

    // Inner dark recessed fan housing
    painter.circle_filled(c, r * 0.80, Color32::from_rgb(10, 14, 28));

    // Spinning sculpted metallic turbine blades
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
/// rainbow-only effects (`SpectrumCycle` / `RainbowWave` / `ColorShift` / `Off`) to `Static`
/// so the chosen color is immediately visible on screen and on hardware.
pub fn apply_picked_color(zone: &mut ZoneLightingConfig, new_color: [u8; 3]) {
    zone.color = new_color;
    zone.enabled = true;
    if !zone.effect.uses_custom_color() {
        zone.effect = RgbEffect::Static;
    }
}

/// Evaluates the live rendered RGB color for a segment at normalized `phase` (`0.0..=1.0`).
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

/// Studio-lit dark-metallic MSI PRO B760M-A motherboard scene matching the owner's mockup:
/// strictly clipped inside its rounded frame, with vertex-shaded metallic VRM armor, feathered
/// diagonal neon RGB diffuser bloom, recessed dark PCB cavity, and glowing Total Control CPU block.
pub fn paint_motherboard_preview(
    painter: &Painter,
    rect: Rect,
    cfg: &ZoneLightingConfig,
    time: f64,
    logo_tex: &TextureHandle,
) {
    let clipped = painter.with_clip_rect(rect);

    // Deep obsidian studio backdrop gradient
    paint_shaded_quad(
        &clipped,
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        Color32::from_rgb(9, 12, 24),
        Color32::from_rgb(13, 17, 34),
        Color32::from_rgb(8, 10, 20),
        Color32::from_rgb(12, 15, 30),
    );

    let w = rect.width();
    let h = rect.height();
    let p = |fx: f32, fy: f32| pos2(rect.left() + w * fx, rect.top() + h * fy);

    let c_vrm_top = live_zone_color(cfg, 0.12, time);
    let c_vrm_bot = live_zone_color(cfg, 0.72, time);
    let c_cpu = live_zone_color(cfg, 0.48, time);

    // Subtle brushed aluminum heatsink slabs & dark vertical PCB channels
    let vrm_slab = Rect::from_min_max(p(0.06, 0.06), p(0.39, 0.94));
    paint_shaded_quad(
        &clipped,
        vrm_slab.left_top(),
        vrm_slab.right_top(),
        vrm_slab.right_bottom(),
        vrm_slab.left_bottom(),
        Color32::from_rgb(24, 29, 48),
        Color32::from_rgb(14, 18, 34),
        Color32::from_rgb(11, 14, 28),
        Color32::from_rgb(20, 24, 42),
    );
    clipped.rect_stroke(
        vrm_slab,
        CornerRadius::same(4),
        Stroke::new(1.0_f32, Color32::from_rgb(38, 48, 78)),
        egui::StrokeKind::Inside,
    );

    // Top VRM metallic armor block
    let top_slab = Rect::from_min_max(p(0.42, 0.06), p(0.82, 0.22));
    paint_shaded_quad(
        &clipped,
        top_slab.left_top(),
        top_slab.right_top(),
        top_slab.right_bottom(),
        top_slab.left_bottom(),
        Color32::from_rgb(24, 30, 50),
        Color32::from_rgb(16, 20, 38),
        Color32::from_rgb(12, 16, 30),
        Color32::from_rgb(16, 20, 36),
    );

    // Recessed vertical structural metallic ribs
    for gx in [0.13, 0.43, 0.79, 0.85, 0.91] {
        clipped.line_segment(
            [p(gx, 0.08), p(gx, 0.92)],
            Stroke::new(2.0_f32, Color32::from_rgb(18, 23, 40)),
        );
    }

    // Feathered diagonal neon VRM light channel (just like the angled neon VRM bar in the mockup!)
    let n_pts = 14usize;
    let mut ribbon_pts = Vec::with_capacity(n_pts);
    let mut bloom_hw = Vec::with_capacity(n_pts);
    let mut core_hw = Vec::with_capacity(n_pts);
    let mut bloom_cols = Vec::with_capacity(n_pts);
    let mut core_cols = Vec::with_capacity(n_pts);
    for i in 0..n_pts {
        let u = i as f32 / (n_pts - 1) as f32;
        let pt = if u < 0.60 {
            let k = u / 0.60;
            p(0.21, 0.13 + k * 0.48)
        } else {
            let k = (u - 0.60) / 0.40;
            p(0.21 + k * 0.15, 0.61 + k * 0.27)
        };
        let col = live_zone_color(cfg, u * 0.85, time);
        ribbon_pts.push(pt);
        bloom_hw.push(14.0);
        core_hw.push(3.6);
        bloom_cols.push(Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 88));
        core_cols.push(lerp_color(col, Color32::WHITE, 0.42));
    }
    paint_feathered_ribbon(&clipped, &ribbon_pts, &bloom_hw, &bloom_cols);
    paint_feathered_ribbon(&clipped, &ribbon_pts, &core_hw, &core_cols);

    // Subtle colored specular edge bounce on the left armor bevel
    clipped.line_segment(
        [p(0.11, 0.14), p(0.11, 0.84)],
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(c_vrm_top.r(), c_vrm_top.g(), c_vrm_top.b(), 95)),
    );

    // Center dark-glass CPU cooler block with softly glowing Total Control logo
    let block = Rect::from_min_max(p(0.45, 0.25), p(0.77, 0.82));
    paint_shaded_quad(
        &clipped,
        block.left_top(),
        block.right_top(),
        block.right_bottom(),
        block.left_bottom(),
        Color32::from_rgb(16, 22, 42),
        Color32::from_rgb(10, 14, 28),
        Color32::from_rgb(9, 12, 24),
        Color32::from_rgb(14, 19, 36),
    );
    clipped.rect_stroke(
        block,
        CornerRadius::same(6),
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(c_cpu.r(), c_cpu.g(), c_cpu.b(), 150)),
        egui::StrokeKind::Inside,
    );
    paint_logo_image(&clipped, block.shrink(6.0), logo_tex, true);

    // Soft glowing right-edge metallic reflections (representing adjacent DIMM light spill)
    for (idx, fx) in [0.85_f32, 0.92].iter().enumerate() {
        let rc = live_zone_color(cfg, 0.65 + idx as f32 * 0.22, time);
        let pts = [p(*fx, 0.14), p(*fx, 0.86)];
        paint_feathered_ribbon(
            &clipped,
            &pts,
            &[5.5, 5.5],
            &[
                Color32::from_rgba_unmultiplied(rc.r(), rc.g(), rc.b(), 55),
                Color32::from_rgba_unmultiplied(c_vrm_bot.r(), c_vrm_bot.g(), c_vrm_bot.b(), 40),
            ],
        );
    }

    // Crisp outer glass bezel border
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, Color32::from_rgb(44, 55, 92)),
        egui::StrokeKind::Inside,
    );
}

/// Studio-lit 3D isometric angled glowing DDR5 RAM preview closely matching the owner's mockup!
/// Shows ONLY the exact sticks detected by the motherboard SMBIOS (e.g. 2 sticks: DIMMA2 & DIMMB2 —
/// zero fake sticks, zero empty dummy slots, zero clipped text over the artwork, zero glow bleed!).
/// Clicking any 3D stick selects it with a crisp pulsing rim + sweeping diffuser light pulse.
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
    let outer_painter = ui.painter();
    let clipped = outer_painter.with_clip_rect(rect);

    // Deep obsidian studio chamber gradient (zero harsh circles!)
    paint_shaded_quad(
        &clipped,
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        Color32::from_rgb(8, 11, 22),
        Color32::from_rgb(13, 17, 34),
        Color32::from_rgb(7, 9, 19),
        Color32::from_rgb(11, 14, 28),
    );

    let count = sticks.len().clamp(1, 4);
    if *selected_stick >= count {
        *selected_stick = 0;
    }

    let w = rect.width();
    let h = rect.height();
    let pointer_pos = ui.input(|i| i.pointer.hover_pos());

    struct StickGeom {
        idx: usize,
        p0: Pos2, // top-left of diffuser ridge
        p1: Pos2, // top-right of diffuser ridge
        body_h: f32,
        diff_h: f32,
        hit_poly: [Pos2; 4],
    }

    let mut geoms = Vec::with_capacity(count);
    let tilt_dy = -(h * 0.28); // bold dramatic upward-right 3D perspective angle like the mockup!
    let x_start_base = rect.left() + w * 0.12;
    let x_len = w * 0.74;
    let body_h = match count {
        1 => h * 0.30,
        2 => h * 0.24,
        3 => h * 0.18,
        _ => h * 0.14,
    };
    let diff_h = match count {
        1 => (h * 0.11).clamp(7.0, 14.0),
        2 => (h * 0.095).clamp(6.0, 12.0),
        _ => (h * 0.075).clamp(5.0, 9.5),
    };

    for idx in 0..count {
        let frac = if count == 1 {
            0.5
        } else {
            idx as f32 / (count - 1) as f32
        };
        let x0 = x_start_base + frac * (w * 0.09);
        let y_top_band = rect.top() + h * 0.37;
        let y_bot_band = rect.top() + h * 0.69;
        let y0 = if count == 1 {
            rect.top() + h * 0.54
        } else {
            y_top_band + frac * (y_bot_band - y_top_band)
        };
        let p0 = pos2(x0, y0);
        let p1 = pos2((x0 + x_len).min(rect.right() - 8.0), y0 + tilt_dy);

        let hit_poly = [
            pos2(p0.x - 5.0, p0.y - diff_h * 1.1),
            pos2(p1.x + 5.0, p1.y - diff_h * 1.1),
            pos2(p1.x + 5.0, p1.y + body_h + 3.0),
            pos2(p0.x - 5.0, p0.y + body_h + 3.0),
        ];
        geoms.push(StickGeom {
            idx,
            p0,
            p1,
            body_h,
            diff_h,
            hit_poly,
        });
    }

    // Hit-test front-to-back so foreground stick wins overlap cleanly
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

    // Paint sticks back-to-front with smooth vertex-shaded metal + feathered neon diffuser bloom!
    for g in &geoms {
        let cfg = if sync_all { synced_cfg } else { &sticks[g.idx] };
        let is_selected = !sync_all && *selected_stick == g.idx;
        let is_hovered = hovered_idx == Some(g.idx);
        let pulse = 0.5 + 0.5 * ((time as f32) * 4.8).sin();

        let p0 = g.p0;
        let p1 = g.p1;
        let d_top0 = pos2(p0.x, p0.y - g.diff_h * 0.55);
        let d_top1 = pos2(p1.x, p1.y - g.diff_h * 0.55);
        let d_bot0 = pos2(p0.x, p0.y + g.diff_h * 0.45);
        let d_bot1 = pos2(p1.x, p1.y + g.diff_h * 0.45);
        let b0 = pos2(p0.x, p0.y + g.body_h);
        let b1 = pos2(p1.x, p1.y + g.body_h);
        let end_dx = 7.5_f32;
        let end_dy = 3.5_f32;

        let c_left = live_zone_color(cfg, g.idx as f32 * 0.28 + 0.08, time);
        let c_right = live_zone_color(cfg, g.idx as f32 * 0.28 + 0.88, time);

        // 1. Soft feathered neon diffuser bloom radiating into the dark studio air behind the stick
        let segs = 12usize;
        let mut ridge_pts = Vec::with_capacity(segs + 1);
        let mut bloom_hws = Vec::with_capacity(segs + 1);
        let mut bloom_cols = Vec::with_capacity(segs + 1);
        for s in 0..=segs {
            let u = s as f32 / segs as f32;
            let pt = pos2(p0.x + (p1.x - p0.x) * u, p0.y + (p1.y - p0.y) * u);
            let col = live_zone_color(cfg, g.idx as f32 * 0.28 + u * 0.72, time);
            ridge_pts.push(pt);
            bloom_hws.push(g.diff_h * 2.5);
            bloom_cols.push(Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 72));
        }
        paint_feathered_ribbon(&clipped, &ridge_pts, &bloom_hws, &bloom_cols);

        // 2. 3D Brushed Dark-Anodized Metallic Heatspreader Side Face (smooth vertex-shaded gradient!)
        let top_sheen_l = lerp_color(Color32::from_rgb(24, 30, 52), c_left, 0.22);
        let top_sheen_r = lerp_color(Color32::from_rgb(20, 26, 46), c_right, 0.22);
        paint_shaded_quad(
            &clipped,
            d_bot0,
            d_bot1,
            b1,
            b0,
            top_sheen_l,
            top_sheen_r,
            Color32::from_rgb(9, 12, 24),
            Color32::from_rgb(12, 16, 30),
        );

        // 3D front-left beveled end-cap for authentic physical depth
        paint_shaded_quad(
            &clipped,
            pos2(d_top0.x - end_dx, d_top0.y + end_dy),
            d_top0,
            b0,
            pos2(b0.x - end_dx, b0.y + end_dy),
            lerp_color(Color32::from_rgb(26, 32, 54), c_left, 0.35),
            Color32::from_rgb(14, 18, 34),
            Color32::from_rgb(7, 10, 20),
            Color32::from_rgb(10, 14, 26),
        );

        // Subtle metallic contour groove + sculpted TeamGroup Delta diagonal notch on heatspreader
        let groove_a = pos2(d_bot0.x + (d_bot1.x - d_bot0.x) * 0.08, d_bot0.y + (d_bot1.y - d_bot0.y) * 0.08 + g.body_h * 0.36);
        let groove_b = pos2(d_bot0.x + (d_bot1.x - d_bot0.x) * 0.92, d_bot0.y + (d_bot1.y - d_bot0.y) * 0.92 + g.body_h * 0.36);
        clipped.line_segment(
            [groove_a, groove_b],
            Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(150, 170, 220, 42)),
        );
        // Subtle metallic edge stroke
        clipped.add(Shape::line(
            vec![d_bot0, b0, b1, d_bot1],
            Stroke::new(1.0_f32, Color32::from_rgb(46, 58, 96)),
        ));

        // 3. Glossy Acrylic Top Diffuser Bar (smooth vertex-colored segments + luminous white-hot top edge!)
        for s in 0..segs {
            let u0 = s as f32 / segs as f32;
            let u1 = (s + 1) as f32 / segs as f32;
            let tl = pos2(d_top0.x + (d_top1.x - d_top0.x) * u0, d_top0.y + (d_top1.y - d_top0.y) * u0);
            let tr = pos2(d_top0.x + (d_top1.x - d_top0.x) * u1, d_top0.y + (d_top1.y - d_top0.y) * u1);
            let bl = pos2(d_bot0.x + (d_bot1.x - d_bot0.x) * u0, d_bot0.y + (d_bot1.y - d_bot0.y) * u0);
            let br = pos2(d_bot0.x + (d_bot1.x - d_bot0.x) * u1, d_bot0.y + (d_bot1.y - d_bot0.y) * u1);

            let c0 = live_zone_color(cfg, g.idx as f32 * 0.28 + u0 * 0.72, time);
            let c1 = live_zone_color(cfg, g.idx as f32 * 0.28 + u1 * 0.72, time);
            let hot0 = lerp_color(c0, Color32::WHITE, 0.55);
            let hot1 = lerp_color(c1, Color32::WHITE, 0.55);

            paint_shaded_quad(&clipped, tl, tr, br, bl, hot0, hot1, c1, c0);
        }

        // 4. Crisp animated selection highlight rim + traveling specular wave along the selected 3D stick!
        if is_selected {
            let rim = lerp_color(NEON_CYAN, NEON_PINK, pulse);
            let outline = vec![
                pos2(d_top0.x - end_dx, d_top0.y + end_dy),
                d_top0,
                d_top1,
                b1,
                b0,
                pos2(b0.x - end_dx, b0.y + end_dy),
                pos2(d_top0.x - end_dx, d_top0.y + end_dy),
            ];
            clipped.add(Shape::line(outline, Stroke::new(1.7_f32, rim)));

            let sweep = ((time as f32) * 0.90).rem_euclid(1.0);
            let u0 = (sweep - 0.12).clamp(0.0, 1.0);
            let u1 = (sweep + 0.12).clamp(0.0, 1.0);
            let sa = pos2(p0.x + (p1.x - p0.x) * u0, p0.y + (p1.y - p0.y) * u0);
            let sb = pos2(p0.x + (p1.x - p0.x) * u1, p0.y + (p1.y - p0.y) * u1);
            paint_feathered_ribbon(
                &clipped,
                &[sa, sb],
                &[g.diff_h * 0.55, g.diff_h * 0.55],
                &[
                    Color32::from_rgba_unmultiplied(255, 255, 255, 235),
                    Color32::from_rgba_unmultiplied(255, 255, 255, 235),
                ],
            );
        } else if is_hovered {
            let outline = vec![
                pos2(d_top0.x - end_dx, d_top0.y + end_dy),
                d_top0,
                d_top1,
                b1,
                b0,
                pos2(b0.x - end_dx, b0.y + end_dy),
                pos2(d_top0.x - end_dx, d_top0.y + end_dy),
            ];
            clipped.add(Shape::line(
                outline,
                Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(210, 230, 255, 160)),
            ));
        }

        // Tiny unobtrusive slot label tucked cleanly inside the right lower metallic corner
        let slot_tag = detected_sticks
            .get(g.idx)
            .map(|d| short_badge_label(&d.slot_name, g.idx))
            .unwrap_or_else(|| format!("S{}", g.idx + 1));
        clipped.text(
            pos2(b1.x - 4.0, b1.y - g.body_h * 0.28),
            egui::Align2::RIGHT_CENTER,
            slot_tag,
            egui::FontId::proportional(if h > 140.0 { 11.0 } else { 9.0 }),
            if is_selected { NEON_CYAN } else { Color32::from_rgb(132, 148, 190) },
        );
    }

    // Crisp outer glass bezel border
    outer_painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, Color32::from_rgb(44, 55, 92)),
        egui::StrokeKind::Inside,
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

/// Paints a smooth cyan-to-purple-to-pink glowing gradient smartphone bezel around `rect`!
pub fn paint_phone_bezel_glow(painter: &Painter, rect: Rect) {
    let r = 22.0_f32;
    // Build perimeter points clockwise starting from top-left rounded corner
    let mut pts = Vec::with_capacity(64);
    let corners = [
        (pos2(rect.left() + r, rect.top() + r), std::f32::consts::PI, std::f32::consts::FRAC_PI_2 * 3.0),
        (pos2(rect.right() - r, rect.top() + r), std::f32::consts::FRAC_PI_2 * 3.0, std::f32::consts::TAU),
        (pos2(rect.right() - r, rect.bottom() - r), 0.0, std::f32::consts::FRAC_PI_2),
        (pos2(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
    ];
    let arc_steps = 8usize;
    for (center, a0, a1) in corners {
        for s in 0..=arc_steps {
            let t = s as f32 / arc_steps as f32;
            let ang = a0 + (a1 - a0) * t;
            pts.push(pos2(center.x + ang.cos() * r, center.y + ang.sin() * r));
        }
    }
    let n = pts.len();
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        let u = i as f32 / n as f32;
        let col = if u < 0.35 {
            lerp_color(NEON_CYAN, NEON_PURPLE, u / 0.35)
        } else if u < 0.70 {
            lerp_color(NEON_PURPLE, NEON_PINK, (u - 0.35) / 0.35)
        } else {
            lerp_color(NEON_PINK, NEON_CYAN, (u - 0.70) / 0.30)
        };
        painter.line_segment(
            [a, b],
            Stroke::new(4.5_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 36)),
        );
        painter.line_segment([a, b], Stroke::new(1.6_f32, col));
    }
}

/// Sleek tilted mini smartphone illustration tucked beside "Phone Monitoring" (like the mockup!).
pub fn paint_mini_phone_graphic(painter: &Painter, rect: Rect) {
    let clipped = painter.with_clip_rect(rect);
    let w = rect.width();
    let h = rect.height();
    let p = |fx: f32, fy: f32| pos2(rect.left() + w * fx, rect.top() + h * fy);

    // Tilted mini screen quad
    let tl = p(0.28, 0.08);
    let tr = p(0.88, 0.18);
    let br = p(0.72, 0.92);
    let bl = p(0.12, 0.82);

    paint_shaded_quad(
        &clipped,
        tl,
        tr,
        br,
        bl,
        Color32::from_rgb(24, 34, 68),
        Color32::from_rgb(38, 28, 76),
        Color32::from_rgb(18, 22, 46),
        Color32::from_rgb(14, 24, 52),
    );
    clipped.add(Shape::line(
        vec![tl, tr, br, bl, tl],
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(168, 85, 247, 190)),
    ));

    // Tiny glowing chart bars on mini phone screen
    let bar_cols = [NEON_CYAN, NEON_BLUE, NEON_PURPLE, NEON_PINK];
    for (idx, &col) in bar_cols.iter().enumerate() {
        let fy = 0.32 + idx as f32 * 0.13;
        let len = 0.26 + ((idx * 17) % 3) as f32 * 0.08;
        clipped.line_segment(
            [p(0.28 - idx as f32 * 0.02, fy), p(0.28 - idx as f32 * 0.02 + len, fy + 0.05)],
            Stroke::new(2.2_f32, col),
        );
    }
}

/// Sleek neon purple-to-pink slider with a glowing white circular thumb matching the mockup!
pub fn neon_slider(
    ui: &mut egui::Ui,
    value: &mut u8,
    left_col: Color32,
    right_col: Color32,
) -> egui::Response {
    let avail = (ui.available_width() - 36.0).clamp(68.0, 220.0);
    let (rect, mut resp) = ui.allocate_exact_size(vec2(avail, 18.0), egui::Sense::click_and_drag());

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
    let track_h = 5.5_f32;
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

    let knob_x = track_rect.left() + fill_w;
    let knob_c = pos2(knob_x, rect.center().y);
    let knob_r = if resp.hovered() || resp.dragged() { 7.0 } else { 6.0 };
    painter.circle_filled(
        knob_c,
        knob_r + 2.8,
        Color32::from_rgba_unmultiplied(right_col.r(), right_col.g(), right_col.b(), 65),
    );
    painter.circle_filled(knob_c, knob_r, Color32::WHITE);

    ui.label(
        egui::RichText::new(format!("{}%", *value))
            .size(11.0)
            .color(TEXT_SECONDARY),
    );

    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    resp
}

/// Compact row of 1-click neon color swatches + full RGB picker button.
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
            let (r, resp) = ui.allocate_exact_size(vec2(13.5, 13.5), egui::Sense::click());
            let c32 = Color32::from_rgb(col[0], col[1], col[2]);
            let is_match = zone.color == col && zone.effect.uses_custom_color();
            ui.painter().circle_filled(r.center(), 5.5, c32);
            if is_match || resp.hovered() {
                ui.painter().circle_stroke(
                    r.center(),
                    6.5,
                    Stroke::new(1.3_f32, Color32::WHITE),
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
    let desired = vec2(38.0, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let painter = ui.painter();
    let bg = if *on { NEON_PURPLE } else { TRACK_BG };
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, if *on { NEON_PINK } else { BORDER_SUBTLE }),
        egui::StrokeKind::Inside,
    );
    let knob_x = if *on { rect.right() - 10.0 } else { rect.left() + 10.0 };
    painter.circle_filled(pos2(knob_x, rect.center().y), 7.5, TEXT_PRIMARY);
    resp
}

/// Paints a crisp status circle dot (zero Unicode font boxes).
pub fn paint_status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, 12.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 3.4, color);
}

/// Compact pill status badge.
pub fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 26);
    egui::Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0_f32, color))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(8, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(11.0).color(color).strong());
        });
}

/// Draws a crisp card header with vector icon + bold title.
pub fn card_header_title(ui: &mut egui::Ui, icon: IconKind, icon_col: Color32, title: &str, size: f32) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(17.0, 17.0), egui::Sense::hover());
        paint_icon(ui.painter(), r, icon, icon_col);
        ui.label(egui::RichText::new(title).size(size).strong().color(TEXT_PRIMARY));
    });
}

/// Draws a sleek feature row with a left vector icon + green checkmark circle on the right (matching mockup!).
pub fn phone_feature_row(
    ui: &mut egui::Ui,
    icon: IconKind,
    icon_col: Color32,
    label: &str,
    active: bool,
) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(19, 25, 47))
        .stroke(Stroke::new(1.0_f32, BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(9, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                let (ir, _) = ui.allocate_exact_size(vec2(15.0, 15.0), egui::Sense::hover());
                paint_icon(ui.painter(), ir, icon, icon_col);
                ui.label(egui::RichText::new(label).size(11.5).color(TEXT_SECONDARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let c = if active { theme::NEON_GREEN } else { TEXT_MUTED };
                    let (r, _) = ui.allocate_exact_size(vec2(15.0, 15.0), egui::Sense::hover());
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

        zone.effect = RgbEffect::Flashing;
        zone.color = [0, 220, 255];
        let c_on = live_zone_color(&zone, 0.2, 0.1);
        assert_eq!(c_on.r(), 0, "Flashing must stay pure cyan-blue, never rainbow");
        assert!(c_on.b() > c_on.r());
    }
}
