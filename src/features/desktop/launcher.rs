// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! The launcher app per account: a small bundle pinned in the Dock that runs `cma launch <name>`.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use anyhow::{ensure, Context, Result};

use super::bundle::{partial_sibling, remove_path};
use crate::account::Account;

/// Only bundles whose script carries this line are overwritten or removed.
const MARKER: &str = "# claude-multi-account launcher";
const SCRIPT: &str = "Contents/MacOS/launcher";

pub fn write_bundle(launcher: &Path, account: &Account, cma_bin: &Path) -> Result<()> {
    ensure!(
        !exists(launcher) || is_ours(launcher),
        "{} exists and was not made by cma; not overwriting it",
        launcher.display()
    );
    let parent = launcher.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    let partial = partial_sibling(launcher)?;
    remove_path(&partial)?;
    if let Err(err) = build(&partial, account, cma_bin) {
        let _ = remove_path(&partial);
        return Err(err);
    }
    remove_path(launcher)?;
    fs::rename(&partial, launcher)
        .with_context(|| format!("moving launcher to {}", launcher.display()))
}

pub fn remove_bundle(launcher: &Path) -> Result<()> {
    if !exists(launcher) {
        return Ok(());
    }
    ensure!(
        is_ours(launcher),
        "{} was not made by cma; not removing it",
        launcher.display()
    );
    remove_path(launcher)
}

fn build(bundle: &Path, account: &Account, cma_bin: &Path) -> Result<()> {
    let macos = bundle.join("Contents/MacOS");
    fs::create_dir_all(&macos).with_context(|| format!("creating {}", macos.display()))?;
    fs::write(bundle.join("Contents/Info.plist"), info_plist(account))
        .context("writing Info.plist")?;
    let script = bundle.join(SCRIPT);
    fs::write(&script, launch_script(account, cma_bin)).context("writing launcher script")?;
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755))
        .context("making launcher executable")?;
    Ok(())
}

fn launch_script(account: &Account, cma_bin: &Path) -> String {
    format!(
        "#!/bin/sh\n{MARKER}\nexec {} launch {}\n",
        sh_quote(&cma_bin.to_string_lossy()),
        sh_quote(account.name.as_str()),
    )
}

fn info_plist(account: &Account) -> String {
    let name = xml_escape(&format!("Claude {}", account.name.display()));
    let id = xml_escape(&format!(
        "io.github.tiagovilasboas.cma.{}",
        account.name.as_str()
    ));
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>CFBundleName</key>
	<string>{name}</string>
	<key>CFBundleDisplayName</key>
	<string>{name}</string>
	<key>CFBundleIdentifier</key>
	<string>{id}</string>
	<key>CFBundleExecutable</key>
	<string>launcher</string>
	<key>CFBundlePackageType</key>
	<string>APPL</string>
	<key>LSUIElement</key>
	<true/>
</dict>
</plist>
"#
    )
}

/// Single-quotes `text` for `sh`, escaping embedded quotes as `'\''`.
fn sh_quote(text: &str) -> String {
    format!("'{}'", text.replace('\'', "'\\''"))
}

pub(super) fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn exists(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok()
}

fn is_ours(launcher: &Path) -> bool {
    fs::read_to_string(launcher.join(SCRIPT))
        .is_ok_and(|text| text.lines().any(|line| line == MARKER))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::account::{AccountName, Color};
    use std::process::Command;

    fn account(name: &str) -> Account {
        Account {
            name: name.parse::<AccountName>().unwrap(),
            color: Color::Graphite,
        }
    }

    fn read(path: &Path) -> String {
        fs::read_to_string(path).unwrap()
    }

    #[test]
    fn writes_bundle_that_runs_cma_launch() {
        let tmp = tempfile::tempdir().unwrap();
        let launcher = tmp.path().join("Applications/Claude Work.app");
        write_bundle(&launcher, &account("work"), Path::new("/opt/cma bin/cma")).unwrap();

        let plist = read(&launcher.join("Contents/Info.plist"));
        assert!(plist.contains("<string>Claude Work</string>"), "{plist}");
        assert!(plist.contains("<string>io.github.tiagovilasboas.cma.work</string>"));
        assert!(plist.contains("<key>LSUIElement</key>\n\t<true/>"));
        assert!(plist.contains("<string>APPL</string>"));
        assert!(!plist.contains("CFBundleIconFile"));

        let script = launcher.join(SCRIPT);
        let text = read(&script);
        assert!(text.starts_with("#!/bin/sh\n"));
        assert!(text.contains(&format!("\n{MARKER}\n")));
        assert!(
            text.contains("exec '/opt/cma bin/cma' launch 'work'\n"),
            "{text}"
        );
        let mode = fs::metadata(&script).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o755);
        Command::new("/bin/sh")
            .arg("-n")
            .arg(&script)
            .status()
            .unwrap();
    }

    #[test]
    fn rewriting_our_bundle_replaces_it() {
        let tmp = tempfile::tempdir().unwrap();
        let launcher = tmp.path().join("Claude Work.app");
        write_bundle(&launcher, &account("work"), Path::new("/old/cma")).unwrap();
        write_bundle(&launcher, &account("work"), Path::new("/new/cma")).unwrap();
        let text = read(&launcher.join(SCRIPT));
        assert!(text.contains("exec '/new/cma' launch 'work'"));
        assert!(!text.contains("/old/cma"));
        assert!(!tmp.path().join(".Claude Work.app.partial").exists());
    }

    #[test]
    fn refuses_to_overwrite_a_foreign_bundle() {
        let tmp = tempfile::tempdir().unwrap();
        let launcher = tmp.path().join("Claude Work.app");
        fs::create_dir_all(launcher.join("Contents/MacOS")).unwrap();
        fs::write(launcher.join(SCRIPT), "#!/bin/sh\necho theirs\n").unwrap();
        let err = write_bundle(&launcher, &account("work"), Path::new("/x/cma")).unwrap_err();
        assert!(err.to_string().contains("not made by cma"), "{err}");
        assert_eq!(read(&launcher.join(SCRIPT)), "#!/bin/sh\necho theirs\n");
    }

    #[test]
    fn remove_missing_launcher_is_ok() {
        let tmp = tempfile::tempdir().unwrap();
        remove_bundle(&tmp.path().join("Claude Work.app")).unwrap();
    }

    #[test]
    fn remove_deletes_our_bundle_only() {
        let tmp = tempfile::tempdir().unwrap();
        let ours = tmp.path().join("Claude Work.app");
        write_bundle(&ours, &account("work"), Path::new("/x/cma")).unwrap();
        remove_bundle(&ours).unwrap();
        assert!(!ours.exists());

        let foreign = tmp.path().join("Claude Home.app");
        fs::create_dir_all(foreign.join("Contents/MacOS")).unwrap();
        fs::write(foreign.join(SCRIPT), "echo hi\n").unwrap();
        let err = remove_bundle(&foreign).unwrap_err();
        assert!(err.to_string().contains("not made by cma"), "{err}");
        assert!(foreign.join(SCRIPT).is_file());
    }

    #[test]
    fn sh_quote_escapes_single_quotes() {
        assert_eq!(sh_quote("/a/b"), "'/a/b'");
        assert_eq!(sh_quote("it's"), r"'it'\''s'");
        assert_eq!(sh_quote("$(rm -rf x)"), "'$(rm -rf x)'");
    }

    #[test]
    fn xml_escape_covers_markup_characters() {
        assert_eq!(
            xml_escape(r#"a&b<c>"d"'e'"#),
            "a&amp;b&lt;c&gt;&quot;d&quot;&apos;e&apos;"
        );
        assert_eq!(xml_escape("plain"), "plain");
    }
}
