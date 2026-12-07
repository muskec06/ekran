#!/usr/bin/env python3
"""Terminal fallback in a real pseudo-terminal (step phase-1/07).

Runs `ekran show examples/approve.json` on a pty with no display, answers
like a user would, and checks the JSON on stdout (a pipe, apart from the
prompts on the terminal). Linux/macOS; needs a built binary.

    python3 scripts/terminal_test.py [path/to/ekran]
"""
import json
import os
import pty
import select
import sys
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "target/debug/ekran")
APPROVE = os.path.join(ROOT, "examples/approve.json")


def run(args, answers, env_extra=None):
    """Runs ekran on a pty; `answers` is a list of (wait_for, send)."""
    out_r, out_w = os.pipe()
    pid, fd = pty.fork()
    if pid == 0:
        os.dup2(out_w, 1)
        os.close(out_r)
        env = {k: v for k, v in os.environ.items() if k not in ("DISPLAY", "WAYLAND_DISPLAY")}
        env.update(env_extra or {})
        os.execve(BIN, [BIN, *args], env)
    os.close(out_w)
    screen = b""
    deadline = time.time() + 20
    pending = list(answers)
    while time.time() < deadline:
        ready, _, _ = select.select([fd], [], [], 0.1)
        if ready:
            try:
                chunk = os.read(fd, 4096)
            except OSError:
                break
            if not chunk:
                break
            screen += chunk
        if pending and pending[0][0].encode() in screen:
            os.write(fd, pending.pop(0)[1].encode())
        if os.waitpid(pid, os.WNOHANG)[0]:
            pid = 0
            break
    if pid:
        _, status = os.waitpid(pid, 0)
    else:
        status = None
    stdout = b""
    while True:
        chunk = os.read(out_r, 4096)
        if not chunk:
            break
        stdout += chunk
    os.close(out_r)
    return stdout.decode(), screen.decode(errors="replace"), status


def main():
    failures = []

    def check(name, ok, detail=""):
        print(("ok   " if ok else "FAIL ") + name)
        if not ok:
            failures.append(name)
            print("     " + detail[-600:].replace("\n", "\n     "))

    # Display detection (no DISPLAY → terminal) applies to Linux/BSD only;
    # elsewhere a window can always open, so these runs use --terminal.
    linux = sys.platform.startswith("linux")
    auto = [] if linux else ["--terminal"]
    stdout, screen, _ = run(["show", APPROVE, *auto], [("Choose", "\r")])
    result = json.loads(stdout or "{}")
    check("no display: Enter approves", result.get("action") == "approve", screen + stdout)
    check("prompts on the terminal, not stdout", "Run database migration?" in screen and "Choose" not in stdout, screen)
    check("ANSI styling on a terminal", "\x1b[1m" in screen, screen)

    stdout, screen, _ = run(["show", APPROVE, "--terminal"], [("Choose", "1\r")])
    check("--terminal: 1 rejects", json.loads(stdout or "{}").get("action") == "reject", screen + stdout)

    stdout, screen, _ = run(["show", APPROVE, "--terminal"], [("Choose", "q\r")])
    check("q closes", json.loads(stdout or "{}").get("closed") is True, screen + stdout)

    stdout, screen, _ = run(["show", APPROVE, "--terminal", "--timeout", "0.5"], [])
    check("timeout", json.loads(stdout or "{}").get("timeout") is True, screen + stdout)

    stdout, screen, _ = run(["show", APPROVE, "--terminal"], [("Choose", "\r")], {"NO_COLOR": "1"})
    check("NO_COLOR: no ANSI", "\x1b[" not in screen and "approve" in stdout, screen)

    stdout, screen, _ = run(["show", APPROVE, "--terminal"], [("Choose", "\r")], {"TERM": "xterm-kitty"})
    check("kitty: inline image", "\x1b_Gf=100" in screen, screen[:200])

    total = 8
    if linux:
        total += 1
        stdout, screen, _ = run(["show", APPROVE], [("Choose", "\r")], {"DISPLAY": ":57"})
        check("window fails: falls back", "no window" in screen and "approve" in stdout, screen)

    print(f"{total - len(failures)}/{total} terminal checks passed")
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
