//! Rasterizes tulpa-ui display lists (rect, text, image, clip and unclip ops) into a tiny-skia pixmap.

use fontdue::{Font, FontSettings};
use serde_json::Value as J;
use std::collections::HashMap;
use tiny_skia::{Color, FillRule, FilterQuality, Mask, Paint, PathBuilder, Pixmap, PixmapPaint, Rect, Stroke, Transform};

pub struct Fonts {
    regular: Font,
    bold: Font,
    mono: Font,
    mono_bold: Font,
}

/// true for the monospace family names tulpa-ui accepts ("mono", "monospace", "DejaVu Sans Mono")
fn is_mono(family: &J) -> bool {
    family
        .as_str()
        .map(|f| {
            let f = f.to_ascii_lowercase();
            f == "mono" || f == "monospace" || f.contains("mono")
        })
        .unwrap_or(false)
}

impl Fonts {
    pub fn load() -> Fonts {
        let f = |b: &[u8]| Font::from_bytes(b, FontSettings::default()).expect("embedded font");
        Fonts {
            regular: f(include_bytes!("../fonts/DejaVuSans.ttf")),
            bold: f(include_bytes!("../fonts/DejaVuSans-Bold.ttf")),
            mono: f(include_bytes!("../fonts/DejaVuSansMono.ttf")),
            mono_bold: f(include_bytes!("../fonts/DejaVuSansMono-Bold.ttf")),
        }
    }

    fn pick(&self, weight: &J, family: &J) -> &Font {
        let bold = weight.as_str() == Some("bold") || weight.as_i64().is_some_and(|w| w >= 600);
        match (is_mono(family), bold) {
            (true, true) => &self.mono_bold,
            (true, false) => &self.mono,
            (false, true) => &self.bold,
            (false, false) => &self.regular,
        }
    }

    /// [width, line height] of one line of text.
    pub fn measure(&self, text: &str, size: f32, weight: &J, family: &J) -> (f32, f32) {
        let font = self.pick(weight, family);
        let w: f32 = text.chars().map(|c| font.metrics(c, size).advance_width).sum();
        let lh = font
            .horizontal_line_metrics(size)
            .map(|m| m.new_line_size)
            .unwrap_or(size * 1.2);
        (w, lh.max(size * 1.2))
    }
}

pub fn parse_color(v: &J, opacity: f32) -> Option<Color> {
    let s = v.as_str()?.trim_start_matches('#');
    let h = |i: usize| u8::from_str_radix(s.get(i..i + 2)?, 16).ok();
    let (r, g, b) = (h(0)?, h(2)?, h(4)?);
    let a = if s.len() >= 8 { h(6)? } else { 255 };
    let a = (a as f32 * opacity.clamp(0.0, 1.0)).round() as u8;
    Some(Color::from_rgba8(r, g, b, a))
}

fn f(v: &J, k: &str) -> f32 {
    v.get(k).and_then(J::as_f64).unwrap_or(0.0) as f32
}

fn rounded(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    if r <= 0.01 {
        return Rect::from_xywh(x, y, w, h).map(PathBuilder::from_rect);
    }
    let k = 0.552_284_8 * r;
    let mut p = PathBuilder::new();
    p.move_to(x + r, y);
    p.line_to(x + w - r, y);
    p.cubic_to(x + w - r + k, y, x + w, y + r - k, x + w, y + r);
    p.line_to(x + w, y + h - r);
    p.cubic_to(x + w, y + h - r + k, x + w - r + k, y + h, x + w - r, y + h);
    p.line_to(x + r, y + h);
    p.cubic_to(x + r - k, y + h, x, y + h - r + k, x, y + h - r);
    p.line_to(x, y + r);
    p.cubic_to(x, y + r - k, x + r - k, y, x + r, y);
    p.close();
    p.finish()
}

/// The current clip: an integer pixel rectangle and its mask (nil = whole surface).
struct Clip {
    rect: (i32, i32, i32, i32), // x0, y0, x1, y1 (exclusive)
    mask: Option<Mask>,
}

fn clip_for(pm: &Pixmap, r: (i32, i32, i32, i32)) -> Clip {
    let (w, h) = (pm.width(), pm.height());
    let mut mask = Mask::new(w, h);
    if let Some(m) = mask.as_mut() {
        if let Some(rect) = Rect::from_ltrb(r.0 as f32, r.1 as f32, r.2.max(r.0) as f32, r.3.max(r.1) as f32) {
            m.fill_path(&PathBuilder::from_rect(rect), FillRule::Winding, false, Transform::identity());
        }
    }
    Clip { rect: r, mask }
}

pub fn render(pm: &mut Pixmap, ops: &[J], fonts: &Fonts, background: Color, images: &HashMap<String, Pixmap>) {
    pm.fill(background);
    let full = (0, 0, pm.width() as i32, pm.height() as i32);
    // clip ops nest: each clip intersects with the one around it; unclip pops
    let mut clips: Vec<Clip> = vec![];
    for op in ops {
        let opacity = op.get("opacity").and_then(J::as_f64).unwrap_or(1.0) as f32;
        let cur = clips.last();
        let mask = cur.and_then(|c| c.mask.as_ref());
        let crect = cur.map(|c| c.rect).unwrap_or(full);
        match op.get("op").and_then(J::as_str) {
            Some("clip") => {
                let (x, y, w, h) = (f(op, "x"), f(op, "y"), f(op, "w"), f(op, "h"));
                let r = (
                    (x.floor() as i32).max(crect.0),
                    (y.floor() as i32).max(crect.1),
                    ((x + w).ceil() as i32).min(crect.2),
                    ((y + h).ceil() as i32).min(crect.3),
                );
                let c = clip_for(pm, r);
                clips.push(c);
            }
            Some("unclip") => {
                clips.pop();
            }
            Some("rect") => {
                if crect.2 <= crect.0 || crect.3 <= crect.1 {
                    continue;
                }
                let (x, y, w, h) = (f(op, "x"), f(op, "y"), f(op, "w"), f(op, "h"));
                if w <= 0.0 || h <= 0.0 {
                    continue;
                }
                let bw = f(op, "border_width");
                let Some(path) = rounded(x, y, w, h, f(op, "radius")) else {
                    continue;
                };
                if let Some(c) = op.get("fill").and_then(|c| parse_color(c, opacity)) {
                    let mut paint = Paint::default();
                    paint.set_color(c);
                    paint.anti_alias = true;
                    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), mask);
                }
                if bw > 0.0 {
                    if let Some(c) = op.get("border_color").and_then(|c| parse_color(c, opacity)) {
                        let inset = bw / 2.0;
                        if let Some(bp) = rounded(
                            x + inset,
                            y + inset,
                            w - bw,
                            h - bw,
                            (f(op, "radius") - inset).max(0.0),
                        ) {
                            let mut paint = Paint::default();
                            paint.set_color(c);
                            paint.anti_alias = true;
                            let stroke = Stroke {
                                width: bw,
                                ..Stroke::default()
                            };
                            pm.stroke_path(&bp, &paint, &stroke, Transform::identity(), mask);
                        }
                    }
                }
            }
            Some("text") => draw_text(pm, op, fonts, opacity, crect),
            Some("image") => {
                let (x, y, w, h) = (f(op, "x"), f(op, "y"), f(op, "w"), f(op, "h"));
                let Some(img) = op.get("key").and_then(J::as_str).and_then(|k| images.get(k)) else {
                    continue;
                };
                if w <= 0.0 || h <= 0.0 || crect.2 <= crect.0 || crect.3 <= crect.1 {
                    continue;
                }
                let sx = w / img.width() as f32;
                let sy = h / img.height() as f32;
                let paint = PixmapPaint {
                    opacity,
                    quality: if sx < 1.0 || sy < 1.0 { FilterQuality::Bicubic } else { FilterQuality::Bilinear },
                    ..PixmapPaint::default()
                };
                pm.draw_pixmap(0, 0, img.as_ref(), &paint, Transform::from_row(sx, 0.0, 0.0, sy, x, y), mask);
            }
            _ => {}
        }
    }
}

fn draw_text(pm: &mut Pixmap, op: &J, fonts: &Fonts, opacity: f32, clip: (i32, i32, i32, i32)) {
    let text = op.get("text").and_then(J::as_str).unwrap_or("");
    let size = f(op, "size").max(1.0);
    let weight = op.get("weight").cloned().unwrap_or(J::Null);
    let family = op.get("family").cloned().unwrap_or(J::Null);
    let font = fonts.pick(&weight, &family);
    let Some(c) = op.get("color").and_then(|c| parse_color(c, opacity)) else {
        return;
    };
    let (tw, lh) = fonts.measure(text, size, &weight, &family);
    let (bx, by, bw, bh) = (f(op, "x"), f(op, "y"), f(op, "w"), f(op, "h"));
    let mut x = match op.get("align").and_then(J::as_str) {
        Some("center") => bx + (bw - tw) / 2.0,
        Some("right") => bx + bw - tw,
        _ => bx,
    };
    let ascent = font
        .horizontal_line_metrics(size)
        .map(|m| m.ascent)
        .unwrap_or(size * 0.8);
    let baseline = by + (bh - lh) / 2.0 + (lh - size * 1.2) / 2.0 + ascent + (size * 1.2 - size * 1.17) / 2.0;
    let w = pm.width() as i32;
    let (x0, y0, x1, y1) = clip;
    let data = pm.data_mut();
    let (cr, cg, cb, ca) = (c.red(), c.green(), c.blue(), c.alpha());
    for ch in text.chars() {
        if x >= x1 as f32 {
            break; // the rest of the line is clipped away
        }
        if ch == ' ' || ch == '\t' || (x + size * 2.0) < x0 as f32 {
            x += font.metrics(ch, size).advance_width;
            continue;
        }
        let (m, bitmap) = font.rasterize(ch, size);
        let gx = x.round() as i32 + m.xmin;
        let gy = baseline.round() as i32 - m.height as i32 - m.ymin;
        for row in 0..m.height as i32 {
            for col in 0..m.width as i32 {
                let (px, py) = (gx + col, gy + row);
                if px < x0 || py < y0 || px >= x1 || py >= y1 {
                    continue;
                }
                let cov = bitmap[(row * m.width as i32 + col) as usize] as f32 / 255.0 * ca;
                if cov <= 0.0 {
                    continue;
                }
                // tiny-skia stores premultiplied RGBA8
                let i = ((py * w + px) * 4) as usize;
                let blend = |dst: u8, src: f32| (src * 255.0 * cov + dst as f32 * (1.0 - cov)).round() as u8;
                data[i] = blend(data[i], cr);
                data[i + 1] = blend(data[i + 1], cg);
                data[i + 2] = blend(data[i + 2], cb);
                data[i + 3] = (cov * 255.0 + data[i + 3] as f32 * (1.0 - cov)).round() as u8;
            }
        }
        x += m.advance_width;
    }
}

/// Base64 (standard or URL-safe alphabet; whitespace and padding ignored) -> bytes.
pub fn b64_decode(s: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut n) = (0u32, 0u32);
    for b in s.bytes() {
        let v = match b {
            b'A'..=b'Z' => b - b'A',
            b'a'..=b'z' => b - b'a' + 26,
            b'0'..=b'9' => b - b'0' + 52,
            b'+' | b'-' => 62,
            b'/' | b'_' => 63,
            _ => continue,
        } as u32;
        acc = (acc << 6) | v;
        n += 6;
        if n >= 8 {
            n -= 8;
            out.push((acc >> n) as u8);
        }
    }
    out
}

/// A pixmap from straight-alpha RGBA bytes (w * h * 4 of them), or None.
pub fn pixmap_rgba(w: u32, h: u32, rgba: &[u8]) -> Option<Pixmap> {
    if w == 0 || h == 0 || w > 8192 || h > 8192 || rgba.len() < (w * h * 4) as usize {
        return None;
    }
    let mut pm = Pixmap::new(w, h)?;
    let d = pm.data_mut();
    for i in 0..(w * h) as usize {
        let a = rgba[i * 4 + 3] as u32;
        // tiny-skia keeps premultiplied colour
        d[i * 4] = ((rgba[i * 4] as u32 * a + 127) / 255) as u8;
        d[i * 4 + 1] = ((rgba[i * 4 + 1] as u32 * a + 127) / 255) as u8;
        d[i * 4 + 2] = ((rgba[i * 4 + 2] as u32 * a + 127) / 255) as u8;
        d[i * 4 + 3] = a as u8;
    }
    Some(pm)
}
