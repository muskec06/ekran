# 03 — Live updates

**Goal:** An agent can open a surface, keep updating it, and read the user's action later.

**Read:** crates/ekran/src/mcp.rs; crates/ekran-egui/src/window.rs; spec "updateDataModel" (grep).

**Do**
- MCP: `open` (shows, returns at once), `update` (apply messages to the open surface), `wait` (blocks for the next action, with timeout); `show` stays as open+wait. Window loop on the main thread receives messages over a channel.
- CLI: `ekran show -` with `--follow` reads JSON Lines from stdin and applies each message as it arrives.
- Status panel example (`examples/progress.json` + a script that streams updates).
- Tests through the headless harness (apply while running) and the scripted MCP client.

**Done when:** check clean; streamed example round-trips in tests.

**Out of scope:** Several windows at once.
