# Ekran — project document

> Planned in a claude.ai conversation, 6 Dec 2026. Update this file when the plan changes.
> "Ekran" is a working name; trademark and package-name checks happen before launch.

## 1. Summary
Coding agents that run in a terminal (Claude Code, Codex and others) can only print
text. Chat apps already let agents answer with interactive screens; the terminal has
nothing. Ekran is one small binary that an agent calls to put a real UI on the user's
desktop: a sortable table, a form, an approval card, a chart, a live status panel.
The user clicks; the agent gets the result as JSON. The agent can also ask for a
screenshot of what it drew.

## 2. Why this shape
- Checked on GitHub (6 Dec 2026): Rust A2UI renderers already exist and have almost no
  stars (the largest has 24 after a year). Protocol implementations alone do not
  attract users. Tools that show their use in ten seconds do.
- So the renderer is a part, not the product. The product is "a screen for your agent".
- Building on the A2UI standard (v1.0, Nov 2026, Apache-2.0) instead of a private
  format: agents and SDKs that already speak it work unchanged.

## 3. Layers
| Layer | What | Source |
| --- | --- | --- |
| Protocol state | data model, bindings, surfaces, catalogs, actions | existing crate if the spike accepts it (candidate: `a2ui-runtime`, MIT/Apache, conformance-tested) |
| Renderer | A2UI components → egui widgets | this repo |
| Headless | same renderer → PNG, snapshot tests | this repo (egui_kittest) |
| Shell | native window (eframe), later a terminal fallback | this repo |
| Front ends | CLI `ekran show|update|close|screenshot`, MCP stdio server | this repo |
| Compact input | A2UI Express (upstream proposal: 55–70 % fewer output tokens) → A2UI | Phase 1, behind a feature |
| Dev catalog | components the basic catalog lacks: Diff, Code, Table, Chart, Log, Tree, Progress | Phase 1, custom `catalogId` |

Basic catalog components (confirm against vendor/a2ui before use): Text, Row, Column,
Card, Button, Divider, List, Icon, Image, TextField, CheckBox, ChoicePicker, Slider,
DateTimeInput, Tabs, Modal, Video, AudioPlayer.

## 4. Competitors
| Project | What it does | Gap |
| --- | --- | --- |
| A2UI official renderers | React, Angular, Lit, Flutter, SwiftUI, Compose | need a host app; nothing for terminal agents |
| MCP Apps in chat hosts | UI inside Claude/Gemini chat | not available to terminal agents |
| webview-cli | native macOS UI for CLI agents, web view based | macOS only |
| Rust A2UI crates (Liangdi/a2ui, a2ui-rs) | protocol + backends as libraries | libraries, not an installable tool |
| json-render, OpenUI, CopilotKit | generative UI for web apps | web stacks |
Difference: one cross-platform binary, MCP + CLI, native (no web view), screenshot
back to the agent, standard A2UI in.

## 5. What makes it spread
Ten-second recording at the top of the README; one-line install; works with Claude
Code out of the box (config snippet, later a plugin); permissive licence (MIT OR
Apache-2.0); prebuilt binaries for Linux, macOS, Windows; listing among A2UI
community renderers. The full checklist is dev/LAUNCH.md.

## 6. Out of scope (for now)
Web view or HTML rendering (MCP Apps) · own UI format · remote/SSH forwarding ·
mobile · theming beyond light/dark · kiosk/embedded mode (Phase 3) · adapters for
other generative-UI formats (Phase 3).

## 7. Roadmap
| Phase | Name | Gate (measurable) |
| --- | --- | --- |
| 0 | Proof | MCP call from Claude Code shows table + approval card on the user's machine and returns the choice; snapshot tests green on 3 OS; cold start and binary size measured |
| 1 | Useful | all basic-catalog components; Express input; dev catalog; live updates; terminal fallback; release binaries + install script |
| 2 | Launch | README recording, docs, comparison numbers, launch checklist done; public release |
| 3 | Beyond | kiosk mode for embedded Linux, adapters for other formats (user decision) |
Step files for phases 1–3 are written at the previous phase's gate.

## 8. Risks
- Agent vendors may add rich UI to their own terminals → keep scope small, ship early.
- egui look is "tool UI"; fine for tables and forms, weak for polished consumer screens.
- A2UI Express is a proposal and may change → feature-gated, pinned to an upstream commit.
- The reused runtime crate may stall → wrapped behind our own trait (phase-0/02).
- Real-window behaviour differs per OS and cannot be seen from the cloud → CI matrix
  and [SCREEN] steps.
- Stars depend on timing and distribution; a good tool can stay unnoticed.
