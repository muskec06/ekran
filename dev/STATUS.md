# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-1/01-release-profile
**Report counter:** 1/4 completed steps
**Last report:** dev/reports/2026-12-07-phase-0-final.md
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
| 00-xvfb-window-tests (user request, no step file) | done | (this push) |
| [01-release-profile](steps/phase-1/01-release-profile.md) | pending | |
| [02-image](steps/phase-1/02-image.md) | pending | |
| [03-live-updates](steps/phase-1/03-live-updates.md) | pending | |
| [04-dev-catalog-a](steps/phase-1/04-dev-catalog-a.md) | pending | |
| [05-dev-catalog-b](steps/phase-1/05-dev-catalog-b.md) | pending | |
| [06-express](steps/phase-1/06-express.md) | pending | |
| [07-terminal-fallback](steps/phase-1/07-terminal-fallback.md) | pending | |
| [08-release](steps/phase-1/08-release.md) | pending | |
| [09-gate](steps/phase-1/09-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing.

## Tried and dropped (max 5 lines; older ones move to history)

## Handoff notes (last 3)

### 06b-tabs-modal — done (5fbc94b)
- What exists: core resolves Tabs `tabs[].child` and Modal `trigger`/`content` into `Node.children`; draw.rs `tabs()` (selection in egui memory, hits `<id>:<index>`), `modal()` (egui::Modal, hits `<id>:close`), `DrawOutput.modal_open`; window Esc closes Modal first; `Harness::{with_screen_height, screenshot}`.
- Next step uses: `ekran show <file>` / `ekran mcp` as they are; gate script drives CLI `--screenshot` + MCP `screenshot`, and prepares one [SCREEN] command for the user.
- Run: `cargo test -p ekran-egui --test interaction`
- Measured: gallery 30/43 with zero placeholders; the other 13 lack only Image (and AudioPlayer once), out of Phase 0 scope.
- Decision: D-018 (Modal trigger opens only; Esc closes Modal before window).
- Open: modal-open snapshot checked numerically only (backdrop brightness), not by eye.

### 07-gate — done (432ab2e)
- What exists: examples/{table,approve}.json; scripts/gate_phase0.py (CI, 3 OS); scripts/measure.sh; binaries workflow; Phase 1 step files dev/steps/phase-1/01..09; final report dev/reports/2026-12-07-phase-0-final.md.
- Next step uses: results/2026-12-07-measure-linux.json as the size baseline (25.0 MB / 18.3 MB stripped).
- Run: `python3 scripts/gate_phase0.py`
- Measured: gate 12/12 (CI 3 OS); user on Windows: CLI approve JSON correct; MCP table → rerun_failed {count:3}, approve → reject {migration}.
- Decision: D-019 (gate passed). Phase 0 table moved to dev/history/phase-0.md.
- Open: window first_frame_ms, focus and DPI on the user's machine not reported; macOS/Linux windows untested.

### 00-xvfb-window-tests — done (this push)
- What exists: scripts/window_test.py (Enter/Escape/timeout/MCP close+action, first frame), CI job `window-linux`; window.rs `show_window` turns window-system panics into `Err` (catch_unwind)
- Next step uses: `xvfb-run -a python3 scripts/window_test.py` after any window change
- Run: xvfb-run -a python3 scripts/window_test.py
- Measured: first frame median 89.1 ms (5 runs), release, Xvfb + Mesa software GL, 4-CPU container; 7/7 checks pass
- Decision: D-020 (Phase 1 continues), D-021 (Xvfb window tests)
- Open: macOS/Windows real windows and GPU/DPI still checked by the user only
