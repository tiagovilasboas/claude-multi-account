// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma remove`: take an account off the Dock, and optionally delete its data.

use std::fs;
use std::io::{self, BufRead, Write};

use anyhow::{bail, Result};

use crate::account::{store, AccountName, Layout};
use crate::features::desktop;

pub fn run(layout: &Layout, name: &AccountName, delete_data: bool, yes: bool) -> Result<()> {
    store::load(layout, name)?;
    let clone = layout.clone_app(name);
    let data_dir = layout.desktop_data_dir(name);
    let processes = desktop::Processes::snapshot();
    if processes.is_running(&data_dir) || !processes.strays(&clone, &data_dir).is_empty() {
        bail!("Claude Desktop for '{name}' is open; quit it (Cmd-Q) and run remove again");
    }
    // Ask before anything is removed, so a "no" leaves the account whole.
    if delete_data && !yes && !confirm(name)? {
        bail!("not deleted");
    }
    desktop::remove_launcher(&layout.launcher(name))?;
    if clone.exists() {
        fs::remove_dir_all(&clone)?;
    }
    println!("Removed the launcher and app clone of '{name}'.");

    if !delete_data {
        println!(
            "Kept its sign-ins and chats in {}. Bring it back with: cma add {name}",
            layout.account_dir(name).display()
        );
        return Ok(());
    }
    store::delete(layout, name)?;
    if store::list(layout)?.is_empty() {
        desktop::remove_guard_agent(layout)?;
    }
    println!("Deleted {}", layout.account_dir(name).display());
    Ok(())
}

fn confirm(name: &AccountName) -> Result<bool> {
    print!(
        "Delete the sign-ins, chats and Claude Code config of '{name}'? Type the name to confirm: "
    );
    io::stdout().flush()?;
    let mut reply = String::new();
    io::stdin().lock().read_line(&mut reply)?;
    Ok(reply.trim() == name.as_str())
}
