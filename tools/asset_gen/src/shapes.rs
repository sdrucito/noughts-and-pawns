//! Flat shapes of the game, drawn at the exact pixel size of each tier.

use crate::canvas::{round_even, round_px, unit, Canvas};
use image::RgbaImage;

const GRID: u32 = 4;

/// Coverage (0..1) of a rounded rectangle on the pixel (x, y). The edge is anti-aliased
/// with its distance from the pixel center; a rectangle on whole pixels stays crisp.
fn rounded_rect(x: u32, y: u32, rect: [f64; 4], radius: f64) -> f32 {
    let [x0, y0, x1, y1] = rect;
    let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
    let (hx, hy) = ((x1 - x0) / 2.0, (y1 - y0) / 2.0);
    let qx = (px - (x0 + x1) / 2.0).abs() - (hx - radius);
    let qy = (py - (y0 + y1) / 2.0).abs() - (hy - radius);
    let distance =
        (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt() + qx.max(qy).min(0.0) - radius;
    (0.5 - distance).clamp(0.0, 1.0) as f32
}

/// Coverage of a circle (ring when `inner` > 0) centered in a square of the given size.
fn ring_coverage(x: u32, y: u32, size: u32, outer: f64, inner: f64) -> f32 {
    let c = size as f64 / 2.0;
    let d = ((x as f64 + 0.5 - c).powi(2) + (y as f64 + 0.5 - c).powi(2)).sqrt();
    let outside = (0.5 - (d - outer)).clamp(0.0, 1.0);
    let hole = if inner > 0.0 {
        (0.5 - (d - inner)).clamp(0.0, 1.0)
    } else {
        0.0
    };
    (outside * (1.0 - hole)) as f32
}

/// Border color where only the outer shape covers the pixel, fill color where the inner one does.
/// The alpha is the coverage of the outer shape (the inner one lies inside it).
fn blend(border: [u8; 3], fill: [u8; 3], a_outer: f32, a_inner: f32) -> [f32; 4] {
    let (b, f) = (unit(border), unit(fill));
    let c = |i: usize| b[i] * (a_outer - a_inner) + f[i] * a_inner;
    [c(0), c(1), c(2), a_outer]
}

/// Frame plus 4x4 cells; the top-left cell is light.
pub fn board(
    s: f64,
    cell: f64,
    frame: f64,
    radius: f64,
    light: [u8; 3],
    dark: [u8; 3],
    border: [u8; 3],
) -> RgbaImage {
    let cell_px = round_even(cell * s);
    let frame_px = round_px(frame * s);
    let size = GRID * cell_px + 2 * frame_px;
    let outer_r = radius * s;
    let inner_r = (outer_r - frame_px as f64).max(0.0);
    let (outer, inner) = (
        [0.0, 0.0, size as f64, size as f64],
        [
            frame_px as f64,
            frame_px as f64,
            (size - frame_px) as f64,
            (size - frame_px) as f64,
        ],
    );
    let mut canvas = Canvas::new(size, size);
    for y in 0..size {
        for x in 0..size {
            let a_outer = rounded_rect(x, y, outer, outer_r);
            let a_inner = rounded_rect(x, y, inner, inner_r).min(a_outer);
            let col = (x.saturating_sub(frame_px) / cell_px).min(GRID - 1);
            let row = (y.saturating_sub(frame_px) / cell_px).min(GRID - 1);
            let fill = if (col + row) & 1 == 0 { light } else { dark };
            canvas.set(x, y, blend(border, fill, a_outer, a_inner));
        }
    }
    canvas.into_image()
}

/// Rounded panel with a border.
pub fn panel(
    s: f64,
    width: f64,
    height: f64,
    border: f64,
    radius: f64,
    fill: [u8; 3],
    border_color: [u8; 3],
) -> RgbaImage {
    let (w, h) = (round_even(width * s), round_even(height * s));
    let border_px = round_px(border * s) as f64;
    let outer_r = radius * s;
    let outer = [0.0, 0.0, w as f64, h as f64];
    let inner = [
        border_px,
        border_px,
        w as f64 - border_px,
        h as f64 - border_px,
    ];
    let mut canvas = Canvas::new(w, h);
    for y in 0..h {
        for x in 0..w {
            let a_outer = rounded_rect(x, y, outer, outer_r);
            let a_inner = rounded_rect(x, y, inner, (outer_r - border_px).max(0.0)).min(a_outer);
            canvas.set(x, y, blend(border_color, fill, a_outer, a_inner));
        }
    }
    canvas.into_image()
}

/// Square frame along the edge of a cell.
pub fn highlight(s: f64, cell: f64, thickness: f64, color: [u8; 3]) -> RgbaImage {
    let size = round_even(cell * s);
    let t = round_px(thickness * s);
    let mut canvas = Canvas::new(size, size);
    for y in 0..size {
        for x in 0..size {
            if x < t || y < t || x >= size - t || y >= size - t {
                canvas.over(x, y, unit(color), 1.0);
            }
        }
    }
    canvas.into_image()
}

/// Disc with a baked-in opacity.
pub fn dot(s: f64, size: f64, color: [u8; 3], opacity: f64) -> RgbaImage {
    let side = round_even(size * s);
    let mut canvas = Canvas::new(side, side);
    for y in 0..side {
        for x in 0..side {
            let coverage = ring_coverage(x, y, side, side as f64 / 2.0, 0.0);
            canvas.over(x, y, unit(color), coverage * opacity as f32);
        }
    }
    canvas.into_image()
}

/// Ring inside a cell-sized square, `inset` away from the edge of the cell.
pub fn ring(s: f64, cell: f64, inset: f64, thickness: f64, color: [u8; 3]) -> RgbaImage {
    let size = round_even(cell * s);
    let outer = size as f64 / 2.0 - round_px(inset * s) as f64;
    let inner = outer - round_px(thickness * s) as f64;
    let mut canvas = Canvas::new(size, size);
    for y in 0..size {
        for x in 0..size {
            canvas.over(x, y, unit(color), ring_coverage(x, y, size, outer, inner));
        }
    }
    canvas.into_image()
}
