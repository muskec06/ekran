//! CPU rasterizer for egui's tessellated output.
//!
//! Deterministic (plain f32 arithmetic, no GPU), so snapshots match across
//! machines. Blending follows egui's convention: premultiplied colours in
//! gamma space, `dst = src + dst * (1 - src.a)`.

use egui::epaint::{ClippedPrimitive, Primitive, Vertex};
use egui::{Color32, TextureId, TexturesDelta};
use std::collections::HashMap;

/// An RGBA8 image with premultiplied alpha, row by row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Canvas {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// `width * height` pixels.
    pub pixels: Vec<Color32>,
}

impl Canvas {
    /// A canvas filled with `fill`.
    pub fn new(width: usize, height: usize, fill: Color32) -> Self {
        Self {
            width,
            height,
            pixels: vec![fill; width * height],
        }
    }

    /// Pixels as straight-alpha RGBA bytes.
    pub fn to_rgba8(&self) -> Vec<u8> {
        self.pixels
            .iter()
            .flat_map(|c| c.to_srgba_unmultiplied())
            .collect()
    }
}

struct Texture {
    width: usize,
    height: usize,
    pixels: Vec<Color32>,
}

impl Texture {
    /// Bilinear sample at normalized `(u, v)`, premultiplied, as f32 0..=255.
    fn sample(&self, u: f32, v: f32) -> [f32; 4] {
        let x = (u * self.width as f32 - 0.5).clamp(0.0, (self.width - 1) as f32);
        let y = (v * self.height as f32 - 0.5).clamp(0.0, (self.height - 1) as f32);
        let (x0, y0) = (x.floor() as usize, y.floor() as usize);
        let (x1, y1) = ((x0 + 1).min(self.width - 1), (y0 + 1).min(self.height - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let px = |x: usize, y: usize| self.pixels[y * self.width + x].to_array();
        let (a, b, c, d) = (px(x0, y0), px(x1, y0), px(x0, y1), px(x1, y1));
        let mut out = [0.0; 4];
        for i in 0..4 {
            let top = f32::from(a[i]) * (1.0 - fx) + f32::from(b[i]) * fx;
            let bottom = f32::from(c[i]) * (1.0 - fx) + f32::from(d[i]) * fx;
            out[i] = top * (1.0 - fy) + bottom * fy;
        }
        out
    }
}

/// Keeps egui textures and paints primitives onto a [`Canvas`].
#[derive(Default)]
pub struct Rasterizer {
    textures: HashMap<TextureId, Texture>,
}

impl Rasterizer {
    /// An empty rasterizer.
    pub fn new() -> Self {
        Self::default()
    }

    /// Applies the texture uploads of a frame (call before [`Self::paint`]).
    pub fn set_textures(&mut self, delta: &TexturesDelta) {
        for (id, deltas) in &delta.set {
            for d in deltas {
                let egui::ImageData::Color(image) = &d.image;
                let [w, h] = image.resolution();
                match d.pos {
                    None => {
                        self.textures.insert(
                            *id,
                            Texture {
                                width: w,
                                height: h,
                                pixels: image.pixels().to_vec(),
                            },
                        );
                    }
                    Some([px, py]) => {
                        if let Some(tex) = self.textures.get_mut(id) {
                            for row in 0..h {
                                let dst = (py + row) * tex.width + px;
                                tex.pixels[dst..dst + w]
                                    .copy_from_slice(&image.pixels()[row * w..(row + 1) * w]);
                            }
                        }
                    }
                }
            }
        }
    }

    /// Frees the textures a frame released (call after [`Self::paint`]).
    pub fn free_textures(&mut self, delta: &TexturesDelta) {
        for id in &delta.free {
            self.textures.remove(id);
        }
    }

    /// Paints tessellated primitives; positions are scaled by `ppp`.
    pub fn paint(&self, canvas: &mut Canvas, primitives: &[ClippedPrimitive], ppp: f32) {
        for prim in primitives {
            let clip = prim.clip_rect;
            let clip = [
                (clip.min.x * ppp).round().max(0.0) as usize,
                (clip.min.y * ppp).round().max(0.0) as usize,
                ((clip.max.x * ppp).round().max(0.0) as usize).min(canvas.width),
                ((clip.max.y * ppp).round().max(0.0) as usize).min(canvas.height),
            ];
            match &prim.primitive {
                Primitive::Mesh(mesh) => {
                    let texture = self.textures.get(&mesh.texture_id);
                    for tri in mesh.indices.as_chunks::<3>().0 {
                        let v = [
                            &mesh.vertices[tri[0] as usize],
                            &mesh.vertices[tri[1] as usize],
                            &mesh.vertices[tri[2] as usize],
                        ];
                        triangle(canvas, clip, v, texture, ppp);
                    }
                }
                Primitive::Clear(_) | Primitive::Callback(_) => {}
            }
        }
    }
}

/// Whether pixels exactly on edge `a → b` belong to this triangle. A shared
/// edge runs in opposite directions in its two triangles, so exactly one of
/// them owns it and no pixel is blended twice.
fn owns_edge(a: (f32, f32), b: (f32, f32)) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    dy > 0.0 || (dy == 0.0 && dx > 0.0)
}

fn triangle(
    canvas: &mut Canvas,
    clip: [usize; 4],
    v: [&Vertex; 3],
    texture: Option<&Texture>,
    ppp: f32,
) {
    let mut v = v;
    let mut p: Vec<(f32, f32)> = v.iter().map(|v| (v.pos.x * ppp, v.pos.y * ppp)).collect();
    let mut area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
    if area.abs() < f32::EPSILON {
        return;
    }
    if area < 0.0 {
        v.swap(1, 2);
        p.swap(1, 2);
        area = -area;
    }
    let own = [
        owns_edge(p[1], p[2]),
        owns_edge(p[2], p[0]),
        owns_edge(p[0], p[1]),
    ];
    let min_x = p.iter().map(|q| q.0).fold(f32::INFINITY, f32::min).floor();
    let max_x = p
        .iter()
        .map(|q| q.0)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil();
    let min_y = p.iter().map(|q| q.1).fold(f32::INFINITY, f32::min).floor();
    let max_y = p
        .iter()
        .map(|q| q.1)
        .fold(f32::NEG_INFINITY, f32::max)
        .ceil();
    let x0 = (min_x.max(0.0) as usize).max(clip[0]);
    let x1 = (max_x.max(0.0) as usize).min(clip[2]);
    let y0 = (min_y.max(0.0) as usize).max(clip[1]);
    let y1 = (max_y.max(0.0) as usize).min(clip[3]);
    let colors = v.map(|v| v.color.to_array().map(f32::from));
    for y in y0..y1 {
        let py = y as f32 + 0.5;
        for x in x0..x1 {
            let px = x as f32 + 0.5;
            let edge =
                |a: (f32, f32), b: (f32, f32)| (b.0 - a.0) * (py - a.1) - (b.1 - a.1) * (px - a.0);
            let e = [edge(p[1], p[2]), edge(p[2], p[0]), edge(p[0], p[1])];
            if (0..3).any(|i| e[i] < 0.0 || (e[i] == 0.0 && !own[i])) {
                continue;
            }
            let (w0, w1, w2) = (e[0] / area, e[1] / area, e[2] / area);
            let mut src = [0.0f32; 4];
            for (i, s) in src.iter_mut().enumerate() {
                *s = colors[0][i] * w0 + colors[1][i] * w1 + colors[2][i] * w2;
            }
            if let Some(tex) = texture {
                let u = v[0].uv.x * w0 + v[1].uv.x * w1 + v[2].uv.x * w2;
                let t = v[0].uv.y * w0 + v[1].uv.y * w1 + v[2].uv.y * w2;
                let s = tex.sample(u, t);
                for i in 0..4 {
                    src[i] = src[i] * s[i] / 255.0;
                }
            }
            if src[3] <= 0.0 {
                continue;
            }
            let dst = &mut canvas.pixels[y * canvas.width + x];
            let d = dst.to_array();
            let k = 1.0 - src[3] / 255.0;
            let mix = |i: usize| (src[i] + f32::from(d[i]) * k).round().clamp(0.0, 255.0) as u8;
            *dst = Color32::from_rgba_premultiplied(mix(0), mix(1), mix(2), mix(3));
        }
    }
}
