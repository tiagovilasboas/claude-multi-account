// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! cma: run several Claude accounts side by side on macOS. Unofficial; not affiliated with Anthropic.
#![allow(dead_code)] // skeleton: features land in their own slices

mod account;
mod features;

fn main() {
    println!("cma {}", env!("CARGO_PKG_VERSION"));
}
