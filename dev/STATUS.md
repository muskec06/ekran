# Status

Each session does the first "pending" or "partial" step in the table below.
Rules: CLAUDE.md → "Session rules".

**Next step:** phase-1/04-dev-catalog-a
**Report counter:** 0/4 completed steps
**Last report:** dev/reports/2026-12-07-phase-1-interim.md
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
| [03-live-updates](steps/phase-1/03-live-updates.md) | done | (this push) |
| [04-dev-catalog-a](steps/phase-1/04-dev-catalog-a.md) | pending | |
| [05-dev-catalog-b](steps/phase-1/05-dev-catalog-b.md) | pending | |
| [06-express](steps/phase-1/06-express.md) | pending | |
| [07-terminal-fallback](steps/phase-1/07-terminal-fallback.md) | pending | |
| [08-release](steps/phase-1/08-release.md) | pending | |
| [09-gate](steps/phase-1/09-gate.md) | pending | |

States: pending · partial · done · skipped · deferred

## Waiting on the user
- Nothing.

## Tried and dropped (max 5 lines; older ones move to history)

## Handoff notes (last 3)

### 01-release-profile — done (fb59022)
- What exists: workspace Cargo.toml `[profile.release]` (strip, lto fat, codegen-units 1); rust-toolchain.toml (1.97.0, also in CI); results/2026-12-07-release-profile.json (8 variants + cargo-bloat crate list)
- Next step uses: `bash scripts/measure.sh` (now measures the window when DISPLAY is set, e.g. Xvfb)
- Run: DISPLAY=:99 bash scripts/measure.sh
- Measured: 25.0 → 15.2 MB; headless 49.5 → 48.2 ms; Xvfb first frame 77.8 ms (4-CPU container)
- Decision: D-022 (no panic abort: catch_unwind; no opt-level s/z: render +24 %/+84 %)
- Open: size candidates (jsonschema ≈ 3 MiB via a2ui-runtime, embedded fonts) recorded, not done

### 02-image — done (f597e2b)
- What exists: ekran-core `assets` (`AssetPolicy::allow_dir/load`, `AssetError`), `base64` (moved from ekran, + `decode`); ekran-egui `media` (Image fit/variant, Video poster box, AudioPlayer label box, `set_asset_policy`); `DrawOutput.asset_errors`, `HeadlessOptions.assets`, `WindowOptions.assets`; CLI `show --allow-dir`, `ekran mcp --allow-dir`
- Next step uses: `Session::ui` unchanged; images are cached per egui context by URL
- Run: cargo test -p ekran-egui --test snapshots media
- Measured: gallery 43/43 with zero placeholders (was 30/43); binary 15.59 MB (was 15.22); Xvfb window tests 7/7
- Decision: D-023 (asset policy)
- Open: Video/AudioPlayer have no playback; README "Planned usage" still says not implemented (launch step)

### 03-live-updates — done (this push)
- What exists: ekran-egui `show_window_live(session, options, Live {updates, actions})`, `LiveUpdate`, `Session::apply`, `Harness::apply`; MCP tools `open`/`update`/`wait` (mcp.rs `WindowJob`, `LiveHandle`); CLI `show - --follow`; examples/progress.json, progress.jsonl, progress-stream.py
- Next step uses: `Session::apply(&[Value])` for any message source
- Run: python3 examples/progress-stream.py | ekran show - --follow
- Measured: tests 77 (live stream round trip, snapshots progress-running/-done); binary 15.71 MB; Xvfb window tests 13/13 incl. MCP open→update×13→wait→Enter→close and CLI --follow
- Decision: D-024
- Open: update latency up to 100 ms (poll); `wait` without timeout blocks until a click or close
