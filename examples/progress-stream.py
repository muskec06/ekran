#!/usr/bin/env python3
"""Replays examples/progress.jsonl line by line with a delay, as an agent
would stream a status panel:

    python3 examples/progress-stream.py | ekran show - --follow

The panel fills in step by step; at the end a Close button appears (Enter
presses it) and ekran prints {"action": "done", ...}.
"""
import os
import sys
import time

DELAY = float(os.environ.get("EKRAN_STREAM_DELAY", "0.4"))
path = os.path.join(os.path.dirname(os.path.abspath(__file__)), "progress.jsonl")
with open(path, encoding="utf-8") as stream:
    for number, line in enumerate(stream):
        sys.stdout.write(line)
        sys.stdout.flush()
        if number >= 2:  # the first three lines build the panel
            time.sleep(DELAY)
