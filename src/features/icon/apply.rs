// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Set a Finder custom icon on a bundle (Icon\r + FinderInfo; signed files stay untouched).

use std::path::Path;

use anyhow::Result;
use image::RgbaImage;

#[cfg(target_os = "macos")]
const ATTEMPTS: usize = 3;

#[cfg(target_os = "macos")]
pub fn apply(bundle: &Path, icon: &RgbaImage) -> Result<()> {
    use anyhow::{anyhow, Context};
    use image::ImageEncoder;
    use objc2::AnyThread;
    use objc2_app_kit::{NSImage, NSWorkspace, NSWorkspaceIconCreationOptions};
    use objc2_foundation::{NSData, NSString};

    let mut png = Vec::new();
    image::codecs::png::PngEncoder::new(&mut png)
        .write_image(
            icon.as_raw(),
            icon.width(),
            icon.height(),
            image::ExtendedColorType::Rgba8,
        )
        .context("encode icon as PNG")?;

    let data = NSData::with_bytes(&png);
    let image = NSImage::initWithData(NSImage::alloc(), &data)
        .ok_or_else(|| anyhow!("macOS could not decode the icon image"))?;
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

#[cfg(not(target_os = "macos"))]
pub fn apply(_bundle: &Path, _icon: &RgbaImage) -> Result<()> {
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
        apply(&bundle, &icon).unwrap();
        assert!(bundle.join("Icon\r").exists());
    }
}
