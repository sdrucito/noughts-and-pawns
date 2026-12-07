use image::{Rgba, RgbaImage};

/// Rounds to the nearest even number: sprites with an even size and an integer center
/// have their edges on whole pixels (an odd size would sit on half pixels and blur).
pub fn round_even(x: f64) -> u32 {
    (2.0 * (x / 2.0).round()) as u32
}

/// Rounds to whole pixels, never below 1 (line widths, radii).
pub fn round_px(x: f64) -> u32 {
    x.round().max(1.0) as u32
}

pub fn unit(color: [u8; 3]) -> [f32; 3] {
    [
        color[0] as f32 / 255.0,
        color[1] as f32 / 255.0,
        color[2] as f32 / 255.0,
    ]
}

/// RGBA image with premultiplied alpha, channels in 0..1.
pub struct Canvas {
    pub w: u32,
    pub h: u32,
    pub px: Vec<[f32; 4]>,
}

impl Canvas {
    pub fn new(w: u32, h: u32) -> Self {
        Canvas {
            w,
            h,
            px: vec![[0.0; 4]; (w * h) as usize],
        }
    }

    pub fn set(&mut self, x: u32, y: u32, premultiplied: [f32; 4]) {
        self.px[(y * self.w + x) as usize] = premultiplied;
    }

    /// Draws a color with the given coverage over what is already there.
    pub fn over(&mut self, x: u32, y: u32, rgb: [f32; 3], coverage: f32) {
        let d = &mut self.px[(y * self.w + x) as usize];
        let keep = 1.0 - coverage;
        for c in 0..3 {
            d[c] = rgb[c] * coverage + d[c] * keep;
        }
        d[3] = coverage + d[3] * keep;
    }

    pub fn into_image(self) -> RgbaImage {
        let mut img = RgbaImage::new(self.w, self.h);
        for (i, p) in self.px.iter().enumerate() {
            let (x, y) = (i as u32 % self.w, i as u32 / self.w);
            img.put_pixel(x, y, to_rgba8(*p));
        }
        img
    }
}

/// Premultiplied float pixel -> straight-alpha 8 bit pixel.
pub fn to_rgba8(p: [f32; 4]) -> Rgba<u8> {
    let a = p[3].clamp(0.0, 1.0);
    if a <= 0.0 {
        return Rgba([0, 0, 0, 0]);
    }
    let c = |v: f32| ((v.min(a) / a).clamp(0.0, 1.0) * 255.0).round() as u8;
    Rgba([c(p[0]), c(p[1]), c(p[2]), (a * 255.0).round() as u8])
}
