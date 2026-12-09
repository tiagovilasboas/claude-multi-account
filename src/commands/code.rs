// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! `cma code` and `cma shell-init`: Claude Code signed in to one account.

use std::ffi::OsString;
use std::os::unix::process::CommandExt;
use std::path::Path;

use anyhow::{Context, Result};

use crate::account::{store, AccountName, Layout};
use crate::features::code;

pub fn run(layout: &Layout, name: &AccountName, args: &[OsString]) -> Result<()> {
    store::load(layout, name)?;
    code::prepare(layout, name)?;
    // exec replaces this process, so claude owns the terminal; it returns only on failure.
    let err = code::command(layout, name, args).exec();
    Err(err).context("starting 'claude' (is Claude Code installed and on PATH?)")
}

pub fn shell_init(layout: &Layout, cma_bin: &Path) -> Result<()> {
    print!("{}", code::shell_init(&store::list(layout)?, cma_bin));
    Ok(())
}
