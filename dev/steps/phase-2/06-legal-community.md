# 06 — Licences, notices, community files

**Goal:** The project can be published and contributed to without legal or process gaps.

**Read:** NOTICE; LICENSE-*; vendor/UPSTREAM; dev/LAUNCH.md.

**Do**
- Third-party notices for every crate in the release binary (generated from `cargo metadata`, licence texts bundled in the archives); font licence; A2UI attribution.
- CONTRIBUTING.md, issue templates, SECURITY.md (payload-is-untrusted model, how to report).
- STOP and ask: trademark search and package-name check (crates.io, Homebrew, winget) for "ekran" — external services and a product decision.

**Done when:** check clean; notices generated in CI and included in release archives; user answered the name question.

**Out of scope:** Publishing to package managers.
