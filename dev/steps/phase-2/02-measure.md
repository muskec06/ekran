# 02 — Numbers for the README

**Goal:** Every number the README will state has a results/ file naming the machine.

**Read:** scripts/measure.sh; results/2026-12-07-measure-linux.json; results/2026-12-07-release-rc1.json.

**Do**
- CI job (3 OS, release binaries from the tag): binary size, archive size, headless render time, MCP `screenshot` round trip; first frame under Xvfb on Linux. Upload as artifacts; copy into results/.
- Cold start of a real window on macOS/Windows: [SCREEN] one command for the user, or "not measured".

**Done when:** results/ has one file per OS for this release; numbers are medians of ≥5 runs.

**Out of scope:** Optimising anything.
