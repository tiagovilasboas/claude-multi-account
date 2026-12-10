// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Where every account lives on disk. All paths derive from one home folder,
//! so tests point it at a temp dir and nothing touches the real one.
//!
//! ```text
//! ~/.claude-accounts/<name>/account.toml       name and colour
//! ~/.claude-accounts/<name>/Claude <Name>.app  APFS clone of Claude.app, with the tinted icon
//! ~/.claude-accounts/<name>/desktop/           Claude Desktop data (--user-data-dir)
//! ~/.claude-accounts/<name>/code/              Claude Code config (CLAUDE_CONFIG_DIR)
//! ~/.claude-accounts/<name>/launch.lock        held while the account's app is being opened
//! ~/Applications/Claude <Name>.app             launcher to pin in the Dock
//! ~/.claude-accounts/guard.log                 what the guard corrected
//! ~/Library/LaunchAgents/<label>.plist         login item that runs the guard
//! ```

use std::path::PathBuf;

use super::AccountName;

#[derive(Debug, Clone)]
pub struct Layout {
    home: PathBuf,
}

impl Layout {
    pub fn new(home: impl Into<PathBuf>) -> Self {
        Self { home: home.into() }
    }

    /// Layout for the current user.
    pub fn for_current_user() -> anyhow::Result<Self> {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .ok_or_else(|| anyhow::anyhow!("HOME is not set to an absolute path"))?;
        Ok(Self::new(home))
    }

    /// Folder holding every account.
    pub fn root(&self) -> PathBuf {
        self.home.join(".claude-accounts")
    }

    pub fn account_dir(&self, name: &AccountName) -> PathBuf {
        self.root().join(name.as_str())
    }

    pub fn meta_file(&self, name: &AccountName) -> PathBuf {
        self.account_dir(name).join("account.toml")
    }

    pub fn clone_app(&self, name: &AccountName) -> PathBuf {
        self.account_dir(name).join(app_name(name))
    }

    pub fn desktop_data_dir(&self, name: &AccountName) -> PathBuf {
        self.account_dir(name).join("desktop")
    }

    /// Locked while the account's app is checked and started, so two launches never race.
    pub fn launch_lock(&self, name: &AccountName) -> PathBuf {
        self.account_dir(name).join("launch.lock")
    }

    pub fn code_config_dir(&self, name: &AccountName) -> PathBuf {
        self.account_dir(name).join("code")
    }

    pub fn launcher(&self, name: &AccountName) -> PathBuf {
        self.home.join("Applications").join(app_name(name))
    }

    /// The launchd agent file named `<label>.plist`.
    pub fn launch_agent(&self, label: &str) -> PathBuf {
        self.home
            .join("Library/LaunchAgents")
            .join(format!("{label}.plist"))
    }

    pub fn guard_log(&self) -> PathBuf {
        self.root().join("guard.log")
    }

    /// The Claude Code config every account shares skills, agents and memory from.
    pub fn shared_claude_dir(&self) -> PathBuf {
        self.home.join(".claude")
    }

    /// Where Claude.app may be installed, in lookup order.
    pub fn claude_app_candidates(&self) -> [PathBuf; 2] {
        [
            PathBuf::from("/Applications/Claude.app"),
            self.home.join("Applications").join("Claude.app"),
        ]
    }
}

fn app_name(name: &AccountName) -> String {
    format!("Claude {}.app", name.display())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_derive_from_home_and_name() {
        let l = Layout::new("/h");
        let n: AccountName = "work".parse().unwrap();
        assert_eq!(
            l.code_config_dir(&n),
            PathBuf::from("/h/.claude-accounts/work/code")
        );
        assert_eq!(
            l.desktop_data_dir(&n),
            PathBuf::from("/h/.claude-accounts/work/desktop")
        );
        assert_eq!(
            l.clone_app(&n),
            PathBuf::from("/h/.claude-accounts/work/Claude Work.app")
        );
        assert_eq!(
            l.launch_lock(&n),
            PathBuf::from("/h/.claude-accounts/work/launch.lock")
        );
        assert_eq!(
            l.launcher(&n),
            PathBuf::from("/h/Applications/Claude Work.app")
        );
    }
}
