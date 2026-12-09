// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Claude Code per account: its own `CLAUDE_CONFIG_DIR` (so its own sign-in),
//! with skills, agents, commands and CLAUDE.md linked from the shared `~/.claude`.
//!
//! CONTRACT (owned by the code slice; signatures are fixed, bodies are not).

use std::ffi::OsString;
use std::path::Path;
use std::process::Command;

use anyhow::Result;

use crate::account::{Account, AccountName, Layout};

/// Create the account's config dir and link the shared setup into it. Idempotent.
pub fn prepare(layout: &Layout, name: &AccountName) -> Result<()> {
    let _ = (layout, name);
    todo!("code slice")
}

/// `claude <args>` with `CLAUDE_CONFIG_DIR` set to the account's config dir.
pub fn command(layout: &Layout, name: &AccountName, args: &[OsString]) -> Command {
    let _ = (layout, name, args);
    todo!("code slice")
}

/// Shell lines defining `claude-<name>` for every account, for `eval "$(cma shell-init)"`.
pub fn shell_init(accounts: &[Account], cma_bin: &Path) -> String {
    let _ = (accounts, cma_bin);
    todo!("code slice")
}
