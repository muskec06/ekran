# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-0/05-mcp-server
**Report counter:** 0/4 completed steps
**Last report:** dev/reports/2026-12-06-phase-0-interim.md
**Completed phases:** none

## Phases

| Phase | Name | Steps | State |
| --- | --- | --- | --- |
| 0 | Proof | 7 | active |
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
| [05-mcp-server](steps/phase-0/05-mcp-server.md) | pending | |
| [06-inputs](steps/phase-0/06-inputs.md) | pending | |
| [07-gate](steps/phase-0/07-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing until 07-gate.

## Tried and dropped (max 5 lines; older ones move to history)

## Handoff notes (last 3)

### 02-runtime-spike — done (0b0989c)
- What exists: `ekran-core` `Runtime` trait (`apply`, `apply_all`, `surface_ids`, `tree`, `value`, `write`, `dispatch`) + `Node {id, component, props, scope, children}`; impl `A2uiRs::new()` over a2ui-runtime 0.4.0 + basic catalog; `tests/basic_examples.rs`.
- Next step uses: `A2uiRs::new()?.apply_all(&msgs)?; rt.tree(surface_id)?` → evaluated props; template children expanded with `scope` (e.g. `/rows/1`); empty `component` = placeholder.
- Run: `cargo test -p ekran-core --test basic_examples -- --nocapture`
- Measured: 43/43 basic examples load (39/43 before fixes); 74 deps; clean core build 25 s debug / 66.7 s release, 4 vCPU Xeon (results/2026-12-06-runtime-spike.json).
- Decision: D-009 (crate adopted; `@checks`/`@accessibility`/`@catalogId`/`@metadata` shim for a2ui#4044; progressive-rendering rules). Workspace rust-version → 1.88.
- Open: local `functionCall` actions not dispatched yet (NO_EVENT_ACTION); drop the key shim when a2ui-runtime catches up.

### 03-render-basic — done (d9ccca6)
- What exists: `ekran-egui` `draw(ui, &Node) -> DrawOutput {activations, placeholders}` (Text, Row, Column, List, Card, Button, Divider, Icon; others → labelled placeholder); `Theme::{Light,Dark}`; `headless::{render, render_messages, encode_png, decode_png, diff}`; `raster::Rasterizer` (CPU); `tests/snapshots.rs` + `tests/fixtures/*.json` → `snapshots/*.png`.
- Next step uses: `render_messages(&msgs, None, &HeadlessOptions{width, pixels_per_point, theme})` → `(Canvas, DrawOutput)`; `encode_png(&canvas)`; in a window call `draw(ui, &runtime.tree(id)?)` and feed `activations` to `Runtime::dispatch`.
- Run: `cargo test -p ekran-egui -- --nocapture` (`UPDATE_SNAPSHOTS=1` rewrites)
- Measured: gallery 22/43 with zero placeholders; snapshots identical within tolerance on ubuntu/macos/windows CI; tests 117 s → 0.7 s (results/2026-12-06-snapshot-tests.json). Visual check (contact-card, button): layout, text, icons, card border correct; primary button contrast fixed after.
- Decision: D-010 (own CPU rasterizer, no GPU/kittest), D-011 (egui =0.38.0 + monochrome emoji fonts for icons), D-012 (dev opt-level).
- Open: Row/Column `justify`/`weight` approximated (spaceBetween via columns); Markdown only headings/bold; CI clippy is newer than local 1.97 (pin toolchain?).

### 04-window-and-cli — done (4e364df)
- What exists: `ekran-egui` `Session::new(&msgs, surface)` + `Session::ui(ui) -> (DrawOutput, Option<Outcome>)`; `Outcome {surface, action, context, message, closed, timeout}` (`to_json`, `exit_code`); `show_window(session, &WindowOptions)` (eframe/glow, Esc closes, timeout); `Harness::click(id)`; `parse_payload`; `ekran` CLI `show <file|-> [--screenshot --timeout --title --size --theme --surface]`.
- Next step uses: MCP tool calls `parse_payload` → `Session::new` → `show_window` (main thread on macOS!) or `render_messages`+`encode_png` for screenshots; result `Outcome::to_json()`.
- Run: `cargo run -p ekran -- show crates/ekran-egui/tests/fixtures/approval.json --screenshot /tmp/a.png`
- Measured: release binary 24.5 MB (17.9 MB stripped), `--screenshot` 52 ms, 4 vCPU Xeon (results/2026-12-06-cli-binary.json); window not run (no display).
- Decision: D-013 (eframe glow, std arg parsing), D-014 (CLI JSON/exit-code contract).
- Open: binary size (release profile untuned); window focus/on-top only via `Focus` command, untested until 07-gate.

