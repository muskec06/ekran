# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-2/04-recording (partial: waiting for the user's recording)
**Report counter:** 3/4 completed steps
**Last report:** dev/reports/2026-12-07-phase-1-final.md
**Completed phases:** 0 (gate 2026-12-07), 1 (gate 2026-12-07)

## Phases

| Phase | Name | Steps | State |
| --- | --- | --- | --- |
| 0 | Proof | 8 | done |
| 1 | Useful | 10 | done |
| 2 | Launch | 9 | active |
| 3 | Beyond | — | pending |

## Phase 2

User decision at the Phase 1 gate (2026-12-07): continue.

| Step | State | Commit |
| --- | --- | --- |
| 00-macos-window-ci (user request, no step file) | done | 06d243a |
| [01-agent-guidance](steps/phase-2/01-agent-guidance.md) | done | eba1d54 |
| [02-measure](steps/phase-2/02-measure.md) | done | 3a8f901 |
| [03-readme](steps/phase-2/03-readme.md) | done | 175858e + this push |
| [04-recording](steps/phase-2/04-recording.md) [SCREEN] | partial | (this push) |
| [05-comparison](steps/phase-2/05-comparison.md) | pending | |
| [06-legal-community](steps/phase-2/06-legal-community.md) | pending | |
| [07-release](steps/phase-2/07-release.md) | pending | |
| [08-gate](steps/phase-2/08-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- [SCREEN] 04-recording: record Claude Code + Ekran on Windows and send the video (steps: dev/reports/2026-12-08-recording-instructions.md).

## Tried and dropped (max 5 lines; older ones move to history)
- Pushing a git tag from the cloud session: proxy answers 403 (branch pushes only) → the user pushes tags.

## Handoff notes (last 3)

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

### 04-recording — partial (this push)
- What exists: scripts/recording_to_gif.sh (trim ≤10 s, 800 px, 12 fps → docs/images/demo.webp + demo.gif, 2 MB budget, results/<date>-recording.json); user steps in dev/reports/2026-12-08-recording-instructions.md
- Run: bash scripts/recording_to_gif.sh <video> [start_s] [length_s]
- Measured: test pattern 1920×1080, 9 s → webp 0.66 MB, gif 1.70 MB (script check only)
- Remaining: user's video → convert → README top (alt text) → readme_check
