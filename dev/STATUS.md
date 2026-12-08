# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-2/06-legal-community (waiting for the user's answer on the name check), then 07-release
**Report counter:** 1/4 completed steps
**Last report:** dev/reports/2026-12-08-phase-2-interim.md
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
| [04-recording](steps/phase-2/04-recording.md) [SCREEN] | done | eb4afc3 |
| [05-comparison](steps/phase-2/05-comparison.md) | done | (this push) |
| [06-legal-community](steps/phase-2/06-legal-community.md) | partial (name question open) | this push |
| [07-release](steps/phase-2/07-release.md) | pending | |
| [08-gate](steps/phase-2/08-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing (optional: look at docs/images/demo.gif).

## Tried and dropped (max 5 lines; older ones move to history)
- Pushing a git tag from the cloud session: proxy answers 403 (branch pushes only) → the user pushes tags.

## Handoff notes (last 3)

### 04-recording — done (eb4afc3)
- What exists: scripts/record_demo.py (Xvfb 1280×720, xterm, real window, pointer click on Approve found in a captured frame, terminal log must show "Approved"); examples/migrate-demo.sh; scripts/recording_to_gif.sh; docs/images/demo.gif in the README top
- Run: python3 scripts/record_demo.py
- Measured: 7.6 s; demo.gif 79 KB, demo.webp 687 KB (results/2026-12-08-recording.json); frames: button visible 2.5–5 s, gone after the click
- Decision: D-032 (Linux recording of a script, captioned as such)
- Open: no agent in the scene; GIF not looked at by me (image budget)

### 05-comparison — done (this push)
- What exists: docs/comparison.md (8 alternatives × what/web view/terminal agent/A2UI/platforms/headless/licence, dated 2026-12-08); results/2026-12-08-comparison-sources.json (sources, registry dates, what we verified directly); README "Related work" links it
- Next step uses: licence facts of dependencies (06); comparison claims must be re-checked on launch day (LAUNCH "Should")
- Run: n.a. (re-check sources by hand)
- Measured: none (facts from sources); verified directly: webview-cli macOS-only/WKWebView, Claude Code has no MCP Apps mark in the client matrix
- Open: GitHub API was unavailable (403) for the research, so last activity is from npm/crates.io

### 06-legal-community — partial (this push)
- What exists: scripts/third_party.py (--check in check.sh; --out writes THIRD-PARTY-NOTICES.txt: 331 crates, licence texts, font, A2UI); release.yml puts it in every archive; licenses/BSL-1.0.txt (clipboard-win ships none); NOTICE (font, notices); SECURITY.md; CONTRIBUTING.md; .github/ISSUE_TEMPLATE/{bug,feature,config}.yml
- Run: python3 scripts/third_party.py --check
- Measured: 331 crates in the binary, 168 distinct licence texts, 0 licence problems; notices file 614 KB
- Open: notices inside an archive not yet seen (first release run is 07); private vulnerability reporting must be enabled in repo settings (user)
- Remaining: user's answer on trademark / package-name check for "ekran"
