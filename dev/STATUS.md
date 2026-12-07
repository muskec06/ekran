# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-1/01-release-profile (after the user's gate decision)
**Report counter:** 0/4 completed steps
**Last report:** dev/reports/2026-12-07-phase-0-final.md
**Completed phases:** 0 (gate 2026-12-07)

## Phases

| Phase | Name | Steps | State |
| --- | --- | --- | --- |
| 0 | Proof | 8 | done |
| 1 | Useful | 9 | proposed |
| 2 | Launch | — | pending |
| 3 | Beyond | — | pending |

## Phase 1

**Awaiting the user's gate decision (continue / change direction / stop).**

| Step | State | Commit |
| --- | --- | --- |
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
- Phase 0 gate decision: continue / change direction / stop (dev/reports/2026-12-07-phase-0-final.md).

## Tried and dropped (max 5 lines; older ones move to history)

## Handoff notes (last 3)

### 06a-inputs — done (9f94aab)
- What exists: `ekran-egui/src/inputs.rs` (TextField, CheckBox, ChoicePicker, Slider, DateTimeInput as ISO text); `Node.bindings` (prop → pointer), `Node.check_failures` + `has_check_errors()`, `ekran_core::coerce_bool`; `DrawOutput.writes/default_button/multiline_focused`; Session applies writes then dispatches; `Harness::{type_text, key, value}`; `tests/forms.rs`.
- Next step uses: `A2uiRs::node` children resolution (add Tabs `tabs[].child`, Modal `trigger`/`content`); `draw_node` match in draw.rs.
- Run: `cargo test -p ekran-egui --test forms`
- Measured: gallery 29/43 with zero placeholders (was 22); order-form and vendored login-form round-trip in tests.
- Decision: D-017 (field errors after first edit; button disabled by its own checks; Enter → first enabled primary button). Step 06 split into 06a/06b.
- Open: no date/time picker widget (text input); Slider drag not covered by a test.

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
