#!/usr/bin/env python3
"""Third-party notices for the `ekran` binary (phase-2/06).

Walks the normal (non-dev, non-build) dependency graph of the `ekran` package
for all targets, using `cargo metadata`, and

  --check        verifies every crate's licence expression allows use under
                 a permissive licence from ALLOWED, and that a licence text
                 is available (in the crate, or the standard text for its
                 SPDX id); exit 1 otherwise
  --out <file>   writes the notices: a summary table, then each licence text
                 once with the crates it covers; plus the bundled font and
                 the vendored A2UI catalog

Usage: python3 scripts/third_party.py --check
       python3 scripts/third_party.py --out THIRD-PARTY-NOTICES.txt
"""
import argparse
import hashlib
import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ALLOWED = {
    "MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause", "ISC",
    "Zlib", "Unicode-3.0", "Unicode-DFS-2016", "BSL-1.0", "MIT-0", "0BSD", "Unlicense", "CC0-1.0",
    "OFL-1.1", "Ubuntu-font-1.0",
}
LICENSE_FILE = re.compile(r"^(LICEN[CS]E|COPYING|NOTICE|UNLICENSE)([-_.].*)?$", re.I)
# Our own files that are standard licence texts, for crates that ship none.
STANDARD = {"MIT": "LICENSE-MIT", "Apache-2.0": "LICENSE-APACHE", "BSL-1.0": "licenses/BSL-1.0.txt"}


def tokens(expr):
    expr = expr.replace("/", " OR ")
    return re.findall(r"\(|\)|[^\s()]+(?:\s+WITH\s+[^\s()]+)?", expr)


def allowed(expr):
    """Evaluates an SPDX expression: True if some choice is all-permissive."""
    toks = tokens(expr)
    pos = 0

    def atom():
        nonlocal pos
        tok = toks[pos]
        pos += 1
        if tok == "(":
            value = disjunction()
            pos += 1  # ")"
            return value
        return tok in ALLOWED

    def conjunction():
        nonlocal pos
        value = atom()
        while pos < len(toks) and toks[pos] == "AND":
            pos += 1
            value = atom() and value
        return value

    def disjunction():
        nonlocal pos
        value = conjunction()
        while pos < len(toks) and toks[pos] == "OR":
            pos += 1
            value = conjunction() or value
        return value

    return disjunction()


def packages():
    meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked"],
                                     cwd=ROOT, capture_output=True, text=True, check=True).stdout)
    by_id = {p["id"]: p for p in meta["packages"]}
    nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
    root = next(p["id"] for p in meta["packages"] if p["name"] == "ekran" and p["source"] is None)
    seen, todo = set(), [root]
    while todo:
        pid = todo.pop()
        if pid in seen:
            continue
        seen.add(pid)
        for dep in nodes[pid]["deps"]:
            if any(k["kind"] is None for k in dep["dep_kinds"]):
                todo.append(dep["pkg"])
    return sorted((by_id[i] for i in seen if by_id[i]["source"]), key=lambda p: (p["name"], p["version"]))


def licence_files(pkg):
    folder = os.path.dirname(pkg["manifest_path"])
    files = []
    for name in sorted(os.listdir(folder)):
        path = os.path.join(folder, name)
        if LICENSE_FILE.match(name) and os.path.isfile(path):
            files.append(path)
    if pkg.get("license_file"):
        path = os.path.join(folder, pkg["license_file"])
        if os.path.isfile(path) and path not in files:
            files.append(path)
    return files


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--out")
    args = parser.parse_args()
    pkgs = packages()
    problems, texts, rows = [], {}, []
    for pkg in pkgs:
        name = f"{pkg['name']} {pkg['version']}"
        expr = pkg.get("license") or ""
        if not expr:
            problems.append(f"{name}: no licence expression")
        elif not allowed(expr):
            problems.append(f"{name}: licence {expr!r} has no permissive choice")
        files = licence_files(pkg)
        if not files:
            ids = [t for t in tokens(expr) if t in STANDARD]
            if ids:
                files = [os.path.join(ROOT, STANDARD[ids[0]])]
            else:
                problems.append(f"{name}: no licence file and no standard text for {expr!r}")
        for path in files:
            text = open(path, encoding="utf-8", errors="replace").read().strip()
            digest = hashlib.sha256(text.encode()).hexdigest()
            texts.setdefault(digest, (text, []))[1].append(name)
        rows.append((name, expr, pkg.get("repository") or ""))
    print(f"third-party: {len(pkgs)} crates in the binary, {len(texts)} distinct licence texts, "
          f"{len(problems)} problems")
    for problem in problems:
        print("FAIL  " + problem)
    if args.out:
        extra = [
            ("Liberation Sans Bold (font, bundled)", "OFL-1.1",
             os.path.join(ROOT, "crates", "ekran-egui", "fonts", "LiberationSans-LICENSE.txt")),
            ("A2UI v1.0 basic catalog and spec (vendored)", "Apache-2.0",
             os.path.join(ROOT, "vendor", "a2ui", "LICENSE")),
        ]
        with open(args.out, "w", encoding="utf-8") as f:
            f.write("Third-party software in the ekran binary\n"
                    "========================================\n\n"
                    "Generated by scripts/third_party.py from Cargo.lock. Ekran itself is\n"
                    "MIT OR Apache-2.0 (LICENSE-MIT, LICENSE-APACHE).\n\n")
            for label, spdx, path in extra:
                f.write(f"{label}: {spdx}\n")
            f.write("\nCrates:\n")
            for name, expr, repo in rows:
                f.write(f"  {name:<44} {expr:<40} {repo}\n")
            for label, spdx, path in extra:
                body = open(path, encoding="utf-8", errors="replace").read().strip() if os.path.exists(path) \
                    else f"(licence file missing: {os.path.relpath(path, ROOT)})"
                f.write(f"\n\n{'=' * 78}\n{label} ({spdx})\n{'=' * 78}\n\n{body}\n")
            for text, names in texts.values():
                f.write(f"\n\n{'=' * 78}\nUsed by: {', '.join(names)}\n{'=' * 78}\n\n{text}\n")
        print(f"written: {args.out}")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
