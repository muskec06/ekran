# 03 — First components, headless

**Goal:** Draw the layout subset and prove it with snapshots, without a display.

**Read:** crates/ekran-core trait signatures; vendor catalog.json entries for the components below (grep, not the whole file).

**Do**
- egui renderer for Text, Row, Column, Card, Button, Divider, List, Icon (text fallback for unknown icons).
- Unsupported component → visible placeholder box with its type name (never a crash).
- Headless harness (egui_kittest or equivalent; pin the version): render a payload to PNG; snapshot tests under `snapshots/` with a tolerance; `UPDATE_SNAPSHOTS=1` regenerates.
- Light and dark theme from one flag.
- Gallery test: run every vendored basic example, report how many render with zero placeholders.

**Done when:** check clean; snapshots committed; gallery count in the handoff note; look at 2 PNGs yourself and say what you saw.

**Out of scope:** Input components (06), real window (04).
