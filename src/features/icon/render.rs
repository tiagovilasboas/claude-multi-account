// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Load Claude.app's icon and draw the account badge on it.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, bail, Context, Result};
use image::{imageops, Rgba, RgbaImage};

use crate::account::Color;

const SIZE: u32 = 1024;
const CENTRE: f32 = 776.0;
const OUTER: f32 = 210.0;
const INNER: f32 = 188.0;

pub fn render_badged(claude_app: &Path, color: Color) -> Result<RgbaImage> {
    let icns_path = icon_path(claude_app)?;
    let base = load_largest(&icns_path)?;
    let mut img = if base.dimensions() == (SIZE, SIZE) {
        base
    } else {
        imageops::resize(&base, SIZE, SIZE, imageops::FilterType::Lanczos3)
    };
    draw_badge(&mut img, color);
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

/// Draw a contrasting ring and a filled `color` disc in the lower-right, anti-aliased.
pub fn draw_badge(img: &mut RgbaImage, color: Color) {
    let [r, g, b] = color.rgb();
    let (w, h) = img.dimensions();
    let scale = w.min(h) as f32 / SIZE as f32;
    let (cx, cy) = (CENTRE * scale, CENTRE * scale);
    let (outer, inner) = (OUTER * scale, INNER * scale);
    let x0 = (cx - outer - 2.0).max(0.0) as u32;
    let y0 = (cy - outer - 2.0).max(0.0) as u32;
    let x1 = ((cx + outer + 2.0) as u32).min(w);
    let y1 = ((cy + outer + 2.0) as u32).min(h);
    for y in y0..y1 {
        for x in x0..x1 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            let outer_cov = (outer + 0.5 - d).clamp(0.0, 1.0);
            if outer_cov <= 0.0 {
                continue;
            }
            let inner_cov = (inner + 0.5 - d).clamp(0.0, 1.0);
            let px = img.get_pixel_mut(x, y);
            blend(px, color.ring_rgb(), outer_cov);
            blend(px, [r, g, b], inner_cov);
        }
    }
}

/// Source-over blend of an opaque `rgb` at `cov` coverage.
fn blend(px: &mut Rgba<u8>, rgb: [u8; 3], cov: f32) {
    if cov <= 0.0 {
        return;
    }
    let dst_a = px[3] as f32 / 255.0;
    let out_a = cov + dst_a * (1.0 - cov);
    for i in 0..3 {
        let c = rgb[i] as f32 * cov + px[i] as f32 * dst_a * (1.0 - cov);
        px[i] = (c / out_a).round().clamp(0.0, 255.0) as u8;
    }
    px[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank() -> RgbaImage {
        RgbaImage::from_pixel(SIZE, SIZE, Rgba([10, 20, 30, 255]))
    }

    #[test]
    fn badge_centre_has_the_colour_and_corner_is_untouched() {
        let mut img = blank();
        draw_badge(&mut img, Color::Steel);
        let [r, g, b] = Color::Steel.rgb();
        assert_eq!(*img.get_pixel(776, 776), Rgba([r, g, b, 255]));
        assert_eq!(*img.get_pixel(0, 0), Rgba([10, 20, 30, 255]));
    }

    #[test]
    fn ring_is_white_on_a_dark_shade() {
        let mut img = blank();
        draw_badge(&mut img, Color::Graphite);
        // radius 199 from the centre: between inner 188 and outer 210
        assert_eq!(*img.get_pixel(776 + 199, 776), Rgba([255, 255, 255, 255]));
    }

    #[test]
    fn renders_real_claude_app_when_present() {
        let app = Path::new("/Applications/Claude.app");
        if !app.exists() {
            return;
        }
        let img = render_badged(app, Color::Slate).unwrap();
        assert_eq!(img.dimensions(), (SIZE, SIZE));
    }
}
