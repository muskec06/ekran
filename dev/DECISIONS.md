# Standing decisions

Read every session. One line each: `D-NNN | date | step | decision | reason`.
A changed decision stays; append "→ replaced by D-MMM".

| No | Date | Step | Decision | Reason |
| --- | --- | --- | --- | --- |
| D-001 | 2026-12-06 | planning | Product is "a screen for terminal agents", not a protocol library | Existing Rust A2UI renderers have almost no users; tools with a visible use do |
| D-002 | 2026-12-06 | planning | Input format is standard A2UI v1.0; extensions only as a custom catalog; no private format | Compatibility with existing agents and SDKs |
| D-003 | 2026-12-06 | planning | Protocol state from an existing crate if the phase-0/02 spike accepts it; otherwise minimal own runtime | Do not rewrite a conformance-tested runtime → replaced by D-009 |
| D-004 | 2026-12-06 | planning | Renderer is egui; no web view | Pure Rust, headless snapshot tests, small binary |
| D-005 | 2026-12-06 | planning | A2UI Express is Phase 1, behind a cargo feature, pinned to an upstream commit | Upstream proposal, may change |
| D-006 | 2026-12-06 | planning | Licence MIT OR Apache-2.0 | Adoption first; matches the Rust ecosystem |
| D-007 | 2026-12-06 | planning | Repository is English; dev/reports are Turkish; chat with the user is Turkish | Public project, reports are for the user |
| D-008 | 2026-12-06 | planning | Cloud sessions verify by headless snapshots; real windows by CI matrix and [SCREEN] steps | No display in the cloud session |
| D-009 | 2026-12-06 | 02-runtime-spike | Protocol state from `a2ui-runtime` 0.4.0 + `a2ui-catalog-basic` 0.4.0 behind `ekran_core::Runtime` (`A2uiRs`); adapter renames the 4 `@`-prefixed envelope keys (a2ui#4044) and allows orphan/dangling/missing-root for progressive rendering | 43/43 vendored basic examples load (39/43 without the adapter fixes); 74 deps, clean core build 25 s debug / 66.7 s release on 4 vCPU (results/2026-12-06-runtime-spike.json); drop the key shim when a2ui-runtime follows #4044 |
| D-010 | 2026-12-06 | 03-render-basic | Headless rendering = egui tessellation + own CPU rasterizer (`ekran_egui::raster`) → PNG; no GPU, no egui_kittest | Container has no Vulkan/GL device; CPU path gives the same pixels on every OS and powers `--screenshot` without a display |
| D-011 | 2026-12-06 | 03-render-basic | egui pinned `=0.38.0`, features `default_fonts` + `monochrome_emoji_fonts`; basic-catalog icons drawn as glyphs from those fonts | All 59 catalog icon names have a glyph (tested); no icon font or SVG dependency |
| D-012 | 2026-12-06 | 03-render-basic | dev profile: opt-level 1, dependencies opt-level 2 | Snapshot tests 117 s → 10 s (results/2026-12-06-snapshot-tests.json) |
| D-013 | 2026-12-06 | 04-window-and-cli | Window via eframe =0.38.0 with the glow (OpenGL) backend, default features off (x11, wayland, default_fonts); CLI args parsed with std, no clap | Smaller than wgpu and builds with no system dev packages; one subcommand does not justify a parser dependency |
| D-014 | 2026-12-06 | 04-window-and-cli | CLI result JSON `{surface, action, context, closed, timeout}`; errors print `{error:{code,message}}` on stdout and a log line on stderr; exit 0/1/2/3 | Agents parse stdout in every case; `timeout` added so exit 3 is visible in the JSON too |
| D-015 | 2026-12-06 | 05-mcp-server | MCP server is a minimal std JSON-RPC loop (initialize, ping, tools/list, tools/call; protocol 2024-11-05..2025-06-18), not the `rmcp` SDK | rmcp pulls tokio and an async stack for 4 methods; windows must run on the main thread anyway; a scripted-client test covers the protocol |
| D-016 | 2026-12-06 | 05-mcp-server | MCP requests run in order on the main thread; `close` is answered by the stdin reader thread and signals the open window | eframe reuses one event loop per thread and macOS needs the main thread; close must work while `show` blocks |
| D-017 | 2026-12-06 | 06a-inputs | Input check messages appear after the user first edits the field; only a Button's own `@checks` disable it (as the spec says); Enter activates the first enabled primary button unless a multi-line field has focus | Spec defines check results and button disabling, not when to show field errors; showing "required" on an untouched form is noise |
| D-018 | 2026-12-07 | 06b-tabs-modal | Activating a Modal's trigger only opens the content; the trigger's own event is not returned, so `show` keeps waiting; Escape closes an open Modal before the window | Ekran's `show` ends on the first event; ending it on "open dialog" would make Modal unusable |
| D-019 | 2026-12-07 | 07-gate | Phase 0 gate passed: headless gate 12/12 on 3 OS in CI; user confirmed on Windows that an MCP call from Claude Code showed the table and approval card and returned the choices; Phase 1 steps written (9) | Phase goal met; window first-frame time and focus/DPI not reported yet, asked again in Phase 1 |
| D-020 | 2026-12-07 | 07-gate | User chose "continue": Phase 1 is active with the 9 proposed steps | Gate decision by the user |
| D-021 | 2026-12-07 | 00-xvfb-window-tests | Real-window behaviour on Linux is tested by `scripts/window_test.py` under Xvfb + Mesa software GL with xdotool (no window manager: `windowfocus` + XTest keys), in the session and as a CI job; a window-system panic (e.g. missing libxkbcommon-x11) becomes a `WINDOW_ERROR` JSON result via `catch_unwind` | User asked the agent to test windows itself; covers Enter/Escape/timeout/MCP close without the user's machine. macOS/Windows real windows and real-GPU DPI still need the user |
