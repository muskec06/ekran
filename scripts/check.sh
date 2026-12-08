#!/usr/bin/env bash
# Full check: fmt, clippy (-D warnings), tests.
# Full log goes to a temp file; the screen shows a summary and failures.
# Last line is "check: OK" or "check: FAIL".
set -uo pipefail
cd "$(dirname "$0")/.."
LOG="${TMPDIR:-/tmp}/ekran-check.log"
: > "$LOG"
status=0

run() {
  local name="$1"; shift
  echo "== $name: $*" >> "$LOG"
  if "$@" >> "$LOG" 2>&1; then
    echo "ok    $name"
  else
    echo "FAIL  $name"
    status=1
  fi
}

run fmt cargo fmt --all -- --check
run clippy cargo clippy --workspace --all-targets --quiet -- -D warnings
run test cargo test --workspace --quiet
# Phase 0 gate as a regression check (CI runs it too).
run gate-phase0 env EKRAN_GATE_OUT="${TMPDIR:-/tmp}/ekran-gate-phase0.json" python3 scripts/gate_phase0.py
# README and docs: command blocks run, links resolve, --help text current.
run readme python3 scripts/readme_check.py
# Every crate in the binary has a permissive licence and a licence text.
run licences python3 scripts/third_party.py --check
# The optional A2UI Express input (feature `express`, off by default).
run clippy-express cargo clippy --workspace --all-targets --all-features --quiet -- -D warnings
run test-express cargo test -p ekran --features express --test express --quiet

if [ "$status" -ne 0 ]; then
  echo "--- failures (full log: $LOG) ---"
  grep -E "^(error|warning)|FAILED|panicked|^Diff in" "$LOG" | head -40
  echo "check: FAIL"
  exit 1
fi
grep -E "^test result:" "$LOG" | awk '{p+=$4; f+=$6} END {printf "tests: %d passed, %d failed\n", p, f}'
echo "log: $LOG"
echo "check: OK"
