// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Set a Finder custom icon on a bundle (Icon\r + FinderInfo; signed files stay untouched).

use std::path::Path;

use anyhow::Result;
use image::RgbaImage;

#[cfg(target_os = "macos")]
const ATTEMPTS: usize = 3;

#[cfg(target_os = "macos")]
pub fn apply(bundle: &Path, sizes: &[RgbaImage]) -> Result<()> {
    use anyhow::{anyhow, Context};
    use image::ImageEncoder;
    use objc2::AnyThread;
    use objc2_app_kit::{NSBitmapImageRep, NSImage, NSWorkspace, NSWorkspaceIconCreationOptions};
    use objc2_foundation::{NSData, NSSize, NSString};

    let largest = sizes.iter().map(RgbaImage::width).max().unwrap_or(0) as f64;
    let image = NSImage::initWithSize(NSImage::alloc(), NSSize::new(largest, largest));
    // One representation per size: macOS stores each as given instead of scaling the largest.
    for icon in sizes {
        let icon = small_size_fix(icon);
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(
                icon.as_raw(),
                icon.width(),
                icon.height(),
                image::ExtendedColorType::Rgba8,
            )
            .context("encode icon as PNG")?;
        let rep =
            NSBitmapImageRep::initWithData(NSBitmapImageRep::alloc(), &NSData::with_bytes(&png))
                .ok_or_else(|| anyhow!("macOS could not decode the icon image"))?;
        rep.setSize(NSSize::new(icon.width() as f64, icon.height() as f64));
        image.addRepresentation(&rep);
    }
    let path = NSString::from_str(&bundle.to_string_lossy());
    // setIcon opens Icon\r/..namedfork/rsrc with O_EXLOCK|O_NONBLOCK and no O_CLOEXEC, twice.
    // A child spawned by another thread in between inherits the locked descriptor, so the
    // second open fails with EWOULDBLOCK until that child exits. Only parallel tests spawn
    // concurrently (cma is single-threaded); setIcon is idempotent, so try again.
    let ok = (0..ATTEMPTS).any(|_| {
        NSWorkspace::sharedWorkspace().setIcon_forFile_options(
            Some(&image),
            &path,
            NSWorkspaceIconCreationOptions(0),
        )
    });
    if !ok {
        return Err(anyhow!(
            "could not set the custom icon on {}",
            bundle.display()
        ));
    }
    Ok(())
}

/// macOS stores the 16 and 32px sizes of a custom icon in its ARGB format and divides their
/// colour by alpha once too often, which turns the soft edge and the shadow white. Multiplying
/// the colour by alpha beforehand cancels that; larger sizes are stored as PNG, untouched.
#[cfg(target_os = "macos")]
fn small_size_fix(icon: &RgbaImage) -> std::borrow::Cow<'_, RgbaImage> {
    if icon.width() > 32 {
        return std::borrow::Cow::Borrowed(icon);
    }
    let mut fixed = icon.clone();
    for px in fixed.pixels_mut() {
        let alpha = px[3] as u16;
        for c in &mut px.0[..3] {
            *c = ((*c as u16 * alpha + 127) / 255) as u8;
        }
    }
    std::borrow::Cow::Owned(fixed)
}

#[cfg(not(target_os = "macos"))]
pub fn apply(_bundle: &Path, _sizes: &[RgbaImage]) -> Result<()> {
    anyhow::bail!("custom icons are only supported on macOS")
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    use image::Rgba;

    #[test]
    fn sets_a_custom_icon_on_a_bundle() {
        let dir = tempfile::tempdir().unwrap();
        let bundle = dir.path().join("x.app");
        std::fs::create_dir_all(bundle.join("Contents")).unwrap();
        let icon = RgbaImage::from_pixel(64, 64, Rgba([200, 30, 30, 255]));
        apply(&bundle, &[icon]).unwrap();
        assert!(bundle.join("Icon\r").exists());
    }
}
