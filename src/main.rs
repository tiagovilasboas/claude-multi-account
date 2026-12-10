// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! cma: run several Claude accounts side by side on macOS. Unofficial; not affiliated with Anthropic.

mod account;
mod commands;
mod features;

use clap::Parser;

fn main() {
    // Rust ignores SIGPIPE, so `cma list | head` would panic on the closed pipe.
    // SAFETY: called once, before any thread exists; SIG_DFL is a valid disposition.
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    if let Err(err) = commands::run(commands::Cli::parse()) {
        eprintln!("cma: {err:#}");
        std::process::exit(1);
    }
}
