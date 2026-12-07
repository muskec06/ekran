#!/usr/bin/env python3
"""Measures an installed Ekran binary for the README (phase-2/02).

    python3 scripts/measure_release.py <path/to/ekran> [--archive <file>] [--out <dir>]

Medians of RUNS runs each:
- binary size (and archive size when given)
- headless: `ekran show examples/approve.json --screenshot out.png`, process
  start to exit
- MCP cold: start `ekran mcp`, initialize, one `screenshot` call, until the
  reply (what an agent waits for the first time)
- MCP warm: further `screenshot` calls on the same server
- window first frame (EKRAN_MEASURE_FIRST_FRAME=1): when a display exists;
  otherwise, or if it fails, "not measured (<reason>)"

Writes <out>/<date>-measure-<os>-<arch>.json (default out: results/).
"""
import argparse
import datetime
import json
import os
import platform
import statistics
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXAMPLE = os.path.join(ROOT, "examples", "approve.json")
RUNS = 7


def median(values):
    return {"median_ms": round(statistics.median(values), 1), "min_ms": round(min(values), 1),
            "max_ms": round(max(values), 1), "runs": len(values)}


def headless(exe):
    times = []
    with tempfile.TemporaryDirectory() as tmp:
        for _ in range(RUNS):
            start = time.perf_counter()
            subprocess.run([exe, "show", EXAMPLE, "--screenshot", os.path.join(tmp, "a.png")],
                           check=True, capture_output=True, timeout=60)
            times.append((time.perf_counter() - start) * 1000)
    return median(times)


def mcp(exe):
    with open(EXAMPLE) as f:
        messages = json.load(f)
    cold, warm = [], []
    for run in range(RUNS):
        start = time.perf_counter()
        proc = subprocess.Popen([exe, "mcp"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                stderr=subprocess.DEVNULL, text=True, bufsize=1)

        def call(id_, method, params):
            proc.stdin.write(json.dumps({"jsonrpc": "2.0", "id": id_, "method": method, "params": params}) + "\n")
            proc.stdin.flush()
            while True:
                line = proc.stdout.readline()
                if not line:
                    raise RuntimeError("server closed")
                reply = json.loads(line)
                if reply.get("id") == id_:
                    if "error" in reply or reply.get("result", {}).get("isError"):
                        raise RuntimeError(str(reply)[:200])
                    return reply

        call(1, "initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                               "clientInfo": {"name": "measure", "version": "0"}})
        screenshot = {"name": "screenshot", "arguments": {"messages": messages}}
        call(2, "tools/call", screenshot)
        cold.append((time.perf_counter() - start) * 1000)
        if run == 0:
            for i in range(RUNS):
                t = time.perf_counter()
                call(10 + i, "tools/call", screenshot)
                warm.append((time.perf_counter() - t) * 1000)
        proc.stdin.close()
        proc.wait(timeout=10)
    return median(cold), median(warm)


def first_frame(exe):
    if platform.system() == "Linux" and not (os.environ.get("DISPLAY") or os.environ.get("WAYLAND_DISPLAY")):
        return "not measured (no display)"
    env = dict(os.environ, EKRAN_MEASURE_FIRST_FRAME="1")
    values = []
    try:
        for _ in range(RUNS):
            out = subprocess.run([exe, "show", EXAMPLE], env=env, capture_output=True, text=True, timeout=60)
            line = next((l for l in out.stderr.splitlines() if l.startswith('{"first_frame_ms"')), None)
            if line is None:
                return f"not measured ({(out.stderr.strip() or 'no first_frame_ms line')[:160]})"
            values.append(json.loads(line)["first_frame_ms"])
    except subprocess.TimeoutExpired:
        return "not measured (window did not report a first frame within 60 s)"
    return median(values)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("exe")
    parser.add_argument("--archive")
    parser.add_argument("--out", default=os.path.join(ROOT, "results"))
    parser.add_argument("--machine-note", default="")
    args = parser.parse_args()
    version = subprocess.run([args.exe, "--version"], capture_output=True, text=True).stdout.strip()
    cold, warm = mcp(args.exe)
    system = platform.system().lower()
    arch = platform.machine().lower()
    result = {
        "name": "measure-release",
        "date": datetime.date.today().isoformat(),
        "version": version,
        "machine": f"{platform.system()} {platform.release()} {platform.machine()}, {os.cpu_count()} CPUs"
                   + (f", {args.machine_note}" if args.machine_note else ""),
        "binary_bytes": os.path.getsize(args.exe),
        "archive_bytes": os.path.getsize(args.archive) if args.archive else None,
        "headless_screenshot": dict(headless(args.exe), command="ekran show examples/approve.json --screenshot"),
        "mcp_first_screenshot": dict(cold, what="start ekran mcp + initialize + one screenshot call"),
        "mcp_screenshot_warm": dict(warm, what="screenshot call on a running server"),
        "window_first_frame": first_frame(args.exe),
    }
    os.makedirs(args.out, exist_ok=True)
    path = os.path.join(args.out, f"{result['date']}-measure-{system}-{arch}.json")
    with open(path, "w") as f:
        json.dump(result, f, indent=2)
        f.write("\n")
    print(json.dumps(result, indent=2))
    print(f"written: {path}")


if __name__ == "__main__":
    sys.exit(main())
