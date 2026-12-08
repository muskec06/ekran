# Phase 2 history

### 00-macos-window-ci — done (06d243a)
- What exists: scripts/window_test.py also on macOS (Quartz window list, System Events keys, "not measured" if keys are refused, screen capture); CI job window-macos (artifact: result JSON + PNG)
- Run: python scripts/window_test.py (macOS: pip install pyobjc-framework-Quartz)
- Measured: macOS runner (Darwin 25.6 arm64 VM, 5 CPUs) 13/13 incl. key input; first frame median 203.6 ms (155.9–450.8, 5 runs; VM, not a desktop) → results/2026-12-07-window-macos.json
- Decision: macOS real-window behaviour is checked in CI instead of by the user (user has no Mac)

### 01-agent-guidance — done (eba1d54)
- What exists: ekran-core `hints` (`hint(&str) -> Option<String>`, `warnings(&[Value]) -> Vec<String>`); MCP `payload_error`, `with_warnings`, payload rules in INSTRUCTIONS + messages schema; CLI `error.hint`, `warnings` in results; docs/claude-code.md "Writing payloads"
- Next step uses: results/ files for every README number
- Run: cargo test -p ekran --test mcp payload_mistakes_get_hints
- Measured: +1166 chars per MCP session (instructions 704→1162, tools/list 4687→5395); tokens not measured
- Decision: D-030
- Open: hints match error text from a2ui-runtime; a crate update may change the wording (tests will catch it)

### 02-measure — done (3a8f901)
- What exists: scripts/measure_release.py (size, headless, MCP cold/warm, window first frame; medians of 7); .github/workflows/measure.yml (installs a tag with the install scripts on 4 runners; dispatch input `tag`)
- Next step uses: results/2026-12-07-measure-{linux-x86_64,linux-aarch64,darwin-arm64,windows-amd64}.json (v0.1.0-rc.1, run 47857254019)
- Run: gh workflow measure (or python3 scripts/measure_release.py <ekran>)
- Measured (medians, GitHub runners): binary 12.1 (macOS) – 16.5 MB (Linux x86_64), archives 5.7–7.3 MB; headless screenshot 55–112 ms; MCP first screenshot incl. start 56–104 ms, warm 41–54 ms; first window frame Linux Xvfb 86–97 ms, macOS VM 406 ms, Windows not measured (no frame in 60 s on the runner)
- Open: real-desktop cold start (user's Windows PC) not measured; VM numbers vary run to run (macOS 204 ms in window_test vs 406 ms here)

### 03-readme — done (3c455da)
- What exists: README.md rewritten (install, Claude Code, CLI, examples, numbers from results/, roadmap states); docs/install.md, docs/cli.md (help text checked), docs/troubleshooting.md; docs/images/*.png from scripts/readme_images.sh; scripts/readme_check.py in check.sh (every shell block marked; marked ones run; links resolve)
- Run: python3 scripts/readme_check.py
- Measured: 5 blocks run, 17 skipped (install/window/terminal), 0 failures
- Decision: D-031 ([SCREEN] check replaced by clean-runner installs; binaries.yml removed)
- Next step uses: docs/images/ for the recording; README top section

### 04-recording — done (eb4afc3)
- What exists: scripts/record_demo.py (Xvfb 1280×720, xterm, real window, pointer click on Approve found in a captured frame, terminal log must show "Approved"); examples/migrate-demo.sh; scripts/recording_to_gif.sh; docs/images/demo.gif in the README top
- Run: python3 scripts/record_demo.py
- Measured: 7.6 s; demo.gif 79 KB, demo.webp 687 KB (results/2026-12-08-recording.json); frames: button visible 2.5–5 s, gone after the click
- Decision: D-032 (Linux recording of a script, captioned as such)
- Open: no agent in the scene; GIF not looked at by me (image budget)
