#!/usr/bin/env python3
"""Phase 0 gate, headless part: examples render, CLI contract, MCP round trip,
snapshot tests. Writes results/<date>-gate-phase0-<os>.json; exit 1 on failure.

The real-window part of the gate is checked by the user on their machine.
Usage: python3 scripts/gate_phase0.py
"""
import datetime
import json
import os
import platform
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.join(ROOT, "target", "debug", "ekran" + (".exe" if os.name == "nt" else ""))
EXAMPLES = ["table", "approve"]
checks = []


def check(name, ok, detail=""):
    checks.append({"name": name, "ok": bool(ok), "detail": detail})
    print(("ok    " if ok else "FAIL  ") + name + (f"  ({detail})" if detail and not ok else ""))


def run(args, stdin=None):
    return subprocess.run([EXE] + args, input=stdin, capture_output=True, text=True, timeout=120)


def example(name):
    return os.path.join(ROOT, "examples", name + ".json")


def gate_examples(tmp):
    for name in EXAMPLES:
        png = os.path.join(tmp, name + ".png")
        out = run(["show", example(name), "--screenshot", png])
        try:
            result = json.loads(out.stdout)
        except ValueError:
            result = {}
        with open(png, "rb") if os.path.exists(png) else open(os.devnull, "rb") as f:
            signature = f.read(8)
        check(
            f"example {name}: headless render",
            out.returncode == 0
            and signature == b"\x89PNG\r\n\x1a\n"
            and result.get("placeholders") == [],
            out.stderr.strip() or out.stdout.strip(),
        )


def gate_cli():
    out = run(["show", os.path.join(ROOT, "no-such-file.json"), "--screenshot", "x.png"])
    try:
        code = json.loads(out.stdout)["error"]["code"]
    except (ValueError, KeyError, TypeError):
        code = None
    check("cli: missing file -> exit 1 + JSON error", out.returncode == 1 and code == "IO_ERROR", out.stdout)
    out = run(["show"])
    check("cli: usage error -> exit 1", out.returncode == 1)
    out = run(["--version"])
    check("cli: --version", out.returncode == 0 and out.stdout.startswith("ekran "), out.stdout)
    with open(example("approve")) as f:
        payload = f.read()
    out = run(["show", "-", "--screenshot", os.devnull if os.name != "nt" else "NUL"], stdin=payload)
    check("cli: payload from stdin", out.returncode == 0, out.stderr)


def gate_mcp():
    payloads = {}
    for name in EXAMPLES:
        with open(example(name)) as f:
            payloads[name] = json.load(f)
    requests = [
        {"jsonrpc": "2.0", "id": 1, "method": "initialize",
         "params": {"protocolVersion": "2025-06-18", "capabilities": {},
                    "clientInfo": {"name": "gate", "version": "0"}}},
        {"jsonrpc": "2.0", "method": "notifications/initialized"},
        {"jsonrpc": "2.0", "id": 2, "method": "tools/list"},
        {"jsonrpc": "2.0", "id": 3, "method": "tools/call",
         "params": {"name": "screenshot", "arguments": {"messages": payloads["table"]}}},
        {"jsonrpc": "2.0", "id": 4, "method": "tools/call",
         "params": {"name": "screenshot", "arguments": {"messages": payloads["approve"]}}},
        {"jsonrpc": "2.0", "id": 5, "method": "tools/call",
         "params": {"name": "screenshot", "arguments": {"messages": [{"version": "1.0"}]}}},
    ]
    out = run(["mcp"], stdin="".join(json.dumps(r) + "\n" for r in requests))
    responses = {}
    for line in out.stdout.splitlines():
        try:
            value = json.loads(line)
            responses[value.get("id")] = value
        except ValueError:
            pass
    tools = [t["name"] for t in responses.get(2, {}).get("result", {}).get("tools", [])]
    check("mcp: initialize", responses.get(1, {}).get("result", {}).get("serverInfo", {}).get("name") == "ekran")
    # Phase 0 tools; later phases add more (open, update, wait).
    check("mcp: tools/list", {"show", "screenshot", "close"} <= set(tools), str(tools))
    for rid, name in [(3, "table"), (4, "approve")]:
        result = responses.get(rid, {}).get("result", {})
        content = result.get("content", [])
        image = content[1] if len(content) > 1 else {}
        check(
            f"mcp: screenshot {name}",
            result.get("isError") is False
            and image.get("mimeType") == "image/png"
            and image.get("data", "").startswith("iVBORw0KGgo"),
            json.dumps(result)[:200],
        )
    check("mcp: bad payload -> tool error", responses.get(5, {}).get("result", {}).get("isError") is True)


def gate_snapshots():
    out = subprocess.run(
        ["cargo", "test", "-q", "-p", "ekran-egui", "--test", "snapshots"],
        cwd=ROOT, capture_output=True, text=True, timeout=1800,
    )
    tail = "\n".join((out.stdout + out.stderr).strip().splitlines()[-3:])
    check("snapshot tests", out.returncode == 0, tail)


def main():
    build = subprocess.run(["cargo", "build", "-q", "-p", "ekran"], cwd=ROOT, timeout=3600)
    if build.returncode != 0 or not os.path.exists(EXE):
        print("FAIL  build")
        return 1
    with tempfile.TemporaryDirectory() as tmp:
        gate_examples(tmp)
    gate_cli()
    gate_mcp()
    gate_snapshots()
    passed = all(c["ok"] for c in checks)
    today = datetime.date.today().isoformat()
    system = platform.system().lower() or "unknown"
    result = {
        "name": "gate-phase0",
        "date": today,
        "machine": f"{platform.system()} {platform.release()} {platform.machine()}, python {platform.python_version()}",
        "passed": passed,
        "checks": checks,
        "real_window": "checked by the user on their machine ([SCREEN])",
    }
    # EKRAN_GATE_OUT: write elsewhere (scripts/check.sh reruns the gate as a
    # regression check without replacing the recorded result).
    path = os.environ.get("EKRAN_GATE_OUT") or os.path.join(ROOT, "results", f"{today}-gate-phase0-{system}.json")
    with open(path, "w") as f:
        json.dump(result, f, indent=2)
        f.write("\n")
    print(f"gate: {'PASS' if passed else 'FAIL'} ({sum(c['ok'] for c in checks)}/{len(checks)}) -> {os.path.relpath(path, ROOT)}")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
