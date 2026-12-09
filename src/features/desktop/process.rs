// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Starts a Claude Desktop instance for an account and tells whether one is running.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{ensure, Context, Result};

const OPEN: &str = "/usr/bin/open";
const PS: &str = "/bin/ps";
/// Main Electron process of an app bundle (helpers are `Claude Helper ...` or `--type=`).
const MAIN_BINARY: &str = "/Contents/MacOS/Claude ";

pub fn spawn(clone: &Path, data_dir: &Path) -> Result<()> {
    fs::create_dir_all(data_dir).with_context(|| format!("creating {}", data_dir.display()))?;
    let status = Command::new(OPEN)
        .arg("-n")
        .arg("-a")
        .arg(clone)
        .arg("--args")
        .arg(user_data_dir_arg(data_dir))
        .status()
        .with_context(|| format!("running {OPEN}"))?;
    ensure!(
        status.success(),
        "open exited with {status} for {}",
        clone.display()
    );
    Ok(())
}

/// False when `ps` cannot be run; callers then treat the account as not running.
pub fn is_running(data_dir: &Path) -> bool {
    let Ok(out) = Command::new(PS).args(["-axo", "command="]).output() else {
        return false;
    };
    if !out.status.success() {
        return false;
    }
    let arg = user_data_dir_arg(data_dir);
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .any(|line| is_main_claude_line(line, &arg))
}

fn user_data_dir_arg(data_dir: &Path) -> String {
    format!("--user-data-dir={}", data_dir.display())
}

/// `line` is a `ps` command line of the main Claude process using exactly `arg`.
/// `arg` must be followed by the end of the line or a space, so `desktop` does not match `desktop2`.
fn is_main_claude_line(line: &str, arg: &str) -> bool {
    line.contains(MAIN_BINARY)
        && !line.contains("--type=")
        && !line.contains("Claude Helper")
        && line
            .match_indices(arg)
            .any(|(at, _)| matches!(line[at + arg.len()..].chars().next(), None | Some(' ')))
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

    #[test]
    fn user_data_dir_arg_is_the_flag_form() {
        assert_eq!(user_data_dir_arg(Path::new("/h/d")), "--user-data-dir=/h/d");
    }
}
