# How Ekran compares

Other ways to put a UI in front of a user from an AI agent, as their own
repositories, docs and package registries describe them. **Checked on
2026-12-08.** Projects move fast: check the sources before relying on a cell.
"not checked" means we could not verify it. No star counts or benchmarks of
other tools. Corrections are welcome as issues.

| | What it is | Needs a browser / web view | Terminal agent out of the box | A2UI | Platforms | Headless render | Licence |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Ekran** | One binary: MCP server + CLI, native window | no (egui) | yes (MCP `show`/`open`, CLI) | renders v1.0 (basic catalog + own dev catalog) | Linux, macOS, Windows | yes (PNG, CPU) | MIT OR Apache-2.0 |
| [A2UI official renderers](https://github.com/a2ui-project/a2ui) | Protocol, renderer libraries, agent SDKs | yes for web renderers; no for Flutter, SwiftUI | no: libraries for your own app | reference implementation (v1.0) | React, Angular, Lit, Flutter, SwiftUI | not described | Apache-2.0 |
| [MCP Apps](https://github.com/modelcontextprotocol/ext-apps) | MCP extension: interactive HTML inside the host | yes (sandboxed HTML in the host) | no in Claude Code: no "MCP Apps" mark in the [client matrix](https://modelcontextprotocol.io/extensions/client-matrix) ¹ | no (HTML) | chat hosts (Claude web/desktop, ChatGPT, VS Code Copilot, Cursor, Goose, …) | n.a. | Apache-2.0 (README) / MIT (npm) ² |
| [webview-cli](https://github.com/giannimassi/webview-cli) | Native macOS window for CLI agents, with a Claude Code skill | yes (WKWebView) ¹ | yes, on macOS | subset of v0.8 | macOS 12+ only ¹ | not mentioned | MIT |
| [Liangdi/a2ui](https://github.com/Liangdi/a2ui) | Rust A2UI library with many backends | mostly no (Dioxus backend uses a web view) | partial: a ratatui terminal renderer; no MCP server or agent CLI mentioned | renders v1.0 | terminal; desktop via Slint, egui, Bevy, Iced, Dioxus, GPUI | partial (Slint example to PNG) | MIT |
| [a2ui-rs](https://github.com/chainyo/a2ui-rs) | Rust SDK: validation, surface state, bindings | n.a. (no renderer) | no (no UI) | protocol/state for v1.0, no rendering | any Cargo target | n.a. | Apache-2.0 |
| [json-render](https://github.com/vercel-labs/json-render) | Generative UI framework with your own component catalog | mostly yes (Ink/TUI and React Native renderers do not) | partial: Ink/TUI renderer, no ready agent tool | no (own JSON spec) | React, Vue, Svelte, Solid, React Native, Ink, PDF, email | partial (images via Satori) | Apache-2.0 |
| [OpenUI](https://github.com/thesysdev/openui) ³ | Generative UI framework ("OpenUI Lang") | yes for web runtimes; no for SwiftUI, Compose | no | own format; an A2UI v1.0 client package with a React renderer | React, Vue, Svelte, Angular, SwiftUI, Compose | not documented | MIT |
| [CopilotKit](https://github.com/CopilotKit/CopilotKit) | Stack for in-app copilots: chat, generative UI, human-in-the-loop | yes (web apps; React Native aside) | no: for building app front ends | renders v1.0; also MCP Apps, AG-UI | React/Next, Angular, Vue, React Native, chat apps | not checked | MIT |

¹ Verified directly by us on 2026-12-08 (repository README, client-matrix
table); the other cells come from the projects' READMEs and registry pages
listed in [results/2026-12-08-comparison-sources.json](../results/2026-12-08-comparison-sources.json).
² The project's README badge and its npm package give different licences.
³ Several projects are called OpenUI; this is thesysdev/openui.

## Where Ekran fits

- **Closest:** webview-cli (a native window for CLI agents, macOS only, web
  view, A2UI v0.8) and Liangdi/a2ui (Rust, A2UI v1.0, egui among its backends,
  but a library without an agent-facing tool).
- **Not competitors so much as other layers:** A2UI's renderers, CopilotKit,
  OpenUI and json-render put UI inside an app you build; MCP Apps puts HTML
  inside chat hosts. Ekran is for agents that run in a terminal and have no
  host app.
- **What Ekran does not do:** rich web styling, embedding in your own app,
  playing video or audio (shown as a labelled box).
