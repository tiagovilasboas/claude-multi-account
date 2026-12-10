// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! An exclusive lock per account, held from "is it running?" until the new instance shows
//! up, so two launches (a double click, or `cma open` racing the guard) never both start it.

use std::fs::{self, File, OpenOptions};
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};

const RETRY: Duration = Duration::from_millis(100);

/// Released when dropped: closing the file ends the `flock`.
pub struct LaunchLock {
    _file: File,
}

impl LaunchLock {
    /// Waits up to `timeout` for the lock at `path`; `None` when someone else still holds it.
    /// Bounded, so a stuck `cma open` cannot stop the guard for every account.
    pub fn acquire_within(path: &Path, timeout: Duration) -> Result<Option<Self>> {
        let deadline = Instant::now() + timeout;
        loop {
            if let Some(lock) = Self::try_acquire(path)? {
                return Ok(Some(lock));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            thread::sleep(RETRY);
        }
    }

    /// `None` when someone else holds the lock.
    fn try_acquire(path: &Path) -> Result<Option<Self>> {
        let file = open(path)?;
        let taken = flock(&file).with_context(|| format!("locking {}", path.display()))?;
        Ok(taken.then_some(Self { _file: file }))
    }
}

fn open(path: &Path) -> Result<File> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
        .with_context(|| format!("opening {}", path.display()))
}

/// True when the lock was taken; false when someone else holds it.
#[cfg(target_os = "macos")]
fn flock(file: &File) -> std::io::Result<bool> {
    use std::os::fd::AsRawFd;
    let op = libc::LOCK_EX | libc::LOCK_NB;
    loop {
        // SAFETY: the descriptor belongs to `file`, which outlives this call.
        if unsafe { libc::flock(file.as_raw_fd(), op) } == 0 {
            return Ok(true);
        }
        let err = std::io::Error::last_os_error();
        match err.kind() {
            std::io::ErrorKind::Interrupted => continue,
            std::io::ErrorKind::WouldBlock => return Ok(false),
            _ => return Err(err),
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn flock(_file: &File) -> std::io::Result<bool> {
    Err(std::io::Error::other(
        "launch locks are only supported on macOS",
    ))
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn lock_is_exclusive_until_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("work/launch.lock");
        let first = LaunchLock::try_acquire(&path).unwrap().unwrap();
        let short = Duration::from_millis(250);
        assert!(LaunchLock::acquire_within(&path, short).unwrap().is_none());
        assert!(LaunchLock::try_acquire(&path).unwrap().is_none());
        // Another thread sees the same: the lock belongs to the open file, not the thread.
        let p = path.clone();
        let other = std::thread::spawn(move || LaunchLock::try_acquire(&p).unwrap().is_none());
        assert!(other.join().unwrap());
        drop(first);
        assert!(LaunchLock::acquire_within(&path, short).unwrap().is_some());
    }
}
