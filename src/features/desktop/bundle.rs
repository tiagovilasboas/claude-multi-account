// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! Finds Claude.app and keeps each account's APFS clone of it up to date.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{ensure, Context, Result};

use super::SyncOutcome;
use crate::account::Layout;

const CP: &str = "/bin/cp";
const PLUTIL: &str = "/usr/bin/plutil";

pub fn find_claude_app(layout: &Layout) -> Option<PathBuf> {
    first_installed(&layout.claude_app_candidates())
}

fn first_installed(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates
        .iter()
        .find(|app| app.join("Contents/MacOS/Claude").is_file())
        .cloned()
}

pub fn sync_clone(source: &Path, clone: &Path) -> Result<SyncOutcome> {
    let wanted = read_version(source)?;
    ensure!(
        wanted.build.is_some(),
        "{} has no CFBundleVersion",
        source.display()
    );
    if fs::symlink_metadata(clone).is_err() {
        install(source, clone)?;
        return Ok(SyncOutcome::Created);
    }
    // A clone whose Info.plist cannot be read counts as stale and is rebuilt.
    // A clone that updated itself ahead of Claude.app is kept: replacing it would
    // downgrade the account, and swap a bundle that may be running.
    match read_version(clone) {
        Ok(found) if found == wanted || found.is_newer_than(&wanted) => {
            return Ok(SyncOutcome::UpToDate)
        }
        _ => {}
    }
    install(source, clone)?;
    Ok(SyncOutcome::Updated)
}

/// Builds the clone beside its final path, then swaps it in, so a failed copy
/// never leaves a half-written clone at `clone`.
fn install(source: &Path, clone: &Path) -> Result<()> {
    let partial = partial_sibling(clone)?;
    let parent = clone.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    remove_path(&partial)?;
    if let Err(err) = copy_app(source, &partial) {
        let _ = remove_path(&partial);
        return Err(err);
    }
    remove_path(clone)?;
    fs::rename(&partial, clone).with_context(|| format!("moving clone to {}", clone.display()))
}

/// `.<name>.partial` next to `path`, where a bundle is built before it is renamed into place.
pub(super) fn partial_sibling(path: &Path) -> Result<PathBuf> {
    let name = path
        .file_name()
        .with_context(|| format!("{} has no file name", path.display()))?;
    Ok(path.with_file_name(format!(".{}.partial", name.to_string_lossy())))
}

/// `cp -c` makes a copy-on-write APFS clone that costs almost no disk.
/// FALLBACK: if `cp -c` fails (a volume without APFS clones), a plain `cp -R`
/// copies the whole bundle instead. It still works, but every account then
/// costs a full copy of Claude.app on disk.
fn copy_app(source: &Path, dest: &Path) -> Result<()> {
    // Only an APFS clone (cp -c): a plain copy would cost the full app size per account.
    run_cp(&["-c", "-R"], source, dest).with_context(|| {
        format!(
            "could not clone {} as an APFS copy; the account folder must be on the same APFS volume as Claude.app",
            source.display()
        )
    })
}

fn run_cp(flags: &[&str], source: &Path, dest: &Path) -> Result<()> {
    let status = Command::new(CP)
        .args(flags)
        .arg(source)
        .arg(dest)
        .status()
        .with_context(|| format!("running {CP}"))?;
    ensure!(
        status.success(),
        "cp {} exited with {status}",
        flags.join(" ")
    );
    Ok(())
}

#[derive(Debug, PartialEq, Eq)]
struct Version {
    short: Option<String>,
    build: Option<String>,
}

impl Version {
    /// True only when both build numbers are dotted integers and this one is higher.
    fn is_newer_than(&self, other: &Version) -> bool {
        match (build_parts(&self.build), build_parts(&other.build)) {
            (Some(mine), Some(theirs)) => mine > theirs,
            _ => false,
        }
    }
}

fn build_parts(build: &Option<String>) -> Option<Vec<u64>> {
    build
        .as_deref()?
        .split('.')
        .map(|p| p.parse().ok())
        .collect()
}

fn read_version(app: &Path) -> Result<Version> {
    let plist = app.join("Contents/Info.plist");
    ensure!(plist.is_file(), "no Info.plist at {}", plist.display());
    Ok(Version {
        short: plist_value(&plist, "CFBundleShortVersionString"),
        build: plist_value(&plist, "CFBundleVersion"),
    })
}

fn plist_value(plist: &Path, key: &str) -> Option<String> {
    let out = Command::new(PLUTIL)
        .args(["-extract", key, "raw", "-o", "-"])
        .arg(plist)
        .output()
        .ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Removes a file, symlink or directory tree; a missing path is fine.
pub(super) fn remove_path(path: &Path) -> Result<()> {
    let meta = match fs::symlink_metadata(path) {
        Ok(meta) => meta,
        Err(err) if err.kind() == ErrorKind::NotFound => return Ok(()),
        Err(err) => return Err(err).with_context(|| format!("reading {}", path.display())),
    };
    let result = if meta.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    result.with_context(|| format!("removing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    const PLIST: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleShortVersionString</key>
	<string>SHORT</string>
	<key>CFBundleVersion</key>
	<string>BUILD</string>
</dict>
</plist>
"#;

    fn fake_app(app: &Path, short: &str, build: &str) -> PathBuf {
        fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
        fs::write(app.join("Contents/MacOS/Claude"), "bin").unwrap();
        let plist = PLIST.replace("SHORT", short).replace("BUILD", build);
        fs::write(app.join("Contents/Info.plist"), plist).unwrap();
        app.to_path_buf()
    }

    #[test]
    fn first_installed_skips_missing_and_picks_first_real() {
        let tmp = tempfile::tempdir().unwrap();
        let missing = tmp.path().join("none/Claude.app");
        let first = fake_app(&tmp.path().join("one/Claude.app"), "1", "1");
        let second = fake_app(&tmp.path().join("two/Claude.app"), "1", "1");
        assert_eq!(
            first_installed(&[missing.clone(), first.clone(), second]),
            Some(first)
        );
        assert_eq!(first_installed(&[missing]), None);
    }

    #[test]
    fn creates_clone_and_its_parent_dirs() {
        let tmp = tempfile::tempdir().unwrap();
        let source = fake_app(&tmp.path().join("Claude.app"), "1.2.3", "456");
        let clone = tmp.path().join("accounts/work/Claude Work.app");
        assert_eq!(sync_clone(&source, &clone).unwrap(), SyncOutcome::Created);
        assert!(clone.join("Contents/MacOS/Claude").is_file());
        assert_eq!(
            read_version(&clone).unwrap(),
            read_version(&source).unwrap()
        );
    }

    #[test]
    fn same_version_leaves_clone_untouched() {
        let tmp = tempfile::tempdir().unwrap();
        let source = fake_app(&tmp.path().join("Claude.app"), "1.2.3", "456");
        let clone = tmp.path().join("Claude Work.app");
        sync_clone(&source, &clone).unwrap();
        let marker = clone.join("Contents/marker");
        fs::write(&marker, "keep").unwrap();
        assert_eq!(sync_clone(&source, &clone).unwrap(), SyncOutcome::UpToDate);
        assert!(marker.is_file());
    }

    #[test]
    fn version_change_replaces_clone_without_leftovers() {
        let tmp = tempfile::tempdir().unwrap();
        let source = fake_app(&tmp.path().join("Claude.app"), "1.2.3", "456");
        let clone = tmp.path().join("Claude Work.app");
        sync_clone(&source, &clone).unwrap();
        fs::write(clone.join("Contents/marker"), "old").unwrap();

        fake_app(&source, "1.2.4", "457");
        assert_eq!(sync_clone(&source, &clone).unwrap(), SyncOutcome::Updated);
        assert_eq!(
            read_version(&clone).unwrap().short.as_deref(),
            Some("1.2.4")
        );
        assert!(!clone.join("Contents/marker").exists());
        let names: Vec<_> = fs::read_dir(tmp.path())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 2, "unexpected entries: {names:?}");
        assert!(names.contains(&"Claude Work.app".to_owned()));
    }

    #[test]
    fn build_number_alone_counts_as_a_change() {
        let tmp = tempfile::tempdir().unwrap();
        let source = fake_app(&tmp.path().join("Claude.app"), "1.2.3", "456");
        let clone = tmp.path().join("Claude Work.app");
        sync_clone(&source, &clone).unwrap();
        fake_app(&source, "1.2.3", "457");
        assert_eq!(sync_clone(&source, &clone).unwrap(), SyncOutcome::Updated);
    }

    #[test]
    fn clone_that_updated_itself_ahead_of_the_source_is_kept() {
        let tmp = tempfile::tempdir().unwrap();
        let source = fake_app(&tmp.path().join("Claude.app"), "18.35363.2", "18.35363.2");
        let clone = tmp.path().join("Claude Work.app");
        sync_clone(&source, &clone).unwrap();
        fake_app(&clone, "18.57950.2", "18.57950.2");
        assert_eq!(sync_clone(&source, &clone).unwrap(), SyncOutcome::UpToDate);
        assert_eq!(
            read_version(&clone).unwrap().build.as_deref(),
            Some("18.57950.2")
        );
    }

    #[test]
    fn build_numbers_compare_as_numbers_not_text() {
        let version = |build: &str| Version {
            short: None,
            build: Some(build.to_owned()),
        };
        assert!(version("18.100000.1").is_newer_than(&version("18.99999.9")));
        assert!(!version("18.9.0").is_newer_than(&version("18.10.0")));
        assert!(!version("abc").is_newer_than(&version("1")));
    }

    #[test]
    fn unreadable_clone_plist_is_rebuilt() {
        let tmp = tempfile::tempdir().unwrap();
        let source = fake_app(&tmp.path().join("Claude.app"), "1.2.3", "456");
        let clone = tmp.path().join("Claude Work.app");
        sync_clone(&source, &clone).unwrap();
        fs::remove_file(clone.join("Contents/Info.plist")).unwrap();
        assert_eq!(sync_clone(&source, &clone).unwrap(), SyncOutcome::Updated);
    }

    #[test]
    fn source_without_info_plist_is_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let source = tmp.path().join("Claude.app");
        fs::create_dir_all(source.join("Contents/MacOS")).unwrap();
        let clone = tmp.path().join("Claude Work.app");
        let err = sync_clone(&source, &clone).unwrap_err();
        assert!(err.to_string().contains("Info.plist"), "{err}");
        assert!(!clone.exists());
    }
}
