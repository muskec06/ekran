# Standing decisions

Read every session. One line each: `D-NNN | date | step | decision | reason`.
A changed decision stays; append "→ replaced by D-MMM".

| No | Date | Step | Decision | Reason |
| --- | --- | --- | --- | --- |
| D-001 | 2026-12-06 | planning | Product is "a screen for terminal agents", not a protocol library | Existing Rust A2UI renderers have almost no users; tools with a visible use do |
| D-002 | 2026-12-06 | planning | Input format is standard A2UI v1.0; extensions only as a custom catalog; no private format | Compatibility with existing agents and SDKs |
| D-003 | 2026-12-06 | planning | Protocol state from an existing crate if the phase-0/02 spike accepts it; otherwise minimal own runtime | Do not rewrite a conformance-tested runtime |
| D-004 | 2026-12-06 | planning | Renderer is egui; no web view | Pure Rust, headless snapshot tests, small binary |
| D-005 | 2026-12-06 | planning | A2UI Express is Phase 1, behind a cargo feature, pinned to an upstream commit | Upstream proposal, may change |
| D-006 | 2026-12-06 | planning | Licence MIT OR Apache-2.0 | Adoption first; matches the Rust ecosystem |
| D-007 | 2026-12-06 | planning | Repository is English; dev/reports are Turkish; chat with the user is Turkish | Public project, reports are for the user |
| D-008 | 2026-12-06 | planning | Cloud sessions verify by headless snapshots; real windows by CI matrix and [SCREEN] steps | No display in the cloud session |
