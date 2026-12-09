// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Claude.app's icon as macOS draws it. Since macOS 26 the app ships an Assets.car icon and
//! the system adds the glass rim, light and depth; the legacy .icns inside the bundle is flat.
//! Asking NSWorkspace for the icon gets the system rendering, so the tinted copy keeps that look.

use std::path::Path;

use anyhow::{anyhow, Result};
use image::RgbaImage;

#[cfg(target_os = "macos")]
pub fn rendered_icon(app: &Path, size: u32) -> Result<RgbaImage> {
    use objc2::AnyThread;
    use objc2_app_kit::{
        NSBitmapImageFileType, NSBitmapImageRep, NSCompositingOperation, NSDeviceRGBColorSpace,
        NSGraphicsContext, NSWorkspace,
    };
    use objc2_foundation::{NSDictionary, NSPoint, NSRect, NSSize, NSString};

    let icon =
        NSWorkspace::sharedWorkspace().iconForFile(&NSString::from_str(&app.to_string_lossy()));
    let side = size as isize;
    // SAFETY: a null plane pointer asks AppKit to allocate the buffer; the sizes describe an
    // 8-bit RGBA bitmap, and AppKit computes bytes-per-row and bits-per-pixel from the 0s.
    let rep = unsafe {
        NSBitmapImageRep::initWithBitmapDataPlanes_pixelsWide_pixelsHigh_bitsPerSample_samplesPerPixel_hasAlpha_isPlanar_colorSpaceName_bytesPerRow_bitsPerPixel(
            NSBitmapImageRep::alloc(),
            std::ptr::null_mut(),
            side,
            side,
            8,
            4,
            true,
            false,
            NSDeviceRGBColorSpace,
            0,
            0,
        )
    }
    .ok_or_else(|| anyhow!("could not allocate a bitmap for the icon"))?;
    let ctx = NSGraphicsContext::graphicsContextWithBitmapImageRep(&rep)
        .ok_or_else(|| anyhow!("could not draw into the icon bitmap"))?;
    let rect = NSRect::new(
        NSPoint::new(0.0, 0.0),
        NSSize::new(size as f64, size as f64),
    );
    NSGraphicsContext::saveGraphicsState_class();
    NSGraphicsContext::setCurrentContext(Some(&ctx));
    icon.drawInRect_fromRect_operation_fraction(
        rect,
        NSRect::ZERO,
        NSCompositingOperation::Copy,
        1.0,
    );
    NSGraphicsContext::restoreGraphicsState_class();

    // SAFETY: an empty properties dictionary is valid for PNG encoding.
    let png = unsafe {
        rep.representationUsingType_properties(NSBitmapImageFileType::PNG, &NSDictionary::new())
    }
    .ok_or_else(|| anyhow!("could not encode the icon"))?;
    let img = image::load_from_memory_with_format(&png.to_vec(), image::ImageFormat::Png)?;
    Ok(img.to_rgba8())
}

#[cfg(not(target_os = "macos"))]
pub fn rendered_icon(_app: &Path, _size: u32) -> Result<RgbaImage> {
    Err(anyhow!("the system icon is only available on macOS"))
}
