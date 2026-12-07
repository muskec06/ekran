#!/usr/bin/env bash
# Renders the README images with the real tool (headless, 2x pixels).
# Usage: bash scripts/readme_images.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build -q -p ekran
EXE=target/debug/ekran
mkdir -p docs/images
"$EXE" show examples/approve.json --screenshot docs/images/approve.png --size 460x300 > /dev/null
"$EXE" show examples/test-results.json --screenshot docs/images/test-results.png --size 620x600 > /dev/null
ls -l docs/images
