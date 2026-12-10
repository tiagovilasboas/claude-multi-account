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
use std::time::{Duration, Instant};

use anyhow::Result;

use super::launch;
use crate::account::{store, Account, Layout};
use crate::features::desktop::{self, Processes, Throttle};

const INTERVAL: Duration = Duration::from_millis(500);

pub fn run(layout: &Layout, once: bool) -> Result<()> {
    // `--once` has no history: a fresh throttle allows every correction.
    let mut throttle = Throttle::default();
    loop {
        sweep(layout, &mut throttle);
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
fn sweep(layout: &Layout, throttle: &mut Throttle) {
    let Ok(accounts) = store::list(layout) else {
        return;
    };
    if accounts.is_empty() {
        return;
    }
    let processes = Processes::snapshot();
    for account in accounts {
        let name = &account.name;
        if processes
            .strays(&layout.clone_app(name), &layout.desktop_data_dir(name))
            .is_empty()
        {
            continue;
        }
        let now = Instant::now();
        if throttle.allows(name, now) {
            // Recorded only when something was ended: a stray that left by itself must
            // not make the guard look away from the account.
            if correct(layout, &account) {
                throttle.record(name, Instant::now());
            }
        } else if let Some(wait) = throttle.report_skip(name, now) {
            eprintln!(
                "guard: '{name}' is still running without its data folder; will retry in {}s",
                wait.as_secs().max(1)
            );
        }
    }
}

/// True when the account counts against the throttle: a stray was ended, or the attempt
/// failed (retrying twice a second would flood the log).
fn correct(layout: &Layout, account: &Account) -> bool {
    let name = &account.name;
    let corrected = match launch::correct(layout, account) {
        // Another `cma` is opening the account and ends the stray itself.
        Ok(None) => return false,
        Ok(Some(corrected)) => corrected,
        Err(err) => {
            eprintln!("guard: could not correct '{name}': {err:#}");
            return true;
        }
    };
    for pid in &corrected.ended {
        eprintln!("guard: '{name}' was opened without its data folder; ended pid {pid}");
    }
    match corrected.reopened {
        Ok(()) if corrected.ended.is_empty() => false,
        Ok(()) => {
            eprintln!("guard: '{name}' is open on its own data folder");
            true
        }
        Err(err) => {
            eprintln!("guard: could not reopen '{name}': {err:#}");
            true
        }
    }
}
