// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Load Claude.app's icon and recolour it in the account's shade.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, bail, Context, Result};
use image::{imageops, RgbaImage};

use crate::account::Color;

const SIZE: u32 = 1024;
/// Luminance (0-1) below which a pixel is background (the shade) and above which it
/// fades into the mark: Claude's orange sits well below, its white star well above.
const MARK_FROM: f32 = 0.55;
const MARK_SPAN: f32 = 0.4;

pub fn render_tinted(claude_app: &Path, color: Color) -> Result<RgbaImage> {
    let icns_path = icon_path(claude_app)?;
    let base = load_largest(&icns_path)?;
    let mut img = if base.dimensions() == (SIZE, SIZE) {
        base
    } else {
        imageops::resize(&base, SIZE, SIZE, imageops::FilterType::Lanczos3)
    };
    tint(&mut img, color);
    Ok(img)
}

fn icon_path(claude_app: &Path) -> Result<std::path::PathBuf> {
    let plist = claude_app.join("Contents/Info.plist");
    let out = Command::new("/usr/bin/plutil")
        .args(["-extract", "CFBundleIconFile", "raw", "-o", "-"])
        .arg(&plist)
        .output()
        .context("run plutil")?;
    if !out.status.success() {
        bail!("no CFBundleIconFile in {}", plist.display());
    }
    let mut name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if name.is_empty() {
        bail!("empty CFBundleIconFile in {}", plist.display());
    }
    if Path::new(&name).extension().is_none() {
        name.push_str(".icns");
    }
    Ok(claude_app.join("Contents/Resources").join(name))
}

/// Largest decodable image in the icns file, as RGBA.
fn load_largest(path: &Path) -> Result<RgbaImage> {
    let file = File::open(path).with_context(|| format!("open {}", path.display()))?;
    let family = icns::IconFamily::read(BufReader::new(file))
        .with_context(|| format!("parse {}", path.display()))?;
    let mut types = family.available_icons();
    types.sort_by_key(|t| std::cmp::Reverse(t.pixel_width() * t.pixel_height()));
    for t in types {
        let Ok(icon) = family.get_icon_with_type(t) else {
            continue;
        };
        let rgba = icon.convert_to(icns::PixelFormat::RGBA);
        if let Some(img) = RgbaImage::from_raw(rgba.width(), rgba.height(), rgba.data().to_vec()) {
            return Ok(img);
        }
    }
    Err(anyhow!("no readable image in {}", path.display()))
}

/// Recolour every pixel: dark areas take the shade, bright areas (the star) take
/// `color.mark_rgb()`, with a smooth ramp between so edges stay anti-aliased. Alpha is kept.
pub fn tint(img: &mut RgbaImage, color: Color) {
    let shade = color.rgb();
    let mark = color.mark_rgb();
    for px in img.pixels_mut() {
        if px[3] == 0 {
            continue;
        }
        let luma = (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32) / 255.0;
        let t = ((luma - MARK_FROM) / MARK_SPAN).clamp(0.0, 1.0);
        for i in 0..3 {
            let c = shade[i] as f32 + (mark[i] as f32 - shade[i] as f32) * t;
            px[i] = c.round() as u8;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn one(px: [u8; 4], color: Color) -> Rgba<u8> {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba(px));
        tint(&mut img, color);
        *img.get_pixel(0, 0)
    }

    #[test]
    fn claude_orange_becomes_the_shade() {
        let [r, g, b] = Color::Graphite.rgb();
        assert_eq!(
            one([0xD9, 0x77, 0x57, 255], Color::Graphite),
            Rgba([r, g, b, 255])
        );
    }

    #[test]
    fn white_star_becomes_the_mark() {
        assert_eq!(
            one([255, 255, 255, 255], Color::Graphite),
            Rgba([255, 255, 255, 255])
        );
        let [r, g, b] = Color::White.mark_rgb();
        assert_eq!(
            one([255, 255, 255, 255], Color::White),
            Rgba([r, g, b, 255])
        );
    }

    #[test]
    fn transparency_is_kept() {
        assert_eq!(one([1, 2, 3, 0], Color::Slate), Rgba([1, 2, 3, 0]));
        assert_eq!(one([255, 255, 255, 128], Color::Slate)[3], 128);
    }

    #[test]
    fn renders_real_claude_app_when_present() {
        let app = Path::new("/Applications/Claude.app");
        if !app.exists() {
            return;
        }
        let img = render_tinted(app, Color::Slate).unwrap();
        assert_eq!(img.dimensions(), (SIZE, SIZE));
    }
}
