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
- It writes only under `~/.claude-accounts/` and `~/Applications/Claude <Name>.app`, and symlinks an allowlist of setup files (see [PRIVACY.md](PRIVACY.md)).
- It **never modifies** the signed files of `Claude.app`. The per-account icon is a Finder custom icon on an APFS clone.

A change that breaks any of these is a security bug.
