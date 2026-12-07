# Phase 1 — history

### 00-xvfb-window-tests — done (e573195)
- What exists: scripts/window_test.py (Enter/Escape/timeout/MCP close+action, first frame), CI job `window-linux`; window.rs `show_window` turns window-system panics into `Err` (catch_unwind)
- Next step uses: `xvfb-run -a python3 scripts/window_test.py` after any window change
- Run: xvfb-run -a python3 scripts/window_test.py
- Measured: first frame median 89.1 ms (5 runs), release, Xvfb + Mesa software GL, 4-CPU container; 7/7 checks pass
- Decision: D-020 (Phase 1 continues), D-021 (Xvfb window tests)
- Open: macOS/Windows real windows and GPU/DPI still checked by the user only
