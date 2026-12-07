use serde::Deserialize;

#[derive(Deserialize)]
pub struct Manifest {
    pub logical: Size,
    pub output: Output,
    pub tier: Vec<Tier>,
    pub asset: Vec<Asset>,
}

#[derive(Deserialize, Clone, Copy)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

#[derive(Deserialize)]
pub struct Output {
    pub dir: String,
}

#[derive(Deserialize)]
pub struct Tier {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub square: u32,
}

impl Tier {
    /// Pixels of this tier for each logical pixel: the logical layout is scaled uniformly to fit.
    pub fn scale(&self, logical: Size) -> f64 {
        (self.width as f64 / logical.width as f64).min(self.height as f64 / logical.height as f64)
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Asset {
    Pieces {
        src: String,
        files: Vec<String>,
        out: String,
        size: f64,
        fill: f64,
    },
    Board {
        out: String,
        cell: f64,
        frame: f64,
        radius: f64,
        light: String,
        dark: String,
        border: String,
    },
    Panel {
        out: String,
        width: f64,
        height: f64,
        border: f64,
        radius: f64,
        fill: String,
        border_color: String,
    },
    Highlight {
        out: String,
        cell: f64,
        thickness: f64,
        color: String,
    },
    Dot {
        out: String,
        size: f64,
        color: String,
        opacity: f64,
    },
    Ring {
        out: String,
        cell: f64,
        inset: f64,
        thickness: f64,
        color: String,
    },
    Title {
        out: String,
        font: String,
        text: String,
        width: f64,
        height: f64,
        font_size: f64,
        outline: f64,
        drop: f64,
        fill: String,
        outline_color: String,
    },
    Manual {
        out: String,
    },
}

pub fn parse_color(hex: &str) -> Result<[u8; 3], String> {
    let hex = hex.trim_start_matches('#');
    if hex.len() != 6 {
        return Err(format!("bad color '{hex}': expected 6 hex digits"));
    }
    let byte =
        |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).map_err(|_| format!("bad color '{hex}'"));
    Ok([byte(0)?, byte(2)?, byte(4)?])
}
