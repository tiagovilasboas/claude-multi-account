# Privacy

`cma` runs only on your Mac. It has no server, no telemetry, and makes no network requests.

## What it reads

- `Claude.app/Contents/Info.plist`: the version, to know when the clone needs refreshing.
- `Claude.app`'s icon: to draw your account's icon. The `cma` binary ships no Anthropic artwork; it reads the icon from your own Claude.app.
- The names of entries in `~/.claude`: to link the shared setup below.
- The process list (`ps`): to tell whether an account's window is open, and for the guard to notice an account's app running without its data folder.

## What it writes

| Path | What |
|---|---|
| `~/.claude-accounts/<name>/account.toml` | name and colour |
| `~/.claude-accounts/<name>/Claude <Name>.app` | APFS clone of Claude.app with the badge icon |
| `~/.claude-accounts/<name>/desktop/` | written by Claude Desktop: that account's sign-in and chats |
| `~/.claude-accounts/<name>/code/` | written by Claude Code, and by the Code tab of that account's Desktop app: config, sessions and sign-in |
| `~/Applications/Claude <Name>.app` | the launcher |
| `~/Library/LaunchAgents/com.github.tiagovilasboas.cma.guard.plist` | the login item that runs `cma guard`; removed with the last account |
| `~/.claude-accounts/guard.log` | what the guard corrected: account names and process ids |

## What it shares between accounts

Only these, as symlinks to your main `~/.claude`: `CLAUDE.md`, `settings.json`, `skills`, `agents`, `commands`, `plugins`, `hooks`, `output-styles`.

These are links, not copies: a setting, hook or plugin added from one account is the same file in all of them and in your main `~/.claude`, and hooks and plugins run code. If `settings.json` holds secrets (an `env` entry, for example), every account reads them. Treat the accounts as one setup with separate sign-ins.

Never shared: credentials (`.credentials.json` and the Keychain entries), `.claude.json`, history, projects, sessions and todos. Each account signs in on its own.

`cma remove <name> --delete-data` deletes that account's folder, after you type its name to confirm.
