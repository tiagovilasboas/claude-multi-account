// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Saves and finds accounts. The folder is the registry: an account exists
//! when `~/.claude-accounts/<name>/account.toml` exists.

use std::fs;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use super::{Account, AccountName, Color, Layout};

#[derive(Serialize, Deserialize)]
struct Meta {
    color: Color,
}

pub fn save(layout: &Layout, account: &Account) -> Result<()> {
    let dir = layout.account_dir(&account.name);
    fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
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

pub fn exists(layout: &Layout, name: &AccountName) -> bool {
    layout.meta_file(name).is_file()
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
    fn save_list_load_delete_round_trip() {
        let tmp = tempfile::tempdir().unwrap();
        let layout = Layout::new(tmp.path());
        let work = Account {
            name: "work".parse().unwrap(),
            color: Color::Red,
        };
        let home = Account {
            name: "home".parse().unwrap(),
            color: Color::Blue,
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
        assert!(!exists(&layout, &work.name));
        assert!(load(&layout, &work.name).is_err());
    }

    #[test]
    fn list_is_empty_without_root() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(list(&Layout::new(tmp.path())).unwrap().is_empty());
    }
}
