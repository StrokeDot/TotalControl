//! Embedded owner Total Control logo, studio-grade supersampled 60 FPS GPU-rotated neon fans,
//! clickable animated SVG-look 3D DDR5 RAM sticks, silky mesh aurora waves, dark-glass MSI
//! motherboard preview, glowing phone bezel, and custom neon sliders.

use crate::core::hardware::DetectedRamStick;
use crate::core::rgb::{RgbEffect, ZoneLightingConfig};
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::theme::{
    self, NEON_BLUE, NEON_CYAN, NEON_GREEN, NEON_PINK, NEON_PURPLE, TEXT_MUTED, TEXT_PRIMARY,
    TEXT_SECONDARY, TRACK_BG, lerp_color, rainbow_at,
};
use egui::{
    Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, Vec2, pos2, vec2,
};

const LOGO_PNG_BYTES: &[u8] = include_bytes!("../../assets/logo.png");
const MOTHERBOARD_MSI_PNG_BYTES: &[u8] = include_bytes!("../../assets/motherboard_msi.png");
const FAN_RING_PNG_BYTES: &[u8] = include_bytes!("../../assets/fan_ring.png");
const FAN_BLADES_PNG_BYTES: &[u8] = include_bytes!("../../assets/fan_blades.png");
const RAM_BODY_PNG_BYTES: &[u8] = include_bytes!("../../assets/ram_stick_body.png");
const RAM_DIFFUSER_PNG_BYTES: &[u8] = include_bytes!("../../assets/ram_stick_diffuser.png");
const RAM_GLOW_PNG_BYTES: &[u8] = include_bytes!("../../assets/ram_stick_glow.png");
const RAM_OUTLINE_PNG_BYTES: &[u8] = include_bytes!("../../assets/ram_stick_outline.png");

const NAV_DASHBOARD_PNG: &[u8] = include_bytes!("../../assets/icons/nav_dashboard.png");
const NAV_COOLING_PNG: &[u8] = include_bytes!("../../assets/icons/nav_cooling.png");
const NAV_LIGHTING_PNG: &[u8] = include_bytes!("../../assets/icons/nav_lighting.png");
const NAV_MOTHERBOARD_PNG: &[u8] = include_bytes!("../../assets/icons/nav_motherboard.png");
const NAV_RAM_PNG: &[u8] = include_bytes!("../../assets/icons/nav_ram.png");
const NAV_PERFORMANCE_PNG: &[u8] = include_bytes!("../../assets/icons/nav_performance.png");
const NAV_PHONE_PNG: &[u8] = include_bytes!("../../assets/icons/nav_phone.png");
const NAV_DRIVERS_PNG: &[u8] = include_bytes!("../../assets/icons/nav_drivers.png");
const NAV_PROFILES_PNG: &[u8] = include_bytes!("../../assets/icons/nav_profiles.png");
const NAV_SETTINGS_PNG: &[u8] = include_bytes!("../../assets/icons/nav_settings.png");

const HW_TOWER_PNG: &[u8] = include_bytes!("../../assets/icons/hw_tower.png");
const HW_LAPTOP_PNG: &[u8] = include_bytes!("../../assets/icons/hw_laptop.png");
const HW_CPU_INTEL_PNG: &[u8] = include_bytes!("../../assets/icons/hw_cpu_intel.png");
const HW_CPU_AMD_PNG: &[u8] = include_bytes!("../../assets/icons/hw_cpu_amd.png");
const HW_GPU_NVIDIA_PNG: &[u8] = include_bytes!("../../assets/icons/hw_gpu_nvidia.png");
const HW_GPU_GENERIC_PNG: &[u8] = include_bytes!("../../assets/icons/hw_gpu_generic.png");
const HW_RAM_DDR5_PNG: &[u8] = include_bytes!("../../assets/icons/hw_ram_ddr5.png");
const HW_MB_MSI_PNG: &[u8] = include_bytes!("../../assets/icons/hw_mb_msi.png");
const HW_MB_GENERIC_PNG: &[u8] = include_bytes!("../../assets/icons/hw_mb_generic.png");

/// GPU-uploaded supersampled textures loaded once at startup.
pub struct UiTextures {
    pub logo: TextureHandle,
    pub motherboard_msi: TextureHandle,
    pub fan_ring: TextureHandle,
    pub fan_blades: TextureHandle,
    pub ram_body: TextureHandle,
    pub ram_diffuser: TextureHandle,
    pub ram_glow: TextureHandle,
    pub ram_outline: TextureHandle,
    pub nav_dashboard: TextureHandle,
    pub nav_cooling: TextureHandle,
    pub nav_lighting: TextureHandle,
    pub nav_motherboard: TextureHandle,
    pub nav_ram: TextureHandle,
    pub nav_performance: TextureHandle,
    pub nav_phone: TextureHandle,
    pub nav_drivers: TextureHandle,
    pub nav_profiles: TextureHandle,
    pub nav_settings: TextureHandle,
    pub hw_tower: TextureHandle,
    pub hw_laptop: TextureHandle,
    pub hw_cpu_intel: TextureHandle,
    pub hw_cpu_amd: TextureHandle,
    pub hw_gpu_nvidia: TextureHandle,
    pub hw_gpu_generic: TextureHandle,
    pub hw_ram_ddr5: TextureHandle,
    pub hw_mb_msi: TextureHandle,
    pub hw_mb_generic: TextureHandle,
}

fn load_png_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> TextureHandle {
    let color_image = if let Ok(img) = image::load_from_memory(bytes) {
        let rgba = img.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw())
    } else {
        egui::ColorImage::new([16, 16], Color32::TRANSPARENT)
    };
    ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR)
}

impl UiTextures {
    pub fn load(ctx: &egui::Context) -> Self {
        Self {
            logo: load_png_texture(ctx, "tc_logo", LOGO_PNG_BYTES),
            motherboard_msi: load_png_texture(ctx, "tc_mb_msi", MOTHERBOARD_MSI_PNG_BYTES),
            fan_ring: load_png_texture(ctx, "tc_fan_ring", FAN_RING_PNG_BYTES),
            fan_blades: load_png_texture(ctx, "tc_fan_blades", FAN_BLADES_PNG_BYTES),
            ram_body: load_png_texture(ctx, "tc_ram_body", RAM_BODY_PNG_BYTES),
            ram_diffuser: load_png_texture(ctx, "tc_ram_diffuser", RAM_DIFFUSER_PNG_BYTES),
            ram_glow: load_png_texture(ctx, "tc_ram_glow", RAM_GLOW_PNG_BYTES),
            ram_outline: load_png_texture(ctx, "tc_ram_outline", RAM_OUTLINE_PNG_BYTES),
            nav_dashboard: load_png_texture(ctx, "tc_nav_dashboard", NAV_DASHBOARD_PNG),
            nav_cooling: load_png_texture(ctx, "tc_nav_cooling", NAV_COOLING_PNG),
            nav_lighting: load_png_texture(ctx, "tc_nav_lighting", NAV_LIGHTING_PNG),
            nav_motherboard: load_png_texture(ctx, "tc_nav_motherboard", NAV_MOTHERBOARD_PNG),
            nav_ram: load_png_texture(ctx, "tc_nav_ram", NAV_RAM_PNG),
            nav_performance: load_png_texture(ctx, "tc_nav_performance", NAV_PERFORMANCE_PNG),
            nav_phone: load_png_texture(ctx, "tc_nav_phone", NAV_PHONE_PNG),
            nav_drivers: load_png_texture(ctx, "tc_nav_drivers", NAV_DRIVERS_PNG),
            nav_profiles: load_png_texture(ctx, "tc_nav_profiles", NAV_PROFILES_PNG),
            nav_settings: load_png_texture(ctx, "tc_nav_settings", NAV_SETTINGS_PNG),
            hw_tower: load_png_texture(ctx, "tc_hw_tower", HW_TOWER_PNG),
            hw_laptop: load_png_texture(ctx, "tc_hw_laptop", HW_LAPTOP_PNG),
            hw_cpu_intel: load_png_texture(ctx, "tc_hw_cpu_intel", HW_CPU_INTEL_PNG),
            hw_cpu_amd: load_png_texture(ctx, "tc_hw_cpu_amd", HW_CPU_AMD_PNG),
            hw_gpu_nvidia: load_png_texture(ctx, "tc_hw_gpu_nvidia", HW_GPU_NVIDIA_PNG),
            hw_gpu_generic: load_png_texture(ctx, "tc_hw_gpu_generic", HW_GPU_GENERIC_PNG),
            hw_ram_ddr5: load_png_texture(ctx, "tc_hw_ram_ddr5", HW_RAM_DDR5_PNG),
            hw_mb_msi: load_png_texture(ctx, "tc_hw_mb_msi", HW_MB_MSI_PNG),
            hw_mb_generic: load_png_texture(ctx, "tc_hw_mb_generic", HW_MB_GENERIC_PNG),
        }
    }

    pub fn sidebar_icon(&self, kind: IconKind) -> Option<&TextureHandle> {
        match kind {
            IconKind::Home => Some(&self.nav_dashboard),
            IconKind::Fan => Some(&self.nav_cooling),
            IconKind::Light => Some(&self.nav_lighting),
            IconKind::Motherboard => Some(&self.nav_motherboard),
            IconKind::Ram => Some(&self.nav_ram),
            IconKind::Chart => Some(&self.nav_performance),
            IconKind::Phone => Some(&self.nav_phone),
            IconKind::Shield => Some(&self.nav_drivers),
            IconKind::Profiles => Some(&self.nav_profiles),
            IconKind::Settings => Some(&self.nav_settings),
            _ => None,
        }
    }
}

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

/// Paints a crisp 4-pane Windows 11 badge emblem.
pub fn paint_windows_badge(painter: &Painter, rect: Rect) {
    let c = rect.center();
    let s = rect.width().min(rect.height()) * 0.44;
    let g = (s * 0.14).max(1.0);
    let col = Color32::from_rgb(56, 189, 248);
    let panes = [
        Rect::from_min_max(pos2(c.x - s, c.y - s), pos2(c.x - g * 0.5, c.y - g * 0.5)),
        Rect::from_min_max(pos2(c.x + g * 0.5, c.y - s), pos2(c.x + s, c.y - g * 0.5)),
        Rect::from_min_max(pos2(c.x - s, c.y + g * 0.5), pos2(c.x - g * 0.5, c.y + s)),
        Rect::from_min_max(pos2(c.x + g * 0.5, c.y + g * 0.5), pos2(c.x + s, c.y + s)),
    ];
    for pane in panes {
        painter.rect_filled(pane, CornerRadius::same(1), col);
    }
}

/// Paints a sleek, cool-steel & ice-cyan luminous border around the top hardware banner
/// (cleanly inset so the soft halo never clips at scroll/panel edges).
pub fn paint_banner_gradient_border(painter: &Painter, rect: Rect) {
    let rect = rect.shrink(1.0);
    let r = 13.5_f32;
    let pts_per_corner = 6usize;
    let mut ring: Vec<Pos2> = Vec::with_capacity(pts_per_corner * 4 + 8);
    let corners = [
        (pos2(rect.left() + r, rect.top() + r), std::f32::consts::PI, std::f32::consts::PI * 1.5),
        (pos2(rect.right() - r, rect.top() + r), std::f32::consts::PI * 1.5, std::f32::consts::TAU),
        (pos2(rect.right() - r, rect.bottom() - r), 0.0, std::f32::consts::FRAC_PI_2),
        (pos2(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
    ];
    for (cc, a0, a1) in corners {
        for i in 0..=pts_per_corner {
            let a = a0 + (a1 - a0) * (i as f32 / pts_per_corner as f32);
            ring.push(pos2(cc.x + a.cos() * r, cc.y + a.sin() * r));
        }
    }
    ring.push(ring[0]);

    let w = rect.width().max(1.0);
    let grad_col = |x: f32| -> Color32 {
        let t = ((x - rect.left()) / w).clamp(0.0, 1.0);
        let steel_blue = Color32::from_rgb(76, 128, 224);
        let slate_silver = Color32::from_rgb(122, 146, 198);
        if t < 0.35 {
            lerp_color(NEON_CYAN, NEON_BLUE, t / 0.35)
        } else if t < 0.72 {
            lerp_color(NEON_BLUE, steel_blue, (t - 0.35) / 0.37)
        } else {
            lerp_color(steel_blue, slate_silver, (t - 0.72) / 0.28)
        }
    };

    // Subtle soft outer halo + crisp 1.35px metallic-cyan rim
    for seg in ring.windows(2) {
        let mid_x = (seg[0].x + seg[1].x) * 0.5;
        let col = grad_col(mid_x);
        painter.line_segment(
            [seg[0], seg[1]],
            Stroke::new(3.4_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 20)),
        );
        painter.line_segment([seg[0], seg[1]], Stroke::new(1.35_f32, col));
    }
}

/// Paints the owner's crisp Total Control logo cleanly (zero clunky flat circles behind it).
pub fn paint_logo_image(painter: &Painter, rect: Rect, tex: &TextureHandle, _with_glow: bool) {
    painter.image(
        tex.id(),
        rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );
}

/// Computes smooth visual angular velocity (radians/sec) directly proportional to real RPM
/// so calm ~1,100 RPM fans visibly spin much slower than hard-working ~2,400 RPM fans at 60 FPS,
/// and 0 RPM fans come to a complete stop.
pub fn fan_angular_velocity_rad_s(rpm: u32) -> f32 {
    if rpm == 0 {
        0.0
    } else {
        // Clear, readable speed contrast across real PC fan speeds:
        //  600 RPM -> ~1.0 rad/s (slow breeze)
        // 1100 RPM -> ~2.1 rad/s (calm)
        // 1600 RPM -> ~3.4 rad/s (medium)
        // 2400 RPM -> ~5.7 rad/s (brisk / high effort)
        // 3000 RPM -> ~7.5 rad/s (max effort)
        let k = (rpm as f32) / 1000.0;
        (k.powf(1.25) * 1.9).clamp(0.65, 8.0)
    }
}

/// Computes the smooth spin-up speed multiplier and wake shimmer intensity (`0.0..=1.0`)
/// over `0.65s` right after restoring Total Control from minimized or the System Tray.
/// Starts immediately moving (`0.22`) so blades never appear frozen at frame 0, then eases smoothly to `1.0`.
pub fn wake_spin_factor(elapsed_secs: f32) -> (f32, f32) {
    const WAKE_DURATION: f32 = 0.65;
    if elapsed_secs <= 0.0 {
        return (0.22, 1.0);
    }
    if elapsed_secs >= WAKE_DURATION {
        return (1.0, 0.0);
    }
    let t = (elapsed_secs / WAKE_DURATION).clamp(0.0, 1.0);
    // Smooth ease-out spool-up from 22% -> 100% live RPM speed (visibly spinning right away!)
    let ease = 1.0 - (1.0 - t).powi(2);
    let speed_mult = 0.22 + 0.78 * ease;
    let wake_pulse = (1.0 - t).powf(1.5);
    (speed_mult, wake_pulse)
}

/// Renders a studio-grade mockup-style neon fan (`fan_ring.png` + GPU-rotated `fan_blades.png`)
/// spinning smoothly at 60 FPS using hardware bilinear texture filtering.
/// When `wake_pulse > 0.0`, renders a subtle expanding ice-cyan wake-up ring as the fan spools up.
pub fn paint_studio_fan(
    painter: &Painter,
    rect: Rect,
    tex: &UiTextures,
    angle_rad: f32,
    wake_pulse: f32,
) {
    let uv_full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    // 1. Luminous emerald-cyan-blue-purple glowing ring + dark recessed fan chamber
    painter.image(tex.fan_ring.id(), rect, uv_full, Color32::WHITE);

    // 2. GPU-rotated 7-blade sculpted metallic turbine + glossy center motor hub
    let center = rect.center();
    let half = rect.width().min(rect.height()) * 0.5;
    let (sin_a, cos_a) = angle_rad.sin_cos();

    let rot = |lx: f32, ly: f32| -> Pos2 {
        pos2(
            center.x + lx * cos_a - ly * sin_a,
            center.y + lx * sin_a + ly * cos_a,
        )
    };

    let mut mesh = Mesh::with_texture(tex.fan_blades.id());
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rot(-half, -half),
        uv: pos2(0.0, 0.0),
        color: Color32::WHITE,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rot(half, -half),
        uv: pos2(1.0, 0.0),
        color: Color32::WHITE,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rot(half, half),
        uv: pos2(1.0, 1.0),
        color: Color32::WHITE,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rot(-half, half),
        uv: pos2(0.0, 1.0),
        color: Color32::WHITE,
    });
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(Shape::mesh(mesh));

    // 3. Subtle expanding ice-cyan wake ring & center hub flash when restoring from minimize/tray
    if wake_pulse > 0.01 {
        let p = wake_pulse.clamp(0.0, 1.0);
        let expand = 1.0 - p;
        let ring_r = half * (0.68 + 0.34 * expand);
        let ring_alpha = (p * 185.0).round() as u8;
        painter.circle_stroke(
            center,
            ring_r,
            Stroke::new(
                1.2 + p * 1.4,
                Color32::from_rgba_unmultiplied(56, 212, 248, ring_alpha),
            ),
        );
        let hub_alpha = (p * 95.0).round() as u8;
        painter.circle_filled(
            center,
            half * (0.24 + 0.08 * p),
            Color32::from_rgba_unmultiplied(186, 236, 255, hub_alpha),
        );
    }
}

/// Ultra-lightweight 1 Hz radial fan gauge for Low-GPU / Lite Mode (ideal for older laptops).
/// Shows exact duty % as a smooth static arc around a crisp dark dial with zero 60 FPS GPU rotation.
pub fn paint_lite_fan_gauge(painter: &Painter, rect: Rect, duty_pct: f32, rpm: u32, accent: Color32) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.45;
    let frac = (duty_pct / 100.0).clamp(0.0, 1.0);

    // Recessed dark metallic dial plate
    painter.circle_filled(c, r, Color32::from_rgb(12, 16, 30));
    painter.circle_stroke(c, r, Stroke::new(1.0_f32, Color32::from_rgb(38, 48, 80)));

    // Subtle track ring
    let arc_r = r - 3.0;
    painter.circle_stroke(c, arc_r, Stroke::new(3.0_f32, Color32::from_rgb(24, 31, 56)));

    // Smooth radial duty arc starting from 12 o'clock clockwise
    if frac > 0.01 && rpm > 0 {
        let segs = ((frac * 32.0).ceil() as usize).max(4);
        let start_a = -std::f32::consts::FRAC_PI_2;
        let span = frac * std::f32::consts::TAU;
        let mut pts = Vec::with_capacity(segs + 1);
        for i in 0..=segs {
            let a = start_a + (i as f32 / segs as f32) * span;
            pts.push(pos2(c.x + a.cos() * arc_r, c.y + a.sin() * arc_r));
        }
        painter.add(Shape::line(pts, Stroke::new(3.1_f32, accent)));
    }

    // Crisp centered percentage readout (or "0%" when stopped)
    let font_sz = (r * 0.56).clamp(9.0, 13.0);
    let label = if rpm == 0 && frac <= 0.01 {
        "OFF".to_string()
    } else {
        format!("{:.0}%", duty_pct.clamp(0.0, 100.0))
    };
    painter.text(
        c,
        egui::Align2::CENTER_CENTER,
        label,
        egui::FontId::proportional(font_sz),
        if rpm > 0 { TEXT_PRIMARY } else { TEXT_MUTED },
    );
}

/// Formats RPM with thousands separator (e.g. `2404` -> `"2,404 RPM"`).
pub fn format_rpm(rpm: u32) -> String {
    if rpm >= 1000 {
        format!("{},{:03} RPM", rpm / 1000, rpm % 1000)
    } else {
        format!("{rpm} RPM")
    }
}

/// Paints a smooth, feathered translucent gradient ribbon along `pts` using a vertex-colored `Mesh`.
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
        mesh.add_triangle(a, a + 1, b + 1);
        mesh.add_triangle(a, b + 1, b);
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

/// Paints a silky multi-layer neon aurora wave sweeping across the center-right of the hero banner.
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

/// Paints the silky translucent neon aurora wave in the bottom-left corner of the sidebar.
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

/// Photorealistic MSI PRO B760M-A WIFI motherboard studio preview with live 60 FPS RGB underglow
/// and illuminated board header accents (MSI motherboard centered cleanly — zero TC logo overlay).
pub fn paint_motherboard_preview(
    painter: &Painter,
    rect: Rect,
    cfg: &ZoneLightingConfig,
    time: f64,
    motherboard_tex: &TextureHandle,
) {
    let clipped = painter.with_clip_rect(rect);

    // Deep obsidian studio backdrop
    paint_shaded_quad(
        &clipped,
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        Color32::from_rgb(8, 11, 22),
        Color32::from_rgb(13, 17, 34),
        Color32::from_rgb(7, 9, 20),
        Color32::from_rgb(11, 14, 28),
    );

    // Center the square MSI PRO B760M-A WIFI board cleanly inside the preview box
    let pad = (rect.height() * 0.04).clamp(3.0, 7.0);
    let side = (rect.width() - pad * 2.0).min(rect.height() - pad * 2.0).max(24.0);
    let board_rect = Rect::from_center_size(rect.center(), vec2(side, side));

    // Live 60 FPS ambient RGB underglow radiating softly behind the real MSI board
    if cfg.enabled && cfg.effect != RgbEffect::Off {
        let c_tl = live_zone_color(cfg, 0.08, time);
        let c_tr = live_zone_color(cfg, 0.36, time);
        let c_br = live_zone_color(cfg, 0.66, time);
        let c_bl = live_zone_color(cfg, 0.90, time);

        let glow_r = side * 0.44;
        for (center, col, alpha) in [
            (pos2(board_rect.left() + side * 0.22, board_rect.top() + side * 0.28), c_tl, 52u8),
            (pos2(board_rect.right() - side * 0.18, board_rect.top() + side * 0.26), c_tr, 54u8),
            (pos2(board_rect.right() - side * 0.20, board_rect.bottom() - side * 0.22), c_br, 56u8),
            (pos2(board_rect.left() + side * 0.24, board_rect.bottom() - side * 0.20), c_bl, 48u8),
        ] {
            clipped.circle_filled(
                center,
                glow_r,
                Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha / 2),
            );
            clipped.circle_filled(
                center,
                glow_r * 0.62,
                Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), alpha),
            );
        }

        // Crisp neon edge-underglow border hugging the back of the motherboard
        let perimeter_pts = [
            pos2(board_rect.left() + side * 0.08, board_rect.top() + side * 0.10),
            pos2(board_rect.right() - side * 0.08, board_rect.top() + side * 0.10),
            pos2(board_rect.right() - side * 0.08, board_rect.bottom() - side * 0.08),
            pos2(board_rect.left() + side * 0.08, board_rect.bottom() - side * 0.08),
            pos2(board_rect.left() + side * 0.08, board_rect.top() + side * 0.10),
        ];
        let hws = [side * 0.09; 5];
        let cols = [
            Color32::from_rgba_unmultiplied(c_tl.r(), c_tl.g(), c_tl.b(), 88),
            Color32::from_rgba_unmultiplied(c_tr.r(), c_tr.g(), c_tr.b(), 88),
            Color32::from_rgba_unmultiplied(c_br.r(), c_br.g(), c_br.b(), 88),
            Color32::from_rgba_unmultiplied(c_bl.r(), c_bl.g(), c_bl.b(), 88),
            Color32::from_rgba_unmultiplied(c_tl.r(), c_tl.g(), c_tl.b(), 88),
        ];
        paint_feathered_ribbon(&clipped, &perimeter_pts, &hws, &cols);
    }

    // Photorealistic MSI PRO B760M-A WIFI motherboard image in the middle
    clipped.image(
        motherboard_tex.id(),
        board_rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        Color32::WHITE,
    );

    // Subtle live RGB header indicator glow points at real MS-7D99 header locations
    // (JARGB_V2_1 top-right, JARGB_V2_2 bottom-left, JRGB1 bottom-right)
    if cfg.enabled && cfg.effect != RgbEffect::Off {
        for (fx, fy, phase) in [(0.86_f32, 0.13_f32, 0.20_f32), (0.30, 0.91, 0.55), (0.79, 0.91, 0.85)] {
            let hc = live_zone_color(cfg, phase, time);
            let hp = pos2(board_rect.left() + side * fx, board_rect.top() + side * fy);
            let r = (side * 0.035).clamp(2.2, 5.5);
            clipped.circle_filled(hp, r * 2.2, Color32::from_rgba_unmultiplied(hc.r(), hc.g(), hc.b(), 72));
            clipped.circle_filled(hp, r * 0.72, lerp_color(hc, Color32::WHITE, 0.45));
        }
    }

    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, Color32::from_rgb(44, 55, 92)),
        egui::StrokeKind::Inside,
    );
}

/// Interactive result returned by `interactive_ram_preview`:
/// - `ClickStick(i)` -> toggle highlight on stick `i` (clicking the already-highlighted stick returns to normal!)
/// - `ClearSelection` -> clicked empty studio background -> return to normal!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RamPreviewEvent {
    None,
    ToggleStick(usize),
    ClearSelection,
}

/// Crisp SVG-look 3D DDR5 RAM selector using 2x-supersampled layered GPU textures:
/// - Shows ONLY the motherboard's detected sticks (e.g. 2 sticks: `DIMMA2` & `DIMMB2`).
/// - Click a stick -> smoothly lifts & highlights ONLY that stick with a glowing cyan SVG outline.
/// - Click the same stick again (or empty space) -> smoothly glides back to normal.
/// - Click the other stick -> switches highlight smoothly to that stick!
/// - Live 10-zone horizontal UV tinting across each stick's 3D acrylic diffuser at 60 FPS!
#[allow(clippy::too_many_arguments)]
pub fn interactive_ram_preview(
    ui: &mut egui::Ui,
    size: Vec2,
    tex: &UiTextures,
    detected_sticks: &[DetectedRamStick],
    sticks: &[ZoneLightingConfig],
    synced_cfg: &ZoneLightingConfig,
    sync_all: bool,
    selected_stick: Option<usize>,
    stick_lifts: &[f32; 4],
    time: f64,
) -> RamPreviewEvent {
    let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click());
    let outer_painter = ui.painter();
    let clipped = outer_painter.with_clip_rect(rect);

    // Deep obsidian studio backdrop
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
    let w = rect.width();
    let h = rect.height();
    let aspect = 440.0_f32 / 240.0_f32;

    // Fit photorealistic TeamGroup T-Force Delta RGB DDR5 sprites cleanly inside the studio box
    let stick_w = (w * 0.96).min(h * 1.48);
    let stick_h = stick_w / aspect;
    let total_span_y = match count {
        1 => 0.0,
        2 => (h - stick_h - 6.0).clamp(24.0, stick_h * 0.72),
        3 => (h - stick_h - 6.0).clamp(32.0, stick_h * 1.05),
        _ => (h - stick_h - 6.0).clamp(36.0, stick_h * 1.25),
    };
    let start_y = rect.center().y - (stick_h + total_span_y) * 0.5;
    let start_x = rect.center().x - stick_w * 0.5 - (count.saturating_sub(1) as f32) * 3.0;

    let mut stick_rects = Vec::with_capacity(count);
    let mut hit_polys = Vec::with_capacity(count);

    for idx in 0..count {
        let frac = if count == 1 {
            0.0
        } else {
            idx as f32 / (count - 1) as f32
        };
        let lift = stick_lifts.get(idx).copied().unwrap_or(0.0);
        let lift_px = lift * (h * 0.048).clamp(3.5, 7.0);
        let x = start_x + frac * ((count - 1) as f32 * 6.0);
        let y = start_y + frac * total_span_y - lift_px;
        let r = Rect::from_min_size(pos2(x, y), vec2(stick_w, stick_h));

        // Accurate angled silhouette quad matching the real T-Force Delta RGB DDR5 sprite (440x240)
        let poly = [
            pos2(r.left() + r.width() * 0.13, r.top() + r.height() * 0.36),
            pos2(r.left() + r.width() * 0.86, r.top() + r.height() * 0.09),
            pos2(r.left() + r.width() * 0.86, r.top() + r.height() * 0.58),
            pos2(r.left() + r.width() * 0.14, r.top() + r.height() * 0.90),
        ];
        stick_rects.push(r);
        hit_polys.push(poly);
    }

    // Hit-test front-to-back so the foreground stick wins cleanly
    let pointer_pos = ui.input(|i| i.pointer.hover_pos());
    let mut hovered_idx: Option<usize> = None;
    if let Some(pt) = pointer_pos {
        for idx in (0..count).rev() {
            if point_in_quad(pt, &hit_polys[idx]) {
                hovered_idx = Some(idx);
                break;
            }
        }
    }

    if hovered_idx.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }

    let event = if resp.clicked() {
        if let Some(hidx) = hovered_idx {
            RamPreviewEvent::ToggleStick(hidx)
        } else if selected_stick.is_some() {
            RamPreviewEvent::ClearSelection
        } else {
            RamPreviewEvent::None
        }
    } else {
        RamPreviewEvent::None
    };

    let any_selected = !sync_all && selected_stick.is_some();
    let uv_full = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let pulse = 0.5 + 0.5 * ((time as f32) * 4.5).sin();

    // Render sticks back-to-front using layered crisp SVG textures!
    for idx in 0..count {
        let r = stick_rects[idx];
        let cfg = if sync_all { synced_cfg } else { &sticks[idx] };
        let is_selected = !sync_all && selected_stick == Some(idx);
        let is_hovered = hovered_idx == Some(idx);
        let lift = stick_lifts.get(idx).copied().unwrap_or(0.0);

        // Dim non-selected sticks slightly when another stick is focused so the highlighted one pops!
        let focus_dim = if any_selected && !is_selected {
            0.70_f32
        } else {
            1.0_f32
        };

        // 1. Real Gaussian-blurred live RGB bloom behind/around the diffuser
        let glow_col = live_zone_color(cfg, idx as f32 * 0.30 + 0.5, time);
        let glow_alpha = ((if is_selected { 225.0 } else { 175.0 }) * focus_dim) as u8;
        clipped.image(
            tex.ram_glow.id(),
            r,
            uv_full,
            Color32::from_rgba_unmultiplied(glow_col.r(), glow_col.g(), glow_col.b(), glow_alpha),
        );

        // 2. Crisp glowing SVG selection outline when highlighted (or gentle hover outline)
        if lift > 0.02 || is_selected {
            let rim_rgb = lerp_color(NEON_CYAN, Color32::from_rgb(210, 245, 255), pulse * 0.45);
            let alpha = (245.0 * lift.max(if is_selected { 0.85 } else { 0.0 })) as u8;
            clipped.image(
                tex.ram_outline.id(),
                r,
                uv_full,
                Color32::from_rgba_unmultiplied(rim_rgb.r(), rim_rgb.g(), rim_rgb.b(), alpha),
            );
        } else if is_hovered {
            clipped.image(
                tex.ram_outline.id(),
                r,
                uv_full,
                Color32::from_rgba_unmultiplied(195, 225, 255, 130),
            );
        }

        // 3. Crisp SVG dark metallic heatspreader + gold DDR5 pins
        let body_tint = if any_selected && !is_selected {
            Color32::from_rgba_unmultiplied(185, 190, 210, 215)
        } else {
            Color32::WHITE
        };
        clipped.image(tex.ram_body.id(), r, uv_full, body_tint);

        // 4. Live 10-zone horizontally tinted 3D acrylic RGB diffuser bar!
        let segs = 10usize;
        for s in 0..segs {
            let u0 = s as f32 / segs as f32;
            let u1 = (s + 1) as f32 / segs as f32;
            let x0 = r.left() + r.width() * u0;
            let x1 = r.left() + r.width() * u1;
            let seg_rect = Rect::from_min_max(pos2(x0, r.top()), pos2(x1, r.bottom()));
            let seg_uv = Rect::from_min_max(pos2(u0, 0.0), pos2(u1, 1.0));
            let c = scale_c32(
                live_zone_color(cfg, idx as f32 * 0.28 + ((u0 + u1) * 0.5) * 0.72, time),
                focus_dim,
            );
            clipped.image(tex.ram_diffuser.id(), seg_rect, seg_uv, c);
        }

        // Tiny clean slot indicator badge tucked unobtrusively at the right edge of the stick
        let slot_tag = detected_sticks
            .get(idx)
            .map(|d| short_badge_label(&d.slot_name, idx))
            .unwrap_or_else(|| format!("S{}", idx + 1));
        clipped.text(
            pos2(r.left() + r.width() * 0.90, r.top() + r.height() * 0.42),
            egui::Align2::LEFT_CENTER,
            slot_tag,
            egui::FontId::proportional(if h > 140.0 { 11.0 } else { 9.5 }),
            if is_selected {
                NEON_CYAN
            } else if any_selected {
                TEXT_MUTED
            } else {
                TEXT_SECONDARY
            },
        );
    }

    outer_painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, Color32::from_rgb(44, 55, 92)),
        egui::StrokeKind::Inside,
    );

    event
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

/// Paints a refined frosted-violet & cool-silver luminous rim around the Phone Monitor card
/// matching the left sidebar's sleek glass aesthetic.
pub fn paint_phone_bezel_glow(painter: &Painter, rect: Rect) {
    let rect = rect.shrink(0.5);
    let r = 18.0_f32;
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
    let violet = Color32::from_rgb(154, 108, 246);
    let slate_silver = Color32::from_rgb(112, 128, 178);
    let cool_indigo = Color32::from_rgb(86, 104, 186);
    let n = pts.len();
    for i in 0..n {
        let a = pts[i];
        let b = pts[(i + 1) % n];
        let u = i as f32 / n as f32;
        let col = if u < 0.35 {
            lerp_color(violet, cool_indigo, u / 0.35)
        } else if u < 0.72 {
            lerp_color(cool_indigo, slate_silver, (u - 0.35) / 0.37)
        } else {
            lerp_color(slate_silver, violet, (u - 0.72) / 0.28)
        };
        painter.line_segment(
            [a, b],
            Stroke::new(3.2_f32, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 20)),
        );
        painter.line_segment([a, b], Stroke::new(1.15_f32, col));
    }
}

/// Sleek tilted mini smartphone illustration tucked beside "Phone Monitoring".
pub fn paint_mini_phone_graphic(painter: &Painter, rect: Rect) {
    let clipped = painter.with_clip_rect(rect);
    let w = rect.width();
    let h = rect.height();
    let p = |fx: f32, fy: f32| pos2(rect.left() + w * fx, rect.top() + h * fy);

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

/// Sleek neon slider with a glowing white circular thumb matching the mockup!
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

/// Draws a sleek horizontal gradient progress bar with optional glowing white tip knob (like the mockup's fan bars!).
pub fn paint_gradient_bar(
    ui: &mut egui::Ui,
    fraction: f32,
    height: f32,
    left_col: Color32,
    right_col: Color32,
) {
    paint_gradient_bar_impl(ui, fraction, height, left_col, right_col, false);
}

pub fn paint_fan_duty_bar(
    ui: &mut egui::Ui,
    fraction: f32,
    height: f32,
    left_col: Color32,
    right_col: Color32,
) {
    paint_gradient_bar_impl(ui, fraction, height, left_col, right_col, true);
}

/// Interactive draggable fan-speed bar used on the Dashboard when `CoolingMode::Custom` is active.
/// Returns `Some(new_percent)` whenever the user clicks or drags the bar.
pub fn interactive_fan_duty_slider(
    ui: &mut egui::Ui,
    current_pct: f32,
    min_pct: f32,
    height: f32,
    left_col: Color32,
    right_col: Color32,
) -> Option<f32> {
    let width = ui.available_width().max(48.0);
    let alloc_h = height.max(16.0);
    let (alloc_rect, resp) =
        ui.allocate_exact_size(Vec2::new(width, alloc_h), egui::Sense::click_and_drag());

    let mut changed_to: Option<f32> = None;
    let mut display_pct = current_pct.clamp(min_pct, 100.0);
    if (resp.clicked() || resp.dragged()) && resp.interact_pointer_pos().is_some() {
        let px = resp.interact_pointer_pos().unwrap().x;
        let t = ((px - alloc_rect.left()) / alloc_rect.width().max(1.0)).clamp(0.0, 1.0);
        let next = (t * 100.0).clamp(min_pct, 100.0).round();
        if (next - display_pct).abs() >= 0.5 || resp.clicked() {
            display_pct = next;
            changed_to = Some(next);
        }
    }

    let rect = Rect::from_min_max(
        pos2(alloc_rect.left(), alloc_rect.center().y - height * 0.5),
        pos2(alloc_rect.right(), alloc_rect.center().y + height * 0.5),
    );
    let painter = ui.painter();
    let r = CornerRadius::same((height * 0.5) as u8);
    painter.rect_filled(rect, r, TRACK_BG);

    // Subtle safety floor marker when AIO pump has a minimum floor (65%)
    if min_pct > 1.0 {
        let floor_x = rect.left() + rect.width() * (min_pct / 100.0);
        painter.line_segment(
            [pos2(floor_x, rect.top() - 1.5), pos2(floor_x, rect.bottom() + 1.5)],
            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(176, 108, 255, 110)),
        );
    }

    let clamped = (display_pct / 100.0).clamp(0.0, 1.0);
    let fill_w = (rect.width() * clamped).max(0.0);
    if fill_w > 0.8 {
        let cap_r = height * 0.5;
        if fill_w <= height {
            let pill = Rect::from_min_max(rect.min, pos2(rect.left() + fill_w.max(height), rect.bottom()));
            painter.rect_filled(pill, r, left_col);
        } else {
            let end_col = lerp_color(left_col, right_col, clamped.max(0.15));
            let lx = rect.left() + cap_r;
            let rx = (rect.left() + fill_w - cap_r).max(lx);
            painter.circle_filled(pos2(lx, rect.center().y), cap_r, left_col);
            painter.circle_filled(pos2(rx, rect.center().y), cap_r, end_col);
            if rx > lx {
                paint_shaded_quad(
                    painter,
                    pos2(lx, rect.top()),
                    pos2(rx, rect.top()),
                    pos2(rx, rect.bottom()),
                    pos2(lx, rect.bottom()),
                    left_col,
                    end_col,
                    end_col,
                    left_col,
                );
            }
        }
    }

    let active = resp.hovered() || resp.dragged();
    let knob_x = (rect.left() + fill_w).clamp(rect.left() + 5.5, rect.right() - 5.5);
    let c = pos2(knob_x, rect.center().y);
    painter.circle_filled(
        c,
        if active { 8.5 } else { 6.8 },
        Color32::from_rgba_unmultiplied(right_col.r(), right_col.g(), right_col.b(), if active { 110 } else { 65 }),
    );
    painter.circle_filled(c, if active { 5.2 } else { 4.6 }, Color32::WHITE);
    if active {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    changed_to
}

fn paint_gradient_bar_impl(
    ui: &mut egui::Ui,
    fraction: f32,
    height: f32,
    left_col: Color32,
    right_col: Color32,
    with_knob: bool,
) {
    let width = ui.available_width().max(36.0);
    let alloc_h = if with_knob { height.max(12.0) } else { height };
    let (alloc_rect, _) = ui.allocate_exact_size(Vec2::new(width, alloc_h), egui::Sense::hover());
    let rect = Rect::from_min_max(
        pos2(alloc_rect.left(), alloc_rect.center().y - height * 0.5),
        pos2(alloc_rect.right(), alloc_rect.center().y + height * 0.5),
    );
    let painter = ui.painter();
    let r = CornerRadius::same((height * 0.5) as u8);
    painter.rect_filled(rect, r, TRACK_BG);

    let clamped = fraction.clamp(0.0, 1.0);
    let fill_w = (rect.width() * clamped).max(0.0);
    if fill_w > 0.8 {
        let cap_r = height * 0.5;
        if fill_w <= height {
            let pill = Rect::from_min_max(rect.min, pos2(rect.left() + fill_w.max(height), rect.bottom()));
            painter.rect_filled(pill, r, left_col);
        } else {
            // Razor-smooth pill gradient: left round cap + continuous vertex-shaded quad + right round cap
            let end_col = lerp_color(left_col, right_col, clamped.max(0.15));
            let lx = rect.left() + cap_r;
            let rx = (rect.left() + fill_w - cap_r).max(lx);
            painter.circle_filled(pos2(lx, rect.center().y), cap_r, left_col);
            painter.circle_filled(pos2(rx, rect.center().y), cap_r, end_col);
            if rx > lx {
                paint_shaded_quad(
                    painter,
                    pos2(lx, rect.top()),
                    pos2(rx, rect.top()),
                    pos2(rx, rect.bottom()),
                    pos2(lx, rect.bottom()),
                    left_col,
                    end_col,
                    end_col,
                    left_col,
                );
            }
        }
    }

    if with_knob {
        let knob_x = (rect.left() + fill_w).clamp(rect.left() + 4.5, rect.right() - 4.5);
        let c = pos2(knob_x, rect.center().y);
        painter.circle_filled(
            c,
            6.5,
            Color32::from_rgba_unmultiplied(right_col.r(), right_col.g(), right_col.b(), 65),
        );
        painter.circle_filled(c, 4.4, Color32::WHITE);
    }
}

/// Renders a frosted-violet glass toggle pill switch matching the left sidebar's active pill.
pub fn neon_toggle(ui: &mut egui::Ui, on: &mut bool) -> egui::Response {
    let desired = vec2(38.0, 20.0);
    let (rect, mut resp) = ui.allocate_exact_size(desired, egui::Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let painter = ui.painter();
    let (bg, border) = if *on {
        (Color32::from_rgb(72, 38, 138), Color32::from_rgb(176, 108, 255))
    } else {
        (Color32::from_rgb(20, 24, 44), Color32::from_rgb(56, 66, 104))
    };
    if *on {
        painter.rect_filled(
            rect.expand(1.2),
            CornerRadius::same(11),
            Color32::from_rgba_unmultiplied(168, 85, 247, 30),
        );
    }
    painter.rect_filled(rect, CornerRadius::same(10), bg);
    // Subtle top frosted glass sheen
    let sheen = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.center().y));
    painter.rect_filled(
        sheen,
        CornerRadius::same(10),
        Color32::from_rgba_unmultiplied(210, 196, 255, if *on { 24 } else { 10 }),
    );
    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );
    let knob_x = if *on { rect.right() - 10.0 } else { rect.left() + 10.0 };
    let knob_col = if *on { Color32::WHITE } else { Color32::from_rgb(164, 174, 206) };
    painter.circle_filled(pos2(knob_x, rect.center().y), 7.0, knob_col);
    resp
}

/// Paints a crisp status circle dot.
pub fn paint_status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, 12.0), egui::Sense::hover());
    ui.painter().circle_filled(
        rect.center(),
        5.0,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 44),
    );
    ui.painter().circle_filled(rect.center(), 3.2, color);
}

/// Sleek frosted dark-glass status pill with a glowing status dot (matches the left sidebar chrome).
pub fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let border = Color32::from_rgba_unmultiplied(
        ((color.r() as u16 + 148) / 2) as u8,
        ((color.g() as u16 + 132) / 2) as u8,
        ((color.b() as u16 + 210) / 2) as u8,
        140,
    );
    let resp = egui::Frame::NONE
        .fill(Color32::from_rgb(19, 23, 44))
        .stroke(Stroke::new(1.0_f32, border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(9, 3))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (dr, _) = ui.allocate_exact_size(vec2(8.0, 12.0), egui::Sense::hover());
                ui.painter().circle_filled(
                    dr.center(),
                    4.6,
                    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 52),
                );
                ui.painter().circle_filled(dr.center(), 2.8, color);
                ui.label(egui::RichText::new(text).size(11.0).color(TEXT_PRIMARY));
            });
        });
    let r = resp.response.rect;
    let sheen = Rect::from_min_max(r.min, pos2(r.max.x, r.center().y));
    ui.painter().rect_filled(
        sheen,
        CornerRadius::same(10),
        Color32::from_rgba_unmultiplied(208, 196, 255, 11),
    );
}

/// Draws a crisp card header with the 3D frosted sidebar icon texture + bold title.
pub fn card_header_title_3d(
    ui: &mut egui::Ui,
    textures: &UiTextures,
    icon: IconKind,
    icon_col: Color32,
    title: &str,
    size: f32,
) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 7.0;
        let (r, _) = ui.allocate_exact_size(vec2(22.0, 22.0), egui::Sense::hover());
        if let Some(tex) = textures.sidebar_icon(icon) {
            ui.painter().image(
                tex.id(),
                r,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            paint_icon(ui.painter(), r, icon, icon_col);
        }
        ui.label(egui::RichText::new(title).size(size).strong().color(TEXT_PRIMARY));
    });
}

/// Draws a crisp card header with vector icon + bold title (fallback where textures aren't passed).
#[allow(dead_code)]
pub fn card_header_title(ui: &mut egui::Ui, icon: IconKind, icon_col: Color32, title: &str, size: f32) {
    ui.horizontal(|ui| {
        let (r, _) = ui.allocate_exact_size(vec2(20.0, 20.0), egui::Sense::hover());
        paint_icon(ui.painter(), r, icon, icon_col);
        ui.label(egui::RichText::new(title).size(size).strong().color(TEXT_PRIMARY));
    });
}

/// Draws a sleek frosted-glass feature row with the matching 3D sidebar icon + subtle status dot.
pub fn phone_feature_row_3d(
    ui: &mut egui::Ui,
    textures: &UiTextures,
    icon: IconKind,
    icon_col: Color32,
    label: &str,
    active: bool,
) {
    egui::Frame::NONE
        .fill(Color32::from_rgb(17, 21, 41))
        .stroke(Stroke::new(1.0_f32, Color32::from_rgb(44, 52, 86)))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(9, 5))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let (ir, _) = ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
                if let Some(tex) = textures.sidebar_icon(icon) {
                    ui.painter().image(
                        tex.id(),
                        ir,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        Color32::WHITE,
                    );
                } else {
                    paint_icon(ui.painter(), ir, icon, icon_col);
                }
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

    #[test]
    fn embedded_studio_textures_decode_cleanly_and_rpm_formats() {
        assert!(image::load_from_memory(MOTHERBOARD_MSI_PNG_BYTES).is_ok());
        assert!(image::load_from_memory(FAN_RING_PNG_BYTES).is_ok());
        assert!(image::load_from_memory(FAN_BLADES_PNG_BYTES).is_ok());
        assert!(image::load_from_memory(RAM_BODY_PNG_BYTES).is_ok());
        assert!(image::load_from_memory(RAM_DIFFUSER_PNG_BYTES).is_ok());
        assert!(image::load_from_memory(RAM_GLOW_PNG_BYTES).is_ok());
        assert!(image::load_from_memory(RAM_OUTLINE_PNG_BYTES).is_ok());
        for bytes in [
            NAV_DASHBOARD_PNG,
            NAV_COOLING_PNG,
            NAV_LIGHTING_PNG,
            NAV_MOTHERBOARD_PNG,
            NAV_RAM_PNG,
            NAV_PERFORMANCE_PNG,
            NAV_PHONE_PNG,
            NAV_DRIVERS_PNG,
            NAV_PROFILES_PNG,
            NAV_SETTINGS_PNG,
        ] {
            let im = image::load_from_memory(bytes).expect("decode sidebar studio icon");
            assert_eq!((im.width(), im.height()), (64, 64));
        }
        for bytes in [
            HW_TOWER_PNG,
            HW_LAPTOP_PNG,
            HW_CPU_INTEL_PNG,
            HW_CPU_AMD_PNG,
            HW_GPU_NVIDIA_PNG,
            HW_GPU_GENERIC_PNG,
            HW_RAM_DDR5_PNG,
            HW_MB_MSI_PNG,
            HW_MB_GENERIC_PNG,
        ] {
            let im = image::load_from_memory(bytes).expect("decode hardware 3D banner icon");
            assert!(im.width() >= 96 && im.height() >= 96);
        }

        assert_eq!(fan_angular_velocity_rad_s(0), 0.0);
        assert!(
            fan_angular_velocity_rad_s(2400) > fan_angular_velocity_rad_s(1100) * 2.0,
            "2400 RPM fan must spin noticeably (>2x) faster than 1100 RPM fan"
        );
        assert_eq!(format_rpm(2404), "2,404 RPM");
        assert_eq!(format_rpm(850), "850 RPM");

        let (s0, p0) = wake_spin_factor(0.0);
        let (sm, pm) = wake_spin_factor(0.32);
        let (s1, p1) = wake_spin_factor(0.70);
        assert!((s0 - 0.22).abs() < 0.01 && (p0 - 1.0).abs() < 0.01);
        assert!(sm > 0.5 && sm < 0.95 && pm > 0.1 && pm < 0.7);
        assert_eq!((s1, p1), (1.0, 0.0));
    }
}
