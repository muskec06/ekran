# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-1/09-gate
**Report counter:** 2/4 completed steps
**Last report:** dev/reports/2026-12-07-phase-1-interim-2.md
**Completed phases:** 0 (gate 2026-12-07)

## Phases

| Phase | Name | Steps | State |
| --- | --- | --- | --- |
| 0 | Proof | 8 | done |
| 1 | Useful | 10 | active |
| 2 | Launch | — | pending |
| 3 | Beyond | — | pending |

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
| [08-release](steps/phase-1/08-release.md) | done | (this push) |
| [09-gate](steps/phase-1/09-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing. (Tags are pushed by the user: the session proxy refuses tag pushes.)

## Tried and dropped (max 5 lines; older ones move to history)
- Pushing a git tag from the cloud session: proxy answers 403 (branch pushes only) → the user pushes tags.

## Handoff notes (last 3)

### 06-express — done (7b1da0e)
- What exists: ekran-core `express` (feature): `compile_express(&str)`, `to_express(&[Value])`; `dev_catalog_document()`; CLI `show --express`, `to-express`; MCP `format: "express"` (schema lists it only when built in); examples/*.express; scripts/express_size.py; check.sh also runs clippy/tests with the feature
- Next step uses: `compile_express` for any text input path
- Run: cargo run -p ekran --features express -- show examples/approve.express --express --screenshot /tmp/a.png
- Measured: Express 36–50 % fewer chars than compact JSON (4 examples, total -45 %; no tokenizer); pixel-identical renders; binary +0.53 MB (16.83 MB)
- Decision: D-026
- Open: `--follow` does not take Express (JSON Lines only); upstream's token claim not reproduced

### 07-terminal-fallback — done (e5f225b)
- What exists: ekran-egui `terminal` (`show_terminal(session, input, output, &TerminalOptions)`, `display_available()`, `detect_image_protocol`, `inline_image`); Session `tree`/`write`/`activate`; CLI `--terminal`, `terminal_io` (/dev/tty, else stdin+stderr), window-error fallback; MCP `NO_DISPLAY` tool error; scripts/terminal_test.py (pty, in CI window-linux)
- Next step uses: `ekran show <file>` works with or without a display; release job can smoke-test with `--terminal`
- Run: python3 scripts/terminal_test.py
- Measured: tests 100; pty checks 9/9 (approve Enter/1/q/timeout, NO_COLOR, kitty image, window-fail fallback); Xvfb window tests 13/13; binary 16.45 MB (was 16.30)
- Decision: D-027
- Open: iTerm2/kitty image not seen in a real terminal (escape bytes tested only); Windows console path not run; Tabs/Modal shown flattened

### 08-release — done (this push)
- What exists: .github/workflows/release.yml (tag vX.Y.Z → 5 targets, SHA256SUMS, GitHub Release, install job on 4 runners); install.sh, install.ps1; version 0.1.0-rc.1; docs/claude-code.md "Install"; check.sh runs gate_phase0
- Next step uses: release v0.1.0-rc.1 (pre-release) on GitHub; `EKRAN_VERSION=v0.1.0-rc.1 sh install.sh`
- Run: EKRAN_VERSION=v0.1.0-rc.1 sh install.sh
- Measured: release run 47811615767 all green (build 5/5, publish, install 4/4 incl. install.ps1), ~8 min; archives 5.7–7.3 MB (results/2026-12-07-release-rc1.json); install from the real release in the container OK
- Decision: D-028; tags are pushed by the user (proxy 403 on tag push)
- Open: unsigned binaries (Gatekeeper/SmartScreen from a browser download not tried); Windows ARM64 uses the x86_64 build
