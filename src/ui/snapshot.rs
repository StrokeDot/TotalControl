//! Draws a window into a PNG without opening it, so a design can be looked at before it ships.
//! Only used by tests.

use egui::epaint::{ImageData, Primitive};
use egui::{Context, Rect, TextureId, Vec2, pos2};
use std::collections::HashMap;

pub type Textures = HashMap<TextureId, Texture>;

pub struct Texture {
    size: [usize; 2],
    pixels: Vec<[f32; 4]>,
}

impl Texture {
    fn at(&self, u: f32, v: f32) -> [f32; 4] {
        let (w, h) = (self.size[0] as f32, self.size[1] as f32);
        let (x, y) = ((u * w - 0.5).clamp(0.0, w - 1.0), (v * h - 0.5).clamp(0.0, h - 1.0));
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(self.size[0] - 1), (y0 + 1).min(self.size[1] - 1));
        let (fx, fy) = (x.fract(), y.fract());
        let p = |x: usize, y: usize| self.pixels[y * self.size[0] + x];
        std::array::from_fn(|i| {
            let top = p(x0, y0)[i] * (1.0 - fx) + p(x1, y0)[i] * fx;
            let bottom = p(x0, y1)[i] * (1.0 - fx) + p(x1, y1)[i] * fx;
            top * (1.0 - fy) + bottom * fy
        })
    }
}

/// Runs `draw` a few times (layouts settle after the first) and saves the last picture.
pub fn save(ctx: &Context, textures: &mut Textures, file: &std::path::Path, size: Vec2, scale: f32, pointer: Option<egui::Pos2>, mut draw: impl FnMut(&Context)) {
    let (w, h) = ((size.x * scale) as usize, (size.y * scale) as usize);
    let mut shapes = Vec::new();
    let start = ctx.input(|i| i.time);
    for pass in 1..5 {
        let mut input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
            time: Some(start + pass as f64 * 0.5),
            ..Default::default()
        };
        input.viewports.get_mut(&egui::ViewportId::ROOT).unwrap().native_pixels_per_point = Some(scale);
        input.events.extend(pointer.map(egui::Event::PointerMoved));
        let out = ctx.run(input, &mut draw);
        for (id, delta) in out.textures_delta.set {
            let size = delta.image.size();
            let pixels: Vec<[f32; 4]> = match &delta.image {
                ImageData::Color(img) => img.pixels.iter().map(|c| c.to_array().map(|v| v as f32 / 255.0)).collect(),
                ImageData::Font(img) => img.srgba_pixels(None).map(|c| c.to_array().map(|v| v as f32 / 255.0)).collect(),
            };
            match (delta.pos, textures.get_mut(&id)) {
                (Some([x, y]), Some(t)) => {
                    for row in 0..size[1] {
                        let at = (y + row) * t.size[0] + x;
                        t.pixels[at..at + size[0]].copy_from_slice(&pixels[row * size[0]..(row + 1) * size[0]]);
                    }
                }
                _ => {
                    textures.insert(id, Texture { size, pixels });
                }
            }
        }
        shapes = out.shapes;
    }

    let mut canvas = vec![[0.0f32, 0.0, 0.0]; w * h];
    for clipped in ctx.tessellate(shapes, scale) {
        let Primitive::Mesh(mesh) = clipped.primitive else { continue };
        let Some(texture) = textures.get(&mesh.texture_id) else { continue };
        let clip = clipped.clip_rect;
        let (cx0, cy0) = ((clip.min.x * scale).round().max(0.0), (clip.min.y * scale).round().max(0.0));
        let (cx1, cy1) = ((clip.max.x * scale).round().min(w as f32), (clip.max.y * scale).round().min(h as f32));
        for t in mesh.indices.chunks_exact(3) {
            let v = [0, 1, 2].map(|i| mesh.vertices[t[i] as usize]);
            let p = v.map(|v| (v.pos.x * scale, v.pos.y * scale));
            let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
            if area.abs() < 1e-6 {
                continue;
            }
            let low = |f: fn(&(f32, f32)) -> f32| p.iter().map(f).fold(f32::MAX, f32::min);
            let high = |f: fn(&(f32, f32)) -> f32| p.iter().map(f).fold(f32::MIN, f32::max);
            let (x0, x1) = (low(|p| p.0).floor().max(cx0) as usize, high(|p| p.0).ceil().min(cx1).max(0.0) as usize);
            let (y0, y1) = (low(|p| p.1).floor().max(cy0) as usize, high(|p| p.1).ceil().min(cy1).max(0.0) as usize);
            let edge = |a: (f32, f32), b: (f32, f32), x: f32, y: f32| ((b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0)) / area;
            // Pixels exactly on a shared edge belong to one triangle only
            let owns = |a: (f32, f32), b: (f32, f32)| {
                let (dx, dy) = ((b.0 - a.0) * area.signum(), (b.1 - a.1) * area.signum());
                dy < 0.0 || (dy == 0.0 && dx > 0.0)
            };
            let own = [owns(p[1], p[2]), owns(p[2], p[0]), owns(p[0], p[1])];
            for y in y0..y1 {
                for x in x0..x1 {
                    let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                    let k = [edge(p[1], p[2], fx, fy), edge(p[2], p[0], fx, fy), edge(p[0], p[1], fx, fy)];
                    if (0..3).any(|i| k[i] < 0.0 || (k[i] == 0.0 && !own[i])) {
                        continue;
                    }
                    let mix = |f: &dyn Fn(usize) -> f32| f(0) * k[0] + f(1) * k[1] + f(2) * k[2];
                    let tex = texture.at(mix(&|i| v[i].uv.x), mix(&|i| v[i].uv.y));
                    let c: [f32; 4] = std::array::from_fn(|n| mix(&|i| v[i].color.to_array()[n] as f32 / 255.0) * tex[n]);
                    let out = &mut canvas[y * w + x];
                    (0..3).for_each(|n| out[n] = c[n] + out[n] * (1.0 - c[3]));
                }
            }
        }
    }
    let bytes = canvas.iter().flat_map(|c| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)).collect();
    image::RgbImage::from_raw(w as u32, h as u32, bytes).unwrap().save(file).unwrap();
}
