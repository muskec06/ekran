# 01 — Release profile and toolchain pin

**Goal:** A smaller binary, measured, and a CI that cannot drift from local clippy.

**Read:** results/2026-12-07-measure-linux.json; workspace Cargo.toml profiles.

**Do**
- Try release settings one at a time (strip, lto = "thin"/"fat", codegen-units = 1, opt-level "s"/"z", panic = "abort") with `scripts/measure.sh`; keep what pays off without slowing the headless render by more than 10 %.
- List the largest crates in the binary (cargo-bloat if installable, else `cargo tree` + size of features) and note which ones could go (e.g. jsonschema features).
- `rust-toolchain.toml` pinning the stable version used in CI and locally (D-012 follow-up: CI clippy broke main once).

**Done when:** check clean; size before/after in results/ and DECISIONS.md.

**Out of scope:** Removing features or swapping crates (record candidates only).
