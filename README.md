# Ekran

**A screen for your terminal AI agent.**

Coding agents that live in a terminal can only print text. Ekran lets them show
a real window on your desktop — a table, a form, an approval card — and get your
answer back. The agent describes the UI in [A2UI](https://a2ui.org), the open
standard for agent-driven interfaces, and Ekran draws it natively. One small
binary. No web view, no Electron.

*Ekran* means "screen" in Turkish and several other languages.

> **Status: pre-alpha.** Ekran is being built in the open and there is nothing
> to install yet. Everything below describes the design; nothing is measured or
> released. Follow the repository to see it land.

## The idea

```
agent ──A2UI JSON──► ekran ──► native window ──► you click
  ▲                                                  │
  └────────────── result as JSON ◄───────────────────┘
```

1. The agent calls Ekran (as an MCP tool or a command) with a description of
   what to show.
2. Ekran opens a native window and draws it.
3. You click, type or choose. The agent receives the result as JSON.
4. The agent can also ask for a screenshot of what it drew, to check its own work.

## What it is for

- **Decisions:** "Approve this migration plan?" as a card with the plan and two
  buttons, instead of a wall of text and `y/n`.
- **Data:** query results, test matrices and benchmark numbers in a table you can
  read.
- **Input:** a form with validation instead of five questions in a row.
- **Long tasks:** a status panel the agent keeps up to date while it works.

## Planned usage

Not implemented yet; this is the interface being built.

As an MCP server, for agents that support MCP:

```json
{ "mcpServers": { "ekran": { "command": "ekran", "args": ["mcp"] } } }
```

As a command, for scripts and any other agent:

```sh
ekran show approve.json              # opens a window, prints the user's choice as JSON
ekran show table.json --screenshot out.png   # renders without a display
```

## Design choices

- **A standard, not a private format.** Input is A2UI v1.0. Agents and SDKs that
  already speak it work unchanged.
- **Native.** Drawn with [egui](https://github.com/emilk/egui); the same code
  renders to a window or, headless, to a PNG.
- **A payload is data.** Ekran never executes what an agent sends and does not
  fetch from the network on its behalf.
- **CLI and MCP are equals.** Every feature works from both.
- **Cross-platform.** Linux, macOS and Windows from the first release.

## Roadmap

| Phase | Goal |
| --- | --- |
| 0 — Proof | An MCP call from a coding agent shows a table and an approval card and returns the choice; headless snapshot tests on three operating systems |
| 1 — Useful | Every component of the A2UI basic catalog; compact A2UI Express input; a developer catalog (diff, code, table, chart, log, tree, progress); live updates; terminal fallback; release binaries |
| 2 — Launch | Documentation, measurements, first public release |
| 3 — Beyond | Kiosk mode for embedded Linux; adapters for other generative-UI formats |

Current state and next step: [`dev/STATUS.md`](dev/STATUS.md). Plan and reasoning:
[`dev/PROJECT.md`](dev/PROJECT.md).

## Related work

Ekran builds on the [A2UI](https://github.com/a2ui-project/a2ui) protocol and
its catalog. Renderers for A2UI exist for web and mobile frameworks, and Rust
libraries implement the protocol; Ekran's aim is narrower: an installable tool
that gives terminal agents a screen.

## Contributing

It is early: the design can still change, and the most useful contribution right
now is an issue describing what you would want an agent to show you. Code
contributions are welcome once Phase 0 lands.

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
