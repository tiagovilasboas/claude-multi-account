// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! cma: run several Claude accounts side by side on macOS. Unofficial; not affiliated with Anthropic.

mod account;
mod commands;
mod features;

use clap::Parser;

fn main() {
    if let Err(err) = commands::run(commands::Cli::parse()) {
        eprintln!("cma: {err:#}");
        std::process::exit(1);
    }
}
