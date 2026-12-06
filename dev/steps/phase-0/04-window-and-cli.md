# 04 — Native window and CLI

**Goal:** Show a payload in a real window and return what the user did.

**Read:** crates/ekran-egui public functions.

**Do**
- `ekran show <file|->`: opens a window (eframe), blocks until the user acts or closes; prints one JSON line to stdout: {surface, action, context, closed}.
- `--screenshot <png>`: render headless and exit (works without a display). `--timeout <s>`, `--title`, `--size WxH`.
- Exit codes: 0 action, 2 closed without action, 3 timeout, 1 error. Logs on stderr only.
- Window appears focused and on top when possible; Escape closes.
- Tests: CLI contract with `--screenshot`; action JSON shape via the headless harness clicking a button.

**Done when:** check clean; `--screenshot` works in the cloud session; real window left for the gate.

**Out of scope:** MCP (05), live updates (Phase 1).
