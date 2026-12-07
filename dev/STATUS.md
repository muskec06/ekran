# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-1/06-express
**Report counter:** 2/4 completed steps
**Last report:** dev/reports/2026-12-07-phase-1-interim.md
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
| [05-dev-catalog-b](steps/phase-1/05-dev-catalog-b.md) | done | (this push) |
| [06-express](steps/phase-1/06-express.md) | pending | |
| [07-terminal-fallback](steps/phase-1/07-terminal-fallback.md) | pending | |
| [08-release](steps/phase-1/08-release.md) | pending | |
| [09-gate](steps/phase-1/09-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing.

## Tried and dropped (max 5 lines; older ones move to history)

## Handoff notes (last 3)

### 03-live-updates — done (c0e9505)
- What exists: ekran-egui `show_window_live(session, options, Live {updates, actions})`, `LiveUpdate`, `Session::apply`, `Harness::apply`; MCP tools `open`/`update`/`wait` (mcp.rs `WindowJob`, `LiveHandle`); CLI `show - --follow`; examples/progress.json, progress.jsonl, progress-stream.py
- Next step uses: `Session::apply(&[Value])` for any message source
- Run: python3 examples/progress-stream.py | ekran show - --follow
- Measured: tests 77 (live stream round trip, snapshots progress-running/-done); binary 15.71 MB; Xvfb window tests 13/13 incl. MCP open→update×13→wait→Enter→close and CLI --follow
- Decision: D-024
- Open: update latency up to 100 ms (poll); `wait` without timeout blocks until a click or close

### 04-dev-catalog-a — done (a234dcc)
- What exists: catalogs/dev/v1/catalog.json; ekran-core `DEV_CATALOG_ID`, `dev_catalog()` (derive from basic + function binding); ekran-egui `dev` (Table, Code, Progress), `fonts` (`install_fonts`, bold family); docs/catalog-dev.md; examples/test-results.json
- Next step uses: add components to catalogs/dev/v1/catalog.json + a match arm in draw.rs → `crate::dev::*`; `fonts::bold()` for emphasis
- Run: cargo test -p ekran-egui --test dev_catalog
- Measured: tests 83; binary 16.23 MB (was 15.71; font 414 KB); dev fixtures and example render with zero placeholders; Xvfb window tests 13/13
- Decision: D-025
- Open: snapshots not looked at (image budget); headings in 11 older snapshots changed to the bold face; long Code lines clip

### 05-dev-catalog-b — done (this push)
- What exists: catalog entries Diff, Log, Tree, Chart; ekran-egui `textblocks` (`diff`, `log`, shared monospace `block`), `tree_chart` (`tree` with CollapsingHeader + leaf actions, `chart` line/bar painted, `nice_step`); examples/code-review.json; docs/catalog-dev.md
- Next step uses: dev catalog complete (7 components); hit ids `tree:<i/j>`, `tree:toggle:<i>`, `table:<i>`
- Run: cargo test -p ekran-egui --test dev_catalog
- Measured: tests 87; binary 16.30 MB (was 16.23); all dev components have snapshots (light, some dark); zero placeholders
- Decision: no plotting crate (chart painted in ~150 lines, +75 KB)
- Open: snapshots not looked at (image budget); Chart has no zoom/tooltips, Code/Diff/Log clip long lines
