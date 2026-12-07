# Command line

`ekran` prints one JSON line on stdout (the result or `{"error": …}`) and logs
on stderr. The same functions serve the MCP server (`ekran mcp`).

## `ekran --help`

<!-- cli-help: kept equal to `ekran --help` by scripts/readme_check.py -->
```text
usage: ekran show <file.json|-> [options]
       ekran mcp [--allow-dir <dir>]...   (MCP server on stdin/stdout)
       ekran to-express <file.json>      (print a payload as A2UI Express;
                                          `express` build feature)
       ekran --version

Shows A2UI v1.0 messages in a native window and prints what the user did
as one JSON line: {"surface", "action", "context", "closed", "timeout"}.

options:
  --screenshot <out.png>  render headless to a PNG and exit (no display needed)
  --timeout <seconds>     give up after this long (exit 3)
  --title <text>          window title (default: Ekran)
  --size <WxH>            window size in points (default: 520x640);
                          with --screenshot, W is the image width in points
  --theme <light|dark>    theme for --screenshot (default: light)
  --surface <id>          surface to show (default: the first one created)
  --express               the input is A2UI Express, not JSON (needs the
                          `express` build feature)
  --follow                with -: read JSON Lines from stdin and apply each
                          message as it arrives (live updates)
  --terminal              ask in the terminal instead of a window (also used
                          when no display is found)
  --allow-dir <dir>       Image files may load from inside <dir> (repeatable);
                          data: URIs always load, network URLs never do

exit codes: 0 action or screenshot, 1 error, 2 closed, 3 timeout
```

## Results

`show` prints `{"surface", "action", "context", "closed", "timeout"}`:
`action` is the clicked button's event name and `context` its resolved
context. `--screenshot` prints `{"surface", "width", "height", "placeholders",
"screenshot"}`; `placeholders` lists components that could not be drawn.
Either may carry `warnings` (for example a `"${/x}"` string that is shown as
plain text). An error is `{"error": {"code", "message", "hint"}}`; `hint` is
there when Ekran knows how to fix the payload.

## Examples

Render without a display:

<!-- readme-check -->
```bash
ekran show examples/approve.json --screenshot /tmp/approve.png --theme dark --size 460x300
```

Read the payload from stdin:

<!-- readme-check -->
```bash
cat examples/table.json | ekran show - --screenshot /tmp/table.png
```

A broken payload, with its hint (exit code 1):

<!-- readme-check: exit 1 -->
```bash
echo '[{"version":"v1.0","createSurface":{"surfaceId":"s","catalogId":"x"}}]' | ekran show - --screenshot /tmp/x.png
```

Ask in the terminal, give up after 60 s:

<!-- readme-check: skip (asks in the terminal) -->
```bash
ekran show examples/approve.json --terminal --timeout 60
```
