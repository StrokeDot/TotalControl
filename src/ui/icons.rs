//! Crisp vector icons painted directly with `egui::Painter` — zero missing Unicode `□` glyphs!

use crate::ui::theme::{NEON_CYAN, NEON_GREEN, NEON_PINK, NEON_PURPLE, TEXT_MUTED, TEXT_PRIMARY, lerp_color};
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
            // Roof
            painter.line_segment([p(-0.40, -0.02), p(0.0, -0.38)], stroke);
            painter.line_segment([p(0.0, -0.38), p(0.40, -0.02)], stroke);
            // House walls
            let body = Rect::from_min_max(p(-0.28, -0.02), p(0.28, 0.36));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
        }
        IconKind::Fan => {
            painter.circle_stroke(c, s * 0.40, Stroke::new(1.3_f32, color));
            for i in 0..4 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_2 + 0.35;
                let tip = pos2(c.x + a.cos() * s * 0.30, c.y + a.sin() * s * 0.30);
                let side = pos2(c.x + (a + 0.55).cos() * s * 0.22, c.y + (a + 0.55).sin() * s * 0.22);
                painter.add(Shape::convex_polygon(vec![c, side, tip], color, Stroke::NONE));
            }
            painter.circle_filled(c, s * 0.10, Color32::from_rgb(12, 15, 29));
        }
        IconKind::Light => {
            painter.circle_stroke(p(0.0, -0.06), s * 0.24, stroke);
            painter.line_segment([p(-0.12, 0.26), p(0.12, 0.26)], stroke);
            painter.line_segment([p(-0.08, 0.36), p(0.08, 0.36)], stroke);
            for i in 0..5 {
                let a = -std::f32::consts::PI * 0.85 + (i as f32) * (std::f32::consts::PI * 0.425);
                let p0 = pos2(c.x + a.cos() * s * 0.34, c.y - s * 0.06 + a.sin() * s * 0.34);
                let p1 = pos2(c.x + a.cos() * s * 0.44, c.y - s * 0.06 + a.sin() * s * 0.44);
                painter.line_segment([p0, p1], Stroke::new(1.3_f32, color));
            }
        }
        IconKind::Motherboard => {
            let chip = Rect::from_min_max(p(-0.28, -0.28), p(0.28, 0.28));
            painter.rect_stroke(chip, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
            painter.rect_filled(chip.shrink(s * 0.14), CornerRadius::same(1), color);
            for d in [-0.14, 0.14] {
                painter.line_segment([p(d, -0.28), p(d, -0.42)], stroke);
                painter.line_segment([p(d, 0.28), p(d, 0.42)], stroke);
                painter.line_segment([p(-0.28, d), p(-0.42, d)], stroke);
                painter.line_segment([p(0.28, d), p(0.42, d)], stroke);
            }
        }
        IconKind::Ram => {
            let body = Rect::from_min_max(p(-0.40, -0.22), p(0.40, 0.20));
            painter.rect_stroke(body, CornerRadius::same(2), stroke, egui::StrokeKind::Middle);
            for x in [-0.24, -0.08, 0.08, 0.24] {
                let sq = Rect::from_center_size(p(x, -0.02), vec2(s * 0.10, s * 0.16));
                painter.rect_filled(sq, CornerRadius::same(1), color);
                painter.line_segment([p(x, 0.20), p(x, 0.34)], stroke);
            }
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
            let body = Rect::from_min_max(p(-0.24, -0.38), p(0.24, 0.38));
            painter.rect_stroke(body, CornerRadius::same(3), stroke, egui::StrokeKind::Middle);
            painter.line_segment([p(-0.08, 0.28), p(0.08, 0.28)], stroke);
        }
        IconKind::Shield => {
            let pts = vec![
                p(0.0, -0.40),
                p(0.34, -0.24),
                p(0.30, 0.10),
                p(0.0, 0.40),
                p(-0.30, 0.10),
                p(-0.34, -0.24),
                p(0.0, -0.40),
            ];
            painter.add(Shape::line(pts, stroke));
            painter.line_segment([p(-0.12, 0.0), p(-0.02, 0.12)], stroke);
            painter.line_segment([p(-0.02, 0.12), p(0.16, -0.10)], stroke);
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

/// Sleek gaming PC tower chassis illustration for the `PANDORA` card (inspired by the owner's mockup).
pub fn paint_pc_tower(painter: &Painter, rect: Rect) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let tower = Rect::from_center_size(c, vec2(s * 0.72, s * 0.92));

    // Outer dark metallic chassis
    painter.rect_filled(tower, CornerRadius::same(5), Color32::from_rgb(20, 25, 45));
    painter.rect_stroke(
        tower,
        CornerRadius::same(5),
        Stroke::new(1.4_f32, Color32::from_rgb(65, 82, 130)),
        egui::StrokeKind::Inside,
    );

    // Side tempered-glass window (left 62%)
    let glass = Rect::from_min_max(
        pos2(tower.left() + 4.0, tower.top() + 5.0),
        pos2(tower.left() + tower.width() * 0.64, tower.bottom() - 5.0),
    );
    painter.rect_filled(glass, CornerRadius::same(3), Color32::from_rgb(10, 14, 28));
    painter.rect_stroke(
        glass,
        CornerRadius::same(3),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(34, 211, 238, 120)),
        egui::StrokeKind::Inside,
    );

    // Glowing RGB fans visible inside the side glass
    let fan_r = (glass.width() * 0.28).clamp(3.0, 7.0);
    for (idx, fy) in [0.28, 0.56, 0.80].iter().enumerate() {
        let fc = pos2(glass.center().x, glass.top() + glass.height() * fy);
        let col = match idx {
            0 => NEON_CYAN,
            1 => NEON_PURPLE,
            _ => NEON_PINK,
        };
        painter.circle_stroke(fc, fan_r, Stroke::new(1.4_f32, col));
        painter.circle_filled(fc, fan_r * 0.35, Color32::from_rgba_unmultiplied(col.r(), col.g(), col.b(), 140));
    }

    // Front neon vertical RGB light strip (right panel)
    let strip_x = tower.right() - tower.width() * 0.18;
    let segs = 6;
    for i in 0..segs {
        let t0 = i as f32 / segs as f32;
        let t1 = (i + 1) as f32 / segs as f32;
        let y0 = tower.top() + 7.0 + t0 * (tower.height() - 18.0);
        let y1 = tower.top() + 7.0 + t1 * (tower.height() - 18.0);
        let col = lerp_color(NEON_CYAN, NEON_PINK, (t0 + t1) * 0.5);
        painter.line_segment([pos2(strip_x, y0), pos2(strip_x, y1)], Stroke::new(2.2_f32, col));
    }

    // Tiny emerald power indicator dot at top right
    painter.circle_filled(
        pos2(strip_x, tower.bottom() - 6.0),
        1.8,
        NEON_GREEN,
    );

    // Feet
    let foot_y = tower.bottom() + 1.0;
    painter.line_segment(
        [pos2(tower.left() + 4.0, foot_y), pos2(tower.left() + 10.0, foot_y)],
        Stroke::new(2.0_f32, TEXT_MUTED),
    );
    painter.line_segment(
        [pos2(tower.right() - 10.0, foot_y), pos2(tower.right() - 4.0, foot_y)],
        Stroke::new(2.0_f32, TEXT_MUTED),
    );

    let _ = (Pos2::ZERO, TEXT_PRIMARY);
}
