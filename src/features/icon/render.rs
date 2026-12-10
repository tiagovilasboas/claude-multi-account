// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Load Claude.app's icon and recolour it in the account's shade.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::Command;

use anyhow::{anyhow, bail, Context, Result};
use image::{imageops, Rgba, RgbaImage};

use crate::account::Color;

/// Every size a Finder custom icon stores. macOS 26 draws the glass rim and the shadow anew
/// at each size, so each one is captured from the system instead of scaled down from 1024:
/// scaled down, the rim fades and the shadow vanishes, and the icon reads smaller in the Dock.
const SIZES: [u32; 7] = [16, 32, 64, 128, 256, 512, 1024];
/// Whiteness (the lowest RGB channel, 0-1) where a pixel starts to fade into the mark, and
/// the span over which it does. Claude's white star sits above it; the orange plate and its
/// glass rim, however light, keep a low blue channel and stay plate.
const MARK_FROM: f32 = 0.75;
const MARK_SPAN: f32 = 0.2;
/// The star stays within this share of the icon's half-width (measured: 0.58), and the plate
/// around it never gets whiter than `EDGE_FROM` (measured: 0.38). Inside that square a pixel
/// whiter than the plate is the star's soft edge, so it fades into the mark from there. Without
/// this the edge was drawn as lit plate, a light fringe around a dark star.
const STAR_REACH: f32 = 0.62;
const EDGE_FROM: f32 = 0.40;

pub fn render_tinted(claude_app: &Path, color: Color) -> Result<Vec<RgbaImage>> {
    // Prefer the icon as macOS draws it (glass rim, light, depth); fall back to the bundle's .icns.
    let system: Result<Vec<RgbaImage>> = SIZES
        .iter()
        .map(|&size| super::system::rendered_icon(claude_app, size))
        .collect();
    let mut sizes = match system {
        Ok(sizes) => sizes,
        Err(_) => {
            let largest = load_largest(&icon_path(claude_app)?)?;
            SIZES
                .iter()
                .map(|&s| imageops::resize(&largest, s, s, imageops::FilterType::Lanczos3))
                .collect()
        }
    };
    for img in &mut sizes {
        tint(img, color);
    }
    Ok(sizes)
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
///
/// Depth survives: each pixel keeps its offset from the plate's average brightness, so the
/// original's top-to-bottom light, rim and drop shadow carry over to the new shade.
/// Recolour the plate in the shade and the star in the mark colour, keeping macOS's light.
/// Light above the plate (the glass rim, the top highlight) is laid on as a screen of white,
/// and shade below it (the lower edge, the drop shadow) as a multiply, as the glass does.
/// Measured against Apple's own dark icons (Terminal), the rim then matches theirs.
pub fn tint(img: &mut RgbaImage, color: Color) {
    let shade = color.rgb().map(|c| c as f32 / 255.0);
    let mark = color.mark_rgb().map(|c| c as f32 / 255.0);
    let plate = plate_luma(img);
    let (half_w, half_h) = (img.width() as f32 / 2.0, img.height() as f32 / 2.0);
    for (x, y, px) in img.enumerate_pixels_mut() {
        if px[3] == 0 {
            continue;
        }
        let l = luma(px);
        let from_centre = ((x as f32 + 0.5 - half_w).abs() / half_w)
            .max((y as f32 + 0.5 - half_h).abs() / half_h);
        let from = if from_centre < STAR_REACH {
            EDGE_FROM
        } else {
            MARK_FROM
        };
        let t = ((whiteness(px) - from) / (MARK_FROM + MARK_SPAN - from)).clamp(0.0, 1.0);
        for i in 0..3 {
            let base = if l >= plate {
                let light = if plate < 1.0 {
                    (l - plate) / (1.0 - plate)
                } else {
                    0.0
                };
                shade[i] + (1.0 - shade[i]) * light
            } else {
                shade[i] * l / plate
            };
            let c = base + (mark[i] - base) * t;
            px[i] = (c.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
    }
}

fn luma(px: &Rgba<u8>) -> f32 {
    (0.2126 * px[0] as f32 + 0.7152 * px[1] as f32 + 0.0722 * px[2] as f32) / 255.0
}

fn whiteness(px: &Rgba<u8>) -> f32 {
    px[0].min(px[1]).min(px[2]) as f32 / 255.0
}

fn plate_luma(img: &RgbaImage) -> f32 {
    let (sum, n) = img
        .pixels()
        .filter(|p| p[3] == 255 && whiteness(p) < MARK_FROM)
        .map(luma)
        .fold((0.0, 0u32), |(s, n), l| (s + l, n + 1));
    if n == 0 {
        0.0
    } else {
        sum / n as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(px: [u8; 4], color: Color) -> Rgba<u8> {
        let mut img = RgbaImage::from_pixel(1, 1, Rgba(px));
        tint(&mut img, color);
        *img.get_pixel(0, 0)
    }

    #[test]
    fn plate_average_becomes_the_shade() {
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
    fn shading_is_kept_around_the_shade() {
        // A plate lit at the top and darker at the bottom, plus a translucent black shadow.
        let mut img = RgbaImage::from_pixel(3, 1, Rgba([0xE0, 0x80, 0x60, 255]));
        img.put_pixel(1, 0, Rgba([0xC0, 0x60, 0x40, 255]));
        img.put_pixel(2, 0, Rgba([0, 0, 0, 60]));
        tint(&mut img, Color::Yellow);
        let (top, bottom, shadow) = (
            img.get_pixel(0, 0),
            img.get_pixel(1, 0),
            img.get_pixel(2, 0),
        );
        assert!(top[0] > bottom[0], "light falls off as in the original");
        assert!(
            shadow[0] < Color::Yellow.rgb()[0],
            "drop shadow stays darker than the shade"
        );
        assert_eq!(shadow[3], 60);
    }

    /// The icon macOS shows for a bundle with our custom icon is, at Dock sizes, the icon
    /// macOS draws for the source app: same edge, same shadow. Runs on any Mac, CI included.
    #[cfg(target_os = "macos")]
    #[test]
    fn custom_icon_matches_the_system_icon_at_dock_sizes() {
        use super::super::{apply, system::rendered_icon};
        let app = Path::new("/System/Applications/Calculator.app");
        if !app.exists() {
            return;
        }
        let sizes: Vec<RgbaImage> = SIZES
            .iter()
            .map(|&size| rendered_icon(app, size).unwrap())
            .collect();
        let dir = tempfile::tempdir().unwrap();
        let bundle = dir.path().join("x.app");
        std::fs::create_dir_all(bundle.join("Contents")).unwrap();
        apply::apply(&bundle, &sizes).unwrap();

        // Colour is compared as drawn (times alpha): where alpha is near zero it is noise.
        let drawn = |img: &RgbaImage| -> Vec<u8> {
            img.pixels()
                .flat_map(|p| {
                    let a = p[3] as u16;
                    [0, 1, 2]
                        .map(|c| (p[c] as u16 * a / 255) as u8)
                        .into_iter()
                        .chain([p[3]])
                })
                .collect()
        };
        for size in [16, 32, 56, 128] {
            let ours = drawn(&rendered_icon(&bundle, size).unwrap());
            let system = drawn(&rendered_icon(app, size).unwrap());
            let worst = ours
                .iter()
                .zip(&system)
                .map(|(a, b)| a.abs_diff(*b))
                .max()
                .unwrap();
            assert!(
                worst <= 6,
                "{size}px differs from the system icon by {worst}"
            );
        }
    }

    #[test]
    fn glass_rim_stays_plate_and_lightens_like_apple() {
        // Claude's plate and its light-orange glass rim, as macOS 26 renders them.
        let mut img = RgbaImage::from_pixel(10, 1, Rgba([233, 104, 66, 255]));
        img.put_pixel(9, 0, Rgba([255, 181, 157, 255]));
        tint(&mut img, Color::Graphite);
        let (plate, rim) = (img.get_pixel(0, 0), img.get_pixel(9, 0));
        let rim_luma = luma(rim);
        assert!(
            rim_luma > luma(plate) + 0.2,
            "the rim stays lighter: {rim:?}"
        );
        // Apple's Terminal rim peaks at 0.61; the old tint pushed it to white (0.73+).
        assert!(
            rim_luma < 0.66,
            "the rim does not turn into the mark: {rim_luma}"
        );
    }

    #[test]
    fn star_edge_fades_into_a_dark_star_without_a_light_fringe() {
        // Plate, a half-covered star edge and the star, at the centre of a yellow icon.
        let mut img = RgbaImage::from_pixel(11, 1, Rgba([233, 104, 66, 255]));
        img.put_pixel(4, 0, Rgba([244, 180, 160, 255]));
        img.put_pixel(5, 0, Rgba([255, 255, 255, 255]));
        tint(&mut img, Color::Yellow);
        let (plate, edge, star) = (
            img.get_pixel(0, 0),
            img.get_pixel(4, 0),
            img.get_pixel(5, 0),
        );
        assert_eq!(star.0[..3], Color::Yellow.mark_rgb());
        assert!(
            luma(edge) < luma(plate),
            "the edge leans to the dark star, not to white: {edge:?} vs plate {plate:?}"
        );
        assert!(luma(edge) > luma(star));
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
        let sizes = render_tinted(app, Color::Slate).unwrap();
        let sides: Vec<u32> = sizes.iter().map(|img| img.width()).collect();
        assert_eq!(sides, SIZES);
        // The system draws each size itself: the plate edge of the 128px icon is solid,
        // where a 1024px icon scaled down leaves it half transparent.
        let small = &sizes[3];
        let edge = (0..small.width())
            .map(|x| small.get_pixel(x, 64)[3])
            .find(|&a| a > 128)
            .unwrap();
        assert_eq!(edge, 255);
    }
}
