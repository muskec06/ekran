# Phase 0 — older handoff notes

### 01-skeleton — done (3a54c12)
- What exists: workspace `Cargo.toml` (MIT OR Apache-2.0), crates `ekran-core` (`VERSION`), `ekran-egui` (empty), `ekran` (bin prints version); `scripts/setup.sh`, `scripts/check.sh` (log /tmp/ekran-check.log, last line `check: OK|FAIL`), `scripts/vendor_sync.sh <commit>`; `.github/workflows/check.yml` (ubuntu/macos/windows); `NOTICE`.
- Next step uses: `vendor/a2ui/specification/v1_0/{json,test/cases}`, `vendor/a2ui/catalogs/basic/v1`; pinned commit in `vendor/UPSTREAM` (aaf3b14).
- Run: `bash scripts/setup.sh && bash scripts/check.sh`
- Measured: nothing.
- Decision: Cargo.lock committed (binary crate); `unsafe_code = "forbid"` workspace lint; vendor copies spec v1_0 test/ (conformance cases) but not root `conformance/`.
- Open: none (CI green on ubuntu, macos, windows: run 47690042564).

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

### 05-mcp-server — done (b45645b)
- What exists: `crates/ekran/src/mcp.rs` (`serve()`: JSON-RPC over stdio; tools `show`, `screenshot`, `close`); `base64.rs`; lib `ekran_egui::screenshot(&msgs, surface, &opts) -> Screenshot` (shared by CLI and MCP); `WindowOptions.close` signal; `Runtime::apply_all` errors prefixed `messages[i]:`; `docs/claude-code.md`.
- Next step uses: new input components draw in `ekran-egui/src/draw.rs` and write back via `Runtime::write(surface, scope, path, value)` (Session needs `&mut` runtime access for that).
- Run: `cargo test -p ekran --test mcp`
- Measured: nothing new.
- Decision: D-015 (own JSON-RPC loop, no rmcp), D-016 (main-thread request loop; `close` from reader thread).
- Open: `show` over MCP untested with a real window (07-gate); `close` answers before queued requests (by design).

## Phase 0

**Steps marked [SCREEN] need the user to run one command on their own machine.**

| Step | State | Commit |
| --- | --- | --- |
| [01-skeleton](../steps/phase-0/01-skeleton.md) | done | 3a54c12 |
| [02-runtime-spike](../steps/phase-0/02-runtime-spike.md) | done | 0b0989c |
| [03-render-basic](../steps/phase-0/03-render-basic.md) | done | d9ccca6 |
| [04-window-and-cli](../steps/phase-0/04-window-and-cli.md) | done | 4e364df |
| [05-mcp-server](../steps/phase-0/05-mcp-server.md) | done | b45645b |
| [06a-inputs](../steps/phase-0/06a-inputs.md) | done | 9f94aab |
| [06b-tabs-modal](../steps/phase-0/06b-tabs-modal.md) | done | 5fbc94b |
| [07-gate](../steps/phase-0/07-gate.md) | done | 432ab2e |

States: pending · partial · done · skipped · deferred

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
