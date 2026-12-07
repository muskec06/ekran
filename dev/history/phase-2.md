# Phase 2 history

### 00-macos-window-ci — done (06d243a)
- What exists: scripts/window_test.py also on macOS (Quartz window list, System Events keys, "not measured" if keys are refused, screen capture); CI job window-macos (artifact: result JSON + PNG)
- Run: python scripts/window_test.py (macOS: pip install pyobjc-framework-Quartz)
- Measured: macOS runner (Darwin 25.6 arm64 VM, 5 CPUs) 13/13 incl. key input; first frame median 203.6 ms (155.9–450.8, 5 runs; VM, not a desktop) → results/2026-12-07-window-macos.json
- Decision: macOS real-window behaviour is checked in CI instead of by the user (user has no Mac)
