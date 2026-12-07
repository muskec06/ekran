# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-2/01-agent-guidance
**Report counter:** 0/4 completed steps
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
| 00-macos-window-ci (user request, no step file) | done | (this push) |
| [01-agent-guidance](steps/phase-2/01-agent-guidance.md) | pending | |
| [02-measure](steps/phase-2/02-measure.md) | pending | |
| [03-readme](steps/phase-2/03-readme.md) | pending | |
| [04-recording](steps/phase-2/04-recording.md) [SCREEN] | pending | |
| [05-comparison](steps/phase-2/05-comparison.md) | pending | |
| [06-legal-community](steps/phase-2/06-legal-community.md) | pending | |
| [07-release](steps/phase-2/07-release.md) | pending | |
| [08-gate](steps/phase-2/08-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing.

## Tried and dropped (max 5 lines; older ones move to history)
- Pushing a git tag from the cloud session: proxy answers 403 (branch pushes only) → the user pushes tags.

## Handoff notes (last 3)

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

### 00-macos-window-ci — done (this push)
- What exists: scripts/window_test.py also on macOS (Quartz window list, System Events keys, "not measured" if keys are refused, screen capture); CI job window-macos (artifact: result JSON + PNG)
- Run: python scripts/window_test.py (macOS: pip install pyobjc-framework-Quartz)
- Measured: macOS runner (Darwin 25.6 arm64 VM, 5 CPUs) 13/13 incl. key input; first frame median 203.6 ms (155.9–450.8, 5 runs; VM, not a desktop) → results/2026-12-07-window-macos.json
- Decision: macOS real-window behaviour is checked in CI instead of by the user (user has no Mac)
