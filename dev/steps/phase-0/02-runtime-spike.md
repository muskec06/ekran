# 02 — Protocol runtime: reuse or write

**Goal:** Decide where protocol state comes from, with evidence.

**Read:** vendor/a2ui/specification/v1_0 (file list only, then the 2 json schema files you need); README of the candidate crate.

**Do**
- Try `a2ui-runtime` (oku-theory/a2ui-rs): feed 5 vendored basic examples, apply the messages, read back the resolved component tree and a bound value. Note API fit, compile time, dependency count, licence.
- If it fails the trial, note why and sketch the minimal own runtime (createSurface, updateComponents, data model update, deleteSurface, path bindings).
- `ekran-core`: trait `Runtime` (apply message, resolved tree, dispatch action) with the chosen implementation behind it, so it can be swapped.
- Test: all vendored basic examples load without error; count and list the ones that do not.
- Record the decision as D-003 with the numbers.

**Done when:** check clean; decision in DECISIONS.md; example load count in the handoff note.

**Out of scope:** Rendering (03), window (04).
