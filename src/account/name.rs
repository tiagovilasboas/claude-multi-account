// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Account names: the one identifier every feature derives its paths from.

use std::fmt;
use std::str::FromStr;

use anyhow::{bail, Result};

const MAX_LEN: usize = 30;

/// A validated account name: 1-30 chars of `a-z`, `0-9` or `-`, starting with a letter or digit.
/// Lowercase only, so it is safe as a folder name, a bundle-id segment and a shell alias.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AccountName(String);

impl AccountName {
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Name shown to people: "work" -> "Work", "client-a" -> "Client-a".
    pub fn display(&self) -> String {
        let mut chars = self.0.chars();
        match chars.next() {
            Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
            None => String::new(),
        }
    }
}

impl FromStr for AccountName {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self> {
        let name = raw.trim().to_ascii_lowercase();
        let valid_chars = name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        let starts_ok = name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphanumeric());
        if name.is_empty() || name.len() > MAX_LEN || !valid_chars || !starts_ok {
            bail!("account name must be 1-{MAX_LEN} letters, digits or '-', starting with a letter or digit: '{raw}'");
        }
        if name == "default" {
            bail!("'default' is reserved for the Claude you already use");
        }
        Ok(Self(name))
    }
}

impl fmt::Display for AccountName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_and_lowercases_valid_names() {
        assert_eq!("Work".parse::<AccountName>().unwrap().as_str(), "work");
        assert_eq!(
            "client-2".parse::<AccountName>().unwrap().as_str(),
            "client-2"
        );
    }

    #[test]
    fn rejects_unsafe_names() {
        for bad in [
            "",
            "-x",
            "a b",
            "../x",
            "a/b",
            "é",
            "default",
            &"x".repeat(31),
        ] {
            assert!(bad.parse::<AccountName>().is_err(), "should reject {bad:?}");
        }
    }

    #[test]
    fn display_capitalises_first_letter() {
        assert_eq!(
            "client-a".parse::<AccountName>().unwrap().display(),
            "Client-a"
        );
    }
}
