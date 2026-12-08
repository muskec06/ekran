# Contributing to Ekran

Thank you for helping. The most useful contribution right now is an issue that
describes **what you would want an agent to show you** — a real situation, the
data, and what you would click.

## Issues

- **Bug:** use the bug template. Attach the payload (JSON) and, if you can, a
  headless render: `ekran show payload.json --screenshot out.png`.
- **Idea / component request:** use the feature template. Ekran follows
  [A2UI v1.0](https://a2ui.org); components beyond the basic catalog go into a
  separate catalog with its own `catalogId`, so say which one you mean.
- **Security problems:** do not open an issue; see [SECURITY.md](SECURITY.md).

## Pull requests

1. Rust stable. Set up once: `bash scripts/setup.sh`.
2. Run `bash scripts/check.sh` before pushing; it runs `cargo fmt`, `clippy
   -D warnings`, the tests (including image snapshot tests), the Phase 0 gate,
   the README command blocks and the licence check of all dependencies.
3. A new component needs a snapshot test under `snapshots/`.
4. Keep changes small and focused; explain *why* in the description.
5. A new dependency must have a permissive licence (`scripts/third_party.py
   --check` lists the accepted ones) and should not duplicate what std or an
   existing dependency already does.
6. Do not invent A2UI fields or message types; the vendored spec in
   `vendor/a2ui` is the source of truth.
7. The README states only what exists and was measured; mark planned things
   as planned.

There is no display in CI or in many dev setups: every rendering path also
runs headless and produces a PNG, and snapshot tests compare images.

## Licence

Unless you explicitly state otherwise, any contribution intentionally
submitted for inclusion in Ekran by you, as defined in the Apache-2.0 licence,
shall be dual licensed under MIT OR Apache-2.0, without any additional terms
or conditions.
