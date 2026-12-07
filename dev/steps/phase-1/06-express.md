# 06 — A2UI Express input (feature)

**Goal:** Accept the compact Express syntax and compile it to plain A2UI (D-005).

**Read:** dev/DECISIONS.md D-005; crates.io `a2ui-express` README (0.4.2, Apache-2.0) and its upstream pin.

**Do**
- Cargo feature `express` (default off): CLI `--express`, MCP `format: "express"`; compile to messages, then the normal path.
- Spike first: does `a2ui-express` emit the current v1.0 envelope keys (`@checks` etc.)? If not, the same shim as D-009 or a pin.
- Measure output-token size of both examples in Express vs JSON → results/.

**Done when:** check clean; both examples round-trip via Express; numbers in results/.

**Out of scope:** Making Express the default.
