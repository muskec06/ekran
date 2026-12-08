# Ekran

**A screen for your terminal AI agent.**

Coding agents that live in a terminal can only print text. Ekran lets them show
a real window on your desktop — a table, a form, an approval card, a live
progress panel — and get your answer back. The agent describes the UI in
[A2UI](https://a2ui.org) v1.0, the open standard for agent-driven interfaces,
and Ekran draws it natively. One binary, no web view, no Electron.

*Ekran* means "screen" in Turkish and several other languages.

> **Status: release candidate (`v0.1.0-rc.1`).** It installs and works on
> Linux, macOS and Windows; expect rough edges. The binaries are not
> code-signed yet.

![A script asks for approval in Ekran, the user clicks Approve, the script continues](docs/images/demo.gif)

*A shell script ([examples/migrate-demo.sh](examples/migrate-demo.sh)) asks
before a risky step; the real Ekran window opens, Approve is clicked, the script
continues. Recorded on Linux under Xvfb with [scripts/record_demo.py](scripts/record_demo.py).
An agent does the same through the MCP `show` tool.*

```
agent ──A2UI JSON──► ekran ──► native window ──► you click
  ▲                                                  │
  └────────────── result as JSON ◄───────────────────┘
```

## Install

Linux and macOS (x86_64, arm64), into `~/.local/bin`:

<!-- readme-check: skip (downloads and installs) -->
```bash
curl -fsSL https://raw.githubusercontent.com/muskec06/ekran/main/install.sh | EKRAN_VERSION=v0.1.0-rc.1 sh
```

Windows (x86_64, PowerShell), into `%LOCALAPPDATA%\Programs\ekran`, added to
your user PATH:

<!-- readme-check: skip (Windows) -->
```powershell
$env:EKRAN_VERSION='v0.1.0-rc.1'; irm https://raw.githubusercontent.com/muskec06/ekran/main/install.ps1 | iex
```

The scripts check the download against the release's `SHA256SUMS` and change
nothing else. `EKRAN_VERSION` is needed while only a pre-release exists. From
source: `cargo install --locked --git https://github.com/muskec06/ekran ekran`.
More: [docs/install.md](docs/install.md).

## Use it from Claude Code

<!-- readme-check: skip (changes the Claude Code config) -->
```bash
claude mcp add ekran -- ~/.local/bin/ekran mcp
```

On Windows: `claude mcp add ekran -- "$env:LOCALAPPDATA\Programs\ekran\ekran.exe" mcp`.
In the Claude desktop app, open a **local** Code session and ask Claude to add
that command as an MCP server named `ekran`. Then start a new session and ask,
for example:

- *"Before you run the migration, show me an approval card in Ekran with the
  database and the number of affected rows. Only continue if I approve."*
- *"Open an Ekran progress panel, update it as you run the test suite, and add a
  Done button at the end."*

The server gives the agent six tools: `show` (window, waits for a click),
`open` / `update` / `wait` (a live window), `screenshot` (render to PNG
without bothering you) and `close`. Details and payload rules:
[docs/claude-code.md](docs/claude-code.md).

## Use it from the command line

Every feature works from the CLI too. The result is one JSON line on stdout:

<!-- readme-check: skip (opens a window and waits for a click) -->
```bash
ekran show examples/approve.json
```

Without a display (SSH, CI), render to a PNG, or answer in the terminal:

<!-- readme-check -->
```bash
ekran show examples/test-results.json --screenshot /tmp/test-results.png
```

<!-- readme-check: skip (asks in the terminal) -->
```bash
ekran show examples/approve.json --terminal
```

A live panel from a stream of JSON Lines:

<!-- readme-check: skip (opens a window) -->
```bash
python3 examples/progress-stream.py | ekran show - --follow
```

Reference: [docs/cli.md](docs/cli.md). Problems: [docs/troubleshooting.md](docs/troubleshooting.md).

## Examples

| File | What it shows |
| --- | --- |
| [examples/approve.json](examples/approve.json) | Approval card: facts, Reject / Approve |
| [examples/table.json](examples/table.json) | Failing tests in a basic-catalog list, re-run button |
| [examples/test-results.json](examples/test-results.json) | Dev catalog: Table and Progress |
| [examples/code-review.json](examples/code-review.json) | Dev catalog: Diff, Code, Log, Tree, Chart |
| [examples/progress.jsonl](examples/progress.jsonl) | Live progress panel (with `--follow`) |
| [examples/migrate-demo.sh](examples/migrate-demo.sh) | A script that asks in Ekran and acts on the answer |

![An approval card drawn by Ekran](docs/images/approve.png)
![Test results drawn by Ekran](docs/images/test-results.png)

## What it supports

- **All 18 components** of the A2UI v1.0 basic catalog, rendered from the
  vendored spec; the 43 upstream gallery examples render with no placeholder.
- **A developer catalog** (its own `catalogId`, A2UI's extension point): Table,
  Code, Progress, Diff, Log, Tree, Chart. See [docs/catalog-dev.md](docs/catalog-dev.md).
- **Live windows**: the agent opens a window and keeps updating it.
- **Terminal fallback** when no window can open.
- **Headless rendering** to PNG with a CPU rasterizer; the same snapshot files
  pass on Linux, macOS and Windows (small pixel tolerance).
- **Hints for agents**: a rejected payload says how to fix it.
- **A2UI Express** input (compact syntax) behind the `express` build feature;
  not in the release binaries.

## Numbers

Measured on GitHub Actions runners with the `v0.1.0-rc.1` release binaries;
medians of 7 runs. Virtual machines, not desktops: treat them as orders of
magnitude.

| | Linux x86_64 | Linux arm64 | macOS arm64 | Windows x86_64 |
| --- | --- | --- | --- | --- |
| Download (archive) | 7.3 MB | 6.6 MB | 5.7 MB | 6.4 MB |
| Binary | 16.5 MB | 14.1 MB | 12.1 MB | 16.0 MB |
| Payload → PNG, process start to exit | 65 ms | 55 ms | 83 ms | 112 ms |
| MCP server start + first screenshot | 67 ms | 56 ms | 104 ms | 57 ms |
| Start to first window frame | 97 ms ¹ | 86 ms ¹ | 406 ms ² | not measured ³ |

¹ Xvfb with software OpenGL. ² macOS VM. ³ The Windows runner reported no
window frame within 60 s. Sources: `results/2026-12-07-measure-*.json`
([linux-x86_64](results/2026-12-07-measure-linux-x86_64.json),
[linux-aarch64](results/2026-12-07-measure-linux-aarch64.json),
[darwin-arm64](results/2026-12-07-measure-darwin-arm64.json),
[windows-amd64](results/2026-12-07-measure-windows-amd64.json)).

## Design choices

- **A standard, not a private format.** Input is A2UI v1.0; anything beyond the
  basic catalog is a separate catalog, as the protocol intends.
- **Native.** Drawn with [egui](https://github.com/emilk/egui); the same code
  renders to a window or, headless, to a PNG.
- **A payload is data.** Ekran never executes what an agent sends and never
  fetches from the network; images load from `data:` URIs or from folders you
  allow with `--allow-dir`.
- **CLI and MCP are equals.** Both call the same library functions.

## Roadmap

| Phase | Goal | State |
| --- | --- | --- |
| 0 — Proof | MCP call shows a table and an approval card and returns the choice | done |
| 1 — Useful | Basic catalog, Express, dev catalog, live updates, terminal fallback, releases | done |
| 2 — Launch | Documentation, measurements, first public release | in progress |
| 3 — Beyond | Kiosk mode for embedded Linux; adapters for other formats | planned |

Current state: [dev/STATUS.md](dev/STATUS.md).

## Related work

Ekran builds on the [A2UI](https://github.com/a2ui-project/a2ui) protocol and
its catalog. A2UI renderers exist for web and mobile frameworks, MCP Apps
shows HTML inside chat hosts, and Rust libraries implement the protocol;
Ekran's aim is narrower: an installable tool that gives terminal agents a
screen. A sourced, dated comparison: [docs/comparison.md](docs/comparison.md).

## Contributing

Issues describing what you would want an agent to show you are the most useful
contribution right now. Pull requests: see [CONTRIBUTING.md](CONTRIBUTING.md).
Security reports: [SECURITY.md](SECURITY.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option. Unless you explicitly state otherwise, any contribution
intentionally submitted for inclusion in this work by you, as defined in the
Apache-2.0 license, shall be dual licensed as above, without any additional
terms or conditions.

A2UI is a project of its respective authors; Ekran is an independent
implementation and is not affiliated with or endorsed by them.
