# 01 — Agent guidance: fewer failed first payloads

**Goal:** An agent writes a valid payload on its first or second try.

**Read:** results/2026-12-07-gate-phase1-user.json ("agent_friction_reported"); crates/ekran/src/mcp.rs (tool descriptions, `format_schema`); the validation error path in ekran-core.

**Do**
- Tool descriptions (MCP) and `ekran show --help`: state the four points the user's agent tripped on: `"version": "1.0"` exactly, bindings `{"@path": "/x"}`, the dev catalogId for Table/Code/Progress/Diff/Log/Tree/Chart, headings via `## ` in Text (variants caption/body only). Keep descriptions short (token cost); measure their length before/after.
- Error messages: name the field, the allowed values and one corrected example (e.g. `version: "v1.0" is not "1.0"`; a dev component on a basic surface → "set catalogId to …").
- A warning (not an error) in the result when a string looks like a binding (`${/…}`, `{"path": …}`), since it renders as plain text.
- Never accept non-spec input silently (Standard rule); hints only.

**Done when:** check clean; a test per friction point asserts the hint text; tool-description length in results/.

**Out of scope:** New components; changing the protocol.
