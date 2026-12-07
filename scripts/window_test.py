#!/usr/bin/env python3
"""Real-window tests on Linux under a virtual X display (Xvfb + Mesa software
OpenGL): first frame, Enter/Escape, timeout, MCP show + close.

Needs DISPLAY (e.g. `xvfb-run -a python3 scripts/window_test.py`) and xdotool.
Writes results/<date>-window-linux-xvfb.json; exit 1 on failure.
Software rendering: timings are not representative of a desktop GPU.
"""
import datetime
import json
import os
import platform
import shutil
import statistics
import subprocess
import sys
import threading
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.join(ROOT, "target", "release", "ekran")
checks = []


def check(name, ok, detail=""):
    checks.append({"name": name, "ok": bool(ok), "detail": detail})
    print(("ok    " if ok else "FAIL  ") + name + (f"  ({detail})" if detail and not ok else ""))


def example(name):
    return os.path.join(ROOT, "examples", name + ".json")


def find_window(timeout=15.0):
    end = time.time() + timeout
    while time.time() < end:
        out = subprocess.run(["xdotool", "search", "--name", "^Ekran$"], capture_output=True, text=True)
        ids = out.stdout.split()
        if ids:
            return ids[0]
        time.sleep(0.2)
    return None


def press(key):
    """Focus the Ekran window (no window manager needed) and press `key`."""
    window = find_window()
    if window is None:
        return False
    time.sleep(0.5)  # let the first frames settle
    subprocess.run(["xdotool", "windowfocus", "--sync", window], capture_output=True)
    time.sleep(0.2)
    subprocess.run(["xdotool", "key", key], capture_output=True)
    return True


def show(args, key=None):
    proc = subprocess.Popen([EXE, "show"] + args, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    if key:
        press(key)
    try:
        out, err = proc.communicate(timeout=30)
    except subprocess.TimeoutExpired:
        proc.kill()
        out, err = proc.communicate()
    try:
        result = json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        result = {}
    return proc.returncode, result, err


def first_frame(runs=5):
    values = []
    env = dict(os.environ, EKRAN_MEASURE_FIRST_FRAME="1")
    for _ in range(runs):
        out = subprocess.run([EXE, "show", example("approve")], env=env, capture_output=True, text=True, timeout=60)
        for line in out.stderr.splitlines():
            if line.startswith('{"first_frame_ms"'):
                values.append(json.loads(line)["first_frame_ms"])
    check("window opens and paints a first frame", len(values) == runs, f"{len(values)}/{runs}")
    return values


def mcp_show_then(action):
    """MCP `show` blocking on the main thread; then `close` or Enter."""
    with open(example("approve")) as f:
        messages = json.load(f)
    proc = subprocess.Popen([EXE, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=subprocess.DEVNULL, text=True, bufsize=1)
    responses = {}

    def read():
        for line in proc.stdout:
            try:
                value = json.loads(line)
                responses[value.get("id")] = value
            except ValueError:
                pass

    reader = threading.Thread(target=read, daemon=True)
    reader.start()

    def send(value):
        proc.stdin.write(json.dumps(value) + "\n")
        proc.stdin.flush()

    send({"jsonrpc": "2.0", "id": 1, "method": "initialize",
          "params": {"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "w", "version": "0"}}})
    send({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
          "params": {"name": "show", "arguments": {"messages": messages, "timeout": 20}}})
    if action == "close":
        find_window()
        time.sleep(0.5)
        send({"jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": {"name": "close", "arguments": {}}})
    else:
        press("Return")
    end = time.time() + 25
    while 2 not in responses and time.time() < end:
        time.sleep(0.1)
    proc.stdin.close()
    proc.wait(timeout=10)
    result = responses.get(2, {}).get("result", {}).get("structuredContent", {})
    return result, responses.get(3, {}).get("result", {}).get("structuredContent", {})


def mcp_live():
    """MCP open → update → wait (timeout) → Enter → wait → close → wait."""
    with open(example("progress")) as f:
        first = json.load(f)
    with open(os.path.join(ROOT, "examples", "progress.jsonl")) as f:
        stream = [json.loads(line) for line in f if line.strip()][3:]
    proc = subprocess.Popen([EXE, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                            stderr=subprocess.DEVNULL, text=True, bufsize=1)
    responses = {}

    def read():
        for line in proc.stdout:
            try:
                value = json.loads(line)
                responses[value.get("id")] = value
            except ValueError:
                pass

    threading.Thread(target=read, daemon=True).start()

    def call(id_, name, arguments, wait=True):
        proc.stdin.write(json.dumps({"jsonrpc": "2.0", "id": id_, "method": "tools/call",
                                     "params": {"name": name, "arguments": arguments}}) + "\n")
        proc.stdin.flush()
        end = time.time() + 25
        while wait and id_ not in responses and time.time() < end:
            time.sleep(0.05)
        return responses.get(id_, {}).get("result", {}).get("structuredContent", {})

    proc.stdin.write(json.dumps({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "w", "version": "0"}}}) + "\n")
    opened = call(2, "open", {"messages": first})
    find_window()
    applied = [call(10 + i, "update", {"messages": [m]}).get("applied") for i, m in enumerate(stream)]
    idle = call(3, "wait", {"timeout": 0.5})
    press("Return")
    acted = call(4, "wait", {"timeout": 10})
    still_open = find_window(timeout=1) is not None
    call(5, "close", {})
    closed = call(6, "wait", {"timeout": 10})
    proc.stdin.close()
    proc.wait(timeout=10)
    check("mcp live: open returns at once", opened.get("open") is True, str(opened))
    check("mcp live: every update applied", applied == [1] * len(stream), str(applied))
    check("mcp live: wait times out while the window stays open", idle.get("timeout") is True, str(idle))
    check("mcp live: wait returns the click; window stays open",
          acted.get("action") == "done" and still_open, f"{acted} open={still_open}")
    check("mcp live: close ends the window, wait reports closed", closed.get("closed") is True, str(closed))


def cli_follow():
    """`progress-stream.py | ekran show - --follow`, then Enter on Close."""
    env = dict(os.environ, EKRAN_STREAM_DELAY="0.1")
    stream = subprocess.Popen([sys.executable, os.path.join(ROOT, "examples", "progress-stream.py")],
                              stdout=subprocess.PIPE, env=env)
    proc = subprocess.Popen([EXE, "show", "-", "--follow"], stdin=stream.stdout,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
    stream.stdout.close()
    stream.wait(timeout=30)
    time.sleep(0.5)  # let the window apply the last lines
    press("Return")
    try:
        out, err = proc.communicate(timeout=30)
    except subprocess.TimeoutExpired:
        proc.kill()
        out, err = proc.communicate()
    try:
        result = json.loads(out.strip().splitlines()[-1])
    except (ValueError, IndexError):
        result = {}
    check("cli --follow: streamed panel, Enter -> done",
          proc.returncode == 0 and result.get("action") == "done", f"{proc.returncode} {result} {err[-300:]}")


def main():
    if not os.environ.get("DISPLAY") or not shutil.which("xdotool"):
        print("FAIL  needs DISPLAY and xdotool (run under xvfb-run)")
        return 1
    if subprocess.run(["cargo", "build", "--release", "-q", "-p", "ekran"], cwd=ROOT).returncode != 0:
        print("FAIL  build")
        return 1
    frames = first_frame()

    code, result, err = show([example("approve")], key="Return")
    check("Enter activates the primary button (exit 0)",
          code == 0 and result.get("action") == "approve"
          and result.get("context", {}).get("database") == "billing (production)", f"{code} {result} {err[-200:]}")
    code, result, _ = show([example("table")], key="Return")
    check("table example: Enter -> rerun_failed", code == 0 and result.get("context") == {"count": 3}, str(result))
    code, result, _ = show([example("approve")], key="Escape")
    check("Escape closes (exit 2)", code == 2 and result.get("closed") is True, f"{code} {result}")
    code, result, _ = show([example("approve"), "--timeout", "1"])
    check("timeout (exit 3)", code == 3 and result.get("timeout") is True, f"{code} {result}")

    shown, closed = mcp_show_then("close")
    check("mcp: close ends a blocking show", shown.get("closed") is True and closed.get("closed") is True,
          f"{shown} {closed}")
    shown, _ = mcp_show_then("enter")
    check("mcp: show returns the user's action", shown.get("action") == "approve", str(shown))

    mcp_live()
    cli_follow()

    passed = all(c["ok"] for c in checks)
    today = datetime.date.today().isoformat()
    result = {
        "name": "window-linux-xvfb",
        "date": today,
        "machine": f"{platform.system()} {platform.release()} {platform.machine()}, {os.cpu_count()} CPUs, "
                   "Xvfb + Mesa software OpenGL, no window manager",
        "passed": passed,
        "first_frame_ms": {"median": round(statistics.median(frames), 1) if frames else None,
                           "runs": len(frames), "values": frames},
        "checks": checks,
    }
    path = os.path.join(ROOT, "results", f"{today}-window-linux-xvfb.json")
    with open(path, "w") as f:
        json.dump(result, f, indent=2)
        f.write("\n")
    print(f"window: {'PASS' if passed else 'FAIL'} ({sum(c['ok'] for c in checks)}/{len(checks)}) -> {os.path.relpath(path, ROOT)}")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
