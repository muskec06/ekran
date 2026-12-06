# Launch checklist (used in Phase 2)

Nothing here is done until it is ticked. Do not announce before every item under
"Must" is true and measured.

## Must
- [ ] One-line install works on Linux, macOS and Windows from a clean machine.
- [ ] The Claude Code setup in the README works by copy and paste.
- [ ] A recording of at most 10 seconds at the top of the README: agent asks,
      window appears, user clicks, agent continues. Recorded from the real tool.
- [ ] Every number in the README (start-up time, binary size, component count)
      has a file in `results/` and names the machine.
- [ ] `ekran show` on a broken payload gives an error that names the bad field.
- [ ] Release binaries are built by CI and attached to a tagged release.
- [ ] Licence files, third-party notices and the A2UI attribution are in place.
- [ ] Name check: trademark search and package names (crates.io, Homebrew, winget).

## Should
- [ ] Five example payloads people can run immediately.
- [ ] A comparison table against the alternatives, with their real behaviour,
      checked on the day of launch.
- [ ] Request to be listed among A2UI community renderers.
- [ ] `CONTRIBUTING.md`, issue templates, a short security policy.

## Announcement
- One sentence that says what it does without adjectives.
- Where: Hacker News (Show HN), r/rust, r/ClaudeAI, r/LocalLLaMA, X, LinkedIn.
- Post once per place, on a weekday morning US time; be present for the first
  hours to answer.
- Claims must match the README; no numbers that are not in `results/`.
