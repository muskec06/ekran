# Using Ekran from Claude Code

Ekran runs as an MCP server over stdio (`ekran mcp`). It offers three tools:

| Tool | Use it to | Returns |
| --- | --- | --- |
| `show` | show a UI in a native window and wait for the user's click | `{surface, action, context, closed, timeout}` |
| `screenshot` | render a UI to a PNG without opening a window | a PNG image plus `{surface, width, height, placeholders}` |
| `close` | close the window a running `show` opened | `{closed}` |

Payloads are A2UI v1.0 messages (`createSurface`, `updateComponents`,
`updateDataModel`) with the basic catalog. Only the layout components, Text,
Button, Divider and Icon are drawn so far; others appear as labelled
placeholders (`screenshot` lists them).

## Install

There is no release yet. Build from a checkout (Rust stable):

```bash
cargo install --path crates/ekran
```

## Add the server

With the Claude Code CLI:

```bash
claude mcp add ekran -- ekran mcp
```

Or in a project's `.mcp.json`:

```json
{
  "mcpServers": {
    "ekran": {
      "command": "ekran",
      "args": ["mcp"]
    }
  }
}
```

`show` needs a display on the machine Claude Code runs on. Without one
(SSH, containers, CI) it returns an error; `screenshot` works everywhere.

## Example prompts

1. *"Before you run the migration, use Ekran to show me an approval card with
   the database, the number of affected rows and Approve / Reject buttons.
   Only continue if I approve."*
2. *"Summarise the failing tests in an Ekran card, one row per test (name,
   file, error), and
   take a screenshot first to check it renders, then show it to me."*

## From the shell

The same functions are available without MCP:

```bash
ekran show payload.json --timeout 120
```

```bash
ekran show payload.json --screenshot out.png
```
