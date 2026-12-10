// Copyright (c) 2026 Tiago Vilas Boas.
// SPDX-License-Identifier: MIT

use super::*;
use crate::account::Color;

fn name(s: &str) -> AccountName {
    s.parse().unwrap()
}

#[test]
fn links_only_present_allowlisted_items() {
    let tmp = tempfile::tempdir().unwrap();
    let layout = Layout::new(tmp.path());
    let shared = layout.shared_claude_dir();
    fs::create_dir_all(shared.join("skills")).unwrap();
    fs::write(shared.join("CLAUDE.md"), "x").unwrap();
    fs::write(shared.join(".credentials.json"), "secret").unwrap();
    fs::create_dir_all(shared.join("projects")).unwrap();
    fs::write(shared.join("history.jsonl"), "h").unwrap();

    let work = name("work");
    prepare(&layout, &work).unwrap();
    let dir = layout.code_config_dir(&work);
    assert_eq!(
        fs::read_link(dir.join("CLAUDE.md")).unwrap(),
        shared.join("CLAUDE.md")
    );
    assert_eq!(
        fs::read_link(dir.join("skills")).unwrap(),
        shared.join("skills")
    );
    assert!(fs::symlink_metadata(dir.join("agents")).is_err());
    for private in [".credentials.json", "projects", "history.jsonl"] {
        assert!(
            fs::symlink_metadata(dir.join(private)).is_err(),
            "{private}"
        );
    }
}

#[test]
fn prepare_is_idempotent() {
    let tmp = tempfile::tempdir().unwrap();
    let layout = Layout::new(tmp.path());
    let shared = layout.shared_claude_dir();
    fs::create_dir_all(&shared).unwrap();
    fs::write(shared.join("settings.json"), "{}").unwrap();
    let work = name("work");
    prepare(&layout, &work).unwrap();
    prepare(&layout, &work).unwrap();
    let link = layout.code_config_dir(&work).join("settings.json");
    assert_eq!(fs::read_link(link).unwrap(), shared.join("settings.json"));
}

#[test]
fn customised_item_is_left_alone() {
    let tmp = tempfile::tempdir().unwrap();
    let layout = Layout::new(tmp.path());
    let shared = layout.shared_claude_dir();
    fs::create_dir_all(&shared).unwrap();
    fs::write(shared.join("CLAUDE.md"), "shared").unwrap();
    let work = name("work");
    let dir = layout.code_config_dir(&work);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("CLAUDE.md"), "mine").unwrap();
    prepare(&layout, &work).unwrap();
    let meta = fs::symlink_metadata(dir.join("CLAUDE.md")).unwrap();
    assert!(!meta.file_type().is_symlink());
    assert_eq!(fs::read_to_string(dir.join("CLAUDE.md")).unwrap(), "mine");
}

#[test]
fn command_sets_config_dir() {
    let tmp = tempfile::tempdir().unwrap();
    let layout = Layout::new(tmp.path());
    let work = name("work");
    let args = [OsString::from("--help")];
    let cmd = command(&layout, &work, &args);
    assert_eq!(cmd.get_program(), "claude");
    assert_eq!(cmd.get_args().collect::<Vec<_>>(), ["--help"]);
    let env = cmd
        .get_envs()
        .find(|(k, _)| *k == "CLAUDE_CONFIG_DIR")
        .and_then(|(_, v)| v)
        .unwrap();
    assert_eq!(Path::new(env), layout.code_config_dir(&work));
}

#[test]
fn shell_init_quotes_binary_path() {
    let accounts = [
        Account {
            name: name("work"),
            color: Color::Graphite,
        },
        Account {
            name: name("home-2"),
            color: Color::Yellow,
        },
    ];
    let out = shell_init(&accounts, Path::new("/opt/it's/cma"));
    let lines: Vec<_> = out.lines().collect();
    assert_eq!(
        lines[0],
        "# claude-multi-account: eval \"$(cma shell-init)\""
    );
    assert_eq!(
        lines[1],
        r"alias claude-work='/opt/it'\''s/cma code work --'"
    );
    assert_eq!(
        lines[2],
        r"alias claude-home-2='/opt/it'\''s/cma code home-2 --'"
    );
    assert_eq!(lines.len(), 3);
}
