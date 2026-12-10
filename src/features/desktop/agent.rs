// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

//! The login item that keeps `cma guard` running: a per-user launchd agent.

use std::fs;
use std::path::Path;
use std::process::Command;

use anyhow::{ensure, Context, Result};

use super::launcher::xml_escape;

pub const LABEL: &str = "com.github.tiagovilasboas.cma.guard";
const LAUNCHCTL: &str = "/bin/launchctl";
const ID: &str = "/usr/bin/id";

/// Writes the agent and starts it, unless the same agent is already written and loaded.
/// The file names this cma version, so the first command after an upgrade finds it changed
/// and restarts the guard; otherwise the old code would keep running until the next login.
pub fn ensure_running(plist: &Path, cma_bin: &Path, log: &Path) -> Result<()> {
    let changed = write_if_changed(plist, &plist_xml(cma_bin, log))?;
    if !changed && is_loaded() {
        return Ok(());
    }
    let domain = gui_domain()?;
    // Not loaded yet is the usual case; bootout then fails and that is fine.
    let _ = launchctl(&["bootout", &format!("{domain}/{LABEL}")]);
    let status = launchctl(&["bootstrap", &domain, &plist.to_string_lossy()])?;
    ensure!(status, "launchctl could not start {}", plist.display());
    Ok(())
}

pub fn is_loaded() -> bool {
    gui_domain()
        .and_then(|domain| launchctl(&["print", &format!("{domain}/{LABEL}")]))
        .unwrap_or(false)
}

/// Stops the agent and deletes its file; a missing agent is fine.
pub fn remove(plist: &Path) -> Result<()> {
    if let Ok(domain) = gui_domain() {
        let _ = launchctl(&["bootout", &format!("{domain}/{LABEL}")]);
    }
    super::bundle::remove_path(plist)
}

/// True when the file was written, false when it already held `xml`.
fn write_if_changed(plist: &Path, xml: &str) -> Result<bool> {
    if fs::read_to_string(plist).is_ok_and(|found| found == xml) {
        return Ok(false);
    }
    let parent = plist.parent().unwrap_or(Path::new("."));
    fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    fs::write(plist, xml).with_context(|| format!("writing {}", plist.display()))?;
    Ok(true)
}

fn plist_xml(cma_bin: &Path, log: &Path) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{LABEL}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{bin}</string>
		<string>guard</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>KeepAlive</key>
	<true/>
	<key>ProcessType</key>
	<string>Background</string>
	<key>EnvironmentVariables</key>
	<dict>
		<key>CMA_VERSION</key>
		<string>{version}</string>
	</dict>
	<key>StandardErrorPath</key>
	<string>{log}</string>
</dict>
</plist>
"#,
        bin = xml_escape(&cma_bin.to_string_lossy()),
        log = xml_escape(&log.to_string_lossy()),
        version = env!("CARGO_PKG_VERSION"),
    )
}

/// launchd's name for this user's login session: `gui/<uid>`.
fn gui_domain() -> Result<String> {
    let out = Command::new(ID)
        .arg("-u")
        .output()
        .with_context(|| format!("running {ID}"))?;
    ensure!(out.status.success(), "id -u exited with {}", out.status);
    Ok(format!(
        "gui/{}",
        String::from_utf8_lossy(&out.stdout).trim()
    ))
}

fn launchctl(args: &[&str]) -> Result<bool> {
    let out = Command::new(LAUNCHCTL)
        .args(args)
        .output()
        .with_context(|| format!("running {LAUNCHCTL}"))?;
    Ok(out.status.success())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plist_runs_cma_guard_at_login_and_keeps_it_alive() {
        let xml = plist_xml(
            Path::new("/opt/homebrew/bin/cma"),
            Path::new("/h/guard.log"),
        );
        assert!(xml.contains("<string>/opt/homebrew/bin/cma</string>\n\t\t<string>guard</string>"));
        assert!(xml.contains("<key>RunAtLoad</key>\n\t<true/>"));
        assert!(xml.contains("<key>KeepAlive</key>\n\t<true/>"));
        assert!(xml.contains(LABEL));
    }

    #[test]
    fn plist_names_this_version_so_an_upgrade_changes_it() {
        let xml = plist_xml(Path::new("/b/cma"), Path::new("/h/guard.log"));
        let version = env!("CARGO_PKG_VERSION");
        assert!(xml.contains(&format!(
            "<key>CMA_VERSION</key>\n\t\t<string>{version}</string>"
        )));
    }

    #[test]
    fn plist_escapes_paths() {
        let xml = plist_xml(Path::new("/a&b/cma"), Path::new("/h/<x>.log"));
        assert!(xml.contains("/a&amp;b/cma"));
        assert!(xml.contains("/h/&lt;x&gt;.log"));
    }

    #[test]
    fn write_if_changed_writes_once() {
        let tmp = tempfile::tempdir().unwrap();
        let plist = tmp.path().join("Library/LaunchAgents/agent.plist");
        assert!(write_if_changed(&plist, "one").unwrap());
        assert!(!write_if_changed(&plist, "one").unwrap());
        assert!(write_if_changed(&plist, "two").unwrap());
        assert_eq!(fs::read_to_string(&plist).unwrap(), "two");
    }
}
