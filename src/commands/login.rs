// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma login`: sign in to one account with every other Claude closed, then bring them back.

use std::io::{self, BufRead, Write};
use std::time::Duration;

use anyhow::{bail, Result};

use super::launch;
use crate::account::{store, AccountName, Layout};
use crate::features::desktop::{self, Other, Processes, Reopen};

/// How long the other apps get to quit after being asked.
const QUIT: Duration = Duration::from_secs(15);

pub fn run(layout: &Layout, name: &AccountName, yes: bool) -> Result<()> {
    let account = store::load(layout, name)?;
    let accounts = store::list(layout)?;
    let others = desktop::others(layout, name, &accounts, Processes::try_snapshot()?.mains());
    if others.is_empty() {
        launch::open(layout, &account)?;
        println!("No other Claude is open. Sign in to '{name}' in its window.");
        return Ok(());
    }

    // Quitting the app this shell runs in would end cma before it reopens anything.
    let ancestors = desktop::ancestors();
    if let Some(host) = others.iter().find(|o| ancestors.contains(&o.pid)) {
        bail!(
            "this shell runs inside {}, which cma login would quit; run it from Terminal",
            label(&host.reopen)
        );
    }

    println!("To sign in to '{name}', cma quits every other Claude and reopens it afterwards:");
    for other in &others {
        println!("  - {}", label(&other.reopen));
    }
    println!("Anything still running in them (a Code or Cowork session) stops.");
    if !yes && !ask("Quit them now? [y/N] ")?.eq_ignore_ascii_case("y") {
        bail!("nothing was closed");
    }
    if let Err(err) = quit_all(&others) {
        reopen(layout, &others);
        return Err(err);
    }

    let opened = launch::open(layout, &account);
    if opened.is_ok() {
        ask(&format!(
            "Sign in to '{name}' in its window, then press Enter here to reopen the others: "
        ))?;
    }
    reopen(layout, &others);
    opened
}

fn quit_all(others: &[Other]) -> Result<()> {
    for other in others {
        // One that is already gone is no failure; the wait below tells what is left.
        if let Err(err) = desktop::quit(other.pid) {
            eprintln!("cma: {err:#}");
        }
    }
    let pids: Vec<u32> = others.iter().map(|o| o.pid).collect();
    let all_gone = Processes::wait_for(QUIT, |now| {
        !now.mains().iter().any(|main| pids.contains(&main.pid))
    });
    if !all_gone {
        bail!("a Claude app did not quit; answer its dialog or quit it (Cmd-Q), then run again");
    }
    Ok(())
}

/// Brings back what was closed. One failure does not stop the rest.
fn reopen(layout: &Layout, others: &[Other]) {
    let mut done: Vec<&Reopen> = Vec::new();
    for other in others {
        if done.contains(&&other.reopen) {
            continue;
        }
        done.push(&other.reopen);
        let result = match &other.reopen {
            Reopen::Account(name) => {
                store::load(layout, name).and_then(|account| launch::open(layout, &account))
            }
            Reopen::App(bundle) => desktop::open_app(bundle),
            Reopen::ByHand(_) => {
                println!("Reopen it yourself: {}", label(&other.reopen));
                Ok(())
            }
        };
        if let Err(err) = result {
            eprintln!("cma: could not reopen {}: {err:#}", label(&other.reopen));
        }
    }
}

fn label(reopen: &Reopen) -> String {
    match reopen {
        Reopen::Account(name) => format!("the '{name}' account"),
        Reopen::App(bundle) => bundle.display().to_string(),
        Reopen::ByHand(bundle) => format!(
            "{} (started by another tool on its own data folder)",
            bundle.display()
        ),
    }
}

fn ask(prompt: &str) -> Result<String> {
    print!("{prompt}");
    io::stdout().flush()?;
    let mut reply = String::new();
    io::stdin().lock().read_line(&mut reply)?;
    Ok(reply.trim().to_owned())
}
