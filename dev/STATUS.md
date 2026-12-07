# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-2/03-readme (partial: waiting for the user [SCREEN] check)
**Report counter:** 2/4 completed steps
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
| [03-readme](steps/phase-2/03-readme.md) | partial | (this push) |
| [04-recording](steps/phase-2/04-recording.md) [SCREEN] | pending | |
| [05-comparison](steps/phase-2/05-comparison.md) | pending | |
| [06-legal-community](steps/phase-2/06-legal-community.md) | pending | |
| [07-release](steps/phase-2/07-release.md) | pending | |
| [08-gate](steps/phase-2/08-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- [SCREEN] 03-readme: follow README.md from "Install" to the first prompt on a machine or Windows user account without Ekran; report every step that did not work as written.

## Tried and dropped (max 5 lines; older ones move to history)
- Pushing a git tag from the cloud session: proxy answers 403 (branch pushes only) → the user pushes tags.

## Handoff notes (last 3)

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

### 03-readme — partial (this push)
- What exists: README.md rewritten (install, Claude Code, CLI, examples, numbers from results/, roadmap states); docs/install.md, docs/cli.md (help text checked), docs/troubleshooting.md; docs/images/*.png from scripts/readme_images.sh; scripts/readme_check.py in check.sh (every shell block marked; marked ones run; links resolve)
- Run: python3 scripts/readme_check.py
- Measured: 5 blocks run, 17 skipped (install/window/terminal), 0 failures
- Remaining: user [SCREEN] follows the README on a fresh machine/account; fix what they report
