# 08 — Releases and install script

**Goal:** One command installs Ekran on Linux, macOS and Windows.

**Read:** .github/workflows/binaries.yml; dev/LAUNCH.md (grep install).

**Do**
- STOP and ask first: GitHub Releases + tag scheme, code signing / notarization on macOS (cost), Windows SmartScreen.
- Release workflow on tags: archives per OS/arch (incl. macOS x86_64, Linux aarch64), SHA-256 sums.
- `install.sh` / `install.ps1` (download, verify checksum, put on PATH); `cargo install` path documented.

**Done when:** a tagged pre-release installs on 3 OS in CI.

**Out of scope:** Package managers (Homebrew, winget, crates.io) — Phase 2.
