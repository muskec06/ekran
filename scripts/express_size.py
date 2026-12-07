#!/usr/bin/env python3
"""Compares payload size: A2UI JSON (as committed, and compact) vs A2UI
Express (examples/<name>.express, written by `ekran to-express`).
Writes results/<date>-express-size.json. Tokens are an estimate
(characters / 4); no tokenizer is run.
"""
import datetime
import json
import os

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NAMES = ["approve", "table", "test-results", "code-review"]

rows = []
for name in NAMES:
    with open(os.path.join(ROOT, "examples", name + ".json"), encoding="utf-8") as f:
        pretty = f.read()
    compact = json.dumps(json.loads(pretty), ensure_ascii=False, separators=(",", ":"))
    with open(os.path.join(ROOT, "examples", name + ".express"), encoding="utf-8") as f:
        express = f.read()
    sizes = {k: len(v) for k, v in [("json_pretty", pretty), ("json_compact", compact), ("express", express)]}
    rows.append({
        "example": name,
        "chars": sizes,
        "tokens_estimate": {k: round(v / 4) for k, v in sizes.items()},
        "express_vs_compact_json": round(1 - sizes["express"] / sizes["json_compact"], 3),
    })
    print(f"{name:14} json {sizes['json_compact']:5} (pretty {sizes['json_pretty']:5})  "
          f"express {sizes['express']:5}  -{rows[-1]['express_vs_compact_json']:.0%}")
total_json = sum(r["chars"]["json_compact"] for r in rows)
total_express = sum(r["chars"]["express"] for r in rows)
result = {
    "name": "express-size",
    "date": datetime.date.today().isoformat(),
    "method": "characters of examples/*.json (compact: json.dumps without spaces) vs examples/*.express "
              "(a2ui-express 0.4.2 decompile, root first); tokens = chars/4, an estimate, no tokenizer run",
    "examples": rows,
    "total": {"json_compact": total_json, "express": total_express,
              "express_vs_compact_json": round(1 - total_express / total_json, 3)},
}
path = os.path.join(ROOT, "results", f"{result['date']}-express-size.json")
with open(path, "w", encoding="utf-8") as f:
    json.dump(result, f, indent=2)
    f.write("\n")
print(f"total: -{result['total']['express_vs_compact_json']:.0%} -> {os.path.relpath(path, ROOT)}")
