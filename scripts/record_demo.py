#!/usr/bin/env python3
"""Records the README demo on Linux (phase-2/04, D-032).

A virtual display (Xvfb, 1280x720) shows a terminal running
examples/migrate-demo.sh: the script asks in Ekran, the real window opens,
the pointer clicks Approve, the script continues. ffmpeg records the screen;
scripts/recording_to_gif.sh turns it into docs/images/demo.webp/.gif.

Needs Xvfb, xterm, xdotool, ffmpeg and Python Pillow (to find the button in
a captured frame). Usage: python3 scripts/record_demo.py
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DISPLAY = ":77"
SIZE = (1280, 720)
APPROVE_FILL = (0, 83, 125)  # primary button fill, light theme


def run(*args, **kw):
    return subprocess.run(list(args), env=ENV, capture_output=True, text=True, **kw)


def find_window(name, timeout=15):
    end = time.time() + timeout
    while time.time() < end:
        ids = run("xdotool", "search", "--name", name).stdout.split()
        if ids:
            return ids[0]
        time.sleep(0.1)
    raise RuntimeError(f"no window {name!r}")


def grab(path):
    run("ffmpeg", "-loglevel", "error", "-y", "-f", "x11grab", "-video_size", f"{SIZE[0]}x{SIZE[1]}",
        "-i", DISPLAY, "-frames:v", "1", path, check=True)


def button_center(path):
    """Centre of the largest patch of the primary-button colour."""
    from PIL import Image

    image = Image.open(path).convert("RGB")
    w, h = image.size
    px = image.load()
    xs, ys = [], []
    for y in range(0, h, 2):
        for x in range(0, w, 2):
            if all(abs(a - b) <= 12 for a, b in zip(px[x, y], APPROVE_FILL)):
                xs.append(x)
                ys.append(y)
    if len(xs) < 20:
        raise RuntimeError("Approve button not found in the captured frame")
    return (min(xs) + max(xs)) // 2, (min(ys) + max(ys)) // 2


def glide(to, steps=25, duration=0.8):
    loc = run("xdotool", "getmouselocation", "--shell").stdout
    cur = dict(line.split("=") for line in loc.split())
    x0, y0 = int(cur["X"]), int(cur["Y"])
    for i in range(1, steps + 1):
        t = i / steps
        t = t * t * (3 - 2 * t)  # ease in/out
        run("xdotool", "mousemove", str(int(x0 + (to[0] - x0) * t)), str(int(y0 + (to[1] - y0) * t)))
        time.sleep(duration / steps)


def main():
    for tool in ("Xvfb", "xterm", "xdotool", "ffmpeg"):
        if not shutil.which(tool):
            print(f"needs {tool}")
            return 1
    if subprocess.run(["cargo", "build", "--release", "-q", "-p", "ekran"], cwd=ROOT).returncode:
        return 1
    tmp = tempfile.mkdtemp(prefix="ekran-demo-")
    video = os.path.join(tmp, "demo.mp4")
    procs = []
    try:
        procs.append(subprocess.Popen(["Xvfb", DISPLAY, "-screen", "0", f"{SIZE[0]}x{SIZE[1]}x24"],
                                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL))
        time.sleep(1)
        if shutil.which("xsetroot"):
            run("xsetroot", "-solid", "#3a4150")
        rc = os.path.join(tmp, "bashrc")
        with open(rc, "w") as f:
            f.write(f"PS1='\\[\\e[1;32m\\]~/project\\[\\e[0m\\] $ '\nexport PATH={ROOT}/target/release:$PATH\n"
                    f"cd {ROOT}\nclear\n")
        procs.append(subprocess.Popen(
            ["xterm", "-fa", "DejaVu Sans Mono", "-fs", "13", "-geometry", "74x26+30+150",
             "-bg", "#1d2128", "-fg", "#e6e6e6", "-b", "12", "-title", "terminal",
             "-l", "-lf", os.path.join(tmp, "terminal.log"),
             "-e", "bash", "--rcfile", rc, "-i"], env=ENV))
        term = find_window("^terminal$")
        time.sleep(1)
        recorder = subprocess.Popen(
            ["ffmpeg", "-loglevel", "error", "-y", "-f", "x11grab", "-framerate", "24",
             "-video_size", f"{SIZE[0]}x{SIZE[1]}", "-i", DISPLAY, "-pix_fmt", "yuv420p", video],
            stdin=subprocess.PIPE, env=ENV)
        time.sleep(0.8)
        run("xdotool", "mousemove", "400", "620")
        run("xdotool", "windowfocus", "--sync", term)
        run("xdotool", "type", "--delay", "55", "examples/migrate-demo.sh")
        time.sleep(0.3)
        run("xdotool", "key", "Return")
        window = find_window("^Ekran$")
        run("xdotool", "windowmove", window, "720", "40")
        time.sleep(1.6)
        frame = os.path.join(tmp, "frame.png")
        grab(frame)
        target = button_center(frame)
        glide(target)
        time.sleep(0.35)
        run("xdotool", "click", "1")
        time.sleep(2.5)
        recorder.communicate(b"q", timeout=20)
    finally:
        for p in reversed(procs):
            p.terminate()
    time.sleep(0.5)
    log = open(os.path.join(tmp, "terminal.log"), errors="replace").read()
    if "Approved: running the migration." not in log:
        print("the demo did not end with Approved; terminal log:\n" + log[-800:])
        return 1
    print("terminal shows: Approved: running the migration.")
    out = subprocess.run(["bash", os.path.join(ROOT, "scripts", "recording_to_gif.sh"), video, "0", "10"],
                         cwd=ROOT, capture_output=True, text=True)
    print(out.stdout + out.stderr)
    print(f"video: {video}")
    return out.returncode


ENV = dict(os.environ, DISPLAY=DISPLAY)

if __name__ == "__main__":
    sys.exit(main())
