mod canvas;
mod check;
mod manifest;
mod pieces;
mod shapes;
mod title;

use canvas::round_px;
use image::RgbaImage;
use manifest::{parse_color, Asset, Manifest, Tier};
use std::path::{Path, PathBuf};

const USAGE: &str = "usage: asset_gen <build|check> [--manifest FILE] [--tier NAME]";

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or(USAGE)?;
    let mut manifest_path = PathBuf::from("tools/asset_gen/assets.toml");
    let mut only_tier: Option<String> = None;
    while let Some(flag) = args.next() {
        let value = args.next().ok_or(USAGE)?;
        match flag.as_str() {
            "--manifest" => manifest_path = PathBuf::from(value),
            "--tier" => only_tier = Some(value),
            _ => return Err(USAGE.into()),
        }
    }

    let text = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let manifest: Manifest =
        toml::from_str(&text).map_err(|e| format!("{}: {e}", manifest_path.display()))?;
    let tiers: Vec<&Tier> = manifest
        .tier
        .iter()
        .filter(|t| only_tier.as_ref().is_none_or(|n| *n == t.name))
        .collect();
    if tiers.is_empty() {
        return Err("no tier with that name in the manifest".into());
    }

    match command.as_str() {
        "build" => build(&manifest, &tiers)?,
        "check" => {}
        _ => return Err(USAGE.into()),
    }
    let problems = check_all(&manifest, &tiers);
    if problems > 0 {
        return Err(format!("{problems} file(s) to fix, see above"));
    }
    println!("everything is in place");
    Ok(())
}

fn build(manifest: &Manifest, tiers: &[&Tier]) -> Result<(), String> {
    // The masters are read once: every tier is made from them, never from another tier.
    let mut masters = Vec::new();
    for asset in &manifest.asset {
        masters.push(match asset {
            Asset::Pieces {
                src, files, fill, ..
            } => pieces::load(Path::new(src), files, *fill)
                .map_err(|e| println!("warning: pieces skipped: {e}"))
                .ok(),
            _ => None,
        });
    }

    for tier in tiers {
        let s = tier.scale(manifest.logical);
        println!("\n== {} (scale {s})", tier.name);
        let dir = Path::new(&manifest.output.dir).join(&tier.name);
        let (mut board_px, mut panel_px) = (None, None);
        for (asset, prepared) in manifest.asset.iter().zip(&masters) {
            let write = |out: &str, img: RgbaImage| save(&dir.join(out), out, img);
            match asset {
                Asset::Pieces { out, size, .. } => {
                    for (name, img) in prepared.iter().flat_map(|p| pieces::render(p, s, *size)) {
                        write(&format!("{out}/{name}.png"), img)?;
                    }
                }
                Asset::Board {
                    out,
                    cell,
                    frame,
                    radius,
                    light,
                    dark,
                    border,
                } => {
                    let img = shapes::board(
                        s,
                        *cell,
                        *frame,
                        *radius,
                        parse_color(light)?,
                        parse_color(dark)?,
                        parse_color(border)?,
                    );
                    board_px = Some(img.dimensions());
                    write(out, img)?;
                }
                Asset::Panel {
                    out,
                    width,
                    height,
                    border,
                    radius,
                    fill,
                    border_color,
                } => {
                    let img = shapes::panel(
                        s,
                        *width,
                        *height,
                        *border,
                        *radius,
                        parse_color(fill)?,
                        parse_color(border_color)?,
                    );
                    panel_px = Some(img.dimensions());
                    write(out, img)?;
                }
                Asset::Highlight {
                    out,
                    cell,
                    thickness,
                    color,
                } => write(
                    out,
                    shapes::highlight(s, *cell, *thickness, parse_color(color)?),
                )?,
                Asset::Dot {
                    out,
                    size,
                    color,
                    opacity,
                } => write(out, shapes::dot(s, *size, parse_color(color)?, *opacity))?,
                Asset::Ring {
                    out,
                    cell,
                    inset,
                    thickness,
                    color,
                } => write(
                    out,
                    shapes::ring(s, *cell, *inset, *thickness, parse_color(color)?),
                )?,
                Asset::Title {
                    out,
                    font,
                    text,
                    width,
                    height,
                    font_size,
                    outline,
                    drop,
                    fill,
                    outline_color,
                } => {
                    let style = title::Style {
                        font_size: *font_size,
                        outline: *outline,
                        drop: *drop,
                        fill: parse_color(fill)?,
                        outline_color: parse_color(outline_color)?,
                    };
                    let size = (round_px(width * s), round_px(height * s));
                    write(out, title::render(Path::new(font), text, size, s, &style)?)?
                }
                Asset::Manual { .. } => {}
            }
        }
        if let (Some(board), Some(panel)) = (board_px, panel_px) {
            if board.1 != panel.1 {
                println!(
                    "  warning: the panel is {} px high and the board {}: they should match",
                    panel.1, board.1
                );
            }
        }
    }
    Ok(())
}

fn save(path: &Path, shown: &str, img: RgbaImage) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    img.save(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    println!("  {shown:<28} {}x{}", img.width(), img.height());
    Ok(())
}

/// Lists what each tier must contain; returns how many files are missing or wrong.
fn check_all(manifest: &Manifest, tiers: &[&Tier]) -> usize {
    let mut problems = 0;
    println!("\n== check");
    for tier in tiers {
        let dir = Path::new(&manifest.output.dir).join(&tier.name);
        for asset in &manifest.asset {
            let files: Vec<String> = match asset {
                Asset::Pieces { out, files, .. } => {
                    files.iter().map(|f| format!("{out}/{f}.png")).collect()
                }
                Asset::Board { out, .. }
                | Asset::Panel { out, .. }
                | Asset::Highlight { out, .. }
                | Asset::Dot { out, .. }
                | Asset::Ring { out, .. }
                | Asset::Title { out, .. }
                | Asset::Manual { out } => vec![out.clone()],
            };
            for file in files {
                let path = dir.join(&file);
                let problem = match asset {
                    Asset::Manual { .. } => check::background(&path, tier),
                    _ => (!path.exists()).then(|| "missing".to_string()),
                };
                if let Some(problem) = problem {
                    problems += 1;
                    println!("  {}/{file}: {problem}", tier.name);
                }
            }
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::round_even;

    // Pixel sizes that the code of the game will rely on, tier by tier.
    #[test]
    fn sizes_per_tier() {
        let logical = manifest::Size {
            width: 960,
            height: 640,
        };
        let tier = |w, h| Tier {
            name: String::new(),
            width: w,
            height: h,
            square: 64,
        };
        let expected = [
            (tier(960, 640), 96, 392, 392),
            (tier(1920, 1080), 162, 662, 662),
            (tier(2560, 1440), 216, 882, 882),
            (tier(3840, 2160), 324, 1324, 1324),
        ];
        for (t, cell, board, panel_height) in expected {
            let s = t.scale(logical);
            let board_px = 4 * round_even(96.0 * s) + 2 * round_px(4.0 * s);
            assert_eq!(round_even(96.0 * s), cell);
            assert_eq!(board_px, board);
            assert_eq!(round_even(392.0 * s), panel_height);
        }
    }
}
