// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma open` / the Dock launcher: keep the clone in step with Claude.app, then open it.

use anyhow::{anyhow, Result};

use crate::account::{store, Account, AccountName, Layout};
use crate::features::{desktop, icon};

pub fn run(layout: &Layout, name: &AccountName) -> Result<()> {
    let account = store::load(layout, name)?;
    refresh_clone(layout, &account, false)?;
    desktop::spawn(&layout.clone_app(name), &layout.desktop_data_dir(name))
}

/// Clone Claude.app again when it changed (an update replaces the clone and drops its icon),
/// and draw the icon whenever the clone is new, or always when `force_icon`.
pub fn refresh_clone(layout: &Layout, account: &Account, force_icon: bool) -> Result<()> {
    let source = desktop::find_claude_app(layout).ok_or_else(|| {
        anyhow!(
            "Claude.app not found in /Applications or ~/Applications; install Claude Desktop first"
        )
    })?;
    let clone = layout.clone_app(&account.name);
    let outcome = desktop::sync_clone(&source, &clone)?;
    if force_icon || outcome != desktop::SyncOutcome::UpToDate {
        let badged = icon::render_badged(&source, account.color)?;
        icon::apply(&clone, &badged)?;
    }
    Ok(())
}
