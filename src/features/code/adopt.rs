// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! One-time adoption of the Claude Code sessions in the shared `~/.claude`.
//!
//! Until 0.1.9 every account's Desktop app kept the sessions of its Code tab in
//! `~/.claude/projects`. With its own `CLAUDE_CONFIG_DIR` the app looks in the account's
//! config dir instead and reports the messages of those sessions as not found. So the first
//! launch clones what is there into the account. A copy, not a link: from then on the
//! accounts keep their sessions apart.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};

use crate::account::{AccountName, Layout};

const PROJECTS: &str = "projects";
/// Its presence means the adoption ran for this account.
const MARKER: &str = ".cma-sessions-adopted";

/// Clones into the account every session file of `~/.claude/projects` it does not have.
/// Runs once per account; true when it copied.
pub fn adopt_sessions(layout: &Layout, name: &AccountName) -> Result<bool> {
    let config = layout.code_config_dir(name);
    let marker = config.join(MARKER);
    if marker.exists() {
        return Ok(false);
    }
    let source = layout.shared_claude_dir().join(PROJECTS);
    let found = source.is_dir();
    if found {
        clone_missing(&source, &config.join(PROJECTS))?;
    }
    fs::write(&marker, "").with_context(|| format!("writing {}", marker.display()))?;
    Ok(found)
}

/// Merges `source` into `dest`: a file the account already has is never replaced, and
/// anything that is neither a file nor a folder (a link) is left out.
fn clone_missing(source: &Path, dest: &Path) -> Result<()> {
    fs::create_dir_all(dest).with_context(|| format!("creating {}", dest.display()))?;
    for entry in fs::read_dir(source).with_context(|| format!("reading {}", source.display()))? {
        let entry = entry?;
        let (from, to) = (entry.path(), dest.join(entry.file_name()));
        let kind = entry.file_type()?;
        if kind.is_dir() {
            clone_missing(&from, &to)?;
        } else if kind.is_file() && fs::symlink_metadata(&to).is_err() {
            // On APFS `fs::copy` makes a clone: no disk is used until either side changes.
            fs::copy(&from, &to).with_context(|| format!("copying {}", from.display()))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, text: &str) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    #[test]
    fn takes_missing_sessions_once_and_keeps_the_accounts_own() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path());
        let name: AccountName = "work".parse().unwrap();
        let shared = layout.shared_claude_dir().join(PROJECTS);
        let own = layout.code_config_dir(&name).join(PROJECTS);
        write(&shared.join("-a/1.jsonl"), "shared a");
        write(&shared.join("-a/1/subagents/x.jsonl"), "nested");
        write(&shared.join("-b/2.jsonl"), "shared b");
        write(&own.join("-b/9.jsonl"), "own b");
        write(&shared.join("-b/9.jsonl"), "shared 9");

        assert!(adopt_sessions(&layout, &name).unwrap());

        assert_eq!(
            fs::read_to_string(own.join("-a/1.jsonl")).unwrap(),
            "shared a"
        );
        assert!(own.join("-a/1/subagents/x.jsonl").is_file());
        // A project the account already has still gets the sessions it lacks.
        assert_eq!(
            fs::read_to_string(own.join("-b/2.jsonl")).unwrap(),
            "shared b"
        );
        assert_eq!(fs::read_to_string(own.join("-b/9.jsonl")).unwrap(), "own b");
        // A copy: the shared folder is untouched and later changes do not follow.
        assert!(shared.join("-a/1.jsonl").is_file());
        write(&shared.join("-c/3.jsonl"), "later");
        assert!(!adopt_sessions(&layout, &name).unwrap());
        assert!(!own.join("-c").exists());
    }

    #[test]
    fn nothing_to_take_still_counts_as_done() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path());
        let name: AccountName = "work".parse().unwrap();
        fs::create_dir_all(layout.code_config_dir(&name)).unwrap();
        assert!(!adopt_sessions(&layout, &name).unwrap());
        assert!(layout.code_config_dir(&name).join(MARKER).is_file());
    }
}
