# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-1/02-image
**Report counter:** 2/4 completed steps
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
| 00-xvfb-window-tests (user request, no step file) | done | e573195 |
| [01-release-profile](steps/phase-1/01-release-profile.md) | done | (this push) |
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

### 07-gate — done (432ab2e)
- What exists: examples/{table,approve}.json; scripts/gate_phase0.py (CI, 3 OS); scripts/measure.sh; binaries workflow; Phase 1 step files dev/steps/phase-1/01..09; final report dev/reports/2026-12-07-phase-0-final.md.
- Next step uses: results/2026-12-07-measure-linux.json as the size baseline (25.0 MB / 18.3 MB stripped).
- Run: `python3 scripts/gate_phase0.py`
- Measured: gate 12/12 (CI 3 OS); user on Windows: CLI approve JSON correct; MCP table → rerun_failed {count:3}, approve → reject {migration}.
- Decision: D-019 (gate passed). Phase 0 table moved to dev/history/phase-0.md.
- Open: window first_frame_ms, focus and DPI on the user's machine not reported; macOS/Linux windows untested.

### 00-xvfb-window-tests — done (e573195)
- What exists: scripts/window_test.py (Enter/Escape/timeout/MCP close+action, first frame), CI job `window-linux`; window.rs `show_window` turns window-system panics into `Err` (catch_unwind)
- Next step uses: `xvfb-run -a python3 scripts/window_test.py` after any window change
- Run: xvfb-run -a python3 scripts/window_test.py
- Measured: first frame median 89.1 ms (5 runs), release, Xvfb + Mesa software GL, 4-CPU container; 7/7 checks pass
- Decision: D-020 (Phase 1 continues), D-021 (Xvfb window tests)
- Open: macOS/Windows real windows and GPU/DPI still checked by the user only

### 01-release-profile — done (this push)
- What exists: workspace Cargo.toml `[profile.release]` (strip, lto fat, codegen-units 1); rust-toolchain.toml (1.97.0, also in CI); results/2026-12-07-release-profile.json (8 variants + cargo-bloat crate list)
- Next step uses: `bash scripts/measure.sh` (now measures the window when DISPLAY is set, e.g. Xvfb)
- Run: DISPLAY=:99 bash scripts/measure.sh
- Measured: 25.0 → 15.2 MB; headless 49.5 → 48.2 ms; Xvfb first frame 77.8 ms (4-CPU container)
- Decision: D-022 (no panic abort: catch_unwind; no opt-level s/z: render +24 %/+84 %)
- Open: size candidates (jsonschema ≈ 3 MiB via a2ui-runtime, embedded fonts) recorded, not done
