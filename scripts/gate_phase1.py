#!/usr/bin/env python3
"""Phase 1 gate ("Useful"), automated part. Runs on Linux, macOS, Windows.

1. Every basic + dev catalog component renders: the 43 vendored basic
   examples, examples/*.json and the test fixtures render headless with zero
   placeholders, and together they use all 25 components.
2. Live updates round trip (headless harness test: stream applied in order,
   then an action).
3. Terminal fallback round trip: in-memory test on every OS; on Linux/macOS
   also `ekran show examples/approve.json --terminal` in a real pty.
4. Express round trip: to-express output equals the committed .express files
   and renders pixel-identical to the JSON (feature `express`).
5. Install script in CI: the recorded release run built, published and
   installed on 4 runners (results/*-release-*.json), and both install scripts
   exist.

The user part (install, progress + dev example from Claude Code) is a
[SCREEN] check. Writes results/<date>-gate-phase1-<os>.json (EKRAN_GATE_OUT
overrides); exit 1 on failure.  Usage: python3 scripts/gate_phase1.py
"""
import datetime
import glob
import json
import os
import platform
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
EXE = os.path.join(ROOT, "target", "debug", "ekran" + (".exe" if os.name == "nt" else ""))
checks = []


def check(name, ok, detail=""):
    checks.append({"name": name, "ok": bool(ok), "detail": detail})
    print(("ok    " if ok else "FAIL  ") + name + (f"  ({detail})" if detail and not ok else ""))


def cargo(*args):
    r = subprocess.run(["cargo", *args, "--quiet"], cwd=ROOT, capture_output=True, text=True)
    return r.returncode == 0, (r.stdout + r.stderr)[-800:]


def catalog_components(path):
    with open(os.path.join(ROOT, path)) as f:
        return set(json.load(f).get("components", {}))


def payload_components(path):
    """Component names used in a payload (JSON or JSON Lines)."""
    with open(path, encoding="utf-8") as f:
        text = f.read()
    found = set()

    def walk(value):
        if isinstance(value, dict):
            if isinstance(value.get("component"), str):
                found.add(value["component"])
            for v in value.values():
                walk(v)
        elif isinstance(value, list):
            for v in value:
                walk(v)

    try:
        walk(json.loads(text))
    except json.JSONDecodeError:
        for line in text.splitlines():
            if line.strip():
                walk(json.loads(line))
    return found


def renders(paths, out_dir):
    """Renders each payload; returns (clean, failures, components)."""
    clean, failures, used = 0, [], set()
    for i, path in enumerate(paths):
        png = os.path.join(out_dir, f"{i}.png")
        r = subprocess.run([EXE, "show", path, "--screenshot", png],
                           capture_output=True, text=True, timeout=120)
        name = os.path.relpath(path, ROOT)
        try:
            summary = json.loads(r.stdout)
        except json.JSONDecodeError:
            failures.append(f"{name}: exit {r.returncode} {r.stderr.strip()[:120]}")
            continue
        if r.returncode == 0 and not summary.get("placeholders"):
            clean += 1
            used |= payload_components(path)
        else:
            failures.append(f"{name}: placeholders {summary.get('placeholders')}")
    return clean, failures, used


def main():
    ok, log = cargo("build", "-p", "ekran")
    check("build", ok, log)
    if not ok:
        return finish()

    # 1. Components.
    basic = catalog_components("vendor/a2ui/catalogs/basic/v1/catalog.json")
    dev = catalog_components("catalogs/dev/v1/catalog.json")
    gallery = sorted(glob.glob(os.path.join(ROOT, "vendor/a2ui/catalogs/basic/v1/examples/*.json")))
    ours = sorted(glob.glob(os.path.join(ROOT, "examples/*.json"))
                  + glob.glob(os.path.join(ROOT, "crates/ekran-egui/tests/fixtures/*.json")))
    with tempfile.TemporaryDirectory() as out:
        clean, failures, used_gallery = renders(gallery, out)
        check(f"gallery: {clean}/{len(gallery)} basic examples, zero placeholders",
              gallery and clean == len(gallery), "; ".join(failures[:5]))
        # placeholder.json is a fixture meant to show the placeholder.
        ours = [p for p in ours if not p.endswith("placeholder.json")]
        clean, failures, used_ours = renders(ours, out)
        check(f"examples + fixtures: {clean}/{len(ours)}, zero placeholders",
              clean == len(ours), "; ".join(failures[:5]))
    used = used_gallery | used_ours
    missing = sorted((basic | dev) - used)
    check(f"components: {len((basic | dev) & used)}/{len(basic | dev)} "
          f"({len(basic)} basic + {len(dev)} dev) rendered", not missing and len(basic) == 18 and len(dev) == 7,
          f"missing {missing}")

    # 2. Live updates.
    ok, log = cargo("test", "-p", "ekran-egui", "--test", "live")
    check("live updates: stream round trip (headless harness)", ok, log)

    # 3. Terminal fallback.
    ok, log = cargo("test", "-p", "ekran-egui", "--test", "terminal")
    check("terminal fallback: in-memory round trips", ok, log)
    if os.name == "posix":
        r = subprocess.run([sys.executable, os.path.join(ROOT, "scripts", "terminal_test.py"), EXE],
                           capture_output=True, text=True, timeout=300)
        check("terminal fallback: pty round trips", r.returncode == 0, r.stdout[-600:])
    else:
        print("skip  terminal fallback: pty (no pty on Windows; in-memory test above)")

    # 4. Express (rebuilds the binary with the feature; keep it last).
    ok, log = cargo("test", "-p", "ekran", "--features", "express", "--test", "express")
    check("express: to-express round trip, pixel-identical renders", ok, log)

    # 5. Install scripts in CI.
    releases = sorted(glob.glob(os.path.join(ROOT, "results", "*-release-*.json")))
    record = {}
    if releases:
        with open(releases[-1]) as f:
            record = json.load(f)
    jobs = record.get("jobs", "")
    check("install: release built, published, installed on 4 runners (recorded run)",
          "install 4/4" in jobs and "all success" in jobs,
          os.path.relpath(releases[-1], ROOT) if releases else "no results/*-release-*.json")
    check("install: install.sh and install.ps1 present",
          all(os.path.exists(os.path.join(ROOT, f)) for f in ("install.sh", "install.ps1")))
    return finish()


def finish():
    passed = all(c["ok"] for c in checks)
    system = platform.system().lower()
    today = datetime.date.today().isoformat()
    result = {
        "gate": "phase-1",
        "date": today,
        "machine": f"{platform.system()} {platform.release()} {platform.machine()}, python {platform.python_version()}",
        "passed": passed,
        "checks": checks,
        "user_check": "install + progress and dev examples from Claude Code: [SCREEN], reported by the user",
    }
    path = os.environ.get("EKRAN_GATE_OUT") or os.path.join(ROOT, "results", f"{today}-gate-phase1-{system}.json")
    with open(path, "w") as f:
        json.dump(result, f, indent=2)
        f.write("\n")
    print(f"gate: {'PASS' if passed else 'FAIL'} ({sum(c['ok'] for c in checks)}/{len(checks)}) -> {path}")
    return 0 if passed else 1


if __name__ == "__main__":
    sys.exit(main())
