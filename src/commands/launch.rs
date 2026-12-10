// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma open` / the Dock launcher: keep the clone in step with Claude.app, then open it.

use std::path::Path;

use anyhow::{anyhow, Result};

use crate::account::{store, Account, AccountName, Layout};
use crate::features::{desktop, icon};

pub fn run(layout: &Layout, name: &AccountName, cma_bin: &Path) -> Result<()> {
    let account = store::load(layout, name)?;
    super::guard::ensure_agent(layout, cma_bin);
    open(layout, &account)
}

/// Refresh the clone and start it on the account's own data folder.
pub fn open(layout: &Layout, account: &Account) -> Result<()> {
    let name = &account.name;
    refresh_clone(layout, account, false)?;
    desktop::spawn(&layout.clone_app(name), &layout.desktop_data_dir(name))
}

/// Clone Claude.app again when it changed (an update replaces the clone and drops its icon),
/// and draw the icon whenever the clone is new, or always when `force_icon`.
pub fn refresh_clone(layout: &Layout, account: &Account, force_icon: bool) -> Result<()> {
    let source = claude_app(layout)?;
    let clone = layout.clone_app(&account.name);
    let outcome = desktop::sync_clone(&source, &clone)?;
    if force_icon || outcome != desktop::SyncOutcome::UpToDate {
        let tinted = icon::render_tinted(&source, account.color)?;
        icon::apply(&clone, &tinted)?;
    }
    Ok(())
}

/// Give the launcher the account's icon too: it is what the Dock pin, Spotlight and
/// Launchpad show while the account is not running.
pub fn tint_launcher(layout: &Layout, account: &Account) -> Result<()> {
    let tinted = icon::render_tinted(&claude_app(layout)?, account.color)?;
    icon::apply(&layout.launcher(&account.name), &tinted)
}

fn claude_app(layout: &Layout) -> Result<std::path::PathBuf> {
    desktop::find_claude_app(layout).ok_or_else(|| {
        anyhow!(
            "Claude.app not found in /Applications or ~/Applications; install Claude Desktop first"
        )
    })
}
