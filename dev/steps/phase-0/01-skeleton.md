# 01 — Skeleton

**Goal:** An empty but working repository that one command sets up and checks.

**Read:** CLAUDE.md "Commands" and "Standard rule".

**Do**
- Cargo workspace: `crates/ekran-core` (lib), `crates/ekran-egui` (lib), `crates/ekran` (bin, prints version).
- `scripts/setup.sh`, `scripts/check.sh` (fmt --check, clippy -D warnings, test; full log to /tmp, summary on screen; last line `check: OK|FAIL`).
- `scripts/vendor_sync.sh <commit>`: copy from a2ui-project/a2ui into `vendor/a2ui` only: specification/v1_0 (docs, json, test), the v1 basic catalog with its examples, LICENSE. Record the commit in `vendor/UPSTREAM`.
- GitHub Actions: check.sh on ubuntu, macos, windows.
- `LICENSE-MIT`, `LICENSE-APACHE` and `README.md` already exist: do not rewrite them. Set `license = "MIT OR Apache-2.0"` in the workspace Cargo.toml and add `NOTICE` once the vendored A2UI files are in.

**Done when:** `bash scripts/setup.sh && bash scripts/check.sh` clean; CI green on 3 OS; pushed.

**Out of scope:** Any protocol or rendering code.
