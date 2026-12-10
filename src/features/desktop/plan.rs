// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! What opening an account does, decided from one process snapshot.

use std::path::Path;

use super::Processes;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenPlan {
    /// The clone runs: never sync a bundle in use, only bring it to the front, and draw the
    /// icon again when Claude's own updater dropped it.
    Activate { redraw_icon: bool },
    /// Nothing runs from the clone: bring it in step with Claude.app, then start it.
    Launch,
}

/// `has_icon`: the clone still carries its custom icon.
pub fn plan_open(processes: &Processes, clone: &Path, data_dir: &Path, has_icon: bool) -> OpenPlan {
    if processes.runs_clone(clone, data_dir) {
        OpenPlan::Activate {
            redraw_icon: !has_icon,
        }
    } else {
        OpenPlan::Launch
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CLONE: &str = "/h/.claude-accounts/work/Claude Work.app";
    const DATA: &str = "/h/.claude-accounts/work/desktop";

    fn plan(lines: &[&str], has_icon: bool) -> OpenPlan {
        let procs = Processes::from_lines(lines);
        plan_open(&procs, Path::new(CLONE), Path::new(DATA), has_icon)
    }

    #[test]
    fn running_on_its_data_dir_only_activates() {
        let line = format!("5 {CLONE}/Contents/MacOS/Claude --user-data-dir={DATA}");
        let expected = OpenPlan::Activate { redraw_icon: false };
        assert_eq!(plan(&[&line], true), expected);
        let missing = OpenPlan::Activate { redraw_icon: true };
        assert_eq!(plan(&[&line], false), missing);
    }

    #[test]
    fn a_stray_alone_still_means_the_clone_is_in_use() {
        let line = format!("6 {CLONE}/Contents/MacOS/Claude");
        assert_eq!(
            plan(&[&line], true),
            OpenPlan::Activate { redraw_icon: false }
        );
    }

    #[test]
    fn nothing_from_the_clone_launches() {
        let other = "7 /Applications/Claude.app/Contents/MacOS/Claude";
        let helper = format!("8 {CLONE}/Contents/MacOS/Claude --type=renderer");
        assert_eq!(plan(&[other, &helper], false), OpenPlan::Launch);
        assert_eq!(plan(&[], true), OpenPlan::Launch);
    }
}
