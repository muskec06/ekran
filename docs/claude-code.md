# Using Ekran from Claude Code

Ekran runs as an MCP server over stdio (`ekran mcp`). It offers six tools:

| Tool | Use it to | Returns |
| --- | --- | --- |
| `show` | show a UI in a native window and wait for the user's click | `{surface, action, context, closed, timeout}` |
| `open` | show a UI the user watches while the agent works (progress, status); returns at once | `{surface, open}` |
| `update` | apply more messages (e.g. `updateDataModel`) to the `open` window | `{surface, applied}` |
| `wait` | wait for the next click on the `open` window (optional timeout; the window stays open) | `{surface, action, context, closed, timeout}` |
| `screenshot` | render a UI to a PNG without opening a window | a PNG image plus `{surface, width, height, placeholders}` and, when an image did not load, `asset_errors` |
| `close` | close the window `show` or `open` opened | `{closed}` |

One window at a time: `show` or `open` while a window is open is an error.

Payloads are A2UI v1.0 messages (`createSurface`, `updateComponents`,
`updateDataModel`) with the basic catalog. Every basic-catalog component is
drawn; Video and AudioPlayer show a poster or label box with the URL (no
playback). A component that has not arrived yet appears as a placeholder
(`screenshot` lists them).

### Images

A payload is untrusted, so images load only from:

- `data:` URIs (base64 PNG or JPEG) — always;
- local files inside a directory the person allowed when starting the server:
  `ekran mcp --allow-dir ~/project/assets` (repeatable; relative URLs resolve
  inside it, and paths that leave it, also through symlinks, are blocked);
- never from the network.

A blocked or broken image is drawn as a box with its description and the
reason, and `screenshot` reports it in `asset_errors`. The CLI takes the same
`--allow-dir` option.

## Install

Linux and macOS (x86_64 and arm64); installs to `~/.local/bin`:

```bash
curl -fsSL https://raw.githubusercontent.com/muskec06/ekran/main/install.sh | sh
```

Windows (x86_64; PowerShell); installs to `%LOCALAPPDATA%\Programs\ekran`
and adds it to your user PATH:

```powershell
irm https://raw.githubusercontent.com/muskec06/ekran/main/install.ps1 | iex
```

Both scripts download one archive from
[GitHub Releases](https://github.com/muskec06/ekran/releases), check its SHA-256
against the release's `SHA256SUMS`, and copy the binary; nothing else is
changed. `EKRAN_VERSION=v0.1.0-rc.1` picks a release (pre-releases are
installed only when named), `EKRAN_INSTALL_DIR` the target folder. You can
also download an archive by hand and check it with `sha256sum -c SHA256SUMS`.

The binaries are not code-signed yet. The scripts download without the
browser quarantine flag, so macOS Gatekeeper and Windows SmartScreen do not
normally stop them; for a file downloaded in a browser on macOS, run
`xattr -d com.apple.quarantine ekran` once. The Linux builds need glibc 2.35
or newer (Ubuntu 22.04, Debian 12, Fedora 36).

From source (Rust stable):

```bash
cargo install --locked --git https://github.com/muskec06/ekran ekran
```

## Add the server

With the Claude Code CLI:

```bash
claude mcp add ekran -- ekran mcp
```

Or in a project's `.mcp.json`:

```json
{
  "mcpServers": {
    "ekran": {
      "command": "ekran",
      "args": ["mcp"]
    }
  }
}
```

`show` needs a display on the machine Claude Code runs on. Without one
(SSH, containers, CI) it returns an error; `screenshot` works everywhere.

## Writing payloads

The four mistakes agents make most often (seen in a real Claude Code session),
and what Ekran says when it sees them:

| Mistake | Fix | Ekran's reply |
| --- | --- | --- |
| `"version": "v1.0"` or no version | `"version": "1.0"` on every message | error + hint |
| `{"path": "/x"}` or `"${/x}"` | `{"@path": "/x"}` | error + hint; `${/x}` renders as text, with a warning |
| Table, Progress, … on a basic surface | createSurface `catalogId` = the dev catalog (it also has every basic component) | error + hint |
| Text `"variant": "h3"` | `"text": "## Title"` (variants are `caption`, `body`) | error + hint |

The MCP server sends these rules once in its instructions. A rejected payload
returns an error whose last line starts with `hint:`; the CLI adds a `hint`
field to its JSON error. Hints never make Ekran accept something the A2UI
v1.0 spec rejects.

## Example prompts

1. *"Before you run the migration, use Ekran to show me an approval card with
   the database, the number of affected rows and Approve / Reject buttons.
   Only continue if I approve."*
2. *"Summarise the failing tests in an Ekran card, one row per test (name,
   file, error), and
   take a screenshot first to check it renders, then show it to me."*

## A2UI Express (optional)

Built with `cargo build --release --features express`, Ekran also reads
[A2UI Express](https://a2ui.org/concepts/inference-formats/), a compact
notation that compiles to the same A2UI messages: pass `"format": "express"`
with `messages` as one Express string (MCP), or `--express` (CLI). On the four
examples it is 36–50 % shorter than compact JSON
(results/2026-12-07-express-size.json, characters, not tokenizer counts).

```bash
ekran show examples/approve.express --express
```

`ekran to-express payload.json` prints a JSON payload as Express. The release
binaries are built without this feature for now.

## From the shell

The same functions are available without MCP:

```bash
ekran show payload.json --timeout 120
```

```bash
ekran show payload.json --screenshot out.png
```

A live panel from a stream of JSON Lines (one message or array per line,
applied as it arrives; the first lines must create the surface and its root):

```bash
python3 examples/progress-stream.py | ekran show - --follow
```

## Without a display

Over SSH or in a container there is no window. `ekran show` then asks in the
terminal instead: it prints the surface as text, asks for each input in
order (Enter keeps the current value), and offers the buttons as a numbered
menu (Enter picks the primary one, `q` closes). The JSON result on stdout is
the same as from a window. `--terminal` forces this mode even where a window
could open; if a window fails to open, Ekran falls back to it by itself.

```bash
ekran show examples/approve.json --terminal
```

The questions go to the controlling terminal (`/dev/tty`), so stdout stays
free for the result. A payload read from stdin (`show -`) needs that
terminal; without one, Ekran stops with `NO_DISPLAY`. In kitty, WezTerm or
iTerm2 the rendered surface is also shown inline as an image. `NO_COLOR`
turns off styling.

The MCP server cannot ask in the terminal: its stdin and stdout carry the
protocol. Without a display, `show` and `open` return a tool error that says
so; `screenshot` still works.
