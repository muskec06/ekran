#!/usr/bin/env python3
"""Print a short progress summary from dev/STATUS.md, dev/DECISIONS.md and results/."""
import re
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def main() -> None:
    status = (ROOT / "dev" / "STATUS.md").read_text(encoding="utf-8")
    print("== progress ==")
    for key in ("Next step", "Report counter", "Last report", "Completed phases"):
        m = re.search(rf"\*\*{key}:\*\*\s*(.+)", status)
        if m:
            print(f"{key}: {m.group(1).strip()}")
    counts: dict[str, int] = {}
    for m in re.finditer(r"^\| \[[^\]]+\]\([^)]+\) \| (\w+) \|", status, re.M):
        counts[m.group(1)] = counts.get(m.group(1), 0) + 1
    if counts:
        print("Steps: " + ", ".join(f"{k}={v}" for k, v in sorted(counts.items())))
    decisions = (ROOT / "dev" / "DECISIONS.md").read_text(encoding="utf-8")
    ids = re.findall(r"^\| (D-\d+) \|", decisions, re.M)
    if ids:
        print(f"Decisions: {len(ids)} (last: {ids[-1]})")
    results = sorted(p.name for p in (ROOT / "results").glob("20*.json"))
    print(f"Last measurement: {results[-1] if results else 'none'}")
    try:
        log = subprocess.run(["git", "log", "--oneline", "-5"], cwd=ROOT, capture_output=True,
                             text=True, check=False).stdout.strip()
        if log:
            print("Recent commits:\n" + log)
    except OSError:
        pass


if __name__ == "__main__":
    main()
