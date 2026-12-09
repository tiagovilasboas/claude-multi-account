// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! The per-account icon: Claude's own icon with a coloured badge, drawn from the
//! Claude.app on this Mac (no Anthropic artwork ships with this tool), set on the
//! clone as a Finder custom icon so the bundle's signed contents stay untouched.
//!
//! CONTRACT (owned by the icon slice; signatures are fixed, bodies are not).

use std::path::Path;

use anyhow::Result;
use image::RgbaImage;

use crate::account::Color;

/// Claude.app's icon at 1024x1024 with a badge of `color` in the lower-right corner.
pub fn render_badged(claude_app: &Path, color: Color) -> Result<RgbaImage> {
    let _ = (claude_app, color);
    todo!("icon slice")
}

/// Set `icon` as the Finder custom icon of the bundle at `bundle` (macOS only).
pub fn apply(bundle: &Path, icon: &RgbaImage) -> Result<()> {
    let _ = (bundle, icon);
    todo!("icon slice")
}
