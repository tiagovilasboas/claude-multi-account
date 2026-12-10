# Changelog

All notable changes to this project are documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [SemVer](https://semver.org/).

## [Unreleased]

### Fixed

- `cma remove --delete-data` asks for confirmation before it removes anything. Answering no
  used to leave the account without its launcher and app.
- `cma remove` also refuses while the account's app runs without its data folder.
- `cma list | head` no longer aborts with "Broken pipe".
- A `cma` built in a source tree (`target/debug`, `target/release`) no longer makes itself
  the login item.

### Security

- Account folders are created for the owner only (mode 700), and existing ones are tightened
  by the next `cma add <name>`.
- SECURITY.md and PRIVACY.md now list the guard's login item, its log, what it force-quits,
  and that shared settings, hooks and plugins are one setup across accounts.

## [0.1.6] - 2026-12-10

### Fixed

- After an upgrade the guard kept running the old version until the next login. The first
  `cma` command after an upgrade now restarts it.

## [0.1.5] - 2026-12-10

### Fixed

- The guard now installs itself: every `cma` command keeps it running while an account
  exists, so upgrading needs no extra step. Before, only `cma add` and `cma open` did.
- Opening an account that is already open brings its window to the front. It used to start
  a second Claude on the same data folder, which the guard could also do right after it
  corrected a wrong launch.

## [0.1.4] - 2026-12-10

### Changed

- New icon colours: blue, cyan, green, yellow, graphite, slate and white replace the
  graphite-to-white scale of greys. On a dark Dock the greys blended into the background or
  looked washed out. Accounts saved with an old grey keep working: charcoal and steel are read
  as slate; ash, silver and mist as white. Run `cma add <name> --color <colour>` to pick another.

### Fixed

- A dark star on a light icon (yellow, white) had a light, jagged fringe around it.

## [0.1.3] - 2026-12-10

### Fixed

- Two windows could end up on the same account. Claude's updater relaunches an account's
  app without its data folder, and so does opening the app clone directly; the app then ran
  on the default Claude profile. A guard (`cma guard`, a login item installed by `cma add`
  and `cma open`) now ends such an instance and reopens the account on its own folder.
  `cma list` warns when the guard is not running.

## [0.1.2] - 2026-12-10

### Fixed

- Opening an account no longer downgrades its app. When the account's copy of Claude had
  updated itself before Claude.app did, `cma` replaced it with the older Claude.app, even
  while it was running. A copy that is newer than Claude.app is now kept.

## [0.1.1] - 2026-12-09

### Fixed

- Account icons looked smaller than other apps in the Dock. The icon is now captured from
  macOS at each size it is stored in (16 to 1024) instead of once at 1024 and scaled down,
  which faded the rim and dropped the shadow at Dock sizes.
- The launcher in `~/Applications` had a blank app icon in the Dock, Spotlight and Launchpad.
  It now carries the account's icon, like the running app.
- At 16 and 32px (lists, Spotlight rows) the icon's soft edge and shadow turned white.

## [0.1.0] - 2026-12-09

First release. macOS only.

### Added
- `cma add`, `open`, `code`, `list`, `remove`, `shell-init`.
- Per-account APFS clone of Claude.app with its icon recoloured in a graphite-to-white shade as a Finder custom icon, so the running window shows the account in the Dock and Cmd-Tab. The clone refreshes when Claude.app updates.
- The tinted icon starts from Claude's icon as macOS draws it and keeps its glass rim, light and shadow, matching Apple's own icons.
- Per-account Claude Code config (`CLAUDE_CONFIG_DIR`) with the shared setup linked from `~/.claude`.
- Homebrew: `brew install tiagovilasboas/tap/claude-multi-account`. Launchers point at `<prefix>/bin/cma`, so they survive `brew upgrade`.
- Release builds: a universal (Apple silicon and Intel) binary attached to each GitHub release.
- README cover: a Mac with two accounts open side by side and one Dock icon per account, with a phone cut (`docs/art/cover`).

[Unreleased]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.6...HEAD
[0.1.6]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/tiagovilasboas/claude-multi-account/releases/tag/v0.1.0
