// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma add`: create an account, or repair it when it already exists.

use std::path::Path;

use anyhow::Result;

use super::launch;
use crate::account::{store, Account, AccountName, Color, Layout};
use crate::features::{code, desktop};

pub fn run(
    layout: &Layout,
    name: &AccountName,
    color: Option<Color>,
    cma_bin: &Path,
) -> Result<()> {
    let existing = store::load(layout, name).ok();
    let account = Account {
        name: name.clone(),
        color: color
            .or(existing.as_ref().map(|a| a.color))
            .unwrap_or_else(|| Color::for_name(name.as_str())),
    };
    store::save(layout, &account)?;
    code::prepare(layout, name)?;
    launch::refresh_clone(layout, &account, true)?;
    desktop::write_launcher(&layout.launcher(name), &account, cma_bin)?;
    launch::tint_launcher(layout, &account)?;
    super::guard::ensure_agent(layout, cma_bin);

    let verb = if existing.is_some() {
        "Updated"
    } else {
        "Created"
    };
    println!("{verb} account '{name}' ({} icon)", account.color);
    println!("  Dock launcher  {}", layout.launcher(name).display());
    println!(
        "  Desktop data   {}",
        layout.desktop_data_dir(name).display()
    );
    println!(
        "  Code config    {}",
        layout.code_config_dir(name).display()
    );
    println!();
    println!("Next:");
    println!("  cma open {name}          sign in to Claude Desktop with this account (close other Claude windows first)");
    println!("  cma code {name}          sign in to Claude Code with this account (/login)");
    println!("  Drag the launcher to the Dock. Add aliases with: eval \"$(cma shell-init)\"");
    Ok(())
}
