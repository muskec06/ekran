# Ekran — rules for Claude Code

Ekran gives terminal AI agents a screen. An agent describes a UI (table, form,
approval card, chart, live status panel) as A2UI v1.0 JSON; Ekran draws it in a
native window, returns what the user did, and can hand a screenshot back to the
agent. One small binary, used as an MCP server or a CLI. No web view, no Electron.
Goal: a tool people actually install, and a widely starred open-source project.
Details: dev/PROJECT.md (never read end to end).

## Screen rule (most important)
- The cloud session has NO display. Every rendering path must also run headless
  and produce a PNG (`ekran show --screenshot out.png`, snapshot tests).
- UI correctness is checked by snapshot tests (image diff against `snapshots/`),
  not by looking. Open a PNG yourself only when the step's "Done when" asks for a
  visual check, and then at most 3 images per session (images cost tokens).
- Real-window behaviour (focus, DPI, input, Wayland/X11, macOS, Windows) is checked
  by the CI matrix and, in steps marked [SCREEN], by the user on their own machine:
  prepare one command, push, STOP and ask the user to run it.
- Never claim a visual result, start-up time or binary size that was not measured.
  Write "not measured" instead.

## Standard rule
- A2UI v1.0 is the source of truth. The spec, the basic catalog, its examples and
  the conformance cases are vendored under `vendor/a2ui` at the commit recorded in
  `vendor/UPSTREAM`. Read the vendored files, not memory.
- Never invent protocol fields or message types. Anything beyond the basic catalog
  is a custom catalog with its own `catalogId` (the protocol's extension point).
- A2UI Express (upstream proposal, compact syntax) is an optional input behind a
  cargo feature; it compiles to plain A2UI messages before rendering.
- A payload is untrusted data: never execute it, never fetch from the network or
  read files outside paths the caller allowed.

## Core rules
- Reuse before writing: protocol state comes from an existing Rust crate if the
  spike in phase-0/02 accepts one (D-003). Rendering is egui.
- One binary. Every feature works from the CLI and from the MCP server; both call
  the same library function.
- Results go to stdout as JSON (CLI) or as the tool result (MCP); logs go to stderr.
- README.md states only what exists and was measured; planned things are labelled
  planned. The launch checklist is dev/LAUNCH.md (Phase 2).
- Each component has a snapshot test. A component without one is not done.
- Decisions about speed or size need a measurement in `results/`.
- Rust stable, cargo workspace: `cargo fmt`, `clippy -D warnings`, `cargo test`.
  New dependency: check first whether std or an existing dependency covers it.

## Commands
- Setup: `bash scripts/setup.sh` · Check: `bash scripts/check.sh`
- Headless render: `cargo run -p ekran -- show <file.json> --screenshot /tmp/out.png`
- Progress summary: `python3 scripts/progress.py`

## Session rules

### Read order (only these)
1. dev/STATUS.md — next step and the last handoff notes
2. dev/DECISIONS.md — standing decisions
3. dev/steps/<phase>/<NN>-*.md — the step, including its "Read" line
4. Code files named in the handoff note or that you will touch
Do not read dev/PROJECT.md end to end (grep the section you need). Do not scan the repo.

### One step
- One session does ONE step. Do not touch what the step lists under "Out of scope".
- If a step is too big for one session, split it into NNa/NNb, add both to STATUS,
  do only NNa.
- When unsure, take the most reasonable option, note it in the handoff, go on.
  A choice with lasting effect also goes to dev/DECISIONS.md.
- Stop and ask for: product, cost, licence or external-service decisions; [SCREEN]
  steps; phase gates.

### Token discipline
- Read files by target (grep, line ranges); never re-read a file.
- Run only `bash scripts/check.sh` to verify: full log goes to /tmp, the screen
  shows a summary and failures. Send any long output to a file and look at it with
  `tail`/`grep` (use runbrief if installed).
- Do not read lock files, vendored upstream files in bulk, build output or binaries;
  use a short command that counts or summarises.
- Final message to the user: Turkish, at most 10 lines: what was done, check
  status, commit hash, next step. Do not repeat code or file contents.

### main stays green
- Push to main only when `bash scripts/check.sh` is clean. No pull requests.
- End of step: check → commit → `git push origin main` → update STATUS (same push).

### Unfinished step
Before stopping because context is running out or a problem cannot be solved:
- Checks green: commit and push main; mark the step "partial" in STATUS.
- Checks red: commit and push to `wip/<step-name>`; on main only STATUS changes
  ("partial, code on wip/<step-name>").
- Either way the handoff note lists what remains.

### Handoff note (end of every step, in dev/STATUS.md, at most 8 lines)
```
### <step-name> — done|partial (<commit-hash>)
- What exists: <file/module> (<key function/type>), ...
- Next step uses: <interface/signature>
- Run: <one command>
- Measured: <number + machine, if any>
- Decision: <if any; lasting ones also in DECISIONS.md>
- Open: <if any>
- Remaining: <partial steps only>
```

### Keeping STATUS.md small
- STATUS.md holds only the current phase table, the LAST 3 handoff notes and
  "Tried and dropped" (at most 5 lines: approach + why it failed).
- Older notes move to dev/history/<phase>.md; so does the table when a phase ends.

### DECISIONS.md
- One line per decision: `D-NNN | date | step | decision | reason`.
- A changed decision is not deleted; append "→ replaced by D-MMM".
- Past 60 lines, move replaced decisions to dev/history/decisions-archive.md.

### Phase gate
- The last step of a phase is its gate: `scripts/gate_phaseN.py` tests the phase's
  measurable goal end to end. No next phase before the gate passes.
- The gate step also writes the next phase's step files from what was measured
  and sets up the STATUS table.
- At the gate the user decides: continue / change direction / stop.

### Reports
- At every phase end (required), after every 4 completed steps, or when the user
  says "rapor".
- dev/reports/YYYY-MM-DD-<phase>-<interim|final>.md, at most 40 lines, in Turkish,
  following dev/reports/TEMPLATE.md. Raw data: `python3 scripts/progress.py`.
- A report is not its own session; it goes into the push of the step that triggered it.

### Language
- Talk to the user in Turkish, briefly. Everything in the repository is English
  (public project), except dev/reports/, which are for the user and in Turkish.

## Current phase
Phase 0 — Proof. Goal: from Claude Code, one MCP call shows a table and an approval
card in a native window on the user's machine and returns the user's choice;
headless snapshot tests are green on Linux, macOS and Windows.
