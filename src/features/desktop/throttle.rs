// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Keeps the guard from ending and reopening one account in an endless loop: after a
//! correction, the account is left alone for a while.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use crate::account::AccountName;

/// How long an account is left alone after the guard corrected it.
pub const WINDOW: Duration = Duration::from_secs(20);

#[derive(Default)]
pub struct Throttle {
    /// Last correction per account, and whether a skip inside its window was reported.
    last: HashMap<AccountName, (Instant, bool)>,
}

impl Throttle {
    pub fn allows(&self, name: &AccountName, now: Instant) -> bool {
        self.last
            .get(name)
            .map_or(true, |(at, _)| now.duration_since(*at) >= WINDOW)
    }

    pub fn record(&mut self, name: &AccountName, now: Instant) {
        self.last.insert(name.clone(), (now, false));
    }

    /// When the account may be corrected again, the first time a skip is reported inside the
    /// current window; `None` afterwards, so the log gets one line per window.
    pub fn report_skip(&mut self, name: &AccountName, now: Instant) -> Option<Duration> {
        let (at, reported) = self.last.get_mut(name)?;
        if *reported {
            return None;
        }
        *reported = true;
        Some(WINDOW.saturating_sub(now.duration_since(*at)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_blocks_within_the_window_then_allows() {
        let name: AccountName = "work".parse().unwrap();
        let other: AccountName = "home".parse().unwrap();
        let t0 = Instant::now();
        let mut throttle = Throttle::default();
        assert!(throttle.allows(&name, t0));
        throttle.record(&name, t0);
        assert!(!throttle.allows(&name, t0 + Duration::from_secs(19)));
        assert!(throttle.allows(&other, t0 + Duration::from_secs(1)));
        assert!(throttle.allows(&name, t0 + WINDOW));
    }

    #[test]
    fn a_skip_is_reported_once_per_window() {
        let name: AccountName = "work".parse().unwrap();
        let t0 = Instant::now();
        let mut throttle = Throttle::default();
        assert_eq!(throttle.report_skip(&name, t0), None);
        throttle.record(&name, t0);
        let wait = throttle.report_skip(&name, t0 + Duration::from_secs(5));
        assert_eq!(wait, Some(Duration::from_secs(15)));
        assert_eq!(
            throttle.report_skip(&name, t0 + Duration::from_secs(6)),
            None
        );
        throttle.record(&name, t0 + WINDOW);
        assert!(throttle.report_skip(&name, t0 + WINDOW).is_some());
    }
}
