#!/usr/bin/env python3
"""Checks README.md and docs/*.md against the real tool (phase-2/03).

- Every ```bash / ```sh / ```powershell block has a marker on the line
  before it: `<!-- readme-check -->` (run it, expect exit 0),
  `<!-- readme-check: exit N -->` (expect exit N) or
  `<!-- readme-check: skip (reason) -->`.
- Marked blocks run with bash from the repository root, with the freshly
  built `ekran` first on PATH.
- The `ekran --help` text in docs/cli.md equals the binary's.
- Relative links and images point to files that exist.
- CHANGELOG.md has a section for a stable Cargo version.

Usage: python3 scripts/readme_check.py   (exit 1 on any failure)
"""
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
BIN_DIR = os.path.join(ROOT, "target", "debug")
EXE = os.path.join(BIN_DIR, "ekran" + (".exe" if os.name == "nt" else ""))
FENCE = re.compile(r"^```(\w*)\s*$")
MARK = re.compile(r"^<!-- readme-check(?::\s*(skip\b.*|exit (\d+)))?\s*-->$")
LINK = re.compile(r"!?\[[^\]]*\]\(([^)\s]+)\)")
failures = []


def fail(message):
    failures.append(message)
    print("FAIL  " + message)


def find_bash():
    """bash to run blocks with. On Windows `bash` on PATH is often WSL's
    (System32), which has no distribution on CI: prefer Git Bash."""
    if os.name != "nt":
        return "bash"
    for candidate in (os.environ.get("EKRAN_BASH", ""),
                      os.path.join(os.environ.get("ProgramFiles", r"C:\Program Files"), "Git", "bin", "bash.exe")):
        if candidate and os.path.exists(candidate):
            return candidate
    return "bash"


def blocks(path):
    """(line number, language, marker line, code) for each fenced block."""
    lines = open(path, encoding="utf-8").read().split("\n")
    out, i = [], 0
    while i < len(lines):
        m = FENCE.match(lines[i])
        if m and m.group(1):
            start, lang = i, m.group(1)
            i += 1
            body = []
            while i < len(lines) and lines[i].strip() != "```":
                body.append(lines[i])
                i += 1
            marker = lines[start - 1].strip() if start > 0 else ""
            out.append((start + 1, lang, marker, "\n".join(body)))
        i += 1
    return out


def main():
    if subprocess.run(["cargo", "build", "-q", "-p", "ekran"], cwd=ROOT).returncode != 0:
        fail("cargo build")
        return 1
    env = dict(os.environ, PATH=BIN_DIR + os.pathsep + os.environ.get("PATH", ""))
    files = [os.path.join(ROOT, "README.md")] + sorted(
        os.path.join(ROOT, "docs", f) for f in os.listdir(os.path.join(ROOT, "docs")) if f.endswith(".md"))
    bash = find_bash()
    ran = skipped = 0
    for path in files:
        name = os.path.relpath(path, ROOT)
        for line, lang, marker, code in blocks(path):
            if lang not in ("bash", "sh", "powershell"):
                continue
            m = MARK.match(marker)
            if not m:
                fail(f"{name}:{line}: {lang} block without a readme-check marker")
                continue
            if m.group(1) and m.group(1).startswith("skip"):
                skipped += 1
                continue
            expect = int(m.group(2)) if m.group(2) else 0
            if lang == "powershell":
                fail(f"{name}:{line}: powershell blocks can only be skipped")
                continue
            r = subprocess.run([bash, "-c", code], cwd=ROOT, env=env, capture_output=True, text=True,
                               timeout=120)
            ran += 1
            if r.returncode != expect:
                fail(f"{name}:{line}: exit {r.returncode}, expected {expect}: {(r.stderr or r.stdout).strip()[:200]}")
        text = open(path, encoding="utf-8").read()
        for target in LINK.findall(text):
            if re.match(r"^[a-z]+:", target) or target.startswith("#"):
                continue
            file = target.split("#")[0]
            if not os.path.exists(os.path.join(os.path.dirname(path), file)):
                fail(f"{name}: broken link {target}")

    cli = open(os.path.join(ROOT, "docs", "cli.md"), encoding="utf-8").read()
    m = re.search(r"<!-- cli-help:[^\n]*\n```text\n(.*?)\n```", cli, re.S)
    help_text = subprocess.run([EXE, "--help"], capture_output=True, text=True)
    actual = (help_text.stdout + help_text.stderr).strip()
    if not m or m.group(1).strip() != actual:
        fail("docs/cli.md: `ekran --help` text is out of date")

    version = re.search(r'^version = "([^"]+)"', open(os.path.join(ROOT, "Cargo.toml")).read(), re.M).group(1)
    if "-" not in version and f"## [{version}]" not in open(os.path.join(ROOT, "CHANGELOG.md"), encoding="utf-8").read():
        fail(f"CHANGELOG.md: no section for version {version}")

    print(f"readme: {ran} blocks ran, {skipped} skipped, {len(failures)} failures")
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
