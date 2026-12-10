# Changelog

All notable changes to this project are documented here. Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow [SemVer](https://semver.org/).

## [Unreleased]

## [0.1.12] - 2026-12-10

### Added

- `cma login <name>`: signs in to one account with every other Claude closed, so the
  `claude://` sign-in link cannot land in another window. It lists the other running
  Claude apps, quits them after a confirmation (`--yes` skips it), opens the account, and
  reopens the others when you press Enter. It refuses to run from a shell inside a Claude
  app it would quit.

### Changed

- README: what the wrong-window risk is today (Claude drops a Google or SSO return the
  window did not start; an email sign-in link is not checked), and the Code tab note now
  describes the session copy of 0.1.11.

### Security

- Account folders created before 0.1.7 could be read by other users of the Mac until the
  next `cma add`. Any `cma` command now closes them (mode 700).
- Release pipeline: the build runs with a read-only token and a separate job publishes;
  every action is pinned to a commit; a tag must point at a commit on `main`; the tarball
  gets a build provenance attestation.

## [0.1.11] - 2026-12-10

### Fixed

- Since 0.1.9 the Code tab of an account's app showed "could not find the messages of this
  session" for every session started before: they are in `~/.claude/projects`, and the app
  now looks in the account's own config dir. The first `cma open` of an account now copies
  the sessions in `~/.claude/projects` into it, once, as APFS clones that take no extra
  disk. Session files the account already has are never replaced. From then on each account
  keeps its Code sessions apart.

## [0.1.10] - 2026-12-10

### Fixed

- `cma open` on an account that is already open printed a notice from macOS about
  environment variables that could not be set. It is expected there and no longer shown.

## [0.1.9] - 2026-12-10

### Changed

- Each account's Desktop app now starts with `CLAUDE_CONFIG_DIR` set to that account's Claude
  Code config dir. The app passes its environment to the Claude Code it runs for the Code
  tab, which until now kept sessions and config in `~/.claude`, shared by every account and
  by Claude.app itself. Sign-ins were already separate: the app gives its own account's token
  to that Claude Code. Code tab sessions from before this version stay in `~/.claude`, so
  the account's app may no longer be able to resume them. Takes effect the next time the account's app starts.

## [0.1.8] - 2026-12-10

### Fixed

- `cma add` on an account that is open no longer replaces its app while it runs: it redraws
  the icon and says the app is brought up to date at the next start.
- A launch now keeps other launches of the same account waiting until Claude shows up, for
  up to 20 seconds instead of 5, and reports an error when it does not.
- The guard corrects an account up to three times in 20 seconds before it pauses. With one,
  a second relaunch by Claude's updater stayed on the default profile for the rest of the
  20 seconds.

## [0.1.7] - 2026-12-10

### Fixed

- Opening an account while its app runs no longer replaces the app under it when Claude.app
  is newer: the window only comes to the front. The app is brought up to date at its next start.
- Opening an account while its app was quitting could start it on the default profile, the one
  Claude.app uses. It now always starts on the account's own data folder.
- Two quick clicks on the launcher, or `cma open` right as the guard reopened the account,
  could start the account twice. One launch per account now runs at a time.
- After Claude updated itself inside an account's app, the account's Dock icon went back to
  Claude's own and stayed that way. It is drawn again the next time the account is opened.
- When the guard could not bring an account's app up to date (Claude.app missing, a copy
  failure), it ended the wrong instance and left the account closed. It now reopens the app
  it has.
- `cma open` and the launcher now end an instance of the account's app that runs without
  its data folder before opening the account, as the guard does. Before, they brought that
  window to the front.
- A stuck `cma open` can no longer stop the guard: it waits at most 15 seconds for another
  launch of the same account.
- The guard no longer ends and reopens one account in a loop: after a correction it leaves
  that account alone for 20 seconds and logs once that it will retry.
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

[Unreleased]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.12...HEAD
[0.1.12]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/tiagovilasboas/claude-multi-account/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/tiagovilasboas/claude-multi-account/releases/tag/v0.1.0
