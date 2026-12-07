//! Checks on files made by hand (the backgrounds).

use crate::manifest::Tier;
use std::path::Path;

/// Returns what is wrong with the background, or None if it is fine.
pub fn background(path: &Path, tier: &Tier) -> Option<String> {
    if !path.exists() {
        return Some("missing".into());
    }
    let img = match image::open(path) {
        Ok(img) => img.to_rgb8(),
        Err(e) => return Some(format!("cannot be read: {e}")),
    };
    let (w, h) = img.dimensions();
    if (w, h) != (tier.width, tier.height) {
        return Some(format!(
            "is {w}x{h}, the tier is {}x{}",
            tier.width, tier.height
        ));
    }
    let luma = |x: u32, y: u32| {
        let p = img.get_pixel(x, y);
        0.299 * p[0] as f32 + 0.587 * p[1] as f32 + 0.114 * p[2] as f32
    };
    // Mean brightness jump between neighbouring columns (rows): peaks exactly where the squares meet.
    let across: Vec<f32> = (0..w)
        .map(|x| {
            if x == 0 {
                0.0
            } else {
                (0..h)
                    .map(|y| (luma(x, y) - luma(x - 1, y)).abs())
                    .sum::<f32>()
                    / h as f32
            }
        })
        .collect();
    let down: Vec<f32> = (0..h)
        .map(|y| {
            if y == 0 {
                0.0
            } else {
                (0..w)
                    .map(|x| (luma(x, y) - luma(x, y - 1)).abs())
                    .sum::<f32>()
                    / w as f32
            }
        })
        .collect();
    let square = tier.square as usize;
    if !on_grid(&across, square) || !on_grid(&down, square) {
        return Some(format!("the squares are not cut exactly every {square} px"));
    }
    None
}

fn on_grid(jumps: &[f32], square: usize) -> bool {
    let edges: Vec<usize> = (square..jumps.len()).step_by(square).collect();
    let weakest_edge = edges.iter().map(|&i| jumps[i]).fold(f32::MAX, f32::min);
    let strongest_other = (1..jumps.len())
        .filter(|i| i % square != 0)
        .map(|i| jumps[i])
        .fold(0.0, f32::max);
    weakest_edge > 1.0 && strongest_other < weakest_edge / 2.0
}
