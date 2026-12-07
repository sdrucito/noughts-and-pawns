//! Title: letters from a font, dark outline that also drops below them.
//!
//! The text is drawn K times bigger than needed; the outline is every point closer than `outline`
//! to the letters moved down by `drop`; the result is averaged down to the tier size (anti-aliasing).

use crate::canvas::{unit, Canvas};
use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use image::RgbaImage;
use std::path::Path;

const K: u32 = 4;

pub struct Style {
    pub font_size: f64,
    pub outline: f64,
    pub drop: f64,
    pub fill: [u8; 3],
    pub outline_color: [u8; 3],
}

/// `size` is the final size in pixels of the image; `s` the tier scale for font, outline and drop.
pub fn render(
    font_path: &Path,
    text: &str,
    size: (u32, u32),
    s: f64,
    style: &Style,
) -> Result<RgbaImage, String> {
    let bytes = std::fs::read(font_path).map_err(|e| format!("{}: {e}", font_path.display()))?;
    let font =
        FontRef::try_from_slice(&bytes).map_err(|e| format!("{}: {e}", font_path.display()))?;
    let (w, h) = (size.0 * K, size.1 * K);
    let k = K as f64 * s;
    let (radius, drop) = (style.outline * k, style.drop * k);

    // font_size is the em size in pixels; ab_glyph scales the whole height (ascent + descent).
    let em = font.units_per_em().ok_or("font without units per em")?;
    let scale = PxScale::from((style.font_size * k) as f32 * font.height_unscaled() / em);
    let scaled = font.as_scaled(scale);

    let mut glyphs = Vec::new();
    let mut x = 0.0f32;
    for c in text.chars() {
        let id = font.glyph_id(c);
        glyphs.push(id.with_scale_and_position(scale, point(x, scaled.ascent())));
        x += scaled.h_advance(id);
    }

    // Box around the letters and their outline, centered in the image.
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for g in &glyphs {
        if let Some(o) = font.outline_glyph(g.clone()) {
            let b = o.px_bounds();
            (x0, y0, x1, y1) = (
                x0.min(b.min.x),
                y0.min(b.min.y),
                x1.max(b.max.x),
                y1.max(b.max.y),
            );
        }
    }
    let (r, d) = (radius as f32, drop as f32);
    let dx = (w as f32 - (x1 - x0 + 2.0 * r)) / 2.0 + r - x0;
    let dy = (h as f32 - (y1 - y0 + 2.0 * r + d)) / 2.0 + r - y0;

    let mut letters = vec![0.0f32; (w * h) as usize];
    for g in &glyphs {
        let mut g = g.clone();
        g.position = point(g.position.x + dx, g.position.y + dy);
        if let Some(o) = font.outline_glyph(g) {
            let b = o.px_bounds();
            o.draw(|px, py, c| {
                let (gx, gy) = (b.min.x as i64 + px as i64, b.min.y as i64 + py as i64);
                if gx >= 0 && gy >= 0 && (gx as u32) < w && (gy as u32) < h {
                    // Overlapping contours of a glyph add up above 1.
                    let c = c.min(1.0);
                    let v = &mut letters[(gy as u32 * w + gx as u32) as usize];
                    *v = *v + c - *v * c;
                }
            });
        }
    }

    let distance = distance_to_letters(&letters, w as usize, h as usize, drop.round() as usize);
    let (fill, line) = (unit(style.fill), unit(style.outline_color));
    let mut canvas = Canvas::new(size.0, size.1);
    let samples = (K * K) as f32;
    for y in 0..size.1 {
        for x in 0..size.0 {
            let mut acc = [0.0f32; 4];
            for sy in 0..K {
                for sx in 0..K {
                    let i = ((y * K + sy) * w + x * K + sx) as usize;
                    let outline = (radius as f32 - distance[i] + 0.5).clamp(0.0, 1.0);
                    let letter = letters[i];
                    // Letters over the outline, premultiplied.
                    let line_part = outline * (1.0 - letter);
                    for c in 0..3 {
                        acc[c] += fill[c] * letter + line[c] * line_part;
                    }
                    acc[3] += letter + line_part;
                }
            }
            canvas.set(x, y, acc.map(|v| v / samples));
        }
    }
    Ok(canvas.into_image())
}

/// For every pixel, the distance to the nearest letter pixel after the letters are smeared
/// downwards by `drop` pixels. (The outline is the set of pixels closer than its radius.)
fn distance_to_letters(letters: &[f32], w: usize, h: usize, drop: usize) -> Vec<f32> {
    const FAR: f64 = 1e12;
    let mut d = vec![0.0f32; w * h];
    for x in 0..w {
        let mut last: Option<usize> = None;
        for y in 0..h {
            if letters[y * w + x] >= 0.5 {
                last = Some(y);
            }
            let covered = last.is_some_and(|l| y - l <= drop);
            d[y * w + x] = if covered { 0.0 } else { FAR as f32 };
        }
    }
    // Squared Euclidean distance: down the columns, then along the rows.
    let n = w.max(h);
    let (mut f, mut out, mut v, mut z) = (
        vec![0.0; n],
        vec![0.0; n],
        vec![0usize; n],
        vec![0.0; n + 1],
    );
    for x in 0..w {
        for y in 0..h {
            f[y] = d[y * w + x] as f64;
        }
        parabolas(&f[..h], &mut out[..h], &mut v, &mut z);
        for y in 0..h {
            d[y * w + x] = out[y] as f32;
        }
    }
    for y in 0..h {
        for x in 0..w {
            f[x] = d[y * w + x] as f64;
        }
        parabolas(&f[..w], &mut out[..w], &mut v, &mut z);
        for x in 0..w {
            d[y * w + x] = (out[x] as f32).sqrt();
        }
    }
    d
}

/// One-dimensional squared distance transform (lower envelope of parabolas).
fn parabolas(f: &[f64], d: &mut [f64], v: &mut [usize], z: &mut [f64]) {
    let n = f.len();
    let mut k = 0;
    v[0] = 0;
    z[0] = f64::MIN;
    z[1] = f64::MAX;
    for q in 1..n {
        loop {
            let p = v[k];
            let s = ((f[q] + (q * q) as f64) - (f[p] + (p * p) as f64))
                / (2.0 * q as f64 - 2.0 * p as f64);
            if s <= z[k] && k > 0 {
                k -= 1;
            } else {
                k += 1;
                v[k] = q;
                z[k] = s;
                z[k + 1] = f64::MAX;
                break;
            }
        }
    }
    k = 0;
    for (q, out) in d.iter_mut().enumerate() {
        while z[k + 1] < q as f64 {
            k += 1;
        }
        let p = v[k];
        *out = ((q as f64 - p as f64).powi(2)) + f[p];
    }
}
