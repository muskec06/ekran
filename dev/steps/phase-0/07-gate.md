# 07 — Phase 0 gate [SCREEN]

**Goal:** Prove the phase goal on a real desktop and plan Phase 1 from what was measured.

**Read:** dev/PROJECT.md §7 (table only); results/ latest file.

**Do**
- `examples/`: `table.json` (rows as a List/Row grid) and `approve.json` (card with Approve / Reject).
- `scripts/gate_phase0.py`: headless run of both, CLI contract, MCP round trip; writes `results/<date>-gate-phase0.json`.
- `scripts/measure.sh`: cold start to first frame and release binary size → results/.
- Ask the user to run on their machine: install, add the MCP server to Claude Code, ask the agent to show both examples, click. STOP until they report.
- Final report (Turkish, ≤40 lines). Write Phase 1 step files; ask continue / change direction / stop.

**Done when:** gate script green on CI (3 OS); user confirmed the real window; report and Phase 1 steps pushed; decision in DECISIONS.md.

**Out of scope:** Phase 1 work.
