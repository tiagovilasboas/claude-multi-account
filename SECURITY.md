# Security Policy

## Supported versions

| Version | Supported |
| ------- | --------- |
| 0.1.x   | ✅        |

## Reporting a vulnerability

**Do not open a public issue.** Report it privately through GitHub:
[Security → Report a vulnerability](https://github.com/tiagovilasboas/claude-multi-account/security/advisories/new).

Include what is affected, how to reproduce it, and the impact you see. You get an acknowledgement within 48 hours and updates on the fix.

## What cma touches

- It **never** reads, copies, links or sends Claude credentials, tokens, chats or history.
- It makes **no network requests** and has no telemetry.
- It writes only under `~/.claude-accounts/`, `~/Applications/Claude <Name>.app` and one login item, `~/Library/LaunchAgents/com.github.tiagovilasboas.cma.guard.plist`, and symlinks an allowlist of setup files (see [PRIVACY.md](PRIVACY.md)).
- It **never modifies** the signed files of `Claude.app`. The per-account icon is a Finder custom icon on an APFS clone.

- The login item runs `cma guard` while an account exists. It reads the process list and force-quits (`kill -9`) one kind of process only: an account's own app clone that was started without that account's data folder. It then reopens the account. It never touches the original `Claude.app` or any other app. Its log, `~/.claude-accounts/guard.log`, holds account names and process ids.
- `cma login <name>` asks the other running Claude apps to quit (`kill -TERM`, the same as Cmd-Q) so a sign-in link cannot land in them. It lists them and waits for your confirmation first, unless you pass `--yes`, and reopens them afterwards.
- Account folders are created readable by you only (mode 700).
- The clone passes `codesign --verify`, so Claude runs with Anthropic's signature. `codesign --verify --strict` reports the custom icon as extra Finder information; the signed files themselves are unchanged.

A change that breaks any of these is a security bug.
