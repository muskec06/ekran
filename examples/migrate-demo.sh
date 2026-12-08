#!/usr/bin/env bash
# Asks for approval in Ekran before a risky step, then acts on the answer.
# An agent does the same through the MCP `show` tool; any script can do it
# through the CLI. Usage: examples/migrate-demo.sh
set -euo pipefail
cd "$(dirname "$0")/.."
echo "Migration 2026_12_07_add_invoice_index: billing (production), 1,284,330 rows."
echo "Asking for approval in Ekran..."
result=$(ekran show examples/approve.json) || true
echo "$result"
action=$(python3 -c 'import json, sys; print(json.load(sys.stdin).get("action") or "none")' <<<"$result")
if [ "$action" = approve ]; then
  echo "Approved: running the migration."
else
  echo "Not approved: stopping."
fi
