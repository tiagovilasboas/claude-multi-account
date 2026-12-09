// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! The account domain: what an account is and where it lives.
//! Features depend on this module; it depends on none of them.

mod color;
mod layout;
mod name;
pub mod store;

pub use color::Color;
pub use layout::Layout;
pub use name::AccountName;

/// One Claude account: its own Desktop sign-in, its own Claude Code sign-in, one badge colour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub name: AccountName,
    pub color: Color,
}
