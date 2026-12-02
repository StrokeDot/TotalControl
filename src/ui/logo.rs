//! Embedded owner Total Control logo, studio-grade supersampled 60 FPS GPU-rotated neon fans,
//! clickable animated SVG-look 3D DDR5 RAM sticks, silky mesh aurora waves, dark-glass MSI
//! motherboard preview, glowing phone bezel, and custom neon sliders.

use crate::core::hardware::DetectedRamStick;
use crate::core::rgb::{RgbEffect, ZoneLightingConfig};
use crate::ui::icons::{IconKind, paint_icon};
use crate::ui::theme::{
    self, NEON_BLUE, NEON_CYAN, NEON_PINK, NEON_PURPLE, TEXT_MUTED, TEXT_PRIMARY, TEXT_SECONDARY,
    TRACK_BG, lerp_color, rainbow_at,
};
use egui::{
    Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Shape, Stroke, TextureHandle, Vec2, pos2, vec2,
};

const LOGO_PNG_BYTES: &[u8] = include_bytes!("../../assets/logo.png");
const MOTHERBOARD_MSI_PNG_BYTES: &[u8] = include_bytes!("../../assets/motherboard_msi.png");
const MOTHERBOARD_MSI_GLOW_PNG_BYTES: &[u8] = include_bytes!("../../assets/motherboard_msi_glow.png");
const FAN_RING_PNG_BYTES: &[u8] = include_bytes!("../../assets/fan_ring.png");
const FAN_BLADES_PNG_BYTES: &[u8] = include_bytes!("../../assets/fan_blades.png");
const RAM_DDR5_BODY_PNG_BYTES: &[u8] = include_bytes!("../../assets/ram_ddr5_body.png");
const RAM_DDR5_GLOW_PNG_BYTES: &[u8] = include_bytes!("../../assets/ram_ddr5_glow.png");
const RAM_DDR5_OUTLINE_PNG_BYTES: &[u8] = include_bytes!("../../assets/ram_ddr5_outline.png");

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

const DRV_WIFI_PNG: &[u8] = include_bytes!("../../assets/icons/drv_wifi.png");
const DRV_ETHERNET_PNG: &[u8] = include_bytes!("../../assets/icons/drv_ethernet.png");
const DRV_BLUETOOTH_PNG: &[u8] = include_bytes!("../../assets/icons/drv_bluetooth.png");
const DRV_AUDIO_PNG: &[u8] = include_bytes!("../../assets/icons/drv_audio.png");

/// GPU-uploaded supersampled textures loaded once at startup.
pub struct UiTextures {
    pub logo: TextureHandle,
    pub motherboard_msi: TextureHandle,
    pub motherboard_msi_glow: TextureHandle,
    pub fan_ring: TextureHandle,
    pub fan_blades: TextureHandle,
    pub ram_ddr5_body: TextureHandle,
    pub ram_ddr5_glow: TextureHandle,
    pub ram_ddr5_outline: TextureHandle,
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
    pub drv_shield_silver: TextureHandle,
    pub drv_mb_msi_silver: TextureHandle,
    pub drv_mb_generic_silver: TextureHandle,
    pub drv_gpu_nvidia_silver: TextureHandle,
    pub drv_gpu_generic_silver: TextureHandle,
    pub drv_cpu_intel_silver: TextureHandle,
    pub drv_cpu_amd_silver: TextureHandle,
    pub drv_me_silver: TextureHandle,
    pub drv_wifi: TextureHandle,
    pub drv_ethernet: TextureHandle,
    pub drv_bluetooth: TextureHandle,
    pub drv_audio: TextureHandle,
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

/// Converts an embedded colored 3D app icon into a brushed cool-titanium silver variant at load time
/// (0 extra binary bytes, 100% matching silhouette & lighting across Drivers & BIOS cards).
fn load_silver_png_texture(ctx: &egui::Context, name: &str, bytes: &[u8]) -> TextureHandle {
    let color_image = if let Ok(img) = image::load_from_memory(bytes) {
        let mut rgba = img.to_rgba8();
        for px in rgba.pixels_mut() {
            let a = px[3];
            if a == 0 {
                continue;
            }
            let lum = (0.299 * px[0] as f32 + 0.587 * px[1] as f32 + 0.114 * px[2] as f32) / 255.0;
            // Subtle metallic S-curve + cool brushed-titanium tint
            let lifted = (lum.powf(0.88) * 1.10).clamp(0.0, 1.0);
            let s = lifted * lifted * (3.0 - 2.0 * lifted);
            let m = lifted * 0.65 + s * 0.35;
            px[0] = (m * 238.0).clamp(0.0, 255.0) as u8;
            px[1] = (m * 244.0).clamp(0.0, 255.0) as u8;
            px[2] = (m * 255.0).clamp(0.0, 255.0) as u8;
        }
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
            motherboard_msi_glow: load_png_texture(
                ctx,
                "tc_mb_msi_glow",
                MOTHERBOARD_MSI_GLOW_PNG_BYTES,
            ),
            fan_ring: load_png_texture(ctx, "tc_fan_ring", FAN_RING_PNG_BYTES),
            fan_blades: load_png_texture(ctx, "tc_fan_blades", FAN_BLADES_PNG_BYTES),
            ram_ddr5_body: load_png_texture(ctx, "tc_ram_ddr5_body", RAM_DDR5_BODY_PNG_BYTES),
            ram_ddr5_glow: load_png_texture(ctx, "tc_ram_ddr5_glow", RAM_DDR5_GLOW_PNG_BYTES),
            ram_ddr5_outline: load_png_texture(ctx, "tc_ram_ddr5_outline", RAM_DDR5_OUTLINE_PNG_BYTES),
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
            drv_shield_silver: load_silver_png_texture(ctx, "tc_drv_shield_silver", NAV_DRIVERS_PNG),
            drv_mb_msi_silver: load_silver_png_texture(ctx, "tc_drv_mb_msi_silver", HW_MB_MSI_PNG),
            drv_mb_generic_silver: load_silver_png_texture(ctx, "tc_drv_mb_generic_silver", HW_MB_GENERIC_PNG),
            drv_gpu_nvidia_silver: load_silver_png_texture(ctx, "tc_drv_gpu_nvidia_silver", HW_GPU_NVIDIA_PNG),
            drv_gpu_generic_silver: load_silver_png_texture(ctx, "tc_drv_gpu_generic_silver", HW_GPU_GENERIC_PNG),
            drv_cpu_intel_silver: load_silver_png_texture(ctx, "tc_drv_cpu_intel_silver", HW_CPU_INTEL_PNG),
            drv_cpu_amd_silver: load_silver_png_texture(ctx, "tc_drv_cpu_amd_silver", HW_CPU_AMD_PNG),
            drv_me_silver: load_silver_png_texture(ctx, "tc_drv_me_silver", NAV_SETTINGS_PNG),
            drv_wifi: load_png_texture(ctx, "tc_drv_wifi", DRV_WIFI_PNG),
            drv_ethernet: load_png_texture(ctx, "tc_drv_ethernet", DRV_ETHERNET_PNG),
            drv_bluetooth: load_png_texture(ctx, "tc_drv_bluetooth", DRV_BLUETOOTH_PNG),
            drv_audio: load_png_texture(ctx, "tc_drv_audio", DRV_AUDIO_PNG),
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

/// Seamless periodic aurora palette (`aurora_palette(0.0) == aurora_palette(1.0)` — zero color seam!).
fn aurora_palette(t: f32) -> Color32 {
    let p = t.rem_euclid(1.0);
    let smooth = |x: f32| 0.5 - 0.5 * (x.clamp(0.0, 1.0) * std::f32::consts::PI).cos();
    let c0 = Color32::from_rgb(38, 198, 238);  // Ice cyan
    let c1 = Color32::from_rgb(76, 120, 246);  // Deep electric blue
    let c2 = Color32::from_rgb(154, 92, 246);  // Frosted violet
    let c3 = Color32::from_rgb(198, 86, 212);  // Soft orchid
    if p < 0.25 {
        lerp_color(c0, c1, smooth(p / 0.25))
    } else if p < 0.50 {
        lerp_color(c1, c2, smooth((p - 0.25) / 0.25))
    } else if p < 0.75 {
        lerp_color(c2, c3, smooth((p - 0.50) / 0.25))
    } else {
        lerp_color(c3, c0, smooth((p - 0.75) / 0.25))
    }
}

/// Paints a true smooth-falloff volumetric radial glow (concentric alpha-fading mesh -> ZERO sharp circle edges!).
fn paint_soft_radial_glow(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    col: Color32,
    center_alpha: u8,
) {
    if radius <= 1.0 || center_alpha == 0 {
        return;
    }
    let spokes = 28usize;
    let rings: [(f32, f32); 3] = [(0.34, 0.52), (0.68, 0.16), (1.0, 0.0)];
    let mut mesh = Mesh::default();
    let c0 = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), center_alpha);
    mesh.colored_vertex(center, c0);

    for (r_frac, a_frac) in rings {
        let a = (center_alpha as f32 * a_frac).round() as u8;
        let rc = Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), a);
        for s in 0..spokes {
            let ang = (s as f32 / spokes as f32) * std::f32::consts::TAU;
            let pt = pos2(
                center.x + ang.cos() * radius * r_frac,
                center.y + ang.sin() * radius * r_frac,
            );
            mesh.colored_vertex(pt, rc);
        }
    }

    // Center fan -> ring 0
    for s in 0..spokes {
        let next = (s + 1) % spokes;
        mesh.add_triangle(0, (1 + s) as u32, (1 + next) as u32);
    }
    // Ring 0 -> ring 1 -> ring 2
    for ring_idx in 0..2 {
        let r0 = 1 + ring_idx * spokes;
        let r1 = r0 + spokes;
        for s in 0..spokes {
            let next = (s + 1) % spokes;
            let a0 = (r0 + s) as u32;
            let b0 = (r0 + next) as u32;
            let a1 = (r1 + s) as u32;
            let b1 = (r1 + next) as u32;
            mesh.add_triangle(a0, a1, b1);
            mesh.add_triangle(a0, b1, b0);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Paints a silky, seamless aurora silk wave sweeping across the center-right of the hero banner.
pub fn paint_header_ribbon(painter: &Painter, rect: Rect, time: f64) {
    let clip = painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    let steps = 64usize;
    let t = (time * 0.14) as f32;
    let start_x = rect.left() + rect.width() * 0.24;
    let span_w = (rect.right() - start_x).max(60.0);

    let layers: [(f32, f32, f32, f32); 3] = [
        (-5.0, 24.0, 38.0, 0.0),
        (1.5, 13.0, 62.0, 0.18),
        (5.5, 5.5, 86.0, 0.36),
    ];

    for (l_idx, &(y_off, max_hw, max_alpha, phase_off)) in layers.iter().enumerate() {
        let mut pts = Vec::with_capacity(steps + 1);
        let mut hws = Vec::with_capacity(steps + 1);
        let mut cols = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = start_x + u * span_w;
            let wave = ((u * 3.2 - t * 1.4 + l_idx as f32 * 0.55).sin() * 10.5)
                + ((u * 1.6 + t * 0.7).cos() * 4.0);
            let y = rect.center().y + y_off + wave;
            // Smooth bell fade on BOTH left and right ends (zero hard edges!)
            let envelope = (u * std::f32::consts::PI).sin().clamp(0.0, 1.0).powf(1.35);
            let c = aurora_palette(u * 0.65 + phase_off + t * 0.08);
            pts.push(pos2(x, y));
            hws.push(max_hw * (0.40 + 0.60 * envelope));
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

/// Paints a silky, seamless frosted-violet & cyan aurora wave in the bottom-left of the sidebar.
pub fn paint_sidebar_aurora(painter: &Painter, rect: Rect, time: f64) {
    let clip = painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
    let steps = 48usize;
    let t = (time * 0.12) as f32;
    let base_y = rect.bottom() - 82.0;

    let layers: [(f32, f32, f32, f32); 3] = [
        (-10.0, 30.0, 32.0, 0.10),
        (2.0, 15.0, 52.0, 0.30),
        (8.5, 6.0, 76.0, 0.50),
    ];

    for (l_idx, &(y_off, max_hw, max_alpha, phase_off)) in layers.iter().enumerate() {
        let mut pts = Vec::with_capacity(steps + 1);
        let mut hws = Vec::with_capacity(steps + 1);
        let mut cols = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let u = i as f32 / steps as f32;
            let x = rect.left() + u * rect.width();
            let curve = (1.0 - u) * 26.0 - (u * u) * 14.0;
            let wave = ((u * 2.4 + t * 1.1 + l_idx as f32 * 0.65).sin()) * 7.0;
            let y = base_y + y_off + curve + wave;
            // Smooth fade on BOTH edges (dissolves softly at left and right margins!)
            let left_fade = (u / 0.18).clamp(0.0, 1.0);
            let right_fade = ((1.0 - u) / 0.45).clamp(0.0, 1.0);
            let fade = (left_fade * right_fade).powf(1.25);
            let c = aurora_palette(0.15 + u * 0.48 + phase_off + t * 0.06);
            pts.push(pos2(x, y));
            hws.push(max_hw * (0.42 + 0.58 * fade));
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

/// Evaluates the live rendered RGB color for a segment at normalized `phase` (`0.0..=1.0`),
/// calibrated to smooth, vivid physical ARGB hardware pacing.
pub fn live_zone_color(cfg: &ZoneLightingConfig, phase: f32, time: f64) -> Color32 {
    if !cfg.enabled || cfg.effect == RgbEffect::Off {
        return Color32::from_rgb(26, 30, 44);
    }
    // Smooth, visibly fluid hardware LED pacing: 0% -> 0.28x, 50% -> 0.84x, 75% -> 1.12x, 100% -> 1.40x
    let speed = 0.28 + (cfg.speed as f32 / 100.0) * 1.12;
    let t = (time as f32) * speed;
    let primary = Color32::from_rgb(cfg.color[0], cfg.color[1], cfg.color[2]);
    let secondary = Color32::from_rgb(cfg.color2[0], cfg.color2[1], cfg.color2[2]);

    let raw = match cfg.effect {
        RgbEffect::Off => Color32::from_rgb(26, 30, 44),
        RgbEffect::Static => primary,
        RgbEffect::Breathing => {
            // Silky deep cosine breath with gentle spatial shimmer across zones
            let breath = 0.5 - 0.5 * (t * 2.1 - phase * 0.45).cos();
            let pulse = 0.10 + 0.90 * breath.powf(1.25);
            scale_c32(primary, pulse)
        }
        RgbEffect::Flashing => {
            // Crisp strobe flash with quick luminous decay tail (keeps pure primary hue!)
            let cyc = (t * 1.35).rem_euclid(1.0);
            let pulse = if cyc < 0.24 {
                1.0
            } else {
                let d = ((cyc - 0.24) / 0.76).clamp(0.0, 1.0);
                0.10 + 0.90 * (1.0 - d).powf(2.6)
            };
            scale_c32(primary, pulse)
        }
        RgbEffect::ColorWave => {
            let mix = 0.5 + 0.5 * (t * 2.1 - phase * std::f32::consts::TAU).sin();
            let sheen = 0.86 + 0.14 * (t * 2.1 - phase * std::f32::consts::TAU * 2.0).cos();
            scale_c32(lerp_color(primary, secondary, mix), sheen)
        }
        RgbEffect::Meteor => {
            let head = (t * 0.68).rem_euclid(1.0);
            let dist = (head - phase.rem_euclid(1.0)).rem_euclid(1.0);
            let tail = (1.0 - dist * 2.35).clamp(0.0, 1.0).powf(1.85);
            let ambient = scale_c32(secondary, 0.16);
            lerp_color(ambient, primary, tail)
        }
        RgbEffect::SpectrumCycle => {
            // Smooth continuous full-spectrum glide with a subtle spatial sheen across the hardware
            rainbow_at(t * 0.15 + phase * 0.18)
        }
        RgbEffect::ColorShift => {
            let pulse = 0.34 + 0.66 * (0.5 - 0.5 * (t * 1.85 - phase * 0.6).cos());
            scale_c32(rainbow_at(t * 0.14 + phase * 0.10), pulse)
        }
        RgbEffect::RainbowWave => rainbow_at(phase * 0.92 - t * 0.32),
    };

    let b = (cfg.brightness as f32 / 100.0).clamp(0.12, 1.0);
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

/// Renders a high-resolution multi-zone vertex-colored LED glow mask across `cols x rows`,
/// giving silky smooth continuous color sweeps, waves, and meteors across real hardware LED channels.
#[allow(clippy::too_many_arguments)]
fn paint_multizone_led_mask(
    painter: &Painter,
    rect: Rect,
    glow_tex: &TextureHandle,
    cfg: &ZoneLightingConfig,
    time: f64,
    cols: usize,
    rows: usize,
    phase_offset: f32,
    phase_u: f32,
    phase_v: f32,
    alpha_scale: f32,
    whiten_core: f32,
) {
    let mut mesh = Mesh::with_texture(glow_tex.id());
    for iy in 0..=rows {
        let v = iy as f32 / rows as f32;
        let y = rect.top() + v * rect.height();
        for ix in 0..=cols {
            let u = ix as f32 / cols as f32;
            let x = rect.left() + u * rect.width();
            let phase = phase_offset + u * phase_u + v * phase_v;
            let base = live_zone_color(cfg, phase, time);
            // Emphasize luminous hot-filament highlight only where LED intensity is bright
            let intensity = base.r().max(base.g()).max(base.b()) as f32 / 255.0;
            let tinted = if whiten_core > 0.0 {
                lerp_color(base, Color32::WHITE, whiten_core * intensity)
            } else {
                base
            };
            let a = (255.0 * alpha_scale * (0.25 + 0.75 * intensity.sqrt())).clamp(0.0, 255.0) as u8;
            mesh.vertices.push(egui::epaint::Vertex {
                pos: pos2(x, y),
                uv: pos2(u, v),
                color: Color32::from_rgba_unmultiplied(tinted.r(), tinted.g(), tinted.b(), a),
            });
        }
    }
    let stride = (cols + 1) as u32;
    for iy in 0..rows {
        for ix in 0..cols {
            let a = (iy as u32) * stride + (ix as u32);
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            mesh.add_triangle(a, b, d);
            mesh.add_triangle(a, d, c);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Studio-grade titanium-gunmetal MSI Dragon motherboard preview with animated volumetric aura
/// and high-resolution (`12x12`) multi-zone LED channel lighting.
pub fn paint_motherboard_preview(
    painter: &Painter,
    rect: Rect,
    cfg: &ZoneLightingConfig,
    time: f64,
    motherboard_tex: &TextureHandle,
    motherboard_glow_tex: &TextureHandle,
) {
    let clip = painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);

    // Deep studio obsidian backdrop
    paint_shaded_quad(
        &clipped,
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        Color32::from_rgb(9, 12, 24),
        Color32::from_rgb(13, 17, 34),
        Color32::from_rgb(8, 10, 21),
        Color32::from_rgb(11, 14, 28),
    );

    let pad = (rect.height() * 0.035).clamp(2.5, 6.0);
    let side = (rect.width() - pad * 2.0).min(rect.height() - pad * 2.0).max(28.0);
    let board_rect = Rect::from_center_size(rect.center(), vec2(side, side));

    let lit = cfg.enabled && cfg.effect != RgbEffect::Off;
    let bright = (cfg.brightness as f32 / 100.0).clamp(0.15, 1.0);

    // 1. Dynamic volumetric case underglow behind the board (expands & shifts cleanly with live effect!)
    if lit {
        let anchors: [(f32, f32, f32, f32); 4] = [
            (0.16, 0.38, 0.10, 0.64), // Left VRM & Dragon
            (0.56, 0.16, 0.34, 0.52), // Top VRM heatsink
            (0.54, 0.84, 0.66, 0.66), // Bottom MSI PCH shield
            (0.84, 0.72, 0.88, 0.50), // Lower-right accent
        ];
        for (fx, fy, ph, rad_mult) in anchors {
            let col = live_zone_color(cfg, ph, time);
            let intensity = col.r().max(col.g()).max(col.b()) as f32 / 255.0;
            let rad = side * rad_mult * (0.82 + 0.24 * intensity);
            let amb_a = (86.0 * bright * (0.35 + 0.65 * intensity)) as u8;
            paint_soft_radial_glow(
                &clipped,
                pos2(board_rect.left() + side * fx, board_rect.top() + side * fy),
                rad,
                col,
                amb_a,
            );
        }
    }

    // 2. Crisp neutral titanium-gunmetal MSI Dragon + msi board
    let base_tint = if lit {
        Color32::WHITE
    } else {
        Color32::from_rgb(178, 184, 204)
    };
    clipped.image(
        motherboard_tex.id(),
        board_rect,
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
        base_tint,
    );

    // 3. Smooth 12x12 multi-zone LED light strips + luminous white-hot LED core pass
    if lit {
        paint_multizone_led_mask(
            &clipped,
            board_rect,
            motherboard_glow_tex,
            cfg,
            time,
            12,
            12,
            0.0,
            0.55,
            0.45,
            1.00 * bright,
            0.0,
        );
        paint_multizone_led_mask(
            &clipped,
            board_rect,
            motherboard_glow_tex,
            cfg,
            time,
            12,
            12,
            0.0,
            0.55,
            0.45,
            0.52 * bright,
            0.54,
        );
    }

    painter.rect_stroke(
        rect,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, Color32::from_rgb(40, 48, 82)),
        egui::StrokeKind::Inside,
    );
}

/// Interactive result returned by `interactive_ram_preview`:
/// - `ToggleStick(i)` -> toggle highlight on stick `i` (clicking the already-highlighted stick returns to normal!)
/// - `ClearSelection` -> clicked empty studio background -> return to normal!
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RamPreviewEvent {
    None,
    ToggleStick(usize),
    ClearSelection,
}

/// Studio-grade front-facing titanium DDR5 RAM selector aligned 1:1 with the MSI Motherboard preview:
/// - Shows ONLY the motherboard's detected sticks (e.g. `DIMMA2` & `DIMMB2`).
/// - Click a stick -> smoothly lifts & highlights ONLY that stick with a glowing cyan outline.
/// - Click the same stick again (or empty space) -> smoothly glides back to normal.
/// - Smooth 16x4 multi-zone live RGB lighting flowing across every LED channel + soft ambient bloom!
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
    let clip = outer_painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return RamPreviewEvent::None;
    }
    let clipped = outer_painter.with_clip_rect(clip);

    // Identical deep obsidian studio backdrop to Motherboard Lighting
    paint_shaded_quad(
        &clipped,
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
        Color32::from_rgb(9, 12, 24),
        Color32::from_rgb(13, 17, 34),
        Color32::from_rgb(8, 10, 21),
        Color32::from_rgb(11, 14, 28),
    );

    let count = sticks.len().clamp(1, 4);
    let ts = tex.ram_ddr5_body.size_vec2();
    let aspect = if ts.y > 1.0 { ts.x / ts.y } else { 340.0 / 187.0 };

    // Layered back-to-front depth layout (same feel as the previous RAM showcase, with the new DDR5 design!):
    // large readable sticks staggered diagonally so clicking any stick unmistakably lifts it upward!
    let w = rect.width();
    let h = rect.height();
    let label_gutter = if w > 200.0 { 26.0 } else { 18.0 };
    let max_w = (w - label_gutter - 12.0).max(52.0);
    let stick_w = (max_w * 0.90).min(h * 1.18);
    let stick_h = stick_w / aspect;

    let step_x = if count <= 1 {
        0.0
    } else {
        ((max_w - stick_w) / (count - 1) as f32).clamp(6.0, 14.0)
    };
    let max_lift = (h * 0.085).clamp(6.5, 13.0);
    let total_span_y = match count {
        1 => 0.0,
        2 => (h - stick_h - max_lift - 10.0).clamp(stick_h * 0.38, stick_h * 0.62),
        3 => (h - stick_h - max_lift - 8.0).clamp(stick_h * 0.56, stick_h * 0.88),
        _ => (h - stick_h - max_lift - 6.0).clamp(stick_h * 0.68, stick_h * 1.05),
    };
    let total_span_x = step_x * (count.saturating_sub(1) as f32);
    let start_x = rect.left() + 6.0 + ((max_w - stick_w - total_span_x) * 0.5).max(0.0);
    // Reserve breathing room at the top so a lifted back stick rises cleanly without clipping
    let start_y = rect.center().y - (stick_h + total_span_y) * 0.5 + max_lift * 0.35;

    let mut stick_rects = Vec::with_capacity(count);
    for idx in 0..count {
        let frac = if count == 1 {
            0.0
        } else {
            idx as f32 / (count - 1) as f32
        };
        let lift = stick_lifts.get(idx).copied().unwrap_or(0.0);
        let lift_px = lift * max_lift;
        let scale = 1.0 + lift * 0.045;
        let x = start_x + idx as f32 * step_x;
        let y = start_y + frac * total_span_y - lift_px;
        let base_r = Rect::from_min_size(pos2(x, y), vec2(stick_w, stick_h));
        let scaled_r = Rect::from_center_size(base_r.center(), base_r.size() * scale);
        stick_rects.push(scaled_r);
    }

    // Hit-test front-to-back so the foreground stick always wins cleanly on overlapping pixels
    let pointer_pos = ui.input(|i| i.pointer.hover_pos());
    let mut hovered_idx: Option<usize> = None;
    if let Some(pt) = pointer_pos {
        for idx in (0..count).rev() {
            if stick_rects[idx].expand(1.5).contains(pt) {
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

    // Render back-to-front (bringing a clearly selected stick cleanly forward when lifted!)
    let mut draw_order: Vec<usize> = (0..count).collect();
    if let Some(sel) = selected_stick.filter(|&s| !sync_all && s < count) {
        if stick_lifts.get(sel).copied().unwrap_or(0.0) > 0.35 {
            draw_order.retain(|&i| i != sel);
            draw_order.push(sel);
        }
    }

    for &idx in &draw_order {
        let r = stick_rects[idx];
        let cfg = if sync_all { synced_cfg } else { &sticks[idx] };
        let is_selected = !sync_all && selected_stick == Some(idx);
        let is_hovered = hovered_idx == Some(idx);
        let lift = stick_lifts.get(idx).copied().unwrap_or(0.0);
        let focus_dim = if any_selected && !is_selected { 0.58 } else { 1.0 };
        let stick_phase_off = idx as f32 * 0.24;

        let stick_lit = cfg.enabled && cfg.effect != RgbEffect::Off;
        let bright = (cfg.brightness as f32 / 100.0).clamp(0.15, 1.0);

        // Soft depth shadow behind foreground / lifted stick so layered sticks separate crisply
        if idx > 0 || lift > 0.05 {
            let shadow_rect = r.translate(vec2(0.0, 3.0 + lift * 4.5)).expand2(vec2(2.0, 1.0));
            clipped.rect_filled(
                shadow_rect,
                CornerRadius::same(8),
                Color32::from_rgba_unmultiplied(3, 5, 12, (110.0 + lift * 65.0) as u8),
            );
        }

        // 1. Soft animated volumetric ambient bloom behind each lit DDR5 stick
        if stick_lit {
            for (fx, ph) in [(0.24_f32, 0.15_f32), (0.50, 0.50), (0.76, 0.85)] {
                let col = live_zone_color(cfg, stick_phase_off + ph * 0.72, time);
                let intensity = col.r().max(col.g()).max(col.b()) as f32 / 255.0;
                let a = ((if is_selected { 92.0 } else { 72.0 }) * bright * focus_dim * (0.35 + 0.65 * intensity)) as u8;
                paint_soft_radial_glow(
                    &clipped,
                    pos2(r.left() + r.width() * fx, r.center().y),
                    r.height() * (0.78 + 0.24 * intensity),
                    col,
                    a,
                );
            }
        }

        // 2. Crisp glowing cyan highlight outline when lifted/selected (or subtle hover glow)
        if lift > 0.02 || is_selected {
            let rim_rgb = lerp_color(NEON_CYAN, Color32::from_rgb(214, 246, 255), pulse * 0.45);
            let alpha = (248.0 * lift.max(if is_selected { 0.88 } else { 0.0 })) as u8;
            clipped.image(
                tex.ram_ddr5_outline.id(),
                r,
                uv_full,
                Color32::from_rgba_unmultiplied(rim_rgb.r(), rim_rgb.g(), rim_rgb.b(), alpha),
            );
        } else if is_hovered {
            clipped.image(
                tex.ram_ddr5_outline.id(),
                r,
                uv_full,
                Color32::from_rgba_unmultiplied(198, 228, 255, 145),
            );
        }

        // 3. Front-facing brushed-titanium DDR5 RAM body (matches Motherboard 1:1!)
        let body_tint = if any_selected && !is_selected {
            Color32::from_rgba_unmultiplied(162, 170, 194, 212)
        } else if stick_lit {
            Color32::WHITE
        } else {
            Color32::from_rgb(178, 184, 204)
        };
        clipped.image(tex.ram_ddr5_body.id(), r, uv_full, body_tint);

        // 4. Silky 16x4 multi-zone live RGB lighting across every DDR5 LED channel!
        if stick_lit {
            paint_multizone_led_mask(
                &clipped,
                r,
                &tex.ram_ddr5_glow,
                cfg,
                time,
                16,
                4,
                stick_phase_off,
                0.76,
                0.14,
                1.00 * bright * focus_dim,
                0.0,
            );
            paint_multizone_led_mask(
                &clipped,
                r,
                &tex.ram_ddr5_glow,
                cfg,
                time,
                16,
                4,
                stick_phase_off,
                0.76,
                0.14,
                0.52 * bright * focus_dim,
                0.54,
            );
        }

        // Clean slot label tucked neatly on the right edge (A2 / B2)
        let slot_tag = detected_sticks
            .get(idx)
            .map(|d| short_badge_label(&d.slot_name, idx))
            .unwrap_or_else(|| format!("S{}", idx + 1));
        clipped.text(
            pos2(r.right() + 4.0, r.center().y),
            egui::Align2::LEFT_CENTER,
            slot_tag,
            egui::FontId::proportional(if rect.height() > 140.0 { 11.0 } else { 9.5 }),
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
        Stroke::new(1.0_f32, Color32::from_rgb(40, 48, 82)),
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

#[allow(dead_code)]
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
    let clip = painter.clip_rect().intersect(rect);
    if !clip.is_positive() {
        return;
    }
    let clipped = painter.with_clip_rect(clip);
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

/// Sleek frosted dark-glass status pill with a glowing status dot (always left-to-right).
pub fn status_pill(ui: &mut egui::Ui, text: &str, color: Color32) {
    let _ = status_pill_impl(ui, text, color, false);
}

/// Clickable version of `status_pill` matching the exact frosted-glass top-bar pill style.
pub fn status_pill_button(ui: &mut egui::Ui, text: &str, color: Color32) -> egui::Response {
    status_pill_impl(ui, text, color, true)
}

fn status_pill_impl(
    ui: &mut egui::Ui,
    text: &str,
    color: Color32,
    clickable: bool,
) -> egui::Response {
    // Measure exact text width so the pill stays compact even inside `Layout::right_to_left`
    // (using `ui.with_layout(left_to_right)` inside `Frame` expands to full available width in egui!).
    let font = egui::FontId::proportional(11.0);
    let galley = ui.painter().layout_no_wrap(text.to_string(), font, TEXT_PRIMARY);
    let pad_x = 10.0_f32;
    let dot_space = 13.0_f32;
    let pill_w = (pad_x * 2.0 + dot_space + galley.size().x).ceil();
    let pill_h = 22.0_f32;
    let sense = if clickable {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (r, resp) = ui.allocate_exact_size(vec2(pill_w, pill_h), sense);

    let border = Color32::from_rgba_unmultiplied(
        ((color.r() as u16 + 148) / 2) as u8,
        ((color.g() as u16 + 132) / 2) as u8,
        ((color.b() as u16 + 210) / 2) as u8,
        145,
    );
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(10), Color32::from_rgb(19, 23, 44));
    if clickable && resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        p.rect_filled(
            r,
            CornerRadius::same(10),
            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 22),
        );
    }
    let sheen = Rect::from_min_max(r.min, pos2(r.max.x, r.center().y));
    p.rect_filled(
        sheen,
        CornerRadius::same(10),
        Color32::from_rgba_unmultiplied(208, 196, 255, 11),
    );
    p.rect_stroke(
        r,
        CornerRadius::same(10),
        Stroke::new(1.0_f32, border),
        egui::StrokeKind::Inside,
    );

    // Always paint dot on the left and label on the right cleanly
    let dot_center = pos2(r.left() + pad_x + 3.5, r.center().y);
    p.circle_filled(
        dot_center,
        4.6,
        Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 54),
    );
    p.circle_filled(dot_center, 2.8, color);
    let text_pos = pos2(
        r.left() + pad_x + dot_space,
        r.center().y - galley.size().y * 0.5,
    );
    p.galley(text_pos, galley, TEXT_PRIMARY);
    resp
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
        assert!(image::load_from_memory(RAM_DDR5_BODY_PNG_BYTES).is_ok());
        assert!(image::load_from_memory(RAM_DDR5_GLOW_PNG_BYTES).is_ok());
        assert!(image::load_from_memory(RAM_DDR5_OUTLINE_PNG_BYTES).is_ok());
        for bytes in [DRV_WIFI_PNG, DRV_ETHERNET_PNG, DRV_BLUETOOTH_PNG, DRV_AUDIO_PNG] {
            let im = image::load_from_memory(bytes).expect("decode silver driver icon");
            assert_eq!((im.width(), im.height()), (96, 96));
        }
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
        assert!(image::load_from_memory(MOTHERBOARD_MSI_GLOW_PNG_BYTES).is_ok());
    }

    #[test]
    fn aurora_and_rainbow_palettes_wrap_seamlessly_without_color_jump() {
        let dist = |a: Color32, b: Color32| -> i32 {
            (a.r() as i32 - b.r() as i32).abs()
                + (a.g() as i32 - b.g() as i32).abs()
                + (a.b() as i32 - b.b() as i32).abs()
        };
        assert!(
            dist(aurora_palette(0.001), aurora_palette(0.999)) < 10,
            "aurora_palette must wrap seamlessly with zero color seam"
        );
        assert!(
            dist(rainbow_at(0.001), rainbow_at(0.999)) < 10,
            "rainbow_at must wrap seamlessly with zero color seam"
        );
    }

    #[test]
    fn live_zone_color_is_dark_when_off_or_disabled() {
        let mut cfg = ZoneLightingConfig::default();
        cfg.enabled = false;
        let off1 = live_zone_color(&cfg, 0.2, 1.5);
        assert!(off1.r() < 40 && off1.g() < 40 && off1.b() < 55);
        cfg.enabled = true;
        cfg.effect = RgbEffect::Off;
        let off2 = live_zone_color(&cfg, 0.2, 1.5);
        assert_eq!(off1, off2);
    }

    #[test]
    fn status_pills_stay_compact_and_non_overlapping_in_right_to_left_topbar() {
        let ctx = egui::Context::default();
        let mut raw = egui::RawInput::default();
        raw.screen_rect = Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 60.0)));
        let mut r_cool = Rect::NOTHING;
        let mut r_upd = Rect::NOTHING;
        let _ = ctx.run(raw, |ctx| {
            egui::TopBottomPanel::top("test_bar").exact_height(42.0).show(ctx, |ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    r_cool = status_pill_impl(ui, "Auto Cooling Active", theme::NEON_GREEN, false).rect;
                    ui.add_space(8.0);
                    r_upd = status_pill_button(ui, "1 Driver Update", theme::NEON_AMBER).rect;
                });
            });
        });
        assert!(r_cool.width() > 90.0 && r_cool.width() < 220.0, "unexpected pill width: {}", r_cool.width());
        assert!(r_upd.width() > 80.0 && r_upd.width() < 220.0, "unexpected pill width: {}", r_upd.width());
        assert!(r_upd.left() > 750.0, "pills must stay on the right side of the top bar: left={}", r_upd.left());
        assert!(r_upd.right() + 6.0 <= r_cool.left(), "pills must not overlap: upd={r_upd:?} cool={r_cool:?}");
    }
}
