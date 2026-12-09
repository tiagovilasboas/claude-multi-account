// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Icon shades, graphite to white, that tell accounts apart in the Dock and the app switcher.

use std::fmt;
use std::str::FromStr;

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Graphite,
    Charcoal,
    Slate,
    Steel,
    Ash,
    Silver,
    Mist,
    White,
}

impl Color {
    /// From darkest to lightest: a graphite-to-white scale.
    pub const ALL: [Color; 8] = [
        Color::Graphite,
        Color::Charcoal,
        Color::Slate,
        Color::Steel,
        Color::Ash,
        Color::Silver,
        Color::Mist,
        Color::White,
    ];

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Color::Graphite => [0x26, 0x28, 0x2C],
            Color::Charcoal => [0x3D, 0x40, 0x47],
            Color::Slate => [0x57, 0x5B, 0x64],
            Color::Steel => [0x7A, 0x7F, 0x89],
            Color::Ash => [0xA3, 0xA7, 0xAE],
            Color::Silver => [0xC9, 0xCC, 0xD1],
            Color::Mist => [0xE6, 0xE7, 0xEA],
            Color::White => [0xFF, 0xFF, 0xFF],
        }
    }

    /// The star drawn on this shade: white on dark shades, graphite on light ones, so it always shows.
    pub fn mark_rgb(self) -> [u8; 3] {
        let [r, g, b] = self.rgb();
        let luma = 0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32;
        if luma > 150.0 {
            Color::Graphite.rgb()
        } else {
            [0xFF, 0xFF, 0xFF]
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
            Color::Graphite => "graphite",
            Color::Charcoal => "charcoal",
            Color::Slate => "slate",
            Color::Steel => "steel",
            Color::Ash => "ash",
            Color::Silver => "silver",
            Color::Mist => "mist",
            Color::White => "white",
        }
    }
}

impl FromStr for Color {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self> {
        let wanted = raw.trim().to_ascii_lowercase();
        match Color::ALL.into_iter().find(|c| c.as_str() == wanted) {
            Some(c) => Ok(c),
            None => bail!("unknown colour '{raw}'; use one of: graphite, charcoal, slate, steel, ash, silver, mist, white"),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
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
        assert!("red".parse::<Color>().is_err());
    }

    #[test]
    fn mark_contrasts_with_the_shade() {
        assert_eq!(Color::Graphite.mark_rgb(), [0xFF, 0xFF, 0xFF]);
        assert_eq!(Color::White.mark_rgb(), Color::Graphite.rgb());
    }

    #[test]
    fn colour_for_name_is_stable() {
        assert_eq!(Color::for_name("work"), Color::for_name("work"));
    }
}
