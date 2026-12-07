# 02 — Image and an asset policy

**Goal:** Image renders without breaking the "payload is untrusted" rule.

**Read:** catalog.json Image entry (grep); CLAUDE.md "Standard rule"; dev/DECISIONS.md.

**Do**
- Asset policy → DECISIONS: `data:` URIs always; local files only under directories passed with `--allow-dir` (CLI) / an `allowDirs` server setting (MCP); network off by default (`--allow-network` opt-in, later).
- Image (PNG/JPEG via `png` + one small decoder if needed; check std/existing deps first), `fit`, `variant` sizes; blocked or failed loads show the description in a placeholder box.
- Video and AudioPlayer: poster/label box with the URL as text (no playback in Phase 1) → counted as rendered, not placeholder.
- Snapshots; gallery recount.

**Done when:** check clean; gallery count in the handoff note; policy tests (blocked path, blocked URL, allowed data URI).

**Out of scope:** Network fetching.
