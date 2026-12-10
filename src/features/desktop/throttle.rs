// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Keeps the guard from ending and reopening one account in an endless loop: an account
//! corrected several times in a short while is left alone for the rest of it.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::account::AccountName;

/// The span the corrections of one account are counted over.
pub const WINDOW: Duration = Duration::from_secs(20);
/// Corrections allowed per account inside one `WINDOW`. More than one, so a second bare
/// relaunch by Claude's updater is still corrected at once.
pub const LIMIT: usize = 3;

#[derive(Default)]
pub struct Throttle {
    accounts: HashMap<AccountName, Recent>,
}

#[derive(Default)]
struct Recent {
    corrections: Vec<Instant>,
    skip_reported: bool,
}

impl Recent {
    fn inside(&self, now: Instant) -> impl Iterator<Item = &Instant> {
        self.corrections
            .iter()
            .filter(move |at| now.duration_since(**at) < WINDOW)
    }
}

impl Throttle {
    pub fn allows(&self, name: &AccountName, now: Instant) -> bool {
        self.accounts
            .get(name)
            .map_or(true, |recent| recent.inside(now).count() < LIMIT)
    }

    pub fn record(&mut self, name: &AccountName, now: Instant) {
        let recent = self.accounts.entry(name.clone()).or_default();
        recent
            .corrections
            .retain(|at| now.duration_since(*at) < WINDOW);
        recent.corrections.push(now);
        recent.skip_reported = false;
    }

    /// How long until the account may be corrected again, the first time a skip is reported
    /// since its last correction; `None` afterwards, so the log gets one line per pause.
    pub fn report_skip(&mut self, name: &AccountName, now: Instant) -> Option<Duration> {
        let recent = self.accounts.get_mut(name)?;
        if recent.skip_reported {
            return None;
        }
        let oldest = *recent.inside(now).min()?;
        recent.skip_reported = true;
        Some(WINDOW.saturating_sub(now.duration_since(oldest)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(n: u64) -> Duration {
        Duration::from_secs(n)
    }

    #[test]
    fn allows_a_few_corrections_then_pauses_until_the_oldest_leaves_the_window() {
        let name: AccountName = "work".parse().unwrap();
        let other: AccountName = "home".parse().unwrap();
        let t0 = Instant::now();
        let mut throttle = Throttle::default();
        for n in 0..LIMIT as u64 {
            assert!(throttle.allows(&name, t0 + secs(n)));
            throttle.record(&name, t0 + secs(n));
        }
        assert!(!throttle.allows(&name, t0 + secs(19)));
        assert!(throttle.allows(&other, t0 + secs(19)));
        assert!(throttle.allows(&name, t0 + WINDOW));
    }

    #[test]
    fn a_skip_is_reported_once_per_pause() {
        let name: AccountName = "work".parse().unwrap();
        let t0 = Instant::now();
        let mut throttle = Throttle::default();
        assert_eq!(throttle.report_skip(&name, t0), None);
        for _ in 0..LIMIT {
            throttle.record(&name, t0);
        }
        assert_eq!(throttle.report_skip(&name, t0 + secs(5)), Some(secs(15)));
        assert_eq!(throttle.report_skip(&name, t0 + secs(6)), None);
        // The next pause is reported again.
        for _ in 0..LIMIT {
            throttle.record(&name, t0 + WINDOW);
        }
        assert!(!throttle.allows(&name, t0 + WINDOW + secs(1)));
        assert_eq!(
            throttle.report_skip(&name, t0 + WINDOW + secs(1)),
            Some(secs(19))
        );
    }
}
