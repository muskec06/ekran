# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-0/07-gate
**Report counter:** 3/4 completed steps
**Last report:** dev/reports/2026-12-06-phase-0-interim.md
**Completed phases:** none

## Phases

| Phase | Name | Steps | State |
| --- | --- | --- | --- |
| 0 | Proof | 8 | active |
| 1 | Useful | — | steps written at the Phase 0 gate |
| 2 | Launch | — | pending |
| 3 | Beyond | — | pending |

## Phase 0

**Steps marked [SCREEN] need the user to run one command on their own machine.**

| Step | State | Commit |
| --- | --- | --- |
| [01-skeleton](steps/phase-0/01-skeleton.md) | done | 3a54c12 |
| [02-runtime-spike](steps/phase-0/02-runtime-spike.md) | done | 0b0989c |
| [03-render-basic](steps/phase-0/03-render-basic.md) | done | d9ccca6 |
| [04-window-and-cli](steps/phase-0/04-window-and-cli.md) | done | 4e364df |
| [05-mcp-server](steps/phase-0/05-mcp-server.md) | done | b45645b |
| [06a-inputs](steps/phase-0/06a-inputs.md) | done | 9f94aab |
| [06b-tabs-modal](steps/phase-0/06b-tabs-modal.md) | done | 5fbc94b |
| [07-gate](steps/phase-0/07-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing until 07-gate.

## Tried and dropped (max 5 lines; older ones move to history)

## Handoff notes (last 3)

### 05-mcp-server — done (b45645b)
- What exists: `crates/ekran/src/mcp.rs` (`serve()`: JSON-RPC over stdio; tools `show`, `screenshot`, `close`); `base64.rs`; lib `ekran_egui::screenshot(&msgs, surface, &opts) -> Screenshot` (shared by CLI and MCP); `WindowOptions.close` signal; `Runtime::apply_all` errors prefixed `messages[i]:`; `docs/claude-code.md`.
- Next step uses: new input components draw in `ekran-egui/src/draw.rs` and write back via `Runtime::write(surface, scope, path, value)` (Session needs `&mut` runtime access for that).
- Run: `cargo test -p ekran --test mcp`
- Measured: nothing new.
- Decision: D-015 (own JSON-RPC loop, no rmcp), D-016 (main-thread request loop; `close` from reader thread).
- Open: `show` over MCP untested with a real window (07-gate); `close` answers before queued requests (by design).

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

