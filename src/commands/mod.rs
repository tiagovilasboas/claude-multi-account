// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! The command line: parses arguments and routes each command to its own file.

mod add;
mod code;
mod guard;
mod launch;
mod list;
mod login;
mod remove;

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};

use crate::account::{store, AccountName, Color, Layout};

#[derive(Parser)]
#[command(
    name = "cma",
    version,
    about = "Run several Claude accounts side by side on macOS: Claude Desktop and Claude Code, one Dock icon per account.",
    after_help = "Unofficial; not affiliated with Anthropic. Use it only with accounts you are entitled to use."
)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Create an account (or repair its launcher): Desktop app with its own icon, plus a Claude Code config
    Add {
        name: AccountName,
        /// Icon colour: blue, cyan, green, yellow, graphite, slate, white
        #[arg(long)]
        color: Option<Color>,
    },
    /// Show every account and whether its Desktop window is open
    #[command(alias = "ls")]
    List,
    /// Open the account's Claude Desktop window
    Open { name: AccountName },
    /// Run Claude Code signed in to this account: cma code work -- [claude args]
    Code {
        name: AccountName,
        #[arg(last = true)]
        args: Vec<OsString>,
    },
    /// Print shell aliases (claude-<name>) for every account: eval "$(cma shell-init)"
    ShellInit,
    /// Remove the account's launcher and app clone; keep its sign-ins unless --delete-data
    #[command(alias = "rm")]
    Remove {
        name: AccountName,
        /// Also delete the account's sign-ins, chats and Claude Code config
        #[arg(long)]
        delete_data: bool,
        /// Do not ask before deleting data
        #[arg(long, short)]
        yes: bool,
    },
    /// Sign in to an account with every other Claude closed, then reopen them
    Login {
        name: AccountName,
        /// Do not ask before quitting the other Claude apps
        #[arg(long, short)]
        yes: bool,
    },
    /// Used by the Dock launcher: refresh the clone if Claude updated, then open it
    #[command(hide = true)]
    Launch { name: AccountName },
    /// Run by the login item: put an account opened without its data folder back on it
    #[command(hide = true)]
    Guard {
        /// Check once and exit
        #[arg(long)]
        once: bool,
    },
}

pub fn run(cli: Cli) -> Result<()> {
    let layout = Layout::for_current_user()?;
    store::keep_private(&layout);
    // The guard is a login item that every command keeps installed while an account exists,
    // so an upgrade needs no extra step. `add` does it after creating the account.
    // A build run from a source tree must not become the login item.
    let cma_bin = self_path()?;
    let installs_guard = !is_dev_build(&cma_bin);
    let is_add = matches!(cli.command, Command::Add { .. });
    if installs_guard && !is_add && !matches!(cli.command, Command::Guard { .. }) {
        guard::ensure_agent(&layout, &cma_bin);
    }
    dispatch(&layout, cli.command)?;
    if installs_guard && is_add {
        guard::ensure_agent(&layout, &cma_bin);
    }
    Ok(())
}

fn dispatch(layout: &Layout, command: Command) -> Result<()> {
    match command {
        Command::Add { name, color } => add::run(layout, &name, color, &self_path()?),
        Command::List => list::run(layout),
        Command::Open { name } | Command::Launch { name } => launch::run(layout, &name),
        Command::Login { name, yes } => login::run(layout, &name, yes),
        Command::Guard { once } => guard::run(layout, once),
        Command::Code { name, args } => code::run(layout, &name, &args),
        Command::ShellInit => code::shell_init(layout, &self_path()?),
        Command::Remove {
            name,
            delete_data,
            yes,
        } => remove::run(layout, &name, delete_data, yes),
    }
}

/// Absolute path of this binary, written into launchers and shell aliases.
fn self_path() -> Result<PathBuf> {
    let exe = std::env::current_exe().context("finding the cma binary")?;
    let real = exe.canonicalize().unwrap_or(exe);
    Ok(stable_path(&real).filter(|p| p.exists()).unwrap_or(real))
}

/// Cargo puts builds in `target/debug` or `target/release`.
fn is_dev_build(bin: &Path) -> bool {
    let mut dirs = bin.components().rev().skip(1).map(|c| c.as_os_str());
    matches!(dirs.next(), Some(profile) if profile == "debug" || profile == "release")
        && dirs.any(|dir| dir == "target")
}

/// A Homebrew install lives in `<prefix>/Cellar/<formula>/<version>/bin/cma`, a path that
/// changes on every `brew upgrade`; `<prefix>/bin/cma` is the link that keeps working.
fn stable_path(real: &Path) -> Option<PathBuf> {
    let parts: Vec<_> = real.components().collect();
    let cellar = parts.iter().rposition(|c| c.as_os_str() == "Cellar")?;
    let prefix: PathBuf = parts[..cellar].iter().collect();
    Some(prefix.join("bin").join(real.file_name()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_in_a_source_tree_is_not_an_install() {
        assert!(is_dev_build(Path::new("/src/cma/target/release/cma")));
        assert!(is_dev_build(Path::new(
            "/src/cma/target/aarch64-apple-darwin/debug/cma"
        )));
        assert!(!is_dev_build(Path::new("/opt/homebrew/bin/cma")));
        assert!(!is_dev_build(Path::new("/Users/me/.cargo/bin/cma")));
        assert!(!is_dev_build(Path::new("/Users/release/bin/cma")));
    }

    #[test]
    fn homebrew_cellar_path_maps_to_the_prefix_bin_link() {
        let real = Path::new("/opt/homebrew/Cellar/claude-multi-account/0.1.0/bin/cma");
        assert_eq!(
            stable_path(real),
            Some(PathBuf::from("/opt/homebrew/bin/cma"))
        );
    }

    #[test]
    fn other_installs_keep_their_path() {
        assert_eq!(stable_path(Path::new("/Users/x/.cargo/bin/cma")), None);
    }
}
