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
