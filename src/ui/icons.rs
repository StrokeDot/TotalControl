//! Crisp vector icons painted directly with `egui::Painter` — zero missing Unicode `□` glyphs!

use crate::core::hardware::{CpuVendor, GpuVendor, RamFormFactor};
use crate::ui::theme::{NEON_BLUE, NEON_CYAN, NEON_GREEN, NEON_PINK, NEON_PURPLE, TEXT_PRIMARY, lerp_color};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconKind {
    Home,
    Fan,
    Light,
    Motherboard,
    Ram,
    Cpu,
    Gpu,
    Chart,
    Phone,
    Shield,
    Profiles,
    Settings,
    Bell,
    CheckCircle,
    ChevronDown,
    ChevronRight,
    #[allow(dead_code)]
    PcTower,
    Wifi,
    Ethernet,
    Bluetooth,
    Audio,
}

pub fn paint_icon(painter: &Painter, rect: Rect, kind: IconKind, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let stroke = Stroke::new((s * 0.11).clamp(1.3, 2.2), color);
    let p = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);

    match kind {
        IconKind::Home => {
            // Modern 2x2 Bento / Command Dashboard Grid (asymmetric pro dashboard tiles)
            let fill_soft = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 52);
            let st = Stroke::new((s * 0.10).clamp(1.2, 1.8), color);
            let tl = Rect::from_min_max(p(-0.40, -0.40), p(-0.05, 0.04));
            let bl = Rect::from_min_max(p(-0.40, 0.14), p(-0.05, 0.40));
            let tr = Rect::from_min_max(p(0.05, -0.40), p(0.40, -0.14));
            let br = Rect::from_min_max(p(0.05, -0.04), p(0.40, 0.40));
            painter.rect_filled(tl, CornerRadius::same(2), fill_soft);
            painter.rect_stroke(tl, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            painter.rect_filled(bl, CornerRadius::same(2), color);
            painter.rect_filled(tr, CornerRadius::same(2), color);
            painter.rect_filled(br, CornerRadius::same(2), fill_soft);
            painter.rect_stroke(br, CornerRadius::same(2), st, egui::StrokeKind::Inside);
        }
        IconKind::Fan => {
            // Sleek 5-blade swept turbine impeller inside a glowing shroud ring
            let ring_r = s * 0.43;
            painter.circle_filled(
                c,
                ring_r,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 22),
            );
            painter.circle_stroke(c, ring_r, Stroke::new((s * 0.095).clamp(1.2, 1.8), color));
            for i in 0..5 {
                let a = (i as f32) * (std::f32::consts::TAU / 5.0) - 0.3;
                let inner = pos2(c.x + a.cos() * s * 0.11, c.y + a.sin() * s * 0.11);
                let mid = pos2(c.x + (a + 0.42).cos() * s * 0.25, c.y + (a + 0.42).sin() * s * 0.25);
                let tip = pos2(c.x + (a + 0.12).cos() * s * 0.36, c.y + (a + 0.12).sin() * s * 0.36);
                let lead = pos2(c.x + (a - 0.18).cos() * s * 0.24, c.y + (a - 0.18).sin() * s * 0.24);
                painter.add(Shape::convex_polygon(vec![inner, lead, tip, mid], color, Stroke::NONE));
            }
            painter.circle_filled(c, s * 0.12, Color32::from_rgb(13, 17, 32));
            painter.circle_stroke(c, s * 0.12, Stroke::new(1.1_f32, color));
            painter.circle_filled(c, s * 0.05, color);
        }
        IconKind::Light => {
            // Sculpted glowing lightbulb with filament spark, screw base, and subtle neon rays
            let bulb_c = p(0.0, -0.09);
            let bulb_r = s * 0.24;
            painter.circle_filled(
                bulb_c,
                bulb_r,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 44),
            );
            painter.circle_stroke(bulb_c, bulb_r, Stroke::new((s * 0.095).clamp(1.2, 1.8), color));
            // Inner glowing filament V
            painter.line_segment([p(-0.08, -0.10), p(0.0, -0.02)], Stroke::new(1.2_f32, color));
            painter.line_segment([p(0.0, -0.02), p(0.08, -0.10)], Stroke::new(1.2_f32, color));
            // Neck & screw base
            let base = Rect::from_min_max(p(-0.11, 0.14), p(0.11, 0.26));
            painter.rect_filled(base, CornerRadius::same(1), color);
            painter.line_segment([p(-0.09, 0.33), p(0.09, 0.33)], Stroke::new(1.5_f32, color));
            // 5 crisp light rays around upper arc
            for i in 0..5 {
                let a = -std::f32::consts::PI * 0.88 + (i as f32) * (std::f32::consts::PI * 0.44);
                let p0 = pos2(bulb_c.x + a.cos() * s * 0.33, bulb_c.y + a.sin() * s * 0.33);
                let p1 = pos2(bulb_c.x + a.cos() * s * 0.43, bulb_c.y + a.sin() * s * 0.43);
                painter.line_segment([p0, p1], Stroke::new(1.3_f32, color));
            }
        }
        IconKind::Motherboard => {
            // Real miniature ATX Motherboard PCB: CPU socket, 2 RAM slots, PCIe slot, chipset
            let pcb = Rect::from_min_max(p(-0.40, -0.40), p(0.40, 0.40));
            painter.rect_filled(
                pcb,
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 26),
            );
            painter.rect_stroke(pcb, CornerRadius::same(2), Stroke::new((s * 0.095).clamp(1.2, 1.7), color), egui::StrokeKind::Inside);
            // Top-left CPU socket square
            let sock = Rect::from_min_max(p(-0.26, -0.26), p(0.02, 0.02));
            painter.rect_stroke(sock, CornerRadius::same(1), Stroke::new(1.2_f32, color), egui::StrokeKind::Inside);
            painter.rect_filled(sock.shrink(s * 0.06), CornerRadius::same(1), color);
            // Top-right 2 vertical RAM slots
            painter.line_segment([p(0.15, -0.26), p(0.15, 0.04)], Stroke::new(1.5_f32, color));
            painter.line_segment([p(0.27, -0.26), p(0.27, 0.04)], Stroke::new(1.5_f32, color));
            // Bottom-left horizontal PCIe x16 slot
            painter.line_segment([p(-0.27, 0.22), p(0.06, 0.22)], Stroke::new(2.0_f32, color));
            // Bottom-right chipset square
            let pch = Rect::from_min_max(p(0.15, 0.14), p(0.30, 0.29));
            painter.rect_filled(pch, CornerRadius::same(1), color);
        }
        IconKind::Ram => {
            // Crisp miniature horizontal RAM stick with glowing top bar, 3 DRAM chips, gold pins + notch
            let body = Rect::from_min_max(p(-0.44, -0.22), p(0.44, 0.16));
            painter.rect_filled(
                body,
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 34),
            );
            painter.rect_stroke(body, CornerRadius::same(2), Stroke::new((s * 0.095).clamp(1.2, 1.7), color), egui::StrokeKind::Inside);
            // Bright top diffuser accent
            painter.line_segment([p(-0.36, -0.22), p(0.36, -0.22)], Stroke::new(1.8_f32, color));
            // 3 distinct DRAM IC packages
            for x in [-0.24_f32, 0.0, 0.24] {
                let chip = Rect::from_center_size(p(x, -0.02), vec2(s * 0.15, s * 0.18));
                painter.rect_filled(chip, CornerRadius::same(1), color);
            }
            // Bottom edge connector pins split by keying notch
            let pin_y = 0.25;
            painter.line_segment([p(-0.38, pin_y), p(-0.05, pin_y)], Stroke::new(1.8_f32, Color32::from_rgb(234, 179, 8)));
            painter.line_segment([p(0.08, pin_y), p(0.38, pin_y)], Stroke::new(1.8_f32, Color32::from_rgb(234, 179, 8)));
        }
        IconKind::Cpu => {
            let die = Rect::from_min_max(p(-0.26, -0.26), p(0.26, 0.26));
            painter.rect_stroke(die, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
            painter.rect_stroke(die.shrink(s * 0.10), CornerRadius::same(1), Stroke::new(1.0_f32, color), egui::StrokeKind::Middle);
            for d in [-0.14, 0.0, 0.14] {
                painter.line_segment([p(d, -0.26), p(d, -0.40)], stroke);
                painter.line_segment([p(d, 0.26), p(d, 0.40)], stroke);
                painter.line_segment([p(-0.26, d), p(-0.40, d)], stroke);
                painter.line_segment([p(0.26, d), p(0.40, d)], stroke);
            }
        }
        IconKind::Gpu => {
            let card = Rect::from_min_max(p(-0.40, -0.24), p(0.40, 0.22));
            painter.rect_stroke(card, CornerRadius::same(3), stroke, egui::StrokeKind::Middle);
            painter.circle_stroke(p(-0.14, -0.01), s * 0.14, Stroke::new(1.2_f32, color));
            painter.circle_stroke(p(0.16, -0.01), s * 0.14, Stroke::new(1.2_f32, color));
            painter.line_segment([p(-0.28, 0.22), p(0.10, 0.22)], Stroke::new(2.2_f32, color));
        }
        IconKind::Chart => {
            for (x, h) in [(-0.28, 0.24), (-0.09, 0.48), (0.10, 0.34), (0.29, 0.62)] {
                let r = Rect::from_min_max(p(x - 0.06, 0.36 - h), p(x + 0.06, 0.36));
                painter.rect_filled(r, CornerRadius::same(1), color);
            }
        }
        IconKind::Phone => {
            // Sleek modern smartphone with Dynamic Island pill, live pulse waveform, and home indicator
            let body = Rect::from_min_max(p(-0.27, -0.43), p(0.27, 0.43));
            painter.rect_filled(
                body,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 28),
            );
            painter.rect_stroke(body, CornerRadius::same(4), Stroke::new((s * 0.095).clamp(1.2, 1.8), color), egui::StrokeKind::Inside);
            // Top speaker / Dynamic Island pill
            painter.line_segment([p(-0.08, -0.32), p(0.08, -0.32)], Stroke::new(1.5_f32, color));
            // Live telemetry pulse line on screen
            let pulse = vec![
                p(-0.18, 0.02),
                p(-0.08, 0.02),
                p(-0.02, -0.14),
                p(0.06, 0.12),
                p(0.12, 0.02),
                p(0.18, 0.02),
            ];
            painter.add(Shape::line(pulse, Stroke::new(1.3_f32, color)));
            // Bottom home indicator bar
            painter.line_segment([p(-0.10, 0.32), p(0.10, 0.32)], Stroke::new(1.5_f32, color));
        }
        IconKind::Shield => {
            // Sleek filled double-layered Security & Update Shield with crisp bold check emblem
            let fill_pts = vec![
                p(0.0, -0.43),
                p(0.36, -0.26),
                p(0.32, 0.10),
                p(0.0, 0.43),
                p(-0.32, 0.10),
                p(-0.36, -0.26),
            ];
            painter.add(Shape::convex_polygon(
                fill_pts.clone(),
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 38),
                Stroke::NONE,
            ));
            let mut outline = fill_pts;
            outline.push(p(0.0, -0.43));
            painter.add(Shape::line(outline, Stroke::new((s * 0.10).clamp(1.3, 1.9), color)));
            // Bold inner check emblem
            let ck = Stroke::new((s * 0.115).clamp(1.5, 2.2), color);
            painter.line_segment([p(-0.15, 0.01), p(-0.03, 0.14)], ck);
            painter.line_segment([p(-0.03, 0.14), p(0.18, -0.12)], ck);
        }
        IconKind::Profiles => {
            // 3 stacked neon diamond layers
            for dy in [-0.18, 0.0, 0.18] {
                let pts = vec![
                    p(0.0, dy - 0.14),
                    p(0.34, dy),
                    p(0.0, dy + 0.14),
                    p(-0.34, dy),
                    p(0.0, dy - 0.14),
                ];
                painter.add(Shape::line(pts, stroke));
            }
        }
        IconKind::Settings => {
            painter.circle_stroke(c, s * 0.20, stroke);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let p0 = pos2(c.x + a.cos() * s * 0.24, c.y + a.sin() * s * 0.24);
                let p1 = pos2(c.x + a.cos() * s * 0.38, c.y + a.sin() * s * 0.38);
                painter.line_segment([p0, p1], stroke);
            }
        }
        IconKind::Bell => {
            let dome = Rect::from_min_max(p(-0.24, -0.32), p(0.24, 0.18));
            painter.rect_stroke(dome, CornerRadius::same(6), stroke, egui::StrokeKind::Middle);
            painter.line_segment([p(-0.34, 0.20), p(0.34, 0.20)], stroke);
            painter.circle_filled(p(0.0, 0.32), s * 0.07, color);
        }
        IconKind::CheckCircle => {
            painter.circle_filled(
                c,
                s * 0.42,
                Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36),
            );
            painter.circle_stroke(c, s * 0.42, Stroke::new(1.4_f32, color));
            painter.line_segment([p(-0.18, 0.02), p(-0.04, 0.16)], Stroke::new(1.8_f32, color));
            painter.line_segment([p(-0.04, 0.16), p(0.20, -0.14)], Stroke::new(1.8_f32, color));
        }
        IconKind::ChevronDown => {
            painter.line_segment([p(-0.24, -0.10), p(0.0, 0.16)], stroke);
            painter.line_segment([p(0.0, 0.16), p(0.24, -0.10)], stroke);
        }
        IconKind::ChevronRight => {
            painter.line_segment([p(-0.10, -0.24), p(0.16, 0.0)], stroke);
            painter.line_segment([p(0.16, 0.0), p(-0.10, 0.24)], stroke);
        }
        IconKind::PcTower => {
            paint_pc_tower(painter, rect);
        }
        IconKind::Wifi => {
            // 3 smooth wireless signal arcs + base dot
            let base = p(0.0, 0.28);
            painter.circle_filled(base, s * 0.08, color);
            for &rad in &[0.22_f32, 0.36, 0.50] {
                let segs = 10;
                let mut pts = Vec::with_capacity(segs + 1);
                for i in 0..=segs {
                    let a = -std::f32::consts::FRAC_PI_4 * 3.0
                        + (i as f32 / segs as f32) * std::f32::consts::FRAC_PI_2;
                    pts.push(pos2(base.x + a.cos() * s * rad, base.y + a.sin() * s * rad));
                }
                painter.add(Shape::line(pts, Stroke::new((s * 0.10).clamp(1.3, 2.0), color)));
            }
        }
        IconKind::Ethernet => {
            // RJ45 jack outline + pins
            let jack = Rect::from_min_max(p(-0.34, -0.26), p(0.34, 0.24));
            painter.rect_stroke(jack, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
            for dx in [-0.16, 0.0, 0.16] {
                painter.line_segment([p(dx, -0.24), p(dx, -0.06)], stroke);
            }
            painter.line_segment([p(0.0, 0.24), p(0.0, 0.40)], stroke);
            painter.line_segment([p(-0.26, 0.40), p(0.26, 0.40)], stroke);
        }
        IconKind::Bluetooth => {
            let pts = vec![
                p(-0.22, -0.18),
                p(0.22, 0.18),
                p(0.0, 0.38),
                p(0.0, -0.38),
                p(0.22, -0.18),
                p(-0.22, 0.18),
            ];
            painter.add(Shape::line(pts, stroke));
        }
        IconKind::Audio => {
            // Speaker cone + sound wave
            let cone = vec![
                p(-0.34, -0.12),
                p(-0.14, -0.12),
                p(0.08, -0.32),
                p(0.08, 0.32),
                p(-0.14, 0.12),
                p(-0.34, 0.12),
            ];
            painter.add(Shape::convex_polygon(cone, color, Stroke::NONE));
            for &rad in &[0.20_f32, 0.34] {
                let mut pts = Vec::with_capacity(9);
                for i in 0..=8 {
                    let a = -0.7 + (i as f32 / 8.0) * 1.4;
                    pts.push(pos2(c.x + s * 0.10 + a.cos() * s * rad, c.y + a.sin() * s * rad));
                }
                painter.add(Shape::line(pts, Stroke::new((s * 0.10).clamp(1.3, 2.0), color)));
            }
        }
    }
}

/// Tall, crisp High-Tower gaming PC chassis illustration for desktop builds (e.g. PANDORA).
pub fn paint_pc_tower(painter: &Painter, rect: Rect) {
    // Tall vertical full-tower proportions (~0.62 width-to-height ratio)
    let h = rect.height() * 0.94;
    let w = (h * 0.62).min(rect.width() * 0.90);
    let c = rect.center();
    let tower = Rect::from_center_size(pos2(c.x, c.y - 1.5), vec2(w, h));

    // Subtle ambient cyan/purple glow behind the high tower
    painter.rect_filled(
        tower.expand(2.5),
        CornerRadius::same(7),
        Color32::from_rgba_unmultiplied(34, 211, 238, 16),
    );

    // Outer brushed-metal high-tower chassis
    painter.rect_filled(tower, CornerRadius::same(5), Color32::from_rgb(19, 24, 44));
    painter.rect_stroke(
        tower,
        CornerRadius::same(5),
        Stroke::new(1.5_f32, Color32::from_rgb(78, 98, 152)),
        egui::StrokeKind::Inside,
    );

    // Top mesh ventilation & subtle I/O accent bar
    painter.line_segment(
        [
            pos2(tower.left() + 5.0, tower.top() + 3.0),
            pos2(tower.right() - 9.0, tower.top() + 3.0),
        ],
        Stroke::new(1.3_f32, Color32::from_rgb(56, 72, 114)),
    );
    painter.circle_filled(pos2(tower.right() - 5.0, tower.top() + 3.2), 1.4, NEON_CYAN);

    // Upper tempered-glass main chamber (top ~72% of chassis)
    let psu_split_y = tower.top() + tower.height() * 0.77;
    let glass = Rect::from_min_max(
        pos2(tower.left() + 3.5, tower.top() + 6.0),
        pos2(tower.left() + tower.width() * 0.72, psu_split_y - 2.0),
    );
    painter.rect_filled(glass, CornerRadius::same(3), Color32::from_rgb(8, 12, 25));
    painter.rect_stroke(
        glass,
        CornerRadius::same(3),
        Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(34, 211, 238, 130)),
        egui::StrokeKind::Inside,
    );

    // Subtle tempered-glass diagonal reflection sheen
    painter.line_segment(
        [
            pos2(glass.left() + 2.5, glass.top() + 8.0),
            pos2(glass.left() + 9.0, glass.top() + 2.5),
        ],
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 34)),
    );

    // 3 vertically stacked RGB intake fans inside the tall chamber
    let fan_r = (glass.width() * 0.29).clamp(3.6, 7.2);
    for (idx, fy) in [0.20_f32, 0.50, 0.80].iter().enumerate() {
        let fc = pos2(glass.center().x, glass.top() + glass.height() * fy);
        let col = match idx {
            0 => NEON_CYAN,
            1 => NEON_PURPLE,
            _ => NEON_PINK,
        };
        painter.circle_filled(fc, fan_r + 1.1, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 28));
        painter.circle_stroke(fc, fan_r, Stroke::new(1.4_f32, col));
        painter.circle_filled(fc, fan_r * 0.36, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 175));
    }

    // Bottom PSU shroud compartment (gives the unmistakable tall tower silhouette!)
    let psu = Rect::from_min_max(
        pos2(tower.left() + 3.5, psu_split_y),
        pos2(tower.left() + tower.width() * 0.72, tower.bottom() - 3.5),
    );
    painter.rect_filled(psu, CornerRadius::same(2), Color32::from_rgb(13, 17, 33));
    painter.rect_stroke(
        psu,
        CornerRadius::same(2),
        Stroke::new(0.9_f32, Color32::from_rgb(48, 60, 96)),
        egui::StrokeKind::Inside,
    );
    // Tiny horizontal PSU accent bar
    painter.line_segment(
        [
            pos2(psu.left() + 3.0, psu.center().y),
            pos2(psu.left() + psu.width() * 0.58, psu.center().y),
        ],
        Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(168, 85, 247, 170)),
    );

    // Tall vertical neon RGB light strip along the right front panel
    let strip_x = tower.right() - tower.width() * 0.14;
    let segs = 8;
    for i in 0..segs {
        let t0 = i as f32 / segs as f32;
        let t1 = (i + 1) as f32 / segs as f32;
        let y0 = tower.top() + 7.5 + t0 * (tower.height() - 18.0);
        let y1 = tower.top() + 7.5 + t1 * (tower.height() - 18.0);
        let col = lerp_color(NEON_CYAN, NEON_PINK, (t0 + t1) * 0.5);
        painter.line_segment([pos2(strip_x, y0), pos2(strip_x, y1)], Stroke::new(2.3_f32, col));
    }

    // Emerald power status indicator at bottom-right front
    painter.circle_filled(pos2(strip_x, tower.bottom() - 5.5), 1.8, NEON_GREEN);

    // Sturdy high-tower rubber feet
    let foot_h = 2.6;
    let left_foot = Rect::from_min_max(
        pos2(tower.left() + 3.0, tower.bottom()),
        pos2(tower.left() + 10.0, tower.bottom() + foot_h),
    );
    let right_foot = Rect::from_min_max(
        pos2(tower.right() - 10.0, tower.bottom()),
        pos2(tower.right() - 3.0, tower.bottom() + foot_h),
    );
    painter.rect_filled(left_foot, CornerRadius::same(1), Color32::from_rgb(90, 108, 152));
    painter.rect_filled(right_foot, CornerRadius::same(1), Color32::from_rgb(90, 108, 152));

    let _ = (Pos2::ZERO, TEXT_PRIMARY);
}

/// Sleek open laptop illustration automatically displayed on laptops (e.g. Acer Nitro / Aspire).
pub fn paint_laptop(painter: &Painter, rect: Rect) {
    let w = rect.width() * 0.94;
    let h = (w * 0.76).min(rect.height() * 0.92);
    let c = rect.center();
    let top = c.y - h * 0.50;
    let screen_h = h * 0.68;
    let screen_w = w * 0.80;

    // Outer display lid
    let lid = Rect::from_min_size(pos2(c.x - screen_w * 0.5, top), vec2(screen_w, screen_h));
    painter.rect_filled(
        lid.expand(2.0),
        CornerRadius::same(5),
        Color32::from_rgba_unmultiplied(34, 211, 238, 18),
    );
    painter.rect_filled(lid, CornerRadius::same(4), Color32::from_rgb(20, 26, 46));
    painter.rect_stroke(
        lid,
        CornerRadius::same(4),
        Stroke::new(1.5_f32, Color32::from_rgb(82, 104, 158)),
        egui::StrokeKind::Inside,
    );

    // Inner glowing widescreen display
    let disp = lid.shrink2(vec2(3.2, 3.2));
    painter.rect_filled(disp, CornerRadius::same(2), Color32::from_rgb(9, 15, 32));
    painter.rect_stroke(
        disp,
        CornerRadius::same(2),
        Stroke::new(0.9_f32, Color32::from_rgba_unmultiplied(34, 211, 238, 110)),
        egui::StrokeKind::Inside,
    );

    // Tiny webcam dot
    painter.circle_filled(pos2(lid.center().x, lid.top() + 1.8), 1.0, Color32::from_rgb(120, 145, 195));

    // Stylized live telemetry glow line inside the laptop screen
    let wave = vec![
        pos2(disp.left() + 3.0, disp.bottom() - 5.0),
        pos2(disp.left() + disp.width() * 0.28, disp.center().y + 1.5),
        pos2(disp.left() + disp.width() * 0.52, disp.top() + 5.5),
        pos2(disp.left() + disp.width() * 0.74, disp.center().y + 0.5),
        pos2(disp.right() - 3.0, disp.top() + 4.5),
    ];
    painter.add(Shape::line(wave, Stroke::new(1.6_f32, NEON_CYAN)));

    // Metallic hinge
    let hinge_y = lid.bottom() + 1.0;
    painter.line_segment(
        [pos2(lid.left() + 5.0, hinge_y), pos2(lid.right() - 5.0, hinge_y)],
        Stroke::new(2.0_f32, Color32::from_rgb(95, 115, 165)),
    );

    // Angled keyboard deck (perspective trapezoid!)
    let deck_top = hinge_y + 1.0;
    let deck_bot = top + h;
    let deck_pts = vec![
        pos2(lid.left() - 1.5, deck_top),
        pos2(lid.right() + 1.5, deck_top),
        pos2(c.x + w * 0.50, deck_bot - 2.0),
        pos2(c.x - w * 0.50, deck_bot - 2.0),
    ];
    painter.add(Shape::convex_polygon(
        deck_pts,
        Color32::from_rgb(28, 36, 62),
        Stroke::new(1.3_f32, Color32::from_rgb(84, 106, 158)),
    ));

    // Front lip bevel + subtle touchpad + emerald power LED
    painter.line_segment(
        [pos2(c.x - w * 0.48, deck_bot - 0.5), pos2(c.x + w * 0.48, deck_bot - 0.5)],
        Stroke::new(2.0_f32, Color32::from_rgb(65, 84, 130)),
    );
    painter.line_segment(
        [pos2(c.x - 6.0, deck_top + 4.0), pos2(c.x + 6.0, deck_top + 4.0)],
        Stroke::new(1.4_f32, Color32::from_rgba_unmultiplied(168, 85, 247, 175)),
    );
    painter.circle_filled(pos2(c.x + w * 0.36, deck_top + 3.0), 1.5, NEON_GREEN);
}

/// Bigger, sharper vendor-aware CPU silicon package badge (Intel cyan-blue / AMD crimson-orange).
pub fn paint_cpu_badge(painter: &Painter, rect: Rect, vendor: CpuVendor) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let (accent, fill_tint) = match vendor {
        CpuVendor::Intel => (NEON_CYAN, Color32::from_rgb(14, 34, 58)),
        CpuVendor::Amd => (Color32::from_rgb(249, 115, 22), Color32::from_rgb(52, 22, 16)),
        CpuVendor::Other => (NEON_BLUE, Color32::from_rgb(18, 28, 52)),
    };

    // Precision gold/metallic pins on all 4 sides
    let pcb = Rect::from_center_size(c, vec2(s * 0.68, s * 0.68));
    let pin_len = s * 0.14;
    let pin_col = Color32::from_rgb(175, 195, 225);
    for i in 0..4 {
        let t = -0.22 + (i as f32) * (0.44 / 3.0);
        let dx = t * s;
        let dy = t * s;
        painter.line_segment([pos2(c.x + dx, pcb.top()), pos2(c.x + dx, pcb.top() - pin_len)], Stroke::new(1.4_f32, pin_col));
        painter.line_segment([pos2(c.x + dx, pcb.bottom()), pos2(c.x + dx, pcb.bottom() + pin_len)], Stroke::new(1.4_f32, pin_col));
        painter.line_segment([pos2(pcb.left(), c.y + dy), pos2(pcb.left() - pin_len, c.y + dy)], Stroke::new(1.4_f32, pin_col));
        painter.line_segment([pos2(pcb.right(), c.y + dy), pos2(pcb.right() + pin_len, c.y + dy)], Stroke::new(1.4_f32, pin_col));
    }

    // Outer substrate PCB
    painter.rect_filled(pcb, CornerRadius::same(3), fill_tint);
    painter.rect_stroke(pcb, CornerRadius::same(3), Stroke::new(1.4_f32, accent), egui::StrokeKind::Inside);

    // Raised metallic IHS heatspreader
    let ihs = pcb.shrink(s * 0.10);
    painter.rect_filled(ihs, CornerRadius::same(2), Color32::from_rgb(24, 32, 56));
    painter.rect_stroke(
        ihs,
        CornerRadius::same(2),
        Stroke::new(1.1_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 190)),
        egui::StrokeKind::Inside,
    );

    // Vendor core emblem inside the heatspreader
    match vendor {
        CpuVendor::Intel => {
            // Crisp Intel-inspired core bar + dot ("i" silhouette)
            painter.circle_filled(pos2(c.x, c.y - s * 0.10), s * 0.055, accent);
            painter.rect_filled(
                Rect::from_center_size(pos2(c.x, c.y + s * 0.055), vec2(s * 0.095, s * 0.18)),
                CornerRadius::same(1),
                accent,
            );
        }
        CpuVendor::Amd => {
            // Crisp AMD corner arrow motif
            let r = s * 0.12;
            painter.line_segment([pos2(c.x - r, c.y - r), pos2(c.x + r, c.y - r)], Stroke::new(2.0_f32, accent));
            painter.line_segment([pos2(c.x + r, c.y - r), pos2(c.x + r, c.y + r)], Stroke::new(2.0_f32, accent));
            painter.circle_filled(pos2(c.x - r * 0.4, c.y + r * 0.4), s * 0.055, accent);
        }
        CpuVendor::Other => {
            painter.rect_filled(ihs.shrink(s * 0.08), CornerRadius::same(1), accent);
        }
    }

    // Tiny gold Pin-1 alignment triangle in bottom-left corner of substrate
    let tri = vec![
        pos2(pcb.left() + 1.5, pcb.bottom() - 1.5),
        pos2(pcb.left() + 4.8, pcb.bottom() - 1.5),
        pos2(pcb.left() + 1.5, pcb.bottom() - 4.8),
    ];
    painter.add(Shape::convex_polygon(tri, Color32::from_rgb(245, 196, 66), Stroke::NONE));
}

/// Real graphics card silhouette (NVIDIA GeForce green / AMD Radeon red / Intel Arc blue).
pub fn paint_gpu_card(painter: &Painter, rect: Rect, vendor: GpuVendor) {
    let w = rect.width() * 0.96;
    let h = (w * 0.54).min(rect.height() * 0.88);
    let c = rect.center();
    let card = Rect::from_center_size(pos2(c.x + 1.0, c.y - 1.0), vec2(w - 3.0, h));

    let accent = match vendor {
        GpuVendor::Nvidia => Color32::from_rgb(118, 185, 0), // Signature NVIDIA green (#76B900)
        GpuVendor::Amd => Color32::from_rgb(239, 68, 68),    // Signature Radeon red
        GpuVendor::Intel => NEON_BLUE,                        // Intel Arc/Iris blue
        GpuVendor::Other => NEON_CYAN,
    };

    // Left vertical stainless I/O display bracket
    let bracket_x = card.left() - 1.5;
    painter.line_segment(
        [pos2(bracket_x, card.top() - 2.0), pos2(bracket_x, card.bottom() + 4.0)],
        Stroke::new(2.0_f32, Color32::from_rgb(155, 172, 205)),
    );
    painter.line_segment(
        [pos2(bracket_x - 2.5, card.top() - 2.0), pos2(bracket_x, card.top() - 2.0)],
        Stroke::new(1.8_f32, Color32::from_rgb(155, 172, 205)),
    );

    // Dark sculpted RTX-style GPU shroud body
    painter.rect_filled(card, CornerRadius::same(3), Color32::from_rgb(19, 24, 42));
    painter.rect_stroke(
        card,
        CornerRadius::same(3),
        Stroke::new(1.3_f32, Color32::from_rgb(86, 102, 146)),
        egui::StrokeKind::Inside,
    );

    // Signature glowing vendor accent strip along the top edge (GeForce / Radeon / Arc)
    painter.line_segment(
        [
            pos2(card.left() + 4.0, card.top() + 1.8),
            pos2(card.right() - 4.0, card.top() + 1.8),
        ],
        Stroke::new(2.1_f32, accent),
    );

    // Dual recessed GPU cooling fans
    let fan_r = (card.height() * 0.30).clamp(3.2, 6.2);
    for fx in [0.30_f32, 0.72] {
        let fc = pos2(card.left() + card.width() * fx, card.center().y + 1.0);
        painter.circle_filled(fc, fan_r, Color32::from_rgb(10, 13, 25));
        painter.circle_stroke(
            fc,
            fan_r,
            Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 210)),
        );
        // Subtle 3-blade fan hub silhouette
        for b in 0..3 {
            let a = (b as f32) * (std::f32::consts::TAU / 3.0) + 0.4;
            painter.line_segment(
                [fc, pos2(fc.x + a.cos() * (fan_r - 1.0), fc.y + a.sin() * (fan_r - 1.0))],
                Stroke::new(1.0_f32, Color32::from_rgb(125, 145, 185)),
            );
        }
        painter.circle_filled(fc, fan_r * 0.30, accent);
    }

    // Gold PCIe x16 bottom edge connector with realistic notch
    let pcie_y = card.bottom() + 1.6;
    let gold = Color32::from_rgb(234, 179, 8);
    painter.line_segment(
        [pos2(card.left() + 4.0, pcie_y), pos2(card.left() + 10.0, pcie_y)],
        Stroke::new(2.2_f32, gold),
    );
    painter.line_segment(
        [pos2(card.left() + 12.5, pcie_y), pos2(card.left() + card.width() * 0.74, pcie_y)],
        Stroke::new(2.2_f32, gold),
    );
}

/// Real RAM module ("stick") silhouette — Desktop RGB DIMM vs compact Laptop SO-DIMM!
pub fn paint_ram_stick(painter: &Painter, rect: Rect, form_factor: RamFormFactor) {
    let c = rect.center();
    let gold = Color32::from_rgb(234, 179, 8);

    match form_factor {
        RamFormFactor::Dimm => {
            let w = rect.width() * 0.96;
            let h = (w * 0.42).min(rect.height() * 0.82);
            let stick = Rect::from_center_size(pos2(c.x, c.y - 1.0), vec2(w, h));

            // Glowing RGB top diffuser lightbar (Cyan -> Purple -> Pink)
            let segs = 6;
            for i in 0..segs {
                let t0 = i as f32 / segs as f32;
                let t1 = (i + 1) as f32 / segs as f32;
                let x0 = stick.left() + 2.0 + t0 * (stick.width() - 4.0);
                let x1 = stick.left() + 2.0 + t1 * (stick.width() - 4.0);
                let col = lerp_color(NEON_CYAN, NEON_PINK, (t0 + t1) * 0.5);
                painter.line_segment(
                    [pos2(x0, stick.top() + 1.4), pos2(x1, stick.top() + 1.4)],
                    Stroke::new(2.4_f32, col),
                );
            }

            // Sculpted dark metallic heatspreader body
            let body = Rect::from_min_max(
                pos2(stick.left(), stick.top() + 3.0),
                pos2(stick.right(), stick.bottom()),
            );
            painter.rect_filled(body, CornerRadius::same(2), Color32::from_rgb(20, 24, 46));
            painter.rect_stroke(
                body,
                CornerRadius::same(2),
                Stroke::new(1.2_f32, NEON_PURPLE),
                egui::StrokeKind::Inside,
            );

            // Subtle vertical heatsink/IC ridges
            for fx in [0.22_f32, 0.41, 0.59, 0.78] {
                let x = body.left() + body.width() * fx;
                painter.rect_filled(
                    Rect::from_center_size(pos2(x, body.center().y), vec2(3.6, body.height() * 0.56)),
                    CornerRadius::same(1),
                    Color32::from_rgb(42, 48, 86),
                );
            }

            // Gold DDR5 edge connector pins with realistic center keying notch
            let pin_y = body.bottom() + 1.6;
            let notch_x = body.left() + body.width() * 0.54;
            painter.line_segment([pos2(body.left() + 2.0, pin_y), pos2(notch_x - 2.0, pin_y)], Stroke::new(2.2_f32, gold));
            painter.line_segment([pos2(notch_x + 2.0, pin_y), pos2(body.right() - 2.0, pin_y)], Stroke::new(2.2_f32, gold));
        }
        RamFormFactor::SoDimm => {
            // Distinct compact, taller laptop SO-DIMM module with side retention notches
            let w = (rect.width() * 0.78).min(30.0);
            let h = (rect.height() * 0.84).min(17.0);
            let body = Rect::from_center_size(pos2(c.x, c.y - 1.0), vec2(w, h));

            painter.rect_filled(body, CornerRadius::same(2), Color32::from_rgb(18, 36, 46));
            painter.rect_stroke(body, CornerRadius::same(2), Stroke::new(1.2_f32, NEON_PURPLE), egui::StrokeKind::Inside);

            // Side retention clip notches (signature laptop SO-DIMM feature!)
            painter.circle_filled(pos2(body.left(), body.center().y), 2.0, Color32::from_rgb(12, 16, 30));
            painter.circle_filled(pos2(body.right(), body.center().y), 2.0, Color32::from_rgb(12, 16, 30));

            // 4 dark DRAM chips in a tight row
            for fx in [0.22_f32, 0.41, 0.59, 0.78] {
                let x = body.left() + body.width() * fx;
                painter.rect_filled(
                    Rect::from_center_size(pos2(x, body.center().y), vec2(3.8, body.height() * 0.58)),
                    CornerRadius::same(1),
                    Color32::from_rgb(38, 46, 78),
                );
            }

            // Gold bottom contact pins with offset laptop keying notch
            let pin_y = body.bottom() + 1.6;
            let notch_x = body.left() + body.width() * 0.42;
            painter.line_segment([pos2(body.left() + 2.0, pin_y), pos2(notch_x - 2.0, pin_y)], Stroke::new(2.2_f32, gold));
            painter.line_segment([pos2(notch_x + 2.0, pin_y), pos2(body.right() - 2.0, pin_y)], Stroke::new(2.2_f32, gold));
        }
    }
}
