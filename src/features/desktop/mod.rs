// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Claude Desktop per account: an APFS clone of Claude.app (so the running window
//! shows the account's tinted icon in the Dock and Cmd-Tab), its own
//! `--user-data-dir`, a launcher app to pin in the Dock, and a guard that puts an
//! instance started without its data folder back on it.
//!
//! CONTRACT (owned by the desktop slice; signatures are fixed, bodies are not).

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::account::{Account, Layout};

mod agent;
mod bundle;
mod launch_lock;
mod launcher;
mod mains;
mod plan;
mod process;
mod throttle;

pub use launch_lock::LaunchLock;
pub use plan::{plan_open, OpenPlan};
pub use throttle::Throttle;

/// What `sync_clone` did. `Created` and `Updated` mean the icon must be applied again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyncOutcome {
    Created,
    Updated,
    UpToDate,
}

/// First installed Claude.app among `layout.claude_app_candidates()`.
pub fn find_claude_app(layout: &Layout) -> Option<PathBuf> {
    bundle::find_claude_app(layout)
}

/// Make `clone` an up-to-date APFS clone of `source` (copy-on-write, no extra disk).
pub fn sync_clone(source: &Path, clone: &Path) -> Result<SyncOutcome> {
    bundle::sync_clone(source, clone)
}

/// Write the launcher bundle that runs `<cma_bin> launch <name>`.
pub fn write_launcher(launcher: &Path, account: &Account, cma_bin: &Path) -> Result<()> {
    launcher::write_bundle(launcher, account, cma_bin)
}

/// Remove a launcher this tool wrote; refuse anything else.
pub fn remove_launcher(launcher: &Path) -> Result<()> {
    launcher::remove_bundle(launcher)
}

/// Start a new instance of `clone` on the account's folders.
pub fn launch(clone: &Path, folders: Folders) -> Result<()> {
    process::launch(clone, folders)
}

/// Bring the running `clone` to the front, still passing the account's folders.
pub fn activate(clone: &Path, folders: Folders) -> Result<()> {
    process::activate(clone, folders)
}

/// True when a Claude main process runs with this `--user-data-dir`.
pub fn is_running(data_dir: &Path) -> bool {
    process::is_running(data_dir)
}

pub use mains::{ancestors, open_app, others, quit, Other, Reopen};
pub use process::{Folders, Processes};

/// Ends the process `pid` at once.
pub fn kill(pid: u32) -> Result<()> {
    process::kill(pid)
}

/// Make `cma guard` a login item of this user and start it; a no-op when it already runs.
pub fn ensure_guard_agent(layout: &Layout, cma_bin: &Path) -> Result<()> {
    agent::ensure_running(
        &layout.launch_agent(agent::LABEL),
        cma_bin,
        &layout.guard_log(),
    )
}

pub fn guard_agent_is_loaded() -> bool {
    agent::is_loaded()
}

/// Stop the guard and remove its login item.
pub fn remove_guard_agent(layout: &Layout) -> Result<()> {
    agent::remove(&layout.launch_agent(agent::LABEL))
}
