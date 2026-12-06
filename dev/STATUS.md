# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-0/02-runtime-spike
**Report counter:** 1/4 completed steps
**Last report:** none
**Completed phases:** none

## Phases

| Phase | Name | Steps | State |
| --- | --- | --- | --- |
| 0 | Proof | 7 | active |
| 1 | Useful | — | steps written at the Phase 0 gate |
| 2 | Launch | — | pending |
| 3 | Beyond | — | pending |

## Phase 0

**Steps marked [SCREEN] need the user to run one command on their own machine.**

| Step | State | Commit |
| --- | --- | --- |
| [01-skeleton](steps/phase-0/01-skeleton.md) | done | 3a54c12 |
| [02-runtime-spike](steps/phase-0/02-runtime-spike.md) | pending | |
| [03-render-basic](steps/phase-0/03-render-basic.md) | pending | |
| [04-window-and-cli](steps/phase-0/04-window-and-cli.md) | pending | |
| [05-mcp-server](steps/phase-0/05-mcp-server.md) | pending | |
| [06-inputs](steps/phase-0/06-inputs.md) | pending | |
| [07-gate](steps/phase-0/07-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing until 07-gate.

## Tried and dropped (max 5 lines; older ones move to history)

## Handoff notes (last 3)

### 01-skeleton — done (3a54c12)
- What exists: workspace `Cargo.toml` (MIT OR Apache-2.0), crates `ekran-core` (`VERSION`), `ekran-egui` (empty), `ekran` (bin prints version); `scripts/setup.sh`, `scripts/check.sh` (log /tmp/ekran-check.log, last line `check: OK|FAIL`), `scripts/vendor_sync.sh <commit>`; `.github/workflows/check.yml` (ubuntu/macos/windows); `NOTICE`.
- Next step uses: `vendor/a2ui/specification/v1_0/{json,test/cases}`, `vendor/a2ui/catalogs/basic/v1`; pinned commit in `vendor/UPSTREAM` (aaf3b14).
- Run: `bash scripts/setup.sh && bash scripts/check.sh`
- Measured: nothing.
- Decision: Cargo.lock committed (binary crate); `unsafe_code = "forbid"` workspace lint; vendor copies spec v1_0 test/ (conformance cases) but not root `conformance/`.
- Open: none (CI green on ubuntu, macos, windows: run 47690042564).

