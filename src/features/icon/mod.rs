// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! The per-account icon: Claude's own icon recoloured in the account's shade, drawn from the
//! Claude.app on this Mac (no Anthropic artwork ships with this tool), set on the
//! clone as a Finder custom icon so the bundle's signed contents stay untouched.
//!
//! CONTRACT (owned by the icon slice; signatures are fixed, bodies are not).

mod apply;
mod render;
mod system;

use std::path::Path;

use anyhow::Result;
use image::RgbaImage;

use crate::account::Color;

/// Claude.app's icon at 1024x1024, recoloured: background in `color`, star in its contrasting mark.
pub fn render_tinted(claude_app: &Path, color: Color) -> Result<RgbaImage> {
    render::render_tinted(claude_app, color)
}

/// Set `icon` as the Finder custom icon of the bundle at `bundle` (macOS only).
pub fn apply(bundle: &Path, icon: &RgbaImage) -> Result<()> {
    apply::apply(bundle, icon)
}
