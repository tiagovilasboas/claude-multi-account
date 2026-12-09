// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Badge colours that tell accounts apart in the Dock and the app switcher.

use std::fmt;
use std::str::FromStr;

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Teal,
    Blue,
    Purple,
    Pink,
}

impl Color {
    pub const ALL: [Color; 8] = [
        Color::Red,
        Color::Orange,
        Color::Yellow,
        Color::Green,
        Color::Teal,
        Color::Blue,
        Color::Purple,
        Color::Pink,
    ];

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Color::Red => [0xD2, 0x3F, 0x3F],
            Color::Orange => [0xE0, 0x7A, 0x1F],
            Color::Yellow => [0xE5, 0xB8, 0x10],
            Color::Green => [0x2E, 0x9D, 0x5A],
            Color::Teal => [0x1F, 0x9A, 0xA8],
            Color::Blue => [0x2F, 0x6B, 0xE0],
            Color::Purple => [0x7A, 0x4F, 0xE0],
            Color::Pink => [0xD9, 0x4F, 0x9A],
        }
    }

    /// Stable colour for a name, so an account keeps its colour if none was chosen.
    pub fn for_name(name: &str) -> Color {
        let hash = name
            .bytes()
            .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32));
        Color::ALL[(hash as usize) % Color::ALL.len()]
    }

    fn as_str(self) -> &'static str {
        match self {
            Color::Red => "red",
            Color::Orange => "orange",
            Color::Yellow => "yellow",
            Color::Green => "green",
            Color::Teal => "teal",
            Color::Blue => "blue",
            Color::Purple => "purple",
            Color::Pink => "pink",
        }
    }
}

impl FromStr for Color {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self> {
        let wanted = raw.trim().to_ascii_lowercase();
        match Color::ALL.into_iter().find(|c| c.as_str() == wanted) {
            Some(c) => Ok(c),
            None => bail!("unknown colour '{raw}'; use one of: red, orange, yellow, green, teal, blue, purple, pink"),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_every_colour_round_trip() {
        for c in Color::ALL {
            assert_eq!(c.to_string().parse::<Color>().unwrap(), c);
        }
        assert!("magenta".parse::<Color>().is_err());
    }

    #[test]
    fn colour_for_name_is_stable() {
        assert_eq!(Color::for_name("work"), Color::for_name("work"));
    }
}
