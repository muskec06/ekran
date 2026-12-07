# 07 — Terminal fallback

**Goal:** `show` still works where there is no display (SSH, containers).

**Read:** crates/ekran-egui/src/session.rs; window.rs error path.

**Do**
- No display detected → render the tree as text in the terminal (headings, rows, inputs as prompts) and read the choice from stdin/tty; same JSON result.
- Optional inline image when the terminal supports it (kitty/iTerm2 protocol) using the headless PNG.
- `--terminal` to force it; MCP `show` returns a clear error instead (stdio is the protocol channel).

**Done when:** check clean; approve example round-trips in a pty test.

**Out of scope:** Full TUI widgets.
