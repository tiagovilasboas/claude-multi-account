# Agent instructions: claude-multi-account

Read by AI coding agents (Claude Code, Codex, Cursor and others) working in this repository.

- **What it is:** `cma`, a Rust CLI for macOS that runs several Claude accounts side by side (Desktop and Code), each with its own sign-in and Dock icon. Unofficial; not affiliated with Anthropic. Author: Tiago Vilas Boas. MIT.
- **Gate:** run `make check` before calling a change done. CI runs the same on macOS.
- **Layering:** `account` imports no feature; a feature imports `account` only; `commands` only wires. Logic in two features is a defect.
- **Never:** read, copy, link or log credentials, tokens, chats or history; modify `Claude.app`'s signed files; add network access or telemetry; touch the real home in tests.
- **Files:** about 300 lines max, no `utils`/`helpers`; keep the copyright header on every Rust file.
- **Shared setup allowlist** lives in `src/features/code/mod.rs`. Widening it is a privacy decision: say so in the PR.
- **Public identity:** credit only "Tiago Vilas Boas".
- Details: [CONTRIBUTING.md](CONTRIBUTING.md), [PRIVACY.md](PRIVACY.md), [SECURITY.md](SECURITY.md).
