// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Icon colours, four sober primaries and three monochromes, that tell accounts apart in the Dock and the app switcher.

use std::fmt;
use std::str::FromStr;

use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Color {
    Blue,
    Cyan,
    Green,
    Yellow,
    Graphite,
    /// Also what the dark greys of the first palette are read as.
    #[serde(alias = "charcoal", alias = "steel")]
    Slate,
    /// Also what the light greys of the first palette are read as.
    #[serde(alias = "ash", alias = "silver", alias = "mist")]
    White,
}

impl Color {
    /// Four sober primaries, then the monochromes from dark to light.
    pub const ALL: [Color; 7] = [
        Color::Blue,
        Color::Cyan,
        Color::Green,
        Color::Yellow,
        Color::Graphite,
        Color::Slate,
        Color::White,
    ];

    pub fn rgb(self) -> [u8; 3] {
        match self {
            Color::Blue => [0x2B, 0x5F, 0xC7],
            Color::Cyan => [0x1F, 0x9A, 0xB8],
            Color::Green => [0x2F, 0x94, 0x5A],
            Color::Yellow => [0xE0, 0xAE, 0x2B],
            Color::Graphite => [0x26, 0x28, 0x2C],
            Color::Slate => [0x4A, 0x4E, 0x57],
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
            Color::Blue => "blue",
            Color::Cyan => "cyan",
            Color::Green => "green",
            Color::Yellow => "yellow",
            Color::Graphite => "graphite",
            Color::Slate => "slate",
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
            None => bail!("unknown colour '{raw}'; use one of: blue, cyan, green, yellow, graphite, slate, white"),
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
    fn greys_of_the_first_palette_still_load() {
        #[derive(Deserialize)]
        struct Meta {
            color: Color,
        }
        let read = |name: &str| {
            toml::from_str::<Meta>(&format!("color = \"{name}\""))
                .unwrap()
                .color
        };
        assert_eq!(read("charcoal"), Color::Slate);
        assert_eq!(read("steel"), Color::Slate);
        assert_eq!(read("ash"), Color::White);
        assert_eq!(read("silver"), Color::White);
        assert_eq!(read("mist"), Color::White);
        assert_eq!(read("blue"), Color::Blue);
    }

    #[test]
    fn light_colours_get_a_dark_star() {
        assert_eq!(Color::Yellow.mark_rgb(), Color::Graphite.rgb());
        assert_eq!(Color::Cyan.mark_rgb(), [0xFF, 0xFF, 0xFF]);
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
