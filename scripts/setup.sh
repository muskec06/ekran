#!/usr/bin/env bash
# One-time setup: Rust toolchain components and a first build.
set -euo pipefail
cd "$(dirname "$0")/.."
if ! command -v cargo >/dev/null; then
  echo "setup: cargo not found; install Rust from https://rustup.rs" >&2
  exit 1
fi
if command -v rustup >/dev/null; then
  rustup component add rustfmt clippy >/dev/null 2>&1 || true
fi
cargo fetch --quiet
cargo build --workspace --quiet
echo "setup: OK"
