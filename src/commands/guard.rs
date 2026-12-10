// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma guard`: keeps every account's app on its own data folder.
//!
//! Claude's updater relaunches an account's app without `--user-data-dir`, and so does
//! opening the app clone directly. Such an instance runs on the default profile, the one
//! Claude.app itself uses, so two windows end up on one account. The guard ends that
//! instance and opens the account the right way.

use std::path::Path;
use std::thread;
use std::time::Duration;

use anyhow::Result;

use super::launch;
use crate::account::{store, Account, Layout};
use crate::features::desktop::{self, Processes};

const INTERVAL: Duration = Duration::from_millis(500);
/// Time for an ended instance to leave the process table before the account is opened again.
const SETTLE: Duration = Duration::from_millis(500);

pub fn run(layout: &Layout, once: bool) -> Result<()> {
    loop {
        sweep(layout);
        if once {
            return Ok(());
        }
        thread::sleep(INTERVAL);
    }
}

/// Install the guard as a login item. A failure is a warning: the account still opens.
/// A no-op without accounts.
pub fn ensure_agent(layout: &Layout, cma_bin: &Path) {
    if !store::list(layout).is_ok_and(|accounts| !accounts.is_empty()) {
        return;
    }
    if let Err(err) = desktop::ensure_guard_agent(layout, cma_bin) {
        eprintln!("cma: warning: the guard is not running ({err:#}).");
        eprintln!("cma: without it, a Claude update can reopen an account on the default profile.");
    }
}

/// One pass over every account. Errors are logged, never returned: the guard keeps running.
fn sweep(layout: &Layout) {
    let Ok(accounts) = store::list(layout) else {
        return;
    };
    if accounts.is_empty() {
        return;
    }
    let processes = Processes::snapshot();
    for account in accounts {
        correct(layout, &account, &processes);
    }
}

fn correct(layout: &Layout, account: &Account, processes: &Processes) {
    let name = &account.name;
    let data_dir = layout.desktop_data_dir(name);
    let strays = processes.strays(&layout.clone_app(name), &data_dir);
    if strays.is_empty() {
        return;
    }
    for pid in &strays {
        match desktop::kill(*pid) {
            Ok(()) => {
                eprintln!("guard: '{name}' was opened without its data folder; ended pid {pid}")
            }
            Err(err) => eprintln!("guard: could not end pid {pid} of '{name}': {err:#}"),
        }
    }
    // Look again once the stray is gone: `cma open` may have started the account meanwhile,
    // and `launch::open` only brings an open account to the front.
    thread::sleep(SETTLE);
    match launch::open(layout, account) {
        Ok(()) => eprintln!("guard: reopened '{name}' on its own data folder"),
        Err(err) => eprintln!("guard: could not reopen '{name}': {err:#}"),
    }
}
