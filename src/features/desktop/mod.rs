// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Claude Desktop per account: an APFS clone of Claude.app (so the running window
//! shows the account's badged icon in the Dock and Cmd-Tab), its own
//! `--user-data-dir`, and a launcher app to pin in the Dock.
//!
//! CONTRACT (owned by the desktop slice; signatures are fixed, bodies are not).

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::account::{Account, Layout};

/// What `sync_clone` did. `Created` and `Updated` mean the icon must be applied again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncOutcome {
    Created,
    Updated,
    UpToDate,
}

/// First installed Claude.app among `layout.claude_app_candidates()`.
pub fn find_claude_app(layout: &Layout) -> Option<PathBuf> {
    let _ = layout;
    todo!("desktop slice")
}

/// Make `clone` an up-to-date APFS clone of `source` (copy-on-write, no extra disk).
pub fn sync_clone(source: &Path, clone: &Path) -> Result<SyncOutcome> {
    let _ = (source, clone);
    todo!("desktop slice")
}

/// Write the launcher bundle that runs `<cma_bin> launch <name>`.
pub fn write_launcher(launcher: &Path, account: &Account, cma_bin: &Path) -> Result<()> {
    let _ = (launcher, account, cma_bin);
    todo!("desktop slice")
}

/// Remove a launcher this tool wrote; refuse anything else.
pub fn remove_launcher(launcher: &Path) -> Result<()> {
    let _ = launcher;
    todo!("desktop slice")
}

/// Start a new instance of `clone` with `--user-data-dir=<data_dir>`.
pub fn spawn(clone: &Path, data_dir: &Path) -> Result<()> {
    let _ = (clone, data_dir);
    todo!("desktop slice")
}

/// True when a Claude main process runs with this `--user-data-dir`.
pub fn is_running(data_dir: &Path) -> bool {
    let _ = data_dir;
    todo!("desktop slice")
}
