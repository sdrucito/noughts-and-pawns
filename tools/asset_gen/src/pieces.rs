//! Pieces: shared square crop of the masters, then a Lanczos resize with premultiplied alpha.

use crate::canvas::{round_even, to_rgba8};
use image::{imageops, imageops::FilterType, ImageBuffer, Rgba, RgbaImage};
use std::path::Path;

pub struct Piece {
    pub name: String,
    crop: RgbaImage,
    outline: [u8; 3],
}

pub struct Pieces {
    pub items: Vec<Piece>,
    /// Side in pixels of the square crop of the masters.
    pub side: u32,
}

/// Loads the masters and cuts all of them with the same square, so the pieces keep their
/// relative sizes. The tallest or widest one fills `fill` of the square.
pub fn load(dir: &Path, files: &[String], fill: f64) -> Result<Pieces, String> {
    let mut masters = Vec::new();
    for name in files {
        let path = dir.join(format!("{name}.png"));
        let img = image::open(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?
            .to_rgba8();
        masters.push((name.clone(), img));
    }
    let dims = masters[0].1.dimensions();
    if masters.iter().any(|(_, img)| img.dimensions() != dims) {
        return Err(
            "the master pieces do not all have the same size, they could not share the crop".into(),
        );
    }

    let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
    for (_, img) in &masters {
        for (x, y, p) in img.enumerate_pixels() {
            if p[3] > 20 {
                left = left.min(x);
                top = top.min(y);
                right = right.max(x + 1);
                bottom = bottom.max(y + 1);
            }
        }
    }
    if right == 0 {
        return Err("the master pieces are fully transparent".into());
    }
    let side = ((right - left).max(bottom - top) as f64 / fill).round() as i64;
    let x0 = ((left + right) as f64 / 2.0 - side as f64 / 2.0).round() as i64;
    let y0 = ((top + bottom) as f64 / 2.0 - side as f64 / 2.0).round() as i64;
    println!("pieces: content x {left}..{right}, y {top}..{bottom}; crop {side}x{side} from ({x0}, {y0})");

    let items = masters
        .into_iter()
        .map(|(name, img)| {
            let outline = outline_color(&img);
            Piece {
                name,
                crop: crop_padded(&img, x0, y0, side as u32),
                outline,
            }
        })
        .collect();
    Ok(Pieces {
        items,
        side: side as u32,
    })
}

/// Crop that may extend past the image: the new area is transparent.
fn crop_padded(img: &RgbaImage, x0: i64, y0: i64, side: u32) -> RgbaImage {
    let mut out = RgbaImage::new(side, side);
    for y in 0..side {
        for x in 0..side {
            let (sx, sy) = (x0 + x as i64, y0 + y as i64);
            if sx >= 0 && sy >= 0 && (sx as u32) < img.width() && (sy as u32) < img.height() {
                out.put_pixel(x, y, *img.get_pixel(sx as u32, sy as u32));
            }
        }
    }
    out
}

/// Median of the darkest 15% of the opaque pixels: the color of the piece outline.
fn outline_color(img: &RgbaImage) -> [u8; 3] {
    let mut opaque: Vec<[u8; 3]> = img
        .pixels()
        .filter(|p| p[3] >= 200)
        .map(|p| [p[0], p[1], p[2]])
        .collect();
    if opaque.is_empty() {
        return [0, 0, 0];
    }
    let brightness = |c: &[u8; 3]| c.iter().map(|&v| v as u32).sum::<u32>();
    opaque.sort_by_key(brightness);
    let darkest = &opaque[..(opaque.len() * 15 / 100).max(1)];
    let median = |i: usize| {
        let mut v: Vec<u8> = darkest.iter().map(|c| c[i]).collect();
        v.sort_unstable();
        v[v.len() / 2]
    };
    [median(0), median(1), median(2)]
}

/// Resizes each piece to `size` logical pixels * `scale` (even number of pixels).
pub fn render(pieces: &Pieces, scale: f64, size: f64) -> Vec<(String, RgbaImage)> {
    let px = round_even(size * scale);
    if px > pieces.side {
        println!("  warning: the masters have {} px and the tier needs {px}: the pieces will be enlarged", pieces.side);
    }
    pieces
        .items
        .iter()
        .map(|p| (p.name.clone(), resize(&p.crop, px, p.outline)))
        .collect()
}

fn resize(img: &RgbaImage, px: u32, outline: [u8; 3]) -> RgbaImage {
    // Premultiplied float: transparent pixels do not tint their neighbours (no halos).
    let mut work: ImageBuffer<Rgba<f32>, Vec<f32>> = ImageBuffer::new(img.width(), img.height());
    for (x, y, p) in img.enumerate_pixels() {
        let a = p[3] as f32 / 255.0;
        work.put_pixel(
            x,
            y,
            Rgba([
                p[0] as f32 / 255.0 * a,
                p[1] as f32 / 255.0 * a,
                p[2] as f32 / 255.0 * a,
                a,
            ]),
        );
    }
    let small = imageops::resize(&work, px, px, FilterType::Lanczos3);
    let mut out = RgbaImage::new(px, px);
    for (x, y, p) in small.enumerate_pixels() {
        let mut q = to_rgba8(p.0);
        // The game filters the textures: what hides under the transparency must not be white or black.
        if q[3] == 0 {
            q = Rgba([outline[0], outline[1], outline[2], 0]);
        }
        out.put_pixel(x, y, q);
    }
    out
}
