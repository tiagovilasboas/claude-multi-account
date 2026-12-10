// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Starts a Claude Desktop instance for an account, tells whether one is running, and
//! finds instances of an account's app that run on the wrong data folder.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{ensure, Context, Result};

const OPEN: &str = "/usr/bin/open";
const PS: &str = "/bin/ps";
const KILL: &str = "/bin/kill";
/// Main Electron process of an app bundle (helpers are `Claude Helper ...` or `--type=`).
const MAIN_BINARY: &str = "/Contents/MacOS/Claude ";

/// Starts `clone` on `data_dir`. When the account is already open, its window comes to the
/// front instead: Claude does not stop a second instance on the same data folder.
pub fn spawn(clone: &Path, data_dir: &Path) -> Result<()> {
    fs::create_dir_all(data_dir).with_context(|| format!("creating {}", data_dir.display()))?;
    let mut open = Command::new(OPEN);
    if is_running(data_dir) {
        open.arg("-a").arg(clone);
    } else {
        open.arg("-n")
            .arg("-a")
            .arg(clone)
            .arg("--args")
            .arg(user_data_dir_arg(data_dir));
    }
    let status = open.status().with_context(|| format!("running {OPEN}"))?;
    ensure!(
        status.success(),
        "open exited with {status} for {}",
        clone.display()
    );
    Ok(())
}

/// The process table at one moment: one `ps` run answers every question about it.
pub struct Processes(Vec<String>);

impl Processes {
    /// Empty when `ps` cannot be run; callers then see no account running and no stray.
    pub fn snapshot() -> Self {
        let lines = Command::new(PS)
            .args(["-axo", "pid=,command="])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        Self(lines)
    }

    pub fn is_running(&self, data_dir: &Path) -> bool {
        let arg = user_data_dir_arg(data_dir);
        self.0.iter().any(|line| is_main_claude_line(line, &arg))
    }

    /// Pids of `clone`'s main process started without `data_dir`. Claude's updater relaunches
    /// the app that way, and so does opening the clone itself: it then runs on the default
    /// profile, the one the user's own Claude.app uses.
    pub fn strays(&self, clone: &Path, data_dir: &Path) -> Vec<u32> {
        // `ps` shows the real path, so a clone reached through a symlink must be resolved.
        let clone = clone.canonicalize().unwrap_or_else(|_| clone.to_path_buf());
        let binary = format!("{}{}", clone.display(), MAIN_BINARY.trim_end());
        let arg = user_data_dir_arg(data_dir);
        self.0
            .iter()
            .filter_map(|line| stray_pid(line, &binary, &arg))
            .collect()
    }
}

pub fn is_running(data_dir: &Path) -> bool {
    Processes::snapshot().is_running(data_dir)
}

/// Ends `pid` at once: a stray must not stay on the wrong profile while it quits politely.
pub fn kill(pid: u32) -> Result<()> {
    let status = Command::new(KILL)
        .args(["-9", &pid.to_string()])
        .status()
        .with_context(|| format!("running {KILL}"))?;
    ensure!(status.success(), "kill -9 {pid} exited with {status}");
    Ok(())
}

fn user_data_dir_arg(data_dir: &Path) -> String {
    format!("--user-data-dir={}", data_dir.display())
}

/// `line` is a `ps` command line of the main Claude process using exactly `arg`.
fn is_main_claude_line(line: &str, arg: &str) -> bool {
    line.contains(MAIN_BINARY)
        && !line.contains("--type=")
        && !line.contains("Claude Helper")
        && has_exact_arg(line, arg)
}

/// `arg` must be followed by the end of the line or a space, so `desktop` does not match `desktop2`.
fn has_exact_arg(line: &str, arg: &str) -> bool {
    line.match_indices(arg)
        .any(|(at, _)| matches!(line[at + arg.len()..].chars().next(), None | Some(' ')))
}

/// The pid on a `pid command` line whose command is exactly `binary`, without `arg`.
fn stray_pid(line: &str, binary: &str, arg: &str) -> Option<u32> {
    let (pid, command) = line.trim_start().split_once(' ')?;
    let rest = command.trim_start().strip_prefix(binary)?;
    let is_binary = rest.is_empty() || rest.starts_with(' ');
    (is_binary && !rest.contains("--type=") && !has_exact_arg(rest, arg))
        .then(|| pid.parse().ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ARG: &str = "--user-data-dir=/h/.claude-accounts/work/desktop";

    #[test]
    fn matches_main_process_with_exact_data_dir() {
        let line = format!("/h/.claude-accounts/work/Claude Work.app/Contents/MacOS/Claude {ARG}");
        assert!(is_main_claude_line(&line, ARG));
        let with_more = format!("/x/Claude.app/Contents/MacOS/Claude {ARG} --flag");
        assert!(is_main_claude_line(&with_more, ARG));
        let at_end = format!("/x/Claude.app/Contents/MacOS/Claude {ARG}");
        assert!(is_main_claude_line(&at_end, ARG));
    }

    #[test]
    fn ignores_helpers_and_child_processes() {
        let helper = format!("/x/Claude.app/Contents/Frameworks/Claude Helper (Renderer).app/Contents/MacOS/Claude Helper (Renderer) {ARG}");
        assert!(!is_main_claude_line(&helper, ARG));
        let child = format!("/x/Claude.app/Contents/MacOS/Claude --type=renderer {ARG}");
        assert!(!is_main_claude_line(&child, ARG));
    }

    #[test]
    fn data_dir_must_match_exactly() {
        let sibling = format!("/x/Claude.app/Contents/MacOS/Claude {ARG}2");
        assert!(!is_main_claude_line(&sibling, ARG));
        let subdir = format!("/x/Claude.app/Contents/MacOS/Claude {ARG}/sub");
        assert!(!is_main_claude_line(&subdir, ARG));
        let other = "/Applications/Claude.app/Contents/MacOS/Claude --user-data-dir=/h/other";
        assert!(!is_main_claude_line(other, ARG));
    }

    #[test]
    fn ignores_unrelated_lines() {
        assert!(!is_main_claude_line("/bin/zsh -l", ARG));
        assert!(!is_main_claude_line(&format!("cma launch work {ARG}"), ARG));
    }

    const BINARY: &str = "/h/.claude-accounts/work/Claude Work.app/Contents/MacOS/Claude";

    #[test]
    fn clone_started_without_its_data_dir_is_a_stray() {
        assert_eq!(
            stray_pid(&format!("  812 {BINARY}"), BINARY, ARG),
            Some(812)
        );
        let other_dir = format!("77 {BINARY} --user-data-dir=/h/other");
        assert_eq!(stray_pid(&other_dir, BINARY, ARG), Some(77));
        let sibling = format!("78 {BINARY} {ARG}2");
        assert_eq!(stray_pid(&sibling, BINARY, ARG), Some(78));
    }

    #[test]
    fn clone_on_its_own_data_dir_is_not_a_stray() {
        assert_eq!(stray_pid(&format!("812 {BINARY} {ARG}"), BINARY, ARG), None);
        let with_more = format!("812 {BINARY} --flag {ARG} --other");
        assert_eq!(stray_pid(&with_more, BINARY, ARG), None);
    }

    #[test]
    fn other_apps_and_helpers_are_never_strays() {
        let main_app = "35171 /Applications/Claude.app/Contents/MacOS/Claude";
        assert_eq!(stray_pid(main_app, BINARY, ARG), None);
        let helper = "9 /h/.claude-accounts/work/Claude Work.app/Contents/Frameworks/Claude Helper.app/Contents/MacOS/Claude Helper --type=utility";
        assert_eq!(stray_pid(helper, BINARY, ARG), None);
        let child = format!("10 {BINARY} --type=renderer");
        assert_eq!(stray_pid(&child, BINARY, ARG), None);
        let longer_name = format!("11 {BINARY}Other");
        assert_eq!(stray_pid(&longer_name, BINARY, ARG), None);
    }

    #[test]
    fn strays_reads_the_snapshot_for_one_clone() {
        let procs = Processes(vec![
            format!("  5 {BINARY}"),
            format!("  6 {BINARY} {ARG}"),
            "7 /Applications/Claude.app/Contents/MacOS/Claude".to_owned(),
        ]);
        let clone = Path::new("/h/.claude-accounts/work/Claude Work.app");
        let data = Path::new("/h/.claude-accounts/work/desktop");
        assert_eq!(procs.strays(clone, data), vec![5]);
        assert!(procs.is_running(data));
    }

    #[test]
    fn user_data_dir_arg_is_the_flag_form() {
        assert_eq!(user_data_dir_arg(Path::new("/h/d")), "--user-data-dir=/h/d");
    }
}
