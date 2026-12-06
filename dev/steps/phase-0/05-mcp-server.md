# 05 — MCP server

**Goal:** Let an agent call the same functions as tools.

**Read:** crates/ekran CLI entry points.

**Do**
- `ekran mcp`: stdio MCP server. Decide between the official Rust SDK and a minimal JSON-RPC loop (dependency weight vs. correctness) → DECISIONS.
- Tools: `show` (payload → user action), `screenshot` (payload → PNG as image content), `close`. Clear descriptions: when an agent should use each.
- Payload validation errors come back as tool errors that name the bad field.
- `docs/claude-code.md`: the config snippet to add the server, and two example prompts.
- Test: a scripted client lists tools and calls `screenshot` end to end.

**Done when:** check clean; scripted MCP round trip green.

**Out of scope:** Streaming updates, permissions UI.
