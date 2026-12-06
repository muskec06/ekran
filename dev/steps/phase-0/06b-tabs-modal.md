# 06b — Tabs and Modal

(Split from 06.)

**Goal:** The two remaining container components of the basic catalog.

**Read:** vendor catalog.json entries for Tabs and Modal (grep); `ekran-core` `A2uiRs::node` (children resolution); `ekran-egui/src/draw.rs`.

**Do**
- Core: resolve Tabs `tabs[].child` and Modal `trigger`/`content` into `Node.children` (titles stay evaluated in props).
- Tabs: tab bar + selected child (selection kept in egui memory).
- Modal: draw the trigger; activating it opens the content in a modal window (Esc / close button dismisses). Decide whether the trigger's own event action also ends `show` → DECISIONS.
- Snapshots for both (Modal open and closed); interaction test: open modal, click a button inside it, get its action.
- Rerun the gallery count.

**Done when:** check clean; gallery count in the handoff note.

**Out of scope:** Image, Video, AudioPlayer (need asset loading rules; Phase 1).
