// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma list`: every account and whether its Desktop window is open.

use anyhow::Result;

use crate::account::{store, Layout};
use crate::features::desktop;

pub fn run(layout: &Layout) -> Result<()> {
    let accounts = store::list(layout)?;
    if accounts.is_empty() {
        println!("No accounts yet. Create one: cma add work --color graphite");
        return Ok(());
    }
    println!(
        "{:<20} {:<8} {:<8} LAUNCHER",
        "ACCOUNT", "COLOUR", "DESKTOP"
    );
    for a in accounts {
        let state = if desktop::is_running(&layout.desktop_data_dir(&a.name)) {
            "open"
        } else {
            "-"
        };
        let launcher = layout.launcher(&a.name);
        let shown = if launcher.exists() {
            launcher.display().to_string()
        } else {
            "(missing: cma add again)".into()
        };
        println!(
            "{:<20} {:<8} {:<8} {}",
            a.name,
            a.color.to_string(),
            state,
            shown
        );
    }
    if !desktop::guard_agent_is_loaded() {
        println!();
        println!(
            "Guard: NOT running. A Claude update can reopen an account on the default profile."
        );
        println!("Start it with: cma add <name>");
    }
    Ok(())
}
