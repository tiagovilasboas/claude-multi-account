// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Every running Claude Desktop, whoever started it. `cma login` closes the ones that are
//! not the account signing in: the sign-in comes back through a `claude://` link, and macOS
//! may hand that link to any open copy of Claude.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{ensure, Context, Result};

use super::process::{has_exact_arg, user_data_dir_arg, KILL, OPEN, PS};
use crate::account::{Account, AccountName, Layout};

/// Main binary inside an app bundle.
const MAIN: &str = "/Contents/MacOS/Claude";
const DATA_DIR_FLAG: &str = "--user-data-dir=";

/// The main process of one running Claude Desktop.
#[derive(Debug)]
pub struct MainProcess {
    pub pid: u32,
    /// The `.app` it runs from.
    pub bundle: PathBuf,
    args: String,
}

impl MainProcess {
    /// Reads a `pid command` line of `ps`; `None` for anything but a Claude main process.
    pub(super) fn parse(line: &str) -> Option<Self> {
        let (pid, command) = line.trim_start().split_once(' ')?;
        let command = command.trim_start();
        let at = command.find(MAIN)?;
        let (bundle, args) = (&command[..at], &command[at + MAIN.len()..]);
        let is_bundle = bundle.starts_with('/') && bundle.ends_with(".app");
        // `Claude Helper (GPU)` and the like start with the same words; children carry `--type=`.
        let is_main = (args.is_empty() || args.starts_with(' '))
            && !args.trim_start().starts_with("Helper")
            && !args.contains("--type=");
        (is_bundle && is_main).then(|| {
            Some(Self {
                pid: pid.parse().ok()?,
                bundle: bundle.into(),
                args: args.to_owned(),
            })
        })?
    }

    fn runs_on(&self, data_dir: &Path) -> bool {
        has_exact_arg(&self.args, &user_data_dir_arg(data_dir))
    }

    fn names_a_data_dir(&self) -> bool {
        self.args.contains(DATA_DIR_FLAG)
    }
}

/// How a closed Claude comes back.
#[derive(Debug, PartialEq, Eq)]
pub enum Reopen {
    /// One of the accounts: through its own launch path.
    Account(AccountName),
    /// A Claude on the default profile, such as the user's own Claude.app.
    App(PathBuf),
    /// A Claude another tool started on a data folder `cma` does not know.
    ByHand(PathBuf),
}

/// A running Claude that is not the account signing in.
#[derive(Debug)]
pub struct Other {
    pub pid: u32,
    pub reopen: Reopen,
}

/// The running Claude apps other than `target`'s. `target`'s own app is left out, also when
/// it runs on the wrong data folder: the launch that follows deals with that.
pub fn others(
    layout: &Layout,
    target: &AccountName,
    accounts: &[Account],
    mains: Vec<MainProcess>,
) -> Vec<Other> {
    let known: Vec<Known> = accounts.iter().map(|a| Known::of(layout, a)).collect();
    mains
        .into_iter()
        .filter_map(|main| {
            let reopen = classify(&main, &known);
            let is_target = matches!(&reopen, Reopen::Account(name) if name == target);
            (!is_target).then_some(Other {
                pid: main.pid,
                reopen,
            })
        })
        .collect()
}

struct Known {
    name: AccountName,
    clone: PathBuf,
    data_dir: PathBuf,
}

impl Known {
    fn of(layout: &Layout, account: &Account) -> Self {
        let clone = layout.clone_app(&account.name);
        Self {
            name: account.name.clone(),
            // `ps` shows the real path, so a clone reached through a symlink must be resolved.
            clone: clone.canonicalize().unwrap_or(clone),
            data_dir: layout.desktop_data_dir(&account.name),
        }
    }
}

fn classify(main: &MainProcess, known: &[Known]) -> Reopen {
    let account = known
        .iter()
        .find(|k| main.runs_on(&k.data_dir) || main.bundle == k.clone);
    match account {
        Some(k) => Reopen::Account(k.name.clone()),
        None if main.names_a_data_dir() => Reopen::ByHand(main.bundle.clone()),
        None => Reopen::App(main.bundle.clone()),
    }
}

/// The processes this one descends from, nearest first. A shell inside a Claude app (its
/// terminal pane, a Code session) has that app among them, and dies with it.
pub fn ancestors() -> Vec<u32> {
    let mut chain = Vec::new();
    let mut pid = std::os::unix::process::parent_id();
    while pid > 1 && !chain.contains(&pid) {
        chain.push(pid);
        pid = parent_of(pid).unwrap_or(0);
    }
    chain
}

fn parent_of(pid: u32) -> Option<u32> {
    let out = Command::new(PS)
        .args(["-o", "ppid=", "-p", &pid.to_string()])
        .output()
        .ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

/// Asks `pid` to quit, as Cmd-Q would: the app closes its windows and saves its state.
pub fn quit(pid: u32) -> Result<()> {
    let status = Command::new(KILL)
        .args(["-TERM", &pid.to_string()])
        .status()
        .with_context(|| format!("running {KILL}"))?;
    ensure!(status.success(), "kill -TERM {pid} exited with {status}");
    Ok(())
}

/// Opens the app at `bundle` on its default profile.
pub fn open_app(bundle: &Path) -> Result<()> {
    let status = Command::new(OPEN)
        .arg("-a")
        .arg(bundle)
        .status()
        .with_context(|| format!("running {OPEN}"))?;
    ensure!(
        status.success(),
        "open exited with {status} for {}",
        bundle.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HELPER: &str = "71 /Applications/Claude.app/Contents/Frameworks/Claude Helper (Renderer).app/Contents/MacOS/Claude Helper (Renderer) --type=renderer --user-data-dir=/h/x";

    fn main_of(line: &str) -> MainProcess {
        MainProcess::parse(line).unwrap()
    }

    #[test]
    fn ancestors_start_at_the_parent_and_end() {
        let chain = ancestors();
        assert_eq!(chain.first(), Some(&std::os::unix::process::parent_id()));
        assert!(!chain.contains(&std::process::id()) && !chain.contains(&1));
    }

    #[test]
    fn reads_main_processes_only() {
        let plain = main_of("  412 /Applications/Claude.app/Contents/MacOS/Claude");
        assert_eq!(
            (plain.pid, plain.bundle.to_str()),
            (412, Some("/Applications/Claude.app"))
        );
        let spaced = main_of("9 /h/.claude-accounts/work/Claude Work.app/Contents/MacOS/Claude --user-data-dir=/h/.claude-accounts/work/desktop");
        assert_eq!(
            spaced.bundle.to_str(),
            Some("/h/.claude-accounts/work/Claude Work.app")
        );

        for not_main in [
            HELPER,
            "72 /Applications/Claude.app/Contents/MacOS/Claude --type=gpu-process",
            "73 /Applications/Claude.app/Contents/Helpers/disclaimer --pgroup -- /h/claude.app/Contents/MacOS/claude",
            "74 grep /Contents/MacOS/Claude",
            "75 /Applications/Claude.app/Contents/MacOS/ClaudeOther",
            "x /Applications/Claude.app/Contents/MacOS/Claude",
        ] {
            assert!(MainProcess::parse(not_main).is_none(), "{not_main}");
        }
    }

    #[test]
    fn tells_accounts_the_default_app_and_foreign_profiles_apart() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path());
        let account = |name: &str| Account {
            name: name.parse().unwrap(),
            color: "blue".parse().unwrap(),
        };
        let (work, home) = (account("work"), account("home"));
        let data = |a: &Account| layout.desktop_data_dir(&a.name).display().to_string();
        let clone = |a: &Account| layout.clone_app(&a.name).display().to_string();
        let lines = [
            // The account signing in, and a stray of its clone: both left alone.
            format!("1 {}{MAIN} --user-data-dir={}", clone(&work), data(&work)),
            format!("2 {}{MAIN}", clone(&work)),
            format!("3 {}{MAIN} --user-data-dir={}", clone(&home), data(&home)),
            format!("4 /Applications/Claude.app{MAIN}"),
            format!("5 /Applications/Claude.app{MAIN} --user-data-dir=/h/elsewhere"),
            HELPER.to_owned(),
        ];
        let mains = lines.iter().filter_map(|l| MainProcess::parse(l)).collect();

        let found = others(&layout, &work.name, &[work.clone(), home.clone()], mains);

        let app = PathBuf::from("/Applications/Claude.app");
        let got: Vec<(u32, &Reopen)> = found.iter().map(|o| (o.pid, &o.reopen)).collect();
        assert_eq!(
            got,
            [
                (3, &Reopen::Account(home.name.clone())),
                (4, &Reopen::App(app.clone())),
                (5, &Reopen::ByHand(app)),
            ]
        );
    }
}
