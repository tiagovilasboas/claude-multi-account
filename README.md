# claude-multi-account

[![ci](https://github.com/tiagovilasboas/claude-multi-account/actions/workflows/ci.yml/badge.svg)](https://github.com/tiagovilasboas/claude-multi-account/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) ![macOS](https://img.shields.io/badge/platform-macOS-lightgrey)

**English** · [Português](README.pt-BR.md)

<picture>
  <source media="(max-width: 600px)" srcset="docs/art/cover/cover-phone.webp">
  <img src="docs/art/cover/cover.webp" width="1280" alt="A Mac with two Claude Desktop windows open side by side, Personal and Work, each with its own icon in the title bar; a terminal runs claude-work; the Dock shows four Claude icons: the default orange one, then blue, green and yellow, one per account.">
</picture>

*Unofficial · not affiliated with Anthropic*

**Run several Claude accounts side by side on one Mac: Claude Desktop and Claude Code, each account with its own sign-in and its own Dock icon.**

One small Rust binary (`cma`). No Node, no Electron of its own. Its only background process is a small guard that keeps each account on its own data folder. It opens the real Claude app, so Claude runs exactly as fast as it always does.

> **Unofficial.** Not affiliated with or endorsed by Anthropic. Use it only with accounts you are entitled to use; it is not a way around usage limits or account sharing rules.

```
cma add work --color blue
cma add clients --color green
```

```
Dock:      Claude        Claude 🔵 Work      Claude 🟢 Clients
Terminal:  claude        claude-work         claude-clients
```

## Why I built it

I use Claude with more than one account: my personal plan and others for work. Signing out and in all day, losing the open chats and the Claude Code login each time, was the problem. `cma` keeps each account in its own window, with its own icon, signed in for good.

**Who it is for:** people who keep separate accounts for personal and work, for different clients or companies, or for different plans they already pay for. It does not merge accounts or move usage between them: each account keeps its own plan and its own limits.

### What it covers

- **Claude Desktop per account:** its own window, sign-in and chats, open at the same time as the others.
- **Claude Code per account:** its own sign-in, through `cma code <name>` or `claude-<name>`, and in the Desktop app's Code tab.
- **One icon per account** in the Dock and Cmd-Tab, in one of seven colours; your default Claude stays orange.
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

- **The icon follows the window.** Each account runs an APFS clone of `Claude.app` (copy-on-write: instant and takes no extra disk) with Claude's icon recoloured in your colour as a Finder custom icon. The Dock and Cmd-Tab show it while the window is open, not only on a launcher. The signed files inside the bundle are not touched, so Gatekeeper still accepts Anthropic's signature.
- **Updates keep working.** Every launch compares the clone with `/Applications/Claude.app`. When Claude has updated, the clone is cloned again and the icon redrawn.
- **Accounts stay apart after an update.** Claude relaunches itself after updating, without the account's data folder. A small guard (`cma guard`, started at login) notices and reopens the account on its own folder, so two windows never end up on one account.
- **One account = Desktop + Code.** `cma add work` also gives Claude Code its own config dir (`CLAUDE_CONFIG_DIR`), so `claude-work` signs in separately. Your skills, agents, commands, hooks, plugins, `settings.json` and `CLAUDE.md` are symlinked from `~/.claude`: change them once, every account sees it. Credentials, history and sessions are never shared.

## Install

```bash
brew install tiagovilasboas/tap/claude-multi-account
```

Or from source, with Rust: `cargo install --git https://github.com/tiagovilasboas/claude-multi-account` (then make sure `~/.cargo/bin` is on your `PATH`).

Needs macOS and Claude Desktop in `/Applications` (or `~/Applications`). Claude Code is optional.

## Use

```bash
cma add work --color blue     # launcher in ~/Applications, clone, Code config
cma open work                # opens Claude Desktop for that account: sign in once
cma code work                # Claude Code on that account: run /login once
eval "$(cma shell-init)"     # adds claude-work, claude-clients... (put it in ~/.zshrc)
cma login work               # sign in with every other Claude closed, then reopen them
cma list                     # accounts and which windows are open
cma remove work              # takes it off the Dock, keeps its sign-ins
cma remove work --delete-data
```

Colours: blue, cyan, green, yellow, graphite, slate, white. Drag `~/Applications/Claude Work.app` to the Dock.

## What's new

The last releases, in short. The full list is in the [CHANGELOG](CHANGELOG.md).

- **0.1.12:** `cma login <name>` signs in to one account with every other Claude closed, then reopens them, so a sign-in link cannot land in another window. Release tarballs now carry a build provenance attestation (`gh attestation verify`).
- **0.1.11:** the first `cma open` of an account copies the Code tab sessions already in `~/.claude/projects` into it, so earlier sessions keep their messages.
- **0.1.9:** the Desktop app's Code tab is per account: each account's app keeps its Claude Code sessions and sign-in in the account's own config dir.
- **0.1.7 and 0.1.8:** opening an account is safe under races (two launches at once, an update in the middle), a running app is never replaced, and account folders are private to your user (mode 700).
- **0.1.5 and 0.1.6:** the guard installs itself as a login item and restarts when `cma` is upgraded.

## How it works

```text
~/.claude-accounts/work/account.toml          name and colour
~/.claude-accounts/work/Claude Work.app       APFS clone of Claude.app + tinted icon
~/.claude-accounts/work/desktop/              Desktop sign-in and chats (--user-data-dir)
~/.claude-accounts/work/code/                 Claude Code config (CLAUDE_CONFIG_DIR)
                       code/skills -> ~/.claude/skills   (and the rest of the shared setup)
~/Applications/Claude Work.app                launcher: runs `cma launch work`
```

`cma launch` refreshes the clone if needed, then runs `open -n --env CLAUDE_CONFIG_DIR=<code> -a <clone> --args --user-data-dir=<desktop>`. Electron's `--user-data-dir` is what keeps each account's sign-in apart; `CLAUDE_CONFIG_DIR` does the same for the app's Code tab.

Code layout: `src/account` is the domain (names, colours, paths, the folder registry). `src/features/{desktop,code,icon}` each do one thing and depend only on `account`. `src/commands` wires them into the CLI.

## Known limits

- **A sign-in link can reach the wrong window.** Desktop sign-in returns through a `claude://` link, and with several copies of Claude open macOS picks which one gets it. As of December 2026 Claude drops a Google or SSO return that the window did not start, so those fail safely. An email sign-in link is not checked: the window that receives it signs in. `cma login <name>` avoids this: it lists the other open Claude apps, quits them after you confirm, opens the account, and reopens the others when you press Enter. Sessions running in the apps it quits stop, so run it from Terminal, not from a shell inside Claude.
- **The window title and the app switcher label still say "Claude".** They come from the signed bundle; changing them would break the signature. The icon colour is how you tell accounts apart.
- **A guard runs in the background.** Claude's updater reopens an account's app without its data folder, and so does opening the clone directly; the app would then run on your default Claude profile. `cma guard`, a login item that `cma add` installs, ends that instance within about a second and reopens the account correctly. `cma list` warns when the guard is not running. Corrections are logged in `~/.claude-accounts/guard.log`.
- **The Desktop app's Code tab is per account too.** Each account's app starts with `CLAUDE_CONFIG_DIR` set to that account's Claude Code config dir, so its Code tab keeps its sessions there, next to `cma code <name>`, instead of in `~/.claude`. The first `cma open` of an account copies the sessions already in `~/.claude/projects` into it, once; from then on each account keeps its own.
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
