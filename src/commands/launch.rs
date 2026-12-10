// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma open` / the Dock launcher: keep the clone in step with Claude.app, then open it.

use std::path::Path;
use std::time::Duration;

use anyhow::{anyhow, bail, Result};

use crate::account::{store, Account, AccountName, Layout};
use crate::features::desktop::{self, OpenPlan, Processes};
use crate::features::{code, icon};

/// How long a launch waits, holding the lock, for the new instance to show up. Past it the
/// launch failed: letting go earlier would let a second click start a second instance.
const APPEAR: Duration = Duration::from_secs(20);
/// Longest wait for an ended stray to leave the process table.
const GONE: Duration = Duration::from_secs(2);
/// Longest wait for another `cma` that is opening the same account: a first launch clones
/// Claude.app and draws the icon, then waits up to `APPEAR`.
const LOCK_WAIT: Duration = Duration::from_secs(30);
const NO_WAIT: Duration = Duration::ZERO;

/// What a failed clone refresh does to opening the account.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refresh {
    /// The error is returned and the account is not opened.
    Required,
    /// The error is logged and the clone opens as it is, if there is one (the guard).
    BestEffort,
}

pub fn run(layout: &Layout, name: &AccountName) -> Result<()> {
    let account = store::load(layout, name)?;
    open(layout, &account)
}

/// Start the account on its own data folder, or bring it to the front when it is open.
/// An instance of its clone on another data folder (a stray) is ended first. One launch at
/// a time per account: the lock is held until the new instance shows up.
pub fn open(layout: &Layout, account: &Account) -> Result<()> {
    let name = &account.name;
    let Some(_lock) = desktop::LaunchLock::acquire_within(&layout.launch_lock(name), LOCK_WAIT)?
    else {
        bail!("another cma is still opening '{name}'; try again in a moment");
    };
    end_strays(layout, name)?;
    start(layout, account, Refresh::Required)
}

/// What the guard's [`correct`] did.
pub struct Corrected {
    /// Pids of the strays it ended. Empty: there was nothing left to correct.
    pub ended: Vec<u32>,
    pub reopened: Result<()>,
}

/// The guard's pass over one account: end its strays, then open it the right way. `None`
/// when another `cma` is opening the account right now: the guard is one loop over every
/// account and must not wait, and that launch ends the strays itself.
pub fn correct(layout: &Layout, account: &Account) -> Result<Option<Corrected>> {
    let name = &account.name;
    let Some(_lock) = desktop::LaunchLock::acquire_within(&layout.launch_lock(name), NO_WAIT)?
    else {
        return Ok(None);
    };
    let ended = end_strays(layout, name)?;
    // Nothing ended: the stray left by itself, and an account the user closed stays closed.
    let reopened = if ended.is_empty() {
        Ok(())
    } else {
        start(layout, account, Refresh::BestEffort)
    };
    Ok(Some(Corrected { ended, reopened }))
}

/// Ends every stray of the account and waits for them to leave the process table: while one
/// shows there, the clone counts as in use. Returns their pids. Call with the lock held.
fn end_strays(layout: &Layout, name: &AccountName) -> Result<Vec<u32>> {
    let clone = layout.clone_app(name);
    let data_dir = layout.desktop_data_dir(name);
    let strays = Processes::try_snapshot()?.strays(&clone, &data_dir);
    for pid in &strays {
        desktop::kill(*pid)?;
    }
    if !strays.is_empty() {
        Processes::wait_for(GONE, |p| p.strays(&clone, &data_dir).is_empty());
    }
    Ok(strays)
}

/// Activate or launch, from a fresh process list. Call with the lock held.
fn start(layout: &Layout, account: &Account, refresh: Refresh) -> Result<()> {
    let name = &account.name;
    let clone = layout.clone_app(name);
    let data_dir = layout.desktop_data_dir(name);
    let code_config = layout.code_config_dir(name);
    let folders = desktop::Folders {
        data: &data_dir,
        code_config: &code_config,
    };
    // The app's Code tab uses this folder: give it the shared setup `cma code` has.
    if let Err(err) = code::prepare(layout, name) {
        eprintln!("cma: could not prepare the Claude Code config of '{name}': {err:#}");
    }
    // Sessions the Code tab started while it still used `~/.claude`.
    match code::adopt_sessions(layout, name) {
        Ok(false) => {}
        Ok(true) => eprintln!("cma: copied the Claude Code sessions in ~/.claude to '{name}'"),
        Err(err) => eprintln!("cma: could not copy earlier Claude Code sessions: {err:#}"),
    }
    let has_icon = icon::has_custom_icon(&clone);
    match desktop::plan_open(&Processes::try_snapshot()?, &clone, &data_dir, has_icon) {
        OpenPlan::Activate { redraw_icon } => {
            if redraw_icon {
                // The window still comes to the front when the icon cannot be drawn.
                let drawn = claude_app(layout).and_then(|app| draw_icon(&app, account, &clone));
                if let Err(err) = drawn {
                    eprintln!("cma: could not redraw the icon of '{name}': {err:#}");
                }
            }
            desktop::activate(&clone, folders)
        }
        OpenPlan::Launch => {
            let refreshed = refresh_clone(layout, account, false);
            settle_refresh(refreshed, refresh, clone.is_dir(), name)?;
            desktop::launch(&clone, folders)?;
            if !Processes::wait_for(APPEAR, |p| p.is_running(&data_dir)) {
                bail!(
                    "Claude for '{name}' did not start within {} seconds",
                    APPEAR.as_secs()
                );
            }
            Ok(())
        }
    }
}

/// Whether [`repair`] could bring the app clone up to date.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Repaired {
    Clone,
    /// The account is open: only the icon was drawn; the clone waits for the next start.
    IconOnly,
}

/// `cma add` on an account: bring the clone in step with Claude.app and draw its icon. Under
/// the launch lock, and never replacing a clone that runs.
pub fn repair(layout: &Layout, account: &Account) -> Result<Repaired> {
    let name = &account.name;
    let clone = layout.clone_app(name);
    let Some(_lock) = desktop::LaunchLock::acquire_within(&layout.launch_lock(name), LOCK_WAIT)?
    else {
        bail!("another cma is still opening '{name}'; try again in a moment");
    };
    let processes = Processes::try_snapshot()?;
    if processes.runs_clone(&clone, &layout.desktop_data_dir(name)) {
        draw_icon(&claude_app(layout)?, account, &clone)?;
        return Ok(Repaired::IconOnly);
    }
    refresh_clone(layout, account, true)?;
    Ok(Repaired::Clone)
}

/// Clone Claude.app again when it changed (an update replaces the clone and drops its icon),
/// and draw the icon whenever the clone is new or lost it, or always when `force_icon`.
/// Never call it while the clone runs: a newer Claude.app replaces the bundle.
fn refresh_clone(layout: &Layout, account: &Account, force_icon: bool) -> Result<()> {
    let source = claude_app(layout)?;
    let clone = layout.clone_app(&account.name);
    let outcome = desktop::sync_clone(&source, &clone)?;
    if force_icon || outcome != desktop::SyncOutcome::UpToDate || !icon::has_custom_icon(&clone) {
        draw_icon(&source, account, &clone)?;
    }
    Ok(())
}

/// Give the launcher the account's icon too: it is what the Dock pin, Spotlight and
/// Launchpad show while the account is not running.
pub fn tint_launcher(layout: &Layout, account: &Account) -> Result<()> {
    draw_icon(
        &claude_app(layout)?,
        account,
        &layout.launcher(&account.name),
    )
}

fn draw_icon(claude_app: &Path, account: &Account, bundle: &Path) -> Result<()> {
    let tinted = icon::render_tinted(claude_app, account.color)?;
    icon::apply(bundle, &tinted)
}

/// With `BestEffort`, a failed refresh is logged and the existing clone still opens: the
/// guard has just ended the account's app and must not leave it closed.
fn settle_refresh(
    result: Result<()>,
    refresh: Refresh,
    clone_exists: bool,
    name: &AccountName,
) -> Result<()> {
    match result {
        Err(err) if refresh == Refresh::BestEffort && clone_exists => {
            eprintln!("cma: could not refresh the app of '{name}' ({err:#}); opening it as it is");
            Ok(())
        }
        other => other,
    }
}

fn claude_app(layout: &Layout) -> Result<std::path::PathBuf> {
    desktop::find_claude_app(layout).ok_or_else(|| {
        anyhow!(
            "Claude.app not found in /Applications or ~/Applications; install Claude Desktop first"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn failed() -> Result<()> {
        Err(anyhow!("Claude.app not found"))
    }

    #[test]
    fn guard_opens_the_existing_clone_when_refresh_fails() {
        let name: AccountName = "work".parse().unwrap();
        assert!(settle_refresh(failed(), Refresh::BestEffort, true, &name).is_ok());
    }

    #[test]
    fn a_failed_refresh_stops_the_launch_otherwise() {
        let name: AccountName = "work".parse().unwrap();
        assert!(settle_refresh(failed(), Refresh::BestEffort, false, &name).is_err());
        assert!(settle_refresh(failed(), Refresh::Required, true, &name).is_err());
        assert!(settle_refresh(Ok(()), Refresh::Required, false, &name).is_ok());
    }
}
