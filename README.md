# claude-multi-account

[![ci](https://github.com/tiagovilasboas/claude-multi-account/actions/workflows/ci.yml/badge.svg)](https://github.com/tiagovilasboas/claude-multi-account/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) ![macOS](https://img.shields.io/badge/platform-macOS-lightgrey)

**English** · [Português](README.pt-BR.md)

<picture>
  <source media="(prefers-color-scheme: dark) and (max-width: 600px)" srcset="docs/art/cover/cover-phone-dark.webp">
  <source media="(prefers-color-scheme: dark)" srcset="docs/art/cover/cover-dark.webp">
  <source media="(max-width: 600px)" srcset="docs/art/cover/cover-phone-light.webp">
  <img src="docs/art/cover/cover-light.webp" width="1280" alt="Burin-style engraving: a steel rail like a Dock holds metal tiles shaped like app icons. The first tile is clay orange, the original; the next ones step from dark graphite to near white. A robotic hand slides a new blank tile onto the rail while fine orange lines arc from the original to it, copying it.">
</picture>

**Run several Claude accounts side by side on one Mac: Claude Desktop and Claude Code, each account with its own sign-in and its own Dock icon.**

One small Rust binary (`cma`). No Node, no Electron of its own, no background process. It opens the real Claude app, so Claude runs exactly as fast as it always does.

> **Unofficial.** Not affiliated with or endorsed by Anthropic. Use it only with accounts you are entitled to use; it is not a way around usage limits or account sharing rules.

```
cma add work --color graphite
cma add clients --color silver
```

```
Dock:      Claude        Claude ⚫ Work      Claude ⚪ Clients
Terminal:  claude        claude-work         claude-clients
```

## Why I built it

I use Claude with more than one account: my personal plan and others for work. Signing out and in all day, losing the open chats and the Claude Code login each time, was the problem. `cma` keeps each account in its own window, with its own icon, signed in for good.

**Who it is for:** people who keep separate accounts for personal and work, for different clients or companies, or for different plans they already pay for. It does not merge accounts or move usage between them: each account keeps its own plan and its own limits.

### What it covers

- **Claude Desktop per account:** its own window, sign-in and chats, open at the same time as the others.
- **Claude Code per account:** its own sign-in, through `cma code <name>` or `claude-<name>`.
- **One icon per account** in the Dock and Cmd-Tab, from graphite to white; your default Claude stays orange.
- **One setup for every account:** skills, agents, commands, hooks, plugins, `settings.json` and `CLAUDE.md` come from your `~/.claude`.
- **Claude updates:** each account's copy refreshes itself the next time you open it.

### What it does not do

- It does not merge accounts, pool usage or raise any plan's limits.
- It does not share or copy sign-ins between accounts, or between people.
- It does not run on Windows or Linux yet.

## Why another one

Other tools do part of this. `cma` does it all in one account model:

| | Desktop per account | Running window shows the account's icon | Claude Code per account | One shared setup (skills, agents, CLAUDE.md), separate sign-ins | Install |
|---|---|---|---|---|---|
| **claude-multi-account** | ✅ | ✅ | ✅ | ✅ linked from `~/.claude` | one binary |
| claude-multi-desktop | ✅ | launcher only | one sign-in for all | shared, but one account | brew / npm |
| claude-multiprofile | ✅ | ✅ | ✅ | copied, drifts | Node 18+ |

- **The icon follows the window.** Each account runs an APFS clone of `Claude.app` (copy-on-write: instant and takes no extra disk) with Claude's icon recoloured in your shade (graphite to white) as a Finder custom icon. The Dock and Cmd-Tab show it while the window is open, not only on a launcher. The signed files inside the bundle are not touched, so Gatekeeper still accepts Anthropic's signature.
- **Updates keep working.** Every launch compares the clone with `/Applications/Claude.app`. When Claude has updated, the clone is cloned again and the icon redrawn.
- **One account = Desktop + Code.** `cma add work` also gives Claude Code its own config dir (`CLAUDE_CONFIG_DIR`), so `claude-work` signs in separately. Your skills, agents, commands, hooks, plugins, `settings.json` and `CLAUDE.md` are symlinked from `~/.claude`: change them once, every account sees it. Credentials, history and sessions are never shared.

## Install

```bash
cargo install --git https://github.com/tiagovilasboas/claude-multi-account
```

Needs macOS and Claude Desktop in `/Applications` (or `~/Applications`). Claude Code is optional.

## Use

```bash
cma add work --color graphite     # launcher in ~/Applications, clone, Code config
cma open work                # opens Claude Desktop for that account: sign in once
cma code work                # Claude Code on that account: run /login once
eval "$(cma shell-init)"     # adds claude-work, claude-clients... (put it in ~/.zshrc)
cma list                     # accounts and which windows are open
cma remove work              # takes it off the Dock, keeps its sign-ins
cma remove work --delete-data
```

Shades, dark to light: graphite, charcoal, slate, steel, ash, silver, mist, white. Drag `~/Applications/Claude Work.app` to the Dock.

## How it works

```text
~/.claude-accounts/work/account.toml          name and colour
~/.claude-accounts/work/Claude Work.app       APFS clone of Claude.app + tinted icon
~/.claude-accounts/work/desktop/              Desktop sign-in and chats (--user-data-dir)
~/.claude-accounts/work/code/                 Claude Code config (CLAUDE_CONFIG_DIR)
                       code/skills -> ~/.claude/skills   (and the rest of the shared setup)
~/Applications/Claude Work.app                launcher: runs `cma launch work`
```

`cma launch` refreshes the clone if needed, then runs `open -n -a <clone> --args --user-data-dir=<desktop>`. Electron's `--user-data-dir` is what keeps each account's sign-in apart.

Code layout: `src/account` is the domain (names, colours, paths, the folder registry). `src/features/{desktop,code,icon}` each do one thing and depend only on `account`. `src/commands` wires them into the CLI.

## Known limits

- **Sign in with one Claude window open.** Desktop sign-in returns through a `claude://` link; with two windows open, macOS may hand it to the wrong one.
- **The window title still says "Claude".** It comes from the signed bundle; changing it would break the signature. The icon shade is how you tell accounts apart.
- **Pin the launcher, not the clone.** Opening the clone directly starts it without its data folder, on your default account.
- **MCP servers are per account.** Claude Code keeps them in `.claude.json`, which carries account state, so `cma` does not share it.
- `CLAUDE_CONFIG_DIR` and `--user-data-dir` work today but are not documented by Anthropic as multi-account features; a Claude update could change them.

## Develop

```bash
make hooks   # once: lefthook runs fmt + clippy on commit, `make check` on push
make check   # fmt, clippy -D warnings, tests: the same gate as CI
```

## Credits

Ideas from [claude-multi-desktop](https://github.com/jackson-cmd/claude-multi-desktop), [claude-multiprofile](https://github.com/jmdarre-v/claude-multiprofile) and [duplex](https://github.com/bnimit/duplex), all MIT. No code was copied.

## License

MIT © Tiago Vilas Boas
