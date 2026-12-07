# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-1/08-release
**Report counter:** 0/4 completed steps
**Last report:** dev/reports/2026-12-07-phase-1-interim-2.md
**Completed phases:** 0 (gate 2026-12-07)

## Phases

| Phase | Name | Steps | State |
| --- | --- | --- | --- |
| 0 | Proof | 8 | done |
| 1 | Useful | 10 | active |
| 2 | Launch | — | pending |
| 3 | Beyond | — | pending |

## Phase 1

| Step | State | Commit |
| --- | --- | --- |
| 00-xvfb-window-tests (user request, no step file) | done | e573195 |
| [01-release-profile](steps/phase-1/01-release-profile.md) | done | fb59022 |
| [02-image](steps/phase-1/02-image.md) | done | f597e2b |
| [03-live-updates](steps/phase-1/03-live-updates.md) | done | c0e9505 |
| [04-dev-catalog-a](steps/phase-1/04-dev-catalog-a.md) | done | a234dcc |
| [05-dev-catalog-b](steps/phase-1/05-dev-catalog-b.md) | done | 3f9e868 |
| [06-express](steps/phase-1/06-express.md) | done | 7b1da0e |
| [07-terminal-fallback](steps/phase-1/07-terminal-fallback.md) | done | (this push) |
| [08-release](steps/phase-1/08-release.md) | pending | |
| [09-gate](steps/phase-1/09-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing.

## Tried and dropped (max 5 lines; older ones move to history)

## Handoff notes (last 3)

### 05-dev-catalog-b — done (3f9e868)
- What exists: catalog entries Diff, Log, Tree, Chart; ekran-egui `textblocks` (`diff`, `log`, shared monospace `block`), `tree_chart` (`tree` with CollapsingHeader + leaf actions, `chart` line/bar painted, `nice_step`); examples/code-review.json; docs/catalog-dev.md
- Next step uses: dev catalog complete (7 components); hit ids `tree:<i/j>`, `tree:toggle:<i>`, `table:<i>`
- Run: cargo test -p ekran-egui --test dev_catalog
- Measured: tests 87; binary 16.30 MB (was 16.23); all dev components have snapshots (light, some dark); zero placeholders
- Decision: no plotting crate (chart painted in ~150 lines, +75 KB)
- Open: snapshots not looked at (image budget); Chart has no zoom/tooltips, Code/Diff/Log clip long lines

### 06-express — done (7b1da0e)
- What exists: ekran-core `express` (feature): `compile_express(&str)`, `to_express(&[Value])`; `dev_catalog_document()`; CLI `show --express`, `to-express`; MCP `format: "express"` (schema lists it only when built in); examples/*.express; scripts/express_size.py; check.sh also runs clippy/tests with the feature
- Next step uses: `compile_express` for any text input path
- Run: cargo run -p ekran --features express -- show examples/approve.express --express --screenshot /tmp/a.png
- Measured: Express 36–50 % fewer chars than compact JSON (4 examples, total -45 %; no tokenizer); pixel-identical renders; binary +0.53 MB (16.83 MB)
- Decision: D-026
- Open: `--follow` does not take Express (JSON Lines only); upstream's token claim not reproduced

### 07-terminal-fallback — done (this push)
- What exists: ekran-egui `terminal` (`show_terminal(session, input, output, &TerminalOptions)`, `display_available()`, `detect_image_protocol`, `inline_image`); Session `tree`/`write`/`activate`; CLI `--terminal`, `terminal_io` (/dev/tty, else stdin+stderr), window-error fallback; MCP `NO_DISPLAY` tool error; scripts/terminal_test.py (pty, in CI window-linux)
- Next step uses: `ekran show <file>` works with or without a display; release job can smoke-test with `--terminal`
- Run: python3 scripts/terminal_test.py
- Measured: tests 100; pty checks 9/9 (approve Enter/1/q/timeout, NO_COLOR, kitty image, window-fail fallback); Xvfb window tests 13/13; binary 16.45 MB (was 16.30)
- Decision: D-027
- Open: iTerm2/kitty image not seen in a real terminal (escape bytes tested only); Windows console path not run; Tabs/Modal shown flattened
