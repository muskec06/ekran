#!/usr/bin/env bash
# Measures the release binary: size, headless cold start (--screenshot) and,
# when a display is available, cold start to the first window frame.
# Writes results/<date>-measure-<os>.json. Usage: bash scripts/measure.sh
set -euo pipefail
cd "$(dirname "$0")/.."
PY=$(command -v python3 || command -v python)
cargo build --release -q -p ekran
EXE=target/release/ekran
[ -f "$EXE.exe" ] && EXE="$EXE.exe"
"$PY" - "$EXE" <<'PYEOF'
import datetime, json, os, platform, shutil, statistics, subprocess, sys, tempfile, time

exe = sys.argv[1]
example = os.path.join("examples", "approve.json")
runs = 5

def headless_ms():
    with tempfile.TemporaryDirectory() as tmp:
        start = time.perf_counter()
        subprocess.run([exe, "show", example, "--screenshot", os.path.join(tmp, "a.png")],
                       check=True, capture_output=True)
        return (time.perf_counter() - start) * 1000

def first_frame_ms():
    env = dict(os.environ, EKRAN_MEASURE_FIRST_FRAME="1")
    out = subprocess.run([exe, "show", example], env=env, capture_output=True, text=True, timeout=60)
    for line in out.stderr.splitlines():
        if line.startswith('{"first_frame_ms"'):
            return json.loads(line)["first_frame_ms"]
    raise RuntimeError(out.stderr.strip() or "no first_frame_ms line")

size = os.path.getsize(exe)
stripped = None
if shutil.which("strip") and os.name != "nt":
    with tempfile.TemporaryDirectory() as tmp:
        copy = os.path.join(tmp, "ekran")
        shutil.copy(exe, copy)
        if subprocess.run(["strip", copy], capture_output=True).returncode == 0:
            stripped = os.path.getsize(copy)

headless = [headless_ms() for _ in range(runs)]
has_display = platform.system() in ("Darwin", "Windows") or bool(
    os.environ.get("DISPLAY") or os.environ.get("WAYLAND_DISPLAY"))
window = "not measured (no display)"
if has_display:
    try:
        window = {"median_ms": round(statistics.median([first_frame_ms() for _ in range(runs)]), 1),
                  "runs": runs}
    except Exception as error:  # report, do not hide
        window = f"not measured ({error})"

today = datetime.date.today().isoformat()
system = platform.system().lower() or "unknown"
result = {
    "name": "measure",
    "date": today,
    "machine": f"{platform.system()} {platform.release()} {platform.machine()}, {os.cpu_count()} CPUs",
    "profile": "release (workspace Cargo.toml)",
    "binary_bytes": size,
    "binary_bytes_stripped": stripped,
    "headless_screenshot_ms": {"median": round(statistics.median(headless), 1), "runs": runs,
                               "command": "ekran show examples/approve.json --screenshot"},
    "window_first_frame": window,
}
path = os.path.join("results", f"{today}-measure-{system}.json")
with open(path, "w") as f:
    json.dump(result, f, indent=2)
    f.write("\n")
print(json.dumps(result, indent=2))
print(f"written: {path}")
PYEOF
