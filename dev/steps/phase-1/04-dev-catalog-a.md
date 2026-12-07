# 04 — Dev catalog, part A: Table, Code, Progress

**Goal:** The components coding agents need most, as a custom catalog.

**Read:** spec "catalog_definition" and catalog ID rules (grep); vendored basic catalog.json as a model.

**Do**
- `catalogs/dev/v1/catalog.json` with its own `catalogId` (URL under this repository); loaded next to the basic catalog.
- Table (columns, rows bound to a list, header, optional row action), Code (monospace, language label, line numbers), Progress (value/indeterminate, label).
- Bold font for headings/table headers (egui default fonts have none → bundle one OFL font if size allows; measure).
- Snapshots and examples; `docs/catalog-dev.md`.

**Done when:** check clean; examples render with zero placeholders.

**Out of scope:** Diff, Chart, Log, Tree (05).
