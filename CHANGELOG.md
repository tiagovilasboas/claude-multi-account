# Changelog

All notable changes to this project are documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [SemVer](https://semver.org/).

## [Unreleased]

## [0.1.0] - 2026-12-09

### Added
- Homebrew: `brew install tiagovilasboas/tap/claude-multi-account`. Launchers point at `<prefix>/bin/cma`, so they survive `brew upgrade`.
- The tinted icon starts from Claude's icon as macOS draws it (glass rim, light, shadow) and keeps its shading, so it looks like a standard Mac icon.
- README cover: a Mac with two accounts open side by side and one Dock icon per account, with a phone cut (`docs/art/cover`).
- `cma add`, `open`, `code`, `list`, `remove`, `shell-init`.

### Fixed
- The glass rim of the tinted icon no longer turns white on dark shades: the star is told apart by whiteness, and macOS's light is laid on the new shade as the glass does, matching the rim of Apple's own dark icons.
- A test that sets a Finder icon no longer fails when other tests spawn processes.
- Per-account APFS clone of Claude.app with its icon recoloured in a graphite-to-white shade as a Finder custom icon, so the running window shows the account in the Dock and Cmd-Tab. The clone refreshes when Claude.app updates.
- Per-account Claude Code config (`CLAUDE_CONFIG_DIR`) with the shared setup linked from `~/.claude`.
