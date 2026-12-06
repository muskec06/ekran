# Phase 0 — older handoff notes

### 01-skeleton — done (3a54c12)
- What exists: workspace `Cargo.toml` (MIT OR Apache-2.0), crates `ekran-core` (`VERSION`), `ekran-egui` (empty), `ekran` (bin prints version); `scripts/setup.sh`, `scripts/check.sh` (log /tmp/ekran-check.log, last line `check: OK|FAIL`), `scripts/vendor_sync.sh <commit>`; `.github/workflows/check.yml` (ubuntu/macos/windows); `NOTICE`.
- Next step uses: `vendor/a2ui/specification/v1_0/{json,test/cases}`, `vendor/a2ui/catalogs/basic/v1`; pinned commit in `vendor/UPSTREAM` (aaf3b14).
- Run: `bash scripts/setup.sh && bash scripts/check.sh`
- Measured: nothing.
- Decision: Cargo.lock committed (binary crate); `unsafe_code = "forbid"` workspace lint; vendor copies spec v1_0 test/ (conformance cases) but not root `conformance/`.
- Open: none (CI green on ubuntu, macos, windows: run 47690042564).
