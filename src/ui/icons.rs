//! Precision futuristic-industrial duotone vector iconography for Total Control.
//!
//! Unified design language across sidebar navigation, card headers, Drivers & BIOS badges,
//! and top-strip hardware monitoring cards:
//! - Consistent monoline stroke weight & chamfered industrial corner geometry
//! - Refined cool-titanium silver primary strokes paired with restrained duotone accents
//! - Subtle vertical plate gradients + hairline top specular highlights for dimensional depth
//! - Zero cartoonish shapes, zero harsh neon overload, zero missing Unicode glyphs.

use crate::core::hardware::{CpuVendor, GpuVendor, RamFormFactor};
use crate::ui::theme::{NEON_BLUE, NEON_CYAN, NEON_GREEN, NEON_PURPLE, lerp_color};
use egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

// Refined industrial hardware material palette (cool titanium + architectural violet + subtle steel)
const TITANIUM_LIGHT: Color32 = Color32::from_rgb(203, 213, 225); // #CBD5E1
const TITANIUM_MID: Color32 = Color32::from_rgb(148, 163, 184); // #94A3B8
const TITANIUM_DIM: Color32 = Color32::from_rgb(94, 108, 134);
const PLATE_TOP: Color32 = Color32::from_rgb(30, 38, 60);
const PLATE_BOT: Color32 = Color32::from_rgb(15, 20, 34);
const CAVITY_DARK: Color32 = Color32::from_rgb(10, 14, 24);
const SPECULAR_TOP: Color32 = Color32::from_rgba_premultiplied(255, 255, 255, 28);
const PIN_GOLD_MUTED: Color32 = Color32::from_rgb(208, 168, 72);
const INDIGO_ACCENT: Color32 = Color32::from_rgb(152, 122, 248);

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
    Apps,
    Phone,
    Shield,
    Profiles,
    Settings,
    #[allow(dead_code)]
    Bell,
    CheckCircle,
    ChevronDown,
    ChevronRight,
    #[allow(dead_code)]
    PcTower,
    #[allow(dead_code)]
    Wifi,
    #[allow(dead_code)]
    Ethernet,
    #[allow(dead_code)]
    Bluetooth,
    #[allow(dead_code)]
    Audio,
}

/// Refined duotone pair derived from any semantic tint passed by callers.
/// Keeps metallic titanium readability while applying controlled accent depth.
#[derive(Debug, Clone, Copy)]
struct Duotone {
    /// Primary precision outline stroke (brushed titanium or softly tinted metal)
    stroke: Color32,
    /// Controlled accent for inner cores, active telemetry indicators, and highlights
    accent: Color32,
    /// Subtle upper duotone plate tint (slight dimensional depth)
    fill_top: Color32,
    /// Deeper lower duotone plate tint (vertical depth gradient)
    fill_bot: Color32,
    /// Hairline top specular edge highlight
    specular: Color32,
}

fn refine_duotone(input: Color32) -> Duotone {
    // Detect neutral/muted slate inputs vs semantic/active accent colors
    let max_c = input.r().max(input.g()).max(input.b()) as i32;
    let min_c = input.r().min(input.g()).min(input.b()) as i32;
    let chroma = max_c - min_c;

    if chroma < 38 {
        // Resting / neutral metallic titanium icon with restrained violet-steel duotone depth
        let stroke = lerp_color(input, TITANIUM_LIGHT, 0.42);
        Duotone {
            stroke,
            accent: lerp_color(stroke, INDIGO_ACCENT, 0.38),
            fill_top: Color32::from_rgba_unmultiplied(148, 163, 184, 30),
            fill_bot: Color32::from_rgba_unmultiplied(15, 20, 34, 42),
            specular: Color32::from_rgba_unmultiplied(226, 232, 240, 34),
        }
    } else {
        // Active or semantic-colored icon: refine raw neon into sophisticated metallic duotone
        let stroke = lerp_color(input, TITANIUM_LIGHT, 0.24);
        let accent = lerp_color(input, Color32::WHITE, 0.08);
        Duotone {
            stroke,
            accent,
            fill_top: Color32::from_rgba_unmultiplied(input.r(), input.g(), input.b(), 44),
            fill_bot: Color32::from_rgba_unmultiplied(input.r(), input.g(), input.b(), 14),
            specular: Color32::from_rgba_unmultiplied(240, 248, 255, 42),
        }
    }
}

/// Paints a crisp 2-band vertical duotone gradient plate + hairline top specular bevel inside `rect`.
fn paint_duotone_plate(painter: &Painter, rect: Rect, rounding: u8, dt: Duotone) {
    painter.rect_filled(rect, CornerRadius::same(rounding), dt.fill_bot);
    let top_half = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.center().y + rect.height() * 0.06));
    painter.rect_filled(top_half, CornerRadius::same(rounding), dt.fill_top);
    let inset = (rounding as f32).max(1.5).min(rect.width() * 0.25);
    if rect.width() > inset * 2.5 {
        painter.line_segment(
            [pos2(rect.left() + inset, rect.top() + 0.9), pos2(rect.right() - inset, rect.top() + 0.9)],
            Stroke::new(0.8_f32, dt.specular),
        );
    }
}

/// Paints a dark brushed-titanium metallic chassis plate with subtle top-to-bottom depth & bevel.
fn paint_metallic_plate(painter: &Painter, rect: Rect, rounding: u8, border: Color32, border_w: f32) {
    painter.rect_filled(rect, CornerRadius::same(rounding), PLATE_BOT);
    let upper = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.top() + rect.height() * 0.52));
    painter.rect_filled(upper, CornerRadius::same(rounding), PLATE_TOP);
    painter.rect_stroke(
        rect,
        CornerRadius::same(rounding),
        Stroke::new(border_w, border),
        egui::StrokeKind::Inside,
    );
    let inset = (rounding as f32).max(2.0).min(rect.width() * 0.25);
    if rect.width() > inset * 2.4 {
        painter.line_segment(
            [pos2(rect.left() + inset, rect.top() + 1.1), pos2(rect.right() - inset, rect.top() + 1.1)],
            Stroke::new(0.85_f32, SPECULAR_TOP),
        );
    }
}

/// Builds a closed industrial rectangle with a 45° chamfered top-right corner.
fn chamfered_tr_points(rect: Rect, cut: f32) -> Vec<Pos2> {
    let c = cut.min(rect.width() * 0.35).min(rect.height() * 0.35);
    vec![
        pos2(rect.left(), rect.top()),
        pos2(rect.right() - c, rect.top()),
        pos2(rect.right(), rect.top() + c),
        pos2(rect.right(), rect.bottom()),
        pos2(rect.left(), rect.bottom()),
    ]
}

fn paint_chamfered_box(painter: &Painter, rect: Rect, cut: f32, fill: Color32, stroke: Stroke) {
    let pts = chamfered_tr_points(rect, cut);
    painter.add(Shape::convex_polygon(pts.clone(), fill, Stroke::NONE));
    let mut outline = pts;
    outline.push(pos2(rect.left(), rect.top()));
    painter.add(Shape::line(outline, stroke));
}

/// Paints a precision swept turbine fan impeller (matches reference sheet's industrial fan geometry).
fn paint_swept_impeller(
    painter: &Painter,
    center: Pos2,
    radius: f32,
    blades: usize,
    blade_col: Color32,
    hub_fill: Color32,
) {
    let hub_r = (radius * 0.28).max(1.2);
    let blade_w = (radius * 0.24).clamp(0.95, 1.8);
    for i in 0..blades {
        let a = (i as f32) * (std::f32::consts::TAU / blades as f32) - 0.35;
        let p0 = pos2(center.x + a.cos() * hub_r, center.y + a.sin() * hub_r);
        let p1 = pos2(
            center.x + (a + 0.34).cos() * (radius * 0.62),
            center.y + (a + 0.34).sin() * (radius * 0.62),
        );
        let p2 = pos2(
            center.x + (a + 0.66).cos() * (radius * 0.90),
            center.y + (a + 0.66).sin() * (radius * 0.90),
        );
        painter.add(Shape::line(vec![p0, p1, p2], Stroke::new(blade_w, blade_col)));
    }
    painter.circle_filled(center, hub_r, hub_fill);
    painter.circle_stroke(center, hub_r, Stroke::new((blade_w * 0.8).clamp(0.8, 1.3), blade_col));
}

pub fn paint_icon(painter: &Painter, rect: Rect, kind: IconKind, color: Color32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let dt = refine_duotone(color);
    let sw = (s * 0.082).clamp(1.2, 1.75);
    let st = Stroke::new(sw, dt.stroke);
    let st_thin = Stroke::new((sw * 0.78).clamp(1.0, 1.35), dt.stroke);
    let st_accent = Stroke::new(sw, dt.accent);
    let p = |x: f32, y: f32| pos2(c.x + x * s, c.y + y * s);

    match kind {
        IconKind::Home => {
            // Precision industrial 3-module telemetry dashboard grid (asymmetric command tiles)
            let tl = Rect::from_min_max(p(-0.42, -0.40), p(0.02, 0.02));
            let bl = Rect::from_min_max(p(-0.42, 0.12), p(0.02, 0.40));
            let right = Rect::from_min_max(p(0.12, -0.40), p(0.42, 0.40));

            paint_duotone_plate(painter, tl, 2, dt);
            painter.rect_stroke(tl, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            // Tiny precision telemetry bar inside primary tile
            painter.line_segment([p(-0.31, -0.14), p(-0.10, -0.14)], Stroke::new((sw * 0.9).clamp(1.1, 1.5), dt.accent));

            painter.rect_filled(bl, CornerRadius::same(2), dt.fill_top);
            painter.rect_stroke(bl, CornerRadius::same(2), st, egui::StrokeKind::Inside);

            paint_duotone_plate(painter, right, 2, dt);
            painter.rect_stroke(right, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            // Precision vertical gauge indicator inside right telemetry column
            painter.line_segment([p(0.27, 0.24), p(0.27, -0.06)], Stroke::new((sw * 1.05).clamp(1.3, 1.8), dt.accent));
            painter.circle_filled(p(0.27, -0.22), (s * 0.055).max(1.0), dt.accent);
        }

        IconKind::Fan => {
            // Industrial square fan frame with 4 corner screw holes + 7-blade swept turbine
            let frame = Rect::from_min_max(p(-0.42, -0.42), p(0.42, 0.42));
            paint_duotone_plate(painter, frame, 3, dt);
            painter.rect_stroke(frame, CornerRadius::same(3), st, egui::StrokeKind::Inside);

            // 4 corner mounting screw holes
            let screw_r = (s * 0.042).max(0.85);
            for (sx, sy) in [(-0.31, -0.31), (0.31, -0.31), (-0.31, 0.31), (0.31, 0.31)] {
                painter.circle_filled(p(sx, sy), screw_r, dt.stroke);
            }

            // Recessed circular shroud + swept impeller
            let shroud_r = s * 0.30;
            painter.circle_filled(c, shroud_r, CAVITY_DARK);
            painter.circle_stroke(c, shroud_r, st_thin);
            paint_swept_impeller(painter, c, shroud_r * 0.92, 6, dt.accent, CAVITY_DARK);
        }

        IconKind::Light => {
            // Futuristic industrial optical LED emitter / prism diode (not a cartoon bulb)
            let dome = Rect::from_min_max(p(-0.22, -0.24), p(0.22, 0.14));
            paint_duotone_plate(painter, dome, 5, dt);
            painter.rect_stroke(dome, CornerRadius::same(5), st, egui::StrokeKind::Inside);

            // Inner glowing optical emitter core diamond
            let core = vec![p(0.0, -0.14), p(0.09, -0.04), p(0.0, 0.06), p(-0.09, -0.04)];
            painter.add(Shape::convex_polygon(core, dt.accent, Stroke::NONE));

            // Precision stepped heatsink collar + twin LED leads
            painter.line_segment([p(-0.28, 0.16), p(0.28, 0.16)], st);
            painter.line_segment([p(-0.11, 0.18), p(-0.11, 0.40)], st_thin);
            painter.line_segment([p(0.11, 0.18), p(0.11, 0.36)], st_thin);

            // 3 clean precision optical emission ticks above lens
            painter.line_segment([p(0.0, -0.34), p(0.0, -0.44)], st_accent);
            painter.line_segment([p(-0.28, -0.24), p(-0.37, -0.33)], st_thin);
            painter.line_segment([p(0.28, -0.24), p(0.37, -0.33)], st_thin);
        }

        IconKind::Motherboard => {
            // Architectural ATX Motherboard PCB: rear I/O shield + audio ports + chamfered top-right
            // corner + CPU socket with micro pins + horizontal PCIe x16 slot (matches reference sheet!)
            let pcb = Rect::from_min_max(p(-0.30, -0.42), p(0.42, 0.42));
            paint_chamfered_box(painter, pcb, s * 0.14, dt.fill_bot, st);
            // Upper sheen band inside PCB
            let top_tint = Rect::from_min_max(p(-0.29, -0.40), p(0.34, 0.0));
            painter.rect_filled(top_tint, CornerRadius::same(1), dt.fill_top);

            // Left rear I/O shield block + 2 port bumps
            let io_block = Rect::from_min_max(p(-0.44, -0.28), p(-0.30, -0.02));
            painter.rect_filled(io_block, CornerRadius::same(1), dt.fill_top);
            painter.rect_stroke(io_block, CornerRadius::same(1), st_thin, egui::StrokeKind::Inside);
            painter.circle_stroke(p(-0.36, 0.12), s * 0.055, st_thin);
            painter.circle_stroke(p(-0.36, 0.28), s * 0.055, st_thin);

            // Recessed CPU socket with micro pin ticks
            let sock = Rect::from_min_max(p(-0.12, -0.24), p(0.16, 0.04));
            painter.rect_filled(sock, CornerRadius::same(1), CAVITY_DARK);
            painter.rect_stroke(sock, CornerRadius::same(1), st_accent, egui::StrokeKind::Inside);
            for d in [-0.04_f32, 0.08] {
                painter.line_segment([p(d, -0.24), p(d, -0.31)], st_thin);
                painter.line_segment([p(d, 0.04), p(d, 0.11)], st_thin);
                painter.line_segment([p(-0.12, d - 0.12), p(-0.19, d - 0.12)], st_thin);
                painter.line_segment([p(0.16, d - 0.12), p(0.23, d - 0.12)], st_thin);
            }

            // Vertical DIMM slot rail on right
            painter.line_segment([p(0.31, -0.24), p(0.31, 0.06)], st_thin);

            // Bottom horizontal PCIe x16 slot bar
            let pcie = Rect::from_min_max(p(-0.16, 0.22), p(0.30, 0.33));
            painter.rect_filled(pcie, CornerRadius::same(1), dt.fill_top);
            painter.rect_stroke(pcie, CornerRadius::same(1), st_thin, egui::StrokeKind::Inside);
        }

        IconKind::Ram => {
            // Precision industrial DDR5 RAM stick: side retention notches, 3 vertical DRAM ICs,
            // segmented bottom edge pins with asymmetric keying gap (matches reference sheet!)
            let body = Rect::from_min_max(p(-0.44, -0.26), p(0.44, 0.14));
            paint_duotone_plate(painter, body, 1, dt);
            painter.rect_stroke(body, CornerRadius::same(1), st, egui::StrokeKind::Inside);

            // Side retention clip notches
            let nr = (s * 0.06).max(1.1);
            painter.circle_filled(p(-0.44, -0.06), nr, CAVITY_DARK);
            painter.circle_filled(p(0.44, -0.06), nr, CAVITY_DARK);

            // 3 crisp vertical DRAM memory IC blocks
            for x in [-0.24_f32, 0.0, 0.24] {
                let ic = Rect::from_center_size(p(x, -0.06), vec2(s * 0.13, s * 0.21));
                painter.rect_filled(ic, CornerRadius::same(1), dt.accent);
            }

            // Bottom edge connector rail + segmented contact ticks + keying notch
            painter.line_segment([p(-0.38, 0.26), p(-0.04, 0.26)], st);
            painter.line_segment([p(0.08, 0.26), p(0.38, 0.26)], st);
            for x in [-0.32_f32, -0.18, 0.16, 0.30] {
                painter.line_segment([p(x, 0.15), p(x, 0.25)], st_thin);
            }
        }

        IconKind::Cpu => {
            // Precision square silicon package with chamfered Pin-1 corner, 12 contact pins,
            // and recessed inner silicon die (matches reference sheet!)
            let pkg = Rect::from_min_max(p(-0.28, -0.28), p(0.28, 0.28));
            paint_chamfered_box(painter, pkg, s * 0.11, dt.fill_bot, st);
            let inner = Rect::from_min_max(p(-0.14, -0.14), p(0.14, 0.14));
            painter.rect_filled(inner, CornerRadius::same(1), dt.fill_top);
            painter.rect_stroke(inner, CornerRadius::same(1), st_accent, egui::StrokeKind::Inside);

            for d in [-0.15_f32, 0.0, 0.15] {
                painter.line_segment([p(d, -0.28), p(d, -0.43)], st_thin);
                painter.line_segment([p(d, 0.28), p(d, 0.43)], st_thin);
                painter.line_segment([p(-0.28, d), p(-0.43, d)], st_thin);
                painter.line_segment([p(0.28, d), p(0.43, d)], st_thin);
            }
        }

        IconKind::Gpu => {
            // Precision industrial PCIe graphics card: left I/O bracket + top lip, chamfered shroud,
            // 2 intake louver vents, swept cooling fan on right, bottom PCIe connector tabs (matches reference!)
            let bx = -0.36_f32;
            painter.line_segment([p(bx - 0.09, -0.34), p(bx, -0.34)], st);
            painter.line_segment([p(bx, -0.34), p(bx, 0.38)], st);

            let shroud = Rect::from_min_max(p(bx + 0.02, -0.22), p(0.44, 0.20));
            paint_chamfered_box(painter, shroud, s * 0.12, dt.fill_bot, st);

            // 2 vertical intake louver vents on left
            painter.line_segment([p(-0.22, -0.10), p(-0.22, 0.08)], st_thin);
            painter.line_segment([p(-0.11, -0.10), p(-0.11, 0.08)], st_thin);

            // Recessed cooling fan on right
            let fc = p(0.18, -0.01);
            let fr = s * 0.15;
            painter.circle_filled(fc, fr, CAVITY_DARK);
            painter.circle_stroke(fc, fr, st_accent);
            paint_swept_impeller(painter, fc, fr * 0.88, 5, dt.accent, CAVITY_DARK);

            // Bottom PCIe connector tabs
            painter.line_segment([p(-0.18, 0.21), p(-0.18, 0.31)], st_thin);
            painter.line_segment([p(-0.18, 0.31), p(0.02, 0.31)], st_thin);
            painter.line_segment([p(0.02, 0.21), p(0.02, 0.31)], st_thin);
            painter.line_segment([p(0.12, 0.21), p(0.12, 0.31)], st_thin);
            painter.line_segment([p(0.12, 0.31), p(0.24, 0.31)], st_thin);
            painter.line_segment([p(0.24, 0.21), p(0.24, 0.31)], st_thin);
        }

        IconKind::Chart => {
            // Precision telemetry analyzer bars + baseline rail + peak highlight
            painter.line_segment([p(-0.42, 0.38), p(0.42, 0.38)], st_thin);
            let bars: [(f32, f32, bool); 4] = [
                (-0.30, 0.24, false),
                (-0.10, 0.44, false),
                (0.10, 0.34, false),
                (0.30, 0.68, true),
            ];
            for (x, h, is_peak) in bars {
                let r = Rect::from_min_max(p(x - 0.07, 0.36 - h), p(x + 0.07, 0.36));
                if is_peak {
                    painter.rect_filled(r, CornerRadius::same(1), dt.accent);
                } else {
                    paint_duotone_plate(painter, r, 1, dt);
                    painter.rect_stroke(r, CornerRadius::same(1), st_thin, egui::StrokeKind::Inside);
                }
            }
        }

        IconKind::Phone => {
            // Machined monolith smartphone with duotone glass screen, live telemetry pulse, & gesture bar
            let body = Rect::from_min_max(p(-0.27, -0.43), p(0.27, 0.43));
            paint_duotone_plate(painter, body, 4, dt);
            painter.rect_stroke(body, CornerRadius::same(4), st, egui::StrokeKind::Inside);
            // Top speaker slit
            painter.line_segment([p(-0.08, -0.33), p(0.08, -0.33)], st_thin);
            // Live hardware pulse waveform on display
            let pulse = vec![
                p(-0.18, 0.02),
                p(-0.08, 0.02),
                p(-0.02, -0.14),
                p(0.06, 0.12),
                p(0.12, 0.02),
                p(0.18, 0.02),
            ];
            painter.add(Shape::line(pulse, st_accent));
            // Bottom gesture rail
            painter.line_segment([p(-0.10, 0.33), p(0.10, 0.33)], st_thin);
        }

        IconKind::Shield => {
            // Architectural double-bevel industrial firmware shield + crisp geometric check
            let pts = vec![
                p(0.0, -0.43),
                p(0.37, -0.27),
                p(0.33, 0.10),
                p(0.0, 0.43),
                p(-0.33, 0.10),
                p(-0.37, -0.27),
            ];
            painter.add(Shape::convex_polygon(pts.clone(), dt.fill_bot, Stroke::NONE));
            let top_facet = vec![p(0.0, -0.42), p(0.35, -0.26), p(0.32, -0.02), p(-0.32, -0.02), p(-0.35, -0.26)];
            painter.add(Shape::convex_polygon(top_facet, dt.fill_top, Stroke::NONE));
            let mut outline = pts;
            outline.push(p(0.0, -0.43));
            painter.add(Shape::line(outline, st));

            // Crisp geometric check emblem
            let ck = Stroke::new((sw * 1.15).clamp(1.4, 2.0), dt.accent);
            painter.line_segment([p(-0.15, 0.01), p(-0.03, 0.14)], ck);
            painter.line_segment([p(-0.03, 0.14), p(0.18, -0.12)], ck);
        }

        IconKind::Apps => {
            // Four app tiles, one lit
            for (i, (x, y)) in [(-0.2, -0.2), (0.2, -0.2), (-0.2, 0.2), (0.2, 0.2)].into_iter().enumerate() {
                let tile = Rect::from_center_size(p(x, y), vec2(s * 0.31, s * 0.31));
                let fill = if i == 1 { dt.accent } else { dt.fill_top };
                painter.rect(tile, CornerRadius::same(2), fill, st, egui::StrokeKind::Inside);
            }
        }

        IconKind::Profiles => {
            // 3 precision isometric stacked hardware profile layers (top duotone plate + crisp chevrons)
            let top_diamond = vec![
                p(0.0, -0.36),
                p(0.36, -0.18),
                p(0.0, 0.0),
                p(-0.36, -0.18),
            ];
            painter.add(Shape::convex_polygon(top_diamond.clone(), dt.fill_top, Stroke::NONE));
            let mut top_outline = top_diamond;
            top_outline.push(p(0.0, -0.36));
            painter.add(Shape::line(top_outline, st));

            // Middle & lower precision chevrons
            let mid = vec![p(-0.36, 0.02), p(0.0, 0.20), p(0.36, 0.02)];
            let bot = vec![p(-0.36, 0.20), p(0.0, 0.38), p(0.36, 0.20)];
            painter.add(Shape::line(mid, st_accent));
            painter.add(Shape::line(bot, st_thin));
        }

        IconKind::Settings => {
            // Machined 8-tooth precision rotary gear with duotone plate & recessed axle bore
            painter.circle_filled(c, s * 0.27, dt.fill_top);
            painter.circle_stroke(c, s * 0.27, st);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::FRAC_PI_4;
                let p0 = pos2(c.x + a.cos() * s * 0.27, c.y + a.sin() * s * 0.27);
                let p1 = pos2(c.x + a.cos() * s * 0.40, c.y + a.sin() * s * 0.40);
                painter.line_segment([p0, p1], Stroke::new((sw * 1.15).clamp(1.4, 2.0), dt.stroke));
            }
            painter.circle_filled(c, s * 0.12, CAVITY_DARK);
            painter.circle_stroke(c, s * 0.12, st_accent);
        }

        IconKind::Bell => {
            // Architectural industrial alert bell with duotone dome & crisp flange
            let dome = Rect::from_min_max(p(-0.24, -0.30), p(0.24, 0.18));
            paint_duotone_plate(painter, dome, 6, dt);
            painter.rect_stroke(dome, CornerRadius::same(6), st, egui::StrokeKind::Inside);
            painter.line_segment([p(0.0, -0.38), p(0.0, -0.30)], st_thin);
            painter.line_segment([p(-0.34, 0.20), p(0.34, 0.20)], st);
            painter.circle_filled(p(0.0, 0.33), (s * 0.075).max(1.3), dt.accent);
        }

        IconKind::CheckCircle => {
            painter.circle_filled(c, s * 0.42, dt.fill_top);
            painter.circle_stroke(c, s * 0.42, st);
            painter.line_segment([p(-0.18, 0.02), p(-0.04, 0.16)], st_accent);
            painter.line_segment([p(-0.04, 0.16), p(0.20, -0.14)], st_accent);
        }

        IconKind::ChevronDown => {
            painter.line_segment([p(-0.24, -0.10), p(0.0, 0.16)], st);
            painter.line_segment([p(0.0, 0.16), p(0.24, -0.10)], st);
        }

        IconKind::ChevronRight => {
            painter.line_segment([p(-0.10, -0.24), p(0.16, 0.0)], st);
            painter.line_segment([p(0.16, 0.0), p(-0.10, 0.24)], st);
        }

        IconKind::PcTower => {
            paint_pc_tower(painter, rect);
        }

        IconKind::Wifi => {
            let base = p(0.0, 0.29);
            painter.circle_filled(base, (s * 0.08).max(1.3), dt.accent);
            for (idx, &rad) in [0.22_f32, 0.36, 0.50].iter().enumerate() {
                let segs = 12;
                let mut pts = Vec::with_capacity(segs + 1);
                for i in 0..=segs {
                    let a = -std::f32::consts::FRAC_PI_4 * 3.0
                        + (i as f32 / segs as f32) * std::f32::consts::FRAC_PI_2;
                    pts.push(pos2(base.x + a.cos() * s * rad, base.y + a.sin() * s * rad));
                }
                let arc_st = if idx == 0 { st_accent } else { st };
                painter.add(Shape::line(pts, arc_st));
            }
        }

        IconKind::Ethernet => {
            // Precision industrial RJ45 socket with stepped clip notch & 4 contact pins
            let jack = Rect::from_min_max(p(-0.35, -0.26), p(0.35, 0.24));
            paint_duotone_plate(painter, jack, 2, dt);
            painter.rect_stroke(jack, CornerRadius::same(2), st, egui::StrokeKind::Inside);
            for dx in [-0.18_f32, -0.06, 0.06, 0.18] {
                painter.line_segment([p(dx, -0.24), p(dx, -0.06)], st_accent);
            }
            painter.line_segment([p(0.0, 0.24), p(0.0, 0.40)], st_thin);
            painter.line_segment([p(-0.26, 0.40), p(0.26, 0.40)], st);
        }

        IconKind::Bluetooth => {
            let badge = Rect::from_min_max(p(-0.34, -0.42), p(0.34, 0.42));
            paint_duotone_plate(painter, badge, 5, dt);
            painter.rect_stroke(badge, CornerRadius::same(5), st_thin, egui::StrokeKind::Inside);
            let pts = vec![
                p(-0.16, -0.15),
                p(0.16, 0.14),
                p(0.0, 0.29),
                p(0.0, -0.29),
                p(0.16, -0.14),
                p(-0.16, 0.15),
            ];
            painter.add(Shape::line(pts, st_accent));
        }

        IconKind::Audio => {
            // Precision studio acoustic driver + 2 clean soundwave arcs
            let housing = Rect::from_min_max(p(-0.36, -0.14), p(-0.16, 0.14));
            painter.rect_filled(housing, CornerRadius::same(1), dt.fill_top);
            let cone = vec![
                p(-0.36, -0.14),
                p(-0.15, -0.14),
                p(0.07, -0.32),
                p(0.07, 0.32),
                p(-0.15, 0.14),
                p(-0.36, 0.14),
            ];
            painter.add(Shape::convex_polygon(cone.clone(), dt.fill_top, Stroke::NONE));
            let mut outline = cone;
            outline.push(p(-0.36, -0.14));
            painter.add(Shape::line(outline, st));
            for (idx, &rad) in [0.20_f32, 0.34].iter().enumerate() {
                let mut pts = Vec::with_capacity(9);
                for i in 0..=8 {
                    let a = -0.68 + (i as f32 / 8.0) * 1.36;
                    pts.push(pos2(c.x + s * 0.09 + a.cos() * s * rad, c.y + a.sin() * s * rad));
                }
                painter.add(Shape::line(pts, if idx == 0 { st_accent } else { st }));
            }
        }
    }
}

/// Futuristic industrial full-tower PC chassis (refined brushed titanium + swept intake turbines).
pub fn paint_pc_tower(painter: &Painter, rect: Rect) {
    let h = rect.height() * 0.94;
    let w = (h * 0.62).min(rect.width() * 0.90);
    let c = rect.center();
    let tower = Rect::from_center_size(pos2(c.x, c.y - 1.5), vec2(w, h));

    // Brushed dark-titanium chassis with subtle vertical depth & precision metallic frame
    paint_metallic_plate(painter, tower, 4, TITANIUM_MID, 1.35);

    // Top brushed I/O vent strip & subtle power dot
    painter.line_segment(
        [
            pos2(tower.left() + 5.0, tower.top() + 3.2),
            pos2(tower.right() - 10.0, tower.top() + 3.2),
        ],
        Stroke::new(1.1_f32, TITANIUM_DIM),
    );
    painter.circle_filled(pos2(tower.right() - 5.2, tower.top() + 3.2), 1.3, NEON_CYAN);

    // Smoked tempered-glass chamber (upper ~75%)
    let psu_split_y = tower.top() + tower.height() * 0.77;
    let glass = Rect::from_min_max(
        pos2(tower.left() + 3.5, tower.top() + 6.2),
        pos2(tower.left() + tower.width() * 0.75, psu_split_y - 2.0),
    );
    painter.rect_filled(glass, CornerRadius::same(2), CAVITY_DARK);
    painter.rect_stroke(
        glass,
        CornerRadius::same(2),
        Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(148, 163, 184, 120)),
        egui::StrokeKind::Inside,
    );

    // Subtle glass specular reflection
    painter.line_segment(
        [
            pos2(glass.left() + 2.5, glass.top() + 8.5),
            pos2(glass.left() + 8.5, glass.top() + 2.5),
        ],
        Stroke::new(0.85_f32, SPECULAR_TOP),
    );

    // 3 precision swept-blade intake turbines in refined duotone (violet-indigo -> titanium)
    let fan_r = (glass.width() * 0.31).clamp(3.8, 7.4);
    for (idx, fy) in [0.20_f32, 0.50, 0.80].iter().enumerate() {
        let fc = pos2(glass.center().x, glass.top() + glass.height() * fy);
        let ring_col = match idx {
            0 => lerp_color(NEON_CYAN, TITANIUM_LIGHT, 0.35),
            1 => INDIGO_ACCENT,
            _ => lerp_color(NEON_PURPLE, TITANIUM_MID, 0.30),
        };
        painter.circle_filled(
            fc,
            fan_r,
            Color32::from_rgba_unmultiplied(ring_col.r(), ring_col.g(), ring_col.b(), 18),
        );
        painter.circle_stroke(fc, fan_r, Stroke::new(1.15_f32, ring_col));
        paint_swept_impeller(painter, fc, fan_r * 0.86, 5, ring_col, CAVITY_DARK);
    }

    // Bottom PSU shroud compartment with precision machined trim
    let psu = Rect::from_min_max(
        pos2(tower.left() + 3.5, psu_split_y),
        pos2(tower.left() + tower.width() * 0.75, tower.bottom() - 3.5),
    );
    painter.rect_filled(psu, CornerRadius::same(2), Color32::from_rgb(16, 21, 36));
    painter.rect_stroke(
        psu,
        CornerRadius::same(2),
        Stroke::new(0.9_f32, TITANIUM_DIM),
        egui::StrokeKind::Inside,
    );
    painter.line_segment(
        [
            pos2(psu.left() + 3.5, psu.center().y),
            pos2(psu.left() + psu.width() * 0.56, psu.center().y),
        ],
        Stroke::new(1.2_f32, Color32::from_rgba_unmultiplied(152, 122, 248, 165)),
    );

    // Restrained architectural vertical edge accent on front fascia
    let strip_x = tower.right() - tower.width() * 0.12;
    let segs = 6;
    for i in 0..segs {
        let t0 = i as f32 / segs as f32;
        let t1 = (i + 1) as f32 / segs as f32;
        let y0 = tower.top() + 8.0 + t0 * (tower.height() - 19.0);
        let y1 = tower.top() + 8.0 + t1 * (tower.height() - 19.0);
        let col = lerp_color(
            lerp_color(NEON_CYAN, TITANIUM_LIGHT, 0.30),
            INDIGO_ACCENT,
            (t0 + t1) * 0.5,
        );
        painter.line_segment([pos2(strip_x, y0), pos2(strip_x, y1)], Stroke::new(1.6_f32, col));
    }

    // Subtle status LED + machined feet
    painter.circle_filled(pos2(strip_x, tower.bottom() - 5.2), 1.5, NEON_GREEN);
    let foot_h = 2.4;
    painter.rect_filled(
        Rect::from_min_max(
            pos2(tower.left() + 3.5, tower.bottom()),
            pos2(tower.left() + 10.5, tower.bottom() + foot_h),
        ),
        CornerRadius::same(1),
        TITANIUM_DIM,
    );
    painter.rect_filled(
        Rect::from_min_max(
            pos2(tower.right() - 10.5, tower.bottom()),
            pos2(tower.right() - 3.5, tower.bottom() + foot_h),
        ),
        CornerRadius::same(1),
        TITANIUM_DIM,
    );
}

/// Futuristic industrial aluminum laptop illustration (auto-shown on laptops like Acer).
#[allow(dead_code)]
pub fn paint_laptop(painter: &Painter, rect: Rect) {
    let w = rect.width() * 0.94;
    let h = (w * 0.76).min(rect.height() * 0.92);
    let c = rect.center();
    let top = c.y - h * 0.50;
    let screen_h = h * 0.68;
    let screen_w = w * 0.80;

    let lid = Rect::from_min_size(pos2(c.x - screen_w * 0.5, top), vec2(screen_w, screen_h));
    paint_metallic_plate(painter, lid, 3, TITANIUM_MID, 1.35);

    let disp = lid.shrink2(vec2(3.2, 3.2));
    painter.rect_filled(disp, CornerRadius::same(2), CAVITY_DARK);
    painter.rect_stroke(
        disp,
        CornerRadius::same(2),
        Stroke::new(0.85_f32, Color32::from_rgba_unmultiplied(148, 163, 184, 110)),
        egui::StrokeKind::Inside,
    );

    // Webcam micro-lens
    painter.circle_filled(pos2(lid.center().x, lid.top() + 1.8), 0.9, TITANIUM_MID);

    // Refined live telemetry curve on laptop display
    let wave = vec![
        pos2(disp.left() + 3.0, disp.bottom() - 5.0),
        pos2(disp.left() + disp.width() * 0.28, disp.center().y + 1.5),
        pos2(disp.left() + disp.width() * 0.52, disp.top() + 5.5),
        pos2(disp.left() + disp.width() * 0.74, disp.center().y + 0.5),
        pos2(disp.right() - 3.0, disp.top() + 4.5),
    ];
    painter.add(Shape::line(wave, Stroke::new(1.4_f32, lerp_color(NEON_CYAN, TITANIUM_LIGHT, 0.28))));

    // Central CNC hinge
    let hinge_y = lid.bottom() + 1.0;
    painter.line_segment(
        [pos2(lid.left() + 6.0, hinge_y), pos2(lid.right() - 6.0, hinge_y)],
        Stroke::new(1.8_f32, TITANIUM_DIM),
    );

    // Brushed aluminum angled deck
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
        PLATE_TOP,
        Stroke::new(1.25_f32, TITANIUM_MID),
    ));
    painter.line_segment(
        [pos2(c.x - w * 0.48, deck_bot - 0.5), pos2(c.x + w * 0.48, deck_bot - 0.5)],
        Stroke::new(1.8_f32, TITANIUM_DIM),
    );
    painter.line_segment(
        [pos2(c.x - 6.0, deck_top + 4.0), pos2(c.x + 6.0, deck_top + 4.0)],
        Stroke::new(1.2_f32, INDIGO_ACCENT),
    );
    painter.circle_filled(pos2(c.x + w * 0.36, deck_top + 3.0), 1.4, NEON_GREEN);
}

/// Precision industrial vendor-aware CPU silicon die badge (matches reference row 2, col 4).
#[allow(dead_code)]
pub fn paint_cpu_badge(painter: &Painter, rect: Rect, vendor: CpuVendor) {
    let s = rect.width().min(rect.height());
    let c = rect.center();
    let accent = match vendor {
        CpuVendor::Intel => lerp_color(NEON_CYAN, TITANIUM_LIGHT, 0.22),
        CpuVendor::Amd => Color32::from_rgb(234, 108, 44),
        CpuVendor::Other => INDIGO_ACCENT,
    };

    let pkg = Rect::from_center_size(c, vec2(s * 0.64, s * 0.64));
    let pin_len = s * 0.14;
    let pin_st = Stroke::new((s * 0.055).clamp(1.15, 1.55), TITANIUM_MID);

    // 12 precision contact pins (3 per side — crisp, spacious, industrial!)
    for d in [-0.17_f32, 0.0, 0.17] {
        let off = d * s;
        painter.line_segment([pos2(c.x + off, pkg.top()), pos2(c.x + off, pkg.top() - pin_len)], pin_st);
        painter.line_segment([pos2(c.x + off, pkg.bottom()), pos2(c.x + off, pkg.bottom() + pin_len)], pin_st);
        painter.line_segment([pos2(pkg.left(), c.y + off), pos2(pkg.left() - pin_len, c.y + off)], pin_st);
        painter.line_segment([pos2(pkg.right(), c.y + off), pos2(pkg.right() + pin_len, c.y + off)], pin_st);
    }

    // Chamfered outer substrate package with subtle metallic depth
    let cut = s * 0.12;
    let pkg_pts = chamfered_tr_points(pkg, cut);
    painter.add(Shape::convex_polygon(pkg_pts.clone(), PLATE_BOT, Stroke::NONE));
    let top_tint = Rect::from_min_max(pkg.min, pos2(pkg.max.x - cut * 0.6, pkg.center().y));
    painter.rect_filled(top_tint, CornerRadius::same(1), PLATE_TOP);
    let mut outline = pkg_pts;
    outline.push(pkg.min);
    painter.add(Shape::line(outline, Stroke::new(1.35_f32, TITANIUM_LIGHT)));

    // Recessed precision silicon core frame in refined vendor accent
    let core = pkg.shrink(s * 0.13);
    painter.rect_filled(
        core,
        CornerRadius::same(1),
        Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 30),
    );
    painter.rect_stroke(
        core,
        CornerRadius::same(1),
        Stroke::new(1.25_f32, accent),
        egui::StrokeKind::Inside,
    );

    // Subtle Pin-1 gold bevel dot in bottom-left
    painter.circle_filled(pos2(pkg.left() + 3.0, pkg.bottom() - 3.0), 1.15, PIN_GOLD_MUTED);
}

/// Precision industrial GPU graphics card (matches reference row 2, col 3 with brushed titanium depth).
#[allow(dead_code)]
pub fn paint_gpu_card(painter: &Painter, rect: Rect, vendor: GpuVendor) {
    let w = rect.width() * 0.94;
    let h = (w * 0.56).min(rect.height() * 0.86);
    let c = rect.center();
    let card = Rect::from_center_size(pos2(c.x + 1.5, c.y - 1.0), vec2(w - 4.0, h));

    let accent = match vendor {
        GpuVendor::Nvidia => Color32::from_rgb(122, 188, 28), // Refined NVIDIA green
        GpuVendor::Amd => Color32::from_rgb(225, 76, 76),     // Refined Radeon crimson
        GpuVendor::Intel => lerp_color(NEON_BLUE, TITANIUM_LIGHT, 0.25),
        GpuVendor::Other => INDIGO_ACCENT,
    };

    // Precision left PCIe stainless I/O bracket + top mounting lip
    let bx = card.left() - 1.5;
    let br_st = Stroke::new(1.55_f32, TITANIUM_LIGHT);
    painter.line_segment([pos2(bx - 3.0, card.top() - 2.5), pos2(bx, card.top() - 2.5)], br_st);
    painter.line_segment([pos2(bx, card.top() - 2.5), pos2(bx, card.bottom() + 4.5)], br_st);

    // Chamfered industrial shroud body with top/bottom metallic depth
    let cut = (card.height() * 0.26).clamp(3.0, 5.5);
    let shroud_pts = chamfered_tr_points(card, cut);
    painter.add(Shape::convex_polygon(shroud_pts.clone(), PLATE_BOT, Stroke::NONE));
    let upper = Rect::from_min_max(card.min, pos2(card.max.x - cut * 0.7, card.center().y));
    painter.rect_filled(upper, CornerRadius::same(1), PLATE_TOP);
    let mut outline = shroud_pts;
    outline.push(card.min);
    painter.add(Shape::line(outline, Stroke::new(1.3_f32, TITANIUM_LIGHT)));

    // Restrained vendor accent rail along top shroud edge
    painter.line_segment(
        [
            pos2(card.left() + 3.0, card.top() + 1.6),
            pos2(card.right() - cut - 1.5, card.top() + 1.6),
        ],
        Stroke::new(1.6_f32, accent),
    );

    // 2 precision vertical intake louver slots on left (signature silhouette from reference!)
    let vent_top = card.top() + card.height() * 0.30;
    let vent_bot = card.bottom() - card.height() * 0.22;
    painter.line_segment(
        [pos2(card.left() + card.width() * 0.18, vent_top), pos2(card.left() + card.width() * 0.18, vent_bot)],
        Stroke::new(1.3_f32, TITANIUM_MID),
    );
    painter.line_segment(
        [pos2(card.left() + card.width() * 0.32, vent_top), pos2(card.left() + card.width() * 0.32, vent_bot)],
        Stroke::new(1.3_f32, TITANIUM_MID),
    );

    // Recessed swept turbine fan on right
    let fan_r = (card.height() * 0.34).clamp(4.0, 6.8);
    let fc = pos2(card.left() + card.width() * 0.67, card.center().y + 0.8);
    painter.circle_filled(fc, fan_r, CAVITY_DARK);
    painter.circle_stroke(fc, fan_r, Stroke::new(1.15_f32, accent));
    paint_swept_impeller(painter, fc, fan_r * 0.88, 6, TITANIUM_LIGHT, CAVITY_DARK);

    // Segmented PCIe edge connector tabs along bottom
    let tab_y = card.bottom() + 2.4;
    let tab_st = Stroke::new(1.35_f32, PIN_GOLD_MUTED);
    painter.line_segment([pos2(card.left() + 5.0, tab_y), pos2(card.left() + 13.0, tab_y)], tab_st);
    painter.line_segment([pos2(card.left() + 16.5, tab_y), pos2(card.left() + card.width() * 0.72, tab_y)], tab_st);
}

/// Precision industrial RAM stick (Desktop DDR5 DIMM vs compact Laptop SO-DIMM — matches reference row 1, col 2).
#[allow(dead_code)]
pub fn paint_ram_stick(painter: &Painter, rect: Rect, form_factor: RamFormFactor) {
    let c = rect.center();

    match form_factor {
        RamFormFactor::Dimm => {
            let w = rect.width() * 0.94;
            let h = (w * 0.44).min(rect.height() * 0.76);
            let body = Rect::from_center_size(pos2(c.x, c.y - 1.2), vec2(w, h));

            // Brushed dark-titanium heatspreader with subtle vertical depth
            paint_metallic_plate(painter, body, 1, TITANIUM_LIGHT, 1.3);

            // Restrained duotone top diffuser accent rail (violet -> steel-cyan)
            let segs = 4;
            for i in 0..segs {
                let t0 = i as f32 / segs as f32;
                let t1 = (i + 1) as f32 / segs as f32;
                let x0 = body.left() + 2.5 + t0 * (body.width() - 5.0);
                let x1 = body.left() + 2.5 + t1 * (body.width() - 5.0);
                let col = lerp_color(
                    lerp_color(NEON_CYAN, TITANIUM_LIGHT, 0.30),
                    INDIGO_ACCENT,
                    (t0 + t1) * 0.5,
                );
                painter.line_segment(
                    [pos2(x0, body.top() + 1.5), pos2(x1, body.top() + 1.5)],
                    Stroke::new(1.5_f32, col),
                );
            }

            // Signature left & right semicircular DIMM retention notches
            painter.circle_filled(pos2(body.left(), body.center().y + 0.5), 2.0, CAVITY_DARK);
            painter.circle_filled(pos2(body.right(), body.center().y + 0.5), 2.0, CAVITY_DARK);

            // 3 crisp vertical DRAM memory IC packages
            for fx in [0.24_f32, 0.50, 0.76] {
                let x = body.left() + body.width() * fx;
                let ic = Rect::from_center_size(pos2(x, body.center().y + 0.8), vec2(4.4, body.height() * 0.52));
                painter.rect_filled(ic, CornerRadius::same(1), INDIGO_ACCENT);
            }

            // Segmented edge-connector rail with asymmetric DDR5 keying notch
            let pin_y = body.bottom() + 2.6;
            let notch_x = body.left() + body.width() * 0.54;
            let pin_st = Stroke::new(1.4_f32, PIN_GOLD_MUTED);
            painter.line_segment([pos2(body.left() + 3.0, pin_y), pos2(notch_x - 2.2, pin_y)], pin_st);
            painter.line_segment([pos2(notch_x + 2.2, pin_y), pos2(body.right() - 3.0, pin_y)], pin_st);
            for fx in [0.18_f32, 0.34, 0.68, 0.84] {
                let x = body.left() + body.width() * fx;
                painter.line_segment([pos2(x, body.bottom() + 0.4), pos2(x, pin_y)], Stroke::new(1.0_f32, TITANIUM_DIM));
            }
        }
        RamFormFactor::SoDimm => {
            // Compact, taller industrial laptop SO-DIMM with side retention notches & offset keying gap
            let w = (rect.width() * 0.78).min(31.0);
            let h = (rect.height() * 0.78).min(17.0);
            let body = Rect::from_center_size(pos2(c.x, c.y - 1.2), vec2(w, h));

            paint_metallic_plate(painter, body, 1, TITANIUM_LIGHT, 1.3);
            painter.circle_filled(pos2(body.left(), body.center().y), 2.1, CAVITY_DARK);
            painter.circle_filled(pos2(body.right(), body.center().y), 2.1, CAVITY_DARK);

            for fx in [0.24_f32, 0.50, 0.76] {
                let x = body.left() + body.width() * fx;
                let ic = Rect::from_center_size(pos2(x, body.center().y), vec2(4.2, body.height() * 0.56));
                painter.rect_filled(ic, CornerRadius::same(1), INDIGO_ACCENT);
            }

            let pin_y = body.bottom() + 2.5;
            let notch_x = body.left() + body.width() * 0.42;
            let pin_st = Stroke::new(1.4_f32, PIN_GOLD_MUTED);
            painter.line_segment([pos2(body.left() + 2.5, pin_y), pos2(notch_x - 2.0, pin_y)], pin_st);
            painter.line_segment([pos2(notch_x + 2.0, pin_y), pos2(body.right() - 2.5, pin_y)], pin_st);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chamfered_geometry_and_duotone_refinement_stay_bounded() {
        let rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(20.0, 20.0));
        let pts = chamfered_tr_points(rect, 4.0);
        assert_eq!(pts.len(), 5);
        assert_eq!(pts[1], pos2(16.0, 0.0));
        assert_eq!(pts[2], pos2(20.0, 4.0));

        // Neutral slate stays refined titanium; active color keeps chromatic accent without blowing out
        let neutral = refine_duotone(Color32::from_rgb(138, 148, 174));
        assert!(neutral.stroke.r() >= 150 && neutral.stroke.b() >= 170);
        let active = refine_duotone(NEON_PURPLE);
        assert!(active.accent.b() > active.accent.g());
    }
}
