# Ekran dev catalog

A custom A2UI v1.0 catalog with components coding agents need often. Its
`catalogId` is

```
https://github.com/muskec06/ekran/catalogs/dev/v1/catalog.json
```

It adds Table, Code, Progress, Diff, Log, Tree and Chart. Use that id in
`createSurface` and the surface gets **every basic-catalog
component and function** plus the components below (Ekran derives the catalog
from the basic one; `catalogs/dev/v1/catalog.json` lists only the additions).
Other renderers that do not know this catalog will not draw these components.

## Table

Rows of records under column headers.

| Property | Type | Notes |
| --- | --- | --- |
| `columns` | array of `{key, header?, align?}` | `key` names the row field; `align`: `start` (default), `center`, `end` (numbers) |
| `rows` | array of objects, or `{"@path": "/list"}` | usually bound to a data-model list |
| `action` | Action | optional; fired when a row is clicked. With bound rows, relative paths in its context (`{"@path": "name"}`) read the clicked row |

Cells show strings as they are and other values as compact JSON. A table
wider than the window is shrunk and its cells clipped.

## Code

| Property | Type | Notes |
| --- | --- | --- |
| `code` | DynamicString | newline-separated lines; tabs become 4 spaces |
| `language` | string | label above the code (no syntax colouring) |
| `lineNumbers` | boolean | default `true` |
| `startLine` | integer | number of the first line, default 1 |

Long lines are clipped, not wrapped.

## Progress

| Property | Type | Notes |
| --- | --- | --- |
| `value` | DynamicNumber | 0 … `max`; omit for indeterminate progress |
| `max` | number | default 1 |
| `label` | DynamicString | shown above the bar, with the percentage |

Update `value` with `updateDataModel` while the window is open (MCP `update`,
or `ekran show - --follow`).

## Diff

| Property | Type | Notes |
| --- | --- | --- |
| `diff` | DynamicString | unified diff text (`git diff` output) |
| `title` | DynamicString | shown above, e.g. the file name |

Added lines are green, removed lines red; old and new line numbers come from
the `@@` hunk headers.

## Log

| Property | Type | Notes |
| --- | --- | --- |
| `lines` | array of strings or `{text, level?, time?}`, or a binding | `level`: `debug`, `info`, `warn`, `error` (coloured) |
| `tail` | integer | show only the last N lines, default 200 |

Append lines while the window is open with `updateDataModel` on the bound
list.

## Tree

| Property | Type | Notes |
| --- | --- | --- |
| `nodes` | array of `{label, children?, expanded?}`, or a binding | `expanded` defaults to `true` |
| `action` | Action | optional; fired when a leaf is clicked. With bound nodes, relative paths in its context read the clicked node (extra fields such as `path` are allowed) |

Nodes with children expand and collapse when clicked.

## Chart

| Property | Type | Notes |
| --- | --- | --- |
| `kind` | `line` or `bar` | default `line` |
| `series` | array of `{name, values}`, or a binding | `values`: numbers, one per label; `null` leaves a gap |
| `labels` | DynamicStringList | x-axis labels; thinned out when they would overlap |
| `title` | DynamicString | shown above |

The y axis starts at zero (or below, for negative values) with rounded ticks.
No zoom or tooltips.

## Examples

`examples/test-results.json`: a failing `cargo test` run with a Progress bar,
a Table of failed tests (clicking a row returns `open_test` with the test's
name and file), the panic output in a Code block and a Re-run button.

<!-- readme-check: skip (opens a window) -->
```bash
ekran show examples/test-results.json
```

`examples/code-review.json`: a changed-file Tree, the Diff, a Log of checks
and Approve / Request changes buttons.
