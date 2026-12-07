# Troubleshooting

**`ekran: command not found`.** The install folder is not on your PATH. Linux
and macOS: add `export PATH="$HOME/.local/bin:$PATH"` to your shell profile.
Windows: open a new terminal after installing. Or use the full path.

**Claude Code does not list the `ekran` tools.** Run `/mcp` in Claude Code:
the server should be "connected". If it fails, check the command with
`claude mcp get ekran` and use the full path to the binary. "already exists"
when adding: `claude mcp remove ekran`, then add again.

**`no display` from `show` or `open`.** The machine Claude Code runs on has no
screen (SSH, a container, a cloud session). Use the `screenshot` tool, or run
`ekran show <file> --terminal` in a terminal there. The CLI falls back to the
terminal by itself when no window can open.

**The window does not appear on Linux.** Ekran needs X11 or Wayland and
OpenGL. Check `echo $DISPLAY $WAYLAND_DISPLAY`. In containers, `--screenshot`
needs neither.

**macOS says the app cannot be checked / is damaged.** The binary is not
signed yet. If you downloaded it in a browser:
`xattr -d com.apple.quarantine ~/.local/bin/ekran`. The install script does
not set the quarantine flag.

**Windows SmartScreen warns.** Same reason; "More info → Run anyway", or
install with `install.ps1`, which does not trigger it.

**The agent's payload is rejected.** The error ends with a `hint`; the
common mistakes are listed in [claude-code.md](claude-code.md#writing-payloads).

**An image shows a box instead of the picture.** Ekran never fetches URLs.
Use a `data:` URI, or a file inside a folder allowed with `--allow-dir`
(`ekran mcp --allow-dir <folder>` for the MCP server).
