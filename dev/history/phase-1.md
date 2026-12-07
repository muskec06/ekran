# Phase 1 — history

### 00-xvfb-window-tests — done (e573195)
- What exists: scripts/window_test.py (Enter/Escape/timeout/MCP close+action, first frame), CI job `window-linux`; window.rs `show_window` turns window-system panics into `Err` (catch_unwind)
- Next step uses: `xvfb-run -a python3 scripts/window_test.py` after any window change
- Run: xvfb-run -a python3 scripts/window_test.py
- Measured: first frame median 89.1 ms (5 runs), release, Xvfb + Mesa software GL, 4-CPU container; 7/7 checks pass
- Decision: D-020 (Phase 1 continues), D-021 (Xvfb window tests)
- Open: macOS/Windows real windows and GPU/DPI still checked by the user only

### 01-release-profile — done (fb59022)
- What exists: workspace Cargo.toml `[profile.release]` (strip, lto fat, codegen-units 1); rust-toolchain.toml (1.97.0, also in CI); results/2026-12-07-release-profile.json (8 variants + cargo-bloat crate list)
- Next step uses: `bash scripts/measure.sh` (now measures the window when DISPLAY is set, e.g. Xvfb)
- Run: DISPLAY=:99 bash scripts/measure.sh
- Measured: 25.0 → 15.2 MB; headless 49.5 → 48.2 ms; Xvfb first frame 77.8 ms (4-CPU container)
- Decision: D-022 (no panic abort: catch_unwind; no opt-level s/z: render +24 %/+84 %)
- Open: size candidates (jsonschema ≈ 3 MiB via a2ui-runtime, embedded fonts) recorded, not done

### 02-image — done (f597e2b)
- What exists: ekran-core `assets` (`AssetPolicy::allow_dir/load`, `AssetError`), `base64` (moved from ekran, + `decode`); ekran-egui `media` (Image fit/variant, Video poster box, AudioPlayer label box, `set_asset_policy`); `DrawOutput.asset_errors`, `HeadlessOptions.assets`, `WindowOptions.assets`; CLI `show --allow-dir`, `ekran mcp --allow-dir`
- Next step uses: `Session::ui` unchanged; images are cached per egui context by URL
- Run: cargo test -p ekran-egui --test snapshots media
- Measured: gallery 43/43 with zero placeholders (was 30/43); binary 15.59 MB (was 15.22); Xvfb window tests 7/7
- Decision: D-023 (asset policy)
- Open: Video/AudioPlayer have no playback; README "Planned usage" still says not implemented (launch step)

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
| [07-terminal-fallback](steps/phase-1/07-terminal-fallback.md) | done | e5f225b |
| [08-release](steps/phase-1/08-release.md) | done | fd28adb |
| [09-gate](steps/phase-1/09-gate.md) | done | (gate push, after 19bc191) |

### 07-terminal-fallback — done (e5f225b)
- What exists: ekran-egui `terminal` (`show_terminal(session, input, output, &TerminalOptions)`, `display_available()`, `detect_image_protocol`, `inline_image`); Session `tree`/`write`/`activate`; CLI `--terminal`, `terminal_io` (/dev/tty, else stdin+stderr), window-error fallback; MCP `NO_DISPLAY` tool error; scripts/terminal_test.py (pty, in CI window-linux)
- Next step uses: `ekran show <file>` works with or without a display; release job can smoke-test with `--terminal`
- Run: python3 scripts/terminal_test.py
- Measured: tests 100; pty checks 9/9 (approve Enter/1/q/timeout, NO_COLOR, kitty image, window-fail fallback); Xvfb window tests 13/13; binary 16.45 MB (was 16.30)
- Decision: D-027
- Open: iTerm2/kitty image not seen in a real terminal (escape bytes tested only); Windows console path not run; Tabs/Modal shown flattened

### 08-release — done (fd28adb)
- What exists: .github/workflows/release.yml (tag vX.Y.Z → 5 targets, SHA256SUMS, GitHub Release, install job on 4 runners); install.sh, install.ps1; version 0.1.0-rc.1; docs/claude-code.md "Install"; check.sh runs gate_phase0
- Next step uses: release v0.1.0-rc.1 (pre-release) on GitHub; `EKRAN_VERSION=v0.1.0-rc.1 sh install.sh`
- Run: EKRAN_VERSION=v0.1.0-rc.1 sh install.sh
- Measured: release run 47811615767 all green (build 5/5, publish, install 4/4 incl. install.ps1), ~8 min; archives 5.7–7.3 MB (results/2026-12-07-release-rc1.json); install from the real release in the container OK
- Decision: D-028; tags are pushed by the user (proxy 403 on tag push)
- Open: unsigned binaries (Gatekeeper/SmartScreen from a browser download not tried); Windows ARM64 uses the x86_64 build

### 09-gate — done (this push)
- What exists: scripts/gate_phase1.py (in CI on 3 OS); results/2026-12-07-gate-phase1-user.json; dev/steps/phase-2/01–08; final report
- Next step uses: Phase 2 step files; agent friction list in the user result file
- Run: python3 scripts/gate_phase1.py
- Measured: gate Linux 10/10, macOS 10/10, Windows 9/9 (CI 8bb431a); user on Windows: install.ps1, MCP open→update×10→wait, dev-catalog review window, choice returned
- Open: macOS real window not tried by the user; Remote Control does not offer the user's folders to cloud sessions
