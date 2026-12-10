// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Saves and finds accounts. The folder is the registry: an account exists
//! when `~/.claude-accounts/<name>/account.toml` exists.

use std::fs;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::{Account, AccountName, Color, Layout};

#[derive(Serialize, Deserialize)]
struct Meta {
    color: Color,
}

/// Owner only.
const PRIVATE: u32 = 0o700;

pub fn save(layout: &Layout, account: &Account) -> Result<()> {
    let dir = layout.account_dir(&account.name);
    // Sign-ins live below: keep other users of this Mac out, whatever the umask.
    fs::DirBuilder::new()
        .recursive(true)
        .mode(PRIVATE)
        .create(&dir)
        .with_context(|| format!("creating {}", dir.display()))?;
    for existing in [layout.root().as_path(), dir.as_path()] {
        fs::set_permissions(existing, fs::Permissions::from_mode(PRIVATE))
            .with_context(|| format!("restricting {}", existing.display()))?;
    }
    let text = toml::to_string(&Meta {
        color: account.color,
    })?;
    fs::write(layout.meta_file(&account.name), text)?;
    Ok(())
}

pub fn load(layout: &Layout, name: &AccountName) -> Result<Account> {
    let path = layout.meta_file(name);
    let text = fs::read_to_string(&path)
        .with_context(|| format!("no account named '{name}' (see: cma list)"))?;
    let meta: Meta =
        toml::from_str(&text).with_context(|| format!("reading {}", path.display()))?;
    Ok(Account {
        name: name.clone(),
        color: meta.color,
    })
}

/// Every account, sorted by name. Folders with a bad name or no metadata are skipped.
pub fn list(layout: &Layout) -> Result<Vec<Account>> {
    let Ok(entries) = fs::read_dir(layout.root()) else {
        return Ok(Vec::new());
    };
    let mut accounts: Vec<Account> = entries
        .filter_map(|e| e.ok()?.file_name().to_str()?.parse::<AccountName>().ok())
        .filter_map(|name| load(layout, &name).ok())
        .collect();
    accounts.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(accounts)
}

/// Closes account folders made by a version that followed the umask to other users of this
/// Mac. Every command runs it; errors are ignored, and a symlinked folder is left alone.
pub fn keep_private(layout: &Layout) {
    let accounts = list(layout).unwrap_or_default();
    let dirs = accounts.iter().map(|a| layout.account_dir(&a.name));
    for dir in std::iter::once(layout.root().to_path_buf()).chain(dirs) {
        let Ok(meta) = fs::symlink_metadata(&dir) else {
            continue;
        };
        if meta.is_dir() && meta.permissions().mode() & 0o077 != 0 {
            let _ = fs::set_permissions(&dir, fs::Permissions::from_mode(PRIVATE));
        }
    }
}

/// Deletes the whole account folder: sign-ins, chats, Code config and the clone.
pub fn delete(layout: &Layout, name: &AccountName) -> Result<()> {
    let dir = layout.account_dir(name);
    anyhow::ensure!(
        dir.starts_with(layout.root()),
        "refusing to delete {}",
        dir.display()
    );
    if dir.exists() {
        fs::remove_dir_all(&dir).with_context(|| format!("deleting {}", dir.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn account_folders_are_owner_only_even_when_they_already_exist() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path());
        let work = Account {
            name: "work".parse().unwrap(),
            color: Color::Blue,
        };
        let dir = layout.account_dir(&work.name);
        fs::create_dir_all(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o755)).unwrap();
        fs::set_permissions(layout.root(), fs::Permissions::from_mode(0o755)).unwrap();

        save(&layout, &work).unwrap();

        for path in [layout.root().as_path(), dir.as_path()] {
            let mode = fs::metadata(path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o700, "{}", path.display());
        }
    }

    #[test]
    fn keep_private_closes_open_folders_and_leaves_links_alone() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path());
        let work = Account {
            name: "work".parse().unwrap(),
            color: Color::Blue,
        };
        save(&layout, &work).unwrap();
        let dir = layout.account_dir(&work.name);
        let open = fs::Permissions::from_mode(0o755);
        fs::set_permissions(&dir, open.clone()).unwrap();
        fs::set_permissions(layout.root(), open.clone()).unwrap();
        // An account folder that is a link to somewhere else: its target is not ours.
        let elsewhere = tmp.path().join("elsewhere");
        fs::create_dir(&elsewhere).unwrap();
        fs::write(elsewhere.join("account.toml"), "color = \"blue\"\n").unwrap();
        fs::set_permissions(&elsewhere, open).unwrap();
        std::os::unix::fs::symlink(&elsewhere, layout.root().join("linked")).unwrap();

        keep_private(&layout);

        let mode = |p: &std::path::Path| fs::metadata(p).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode(layout.root().as_path()), 0o700);
        assert_eq!(mode(&dir), 0o700);
        assert_eq!(mode(&elsewhere), 0o755);
    }

    #[test]
    fn save_list_load_delete_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path());
        let work = Account {
            name: "work".parse().unwrap(),
            color: Color::Graphite,
        };
        let home = Account {
            name: "home".parse().unwrap(),
            color: Color::Yellow,
        };
        save(&layout, &work).unwrap();
        save(&layout, &home).unwrap();
        fs::create_dir_all(layout.root().join("Not Valid")).unwrap();

        let names: Vec<_> = list(&layout)
            .unwrap()
            .into_iter()
            .map(|a| a.name.to_string())
            .collect();
        assert_eq!(names, ["home", "work"]);
        assert_eq!(load(&layout, &work.name).unwrap(), work);

        delete(&layout, &work.name).unwrap();
        assert!(!layout.meta_file(&work.name).exists());
        assert!(load(&layout, &work.name).is_err());
    }

    #[test]
    fn list_is_empty_without_root() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(list(&Layout::new(tmp.path())).unwrap().is_empty());
    }
}
