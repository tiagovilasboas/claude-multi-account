# Contributing to claude-multi-account

Thanks for helping. `cma` stays small on purpose: one binary that lets one Mac run several Claude accounts, each with its own sign-in and Dock icon.

## What gets accepted

- Fixes, and features with a real pain behind them, in scope: Claude Desktop and Claude Code accounts on macOS.
- **Out of scope:** anything that reads or moves credentials, edits `Claude.app`'s signed files, gets around Anthropic's usage limits or account rules, adds network access or telemetry, or adds a background process.
- **Size:** one subject per PR, about 400 lines of code at most (tests don't count). Bigger: split it, or explain why it can't be.
- **Issue first** for new commands or behaviour changes. Bug fixes and docs can go straight to a PR.
- **AI-assisted contributions are welcome**, but you own every line you submit. Small, understood changes merge fast.

## Setup

Needs macOS, Rust (stable) and [lefthook](https://github.com/evilmartians/lefthook).

```bash
git clone https://github.com/tiagovilasboas/claude-multi-account.git
cd claude-multi-account
make hooks   # fmt + clippy on commit, `make check` on push
make check   # the same gate as CI
```

## Code rules

- **Layering:** `src/account` is the domain and imports no feature. Each `src/features/<x>` imports `account` only, never another feature. `src/commands` wires features into the CLI and holds no rules of its own.
- **Small files:** about 300 lines and 10 functions per file; no `utils`/`helpers` modules. Split by what the code does.
- **Tests:** every behaviour gets a unit test, and tests use a temp home (`Layout::new(tempdir)`), never your real one. Risky code (deleting, linking, quoting, parsing) needs a regression test.
- **Headers:** every Rust file starts with `// Copyright (c) 2026 Tiago Vilas Boas.` and `// SPDX-License-Identifier: MIT`.
- **Commits:** English, imperative mood.

## License

By contributing you license your work under the [MIT License](LICENSE).
