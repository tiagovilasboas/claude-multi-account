// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Claude Code per account: its own `CLAUDE_CONFIG_DIR` (so its own sign-in),
//! with skills, agents, commands and CLAUDE.md linked from the shared `~/.claude`.
//!
//! MCP servers: `~/.claude.json` (MCP servers, onboarding state) lives next to
//! the config dir in default mode but inside `CLAUDE_CONFIG_DIR` when that is
//! set. It carries account state, so it is never copied or linked. Add MCP
//! servers per account, or through the shared `settings.json`.

mod adopt;

pub use adopt::adopt_sessions;

use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;
use std::process::Command;

use anyhow::{Context, Result};

use crate::account::{Account, AccountName, Layout};

/// Items linked from the shared `~/.claude` into every account's config dir.
///
/// Each one is the user's setup, not an identity: instructions (`CLAUDE.md`),
/// preferences and permissions (`settings.json`), and the extension points
/// (`skills`, `agents`, `commands`, `plugins`, `hooks`, `output-styles`).
/// Credentials are deliberately absent: `.credentials.json`, history,
/// projects, sessions, todos and statsig hold account or conversation state,
/// and sharing them would merge the accounts this tool exists to separate.
const SHARED_ITEMS: [&str; 8] = [
    "CLAUDE.md",
    "settings.json",
    "skills",
    "agents",
    "commands",
    "plugins",
    "hooks",
    "output-styles",
];

/// Create the account's config dir and link the shared setup into it. Idempotent.
pub fn prepare(layout: &Layout, name: &AccountName) -> Result<()> {
    let dir = layout.code_config_dir(name);
    fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let shared = layout.shared_claude_dir();
    for item in SHARED_ITEMS {
        let source = shared.join(item);
        let target = dir.join(item);
        if fs::symlink_metadata(&source).is_err() || fs::symlink_metadata(&target).is_ok() {
            // Missing source, or the target is already a link or the user's own file.
            continue;
        }
        symlink(&source, &target)
            .with_context(|| format!("linking {} -> {}", target.display(), source.display()))?;
    }
    Ok(())
}

/// `claude <args>` with `CLAUDE_CONFIG_DIR` set to the account's config dir.
pub fn command(layout: &Layout, name: &AccountName, args: &[OsString]) -> Command {
    let mut cmd = Command::new("claude");
    cmd.args(args)
        .env("CLAUDE_CONFIG_DIR", layout.code_config_dir(name));
    cmd
}

/// Shell lines defining `claude-<name>` for every account, for `eval "$(cma shell-init)"`.
pub fn shell_init(accounts: &[Account], cma_bin: &Path) -> String {
    let bin = cma_bin.to_string_lossy().replace('\'', r"'\''");
    let mut out = String::from("# claude-multi-account: eval \"$(cma shell-init)\"\n");
    for account in accounts {
        let name = account.name.as_str();
        out.push_str(&format!("alias claude-{name}='{bin} code {name} --'\n"));
    }
    out
}

#[cfg(test)]
mod tests;
