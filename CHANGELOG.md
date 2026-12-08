# Changelog

All notable changes to Ekran. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); versions follow
[Semantic Versioning](https://semver.org/).

## [0.1.0] - 2026-12-08

First public release. Ekran gives terminal AI agents a screen: an agent
describes a UI in A2UI v1.0, Ekran draws it in a native window and returns
what the user did.

### Added

- **MCP server** (`ekran mcp`) with six tools: `show` (window, waits for a
  click), `open` / `update` / `wait` (a live window), `screenshot` (render to
  PNG without a window) and `close`.
- **CLI** with the same features: `ekran show <file|->`, `--screenshot`,
  `--follow` (live panel from JSON Lines), `--terminal` (answer in the
  terminal), `--allow-dir` (folders images may load from). Results are one
  JSON line on stdout.
- **A2UI v1.0 basic catalog**: all 18 components, rendered from the vendored
  spec; the 43 upstream gallery examples render with no placeholder.
- **Developer catalog** (own `catalogId`): Table, Code, Progress, Diff, Log,
  Tree, Chart.
- **Terminal fallback** when no display is available.
- **Headless rendering** to PNG with a CPU rasterizer; snapshot tests pass on
  Linux, macOS and Windows.
- **Hints for agents**: a rejected payload comes back with how to fix it, and
  results carry warnings for likely mistakes.
- **A2UI Express** input behind the `express` build feature (not in the
  release binaries).
- **Install scripts** for Linux/macOS (`install.sh`) and Windows
  (`install.ps1`) that verify `SHA256SUMS`.
- Release archives for Linux (x86_64, arm64), macOS (arm64, x86_64) and
  Windows (x86_64), each with `THIRD-PARTY-NOTICES.txt`.

### Known limitations

- Binaries are not code-signed: macOS Gatekeeper and Windows SmartScreen may
  warn on first start (see docs/troubleshooting.md).
- Start-to-first-window time on Windows is not measured yet.

[0.1.0]: https://github.com/muskec06/ekran/releases/tag/v0.1.0
