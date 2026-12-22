#!/usr/bin/env python3
"""Rebuilds the story of "Duo en la mineur" from its session note.

The session of 2026-10-03 predates the story file. NOTE.md says who wrote what and in which order:
drums, hi-hat and bass (agent), melody on voice 4 (JB), glides 310 (agent), then a counter-melody
in a second pattern (agent). The order of the notes inside a part is not known: rows are told from
top to bottom. Times are not known either, and left at 0.
"""
import json
import pathlib

here = pathlib.Path(__file__).parent
data = (here / "../sessions/2026-10-03-duo-en-la-mineur/duo-en-la-mineur.mod").read_bytes()


def cell(p, r, v):
    a, b, c, d = data[1084 + p * 1024 + r * 16 + v * 4 :][:4]
    return [p, r, v, (a & 15) << 8 | b, a & 0xF0 | c >> 4, c & 15, d]


def part(p, v):
    return [c for c in (cell(p, r, v) for r in range(64)) if any(c[3:])]


lines = [{"start": {"version": 1, "time": 0, "title": "Duo en la mineur", "voices": 4,
                    "patterns": 1, "orders": [0], "cells": [], "samples": []}}]


def step(who, what, cells, **more):
    lines.append({"step": {"time": 0, "who": who, "kind": "edit", "what": what, **more, "cells": cells}})


GLIDE = [3, 0x10]
step("agent", "drums", part(0, 0))
step("agent", "hi-hat", part(0, 1))
step("agent", "bass", part(0, 2))
for c in part(0, 3):
    step("keyboard", "melody", [c[:5] + [0, 0] if c[5:] == GLIDE else c])
step("agent", "glides", [c for c in part(0, 3) if c[5:] == GLIDE])
step("agent", "copy of the first pattern", [[1] + c[1:] for v in range(4) for c in part(0, v)],
     patterns=2, orders=[0, 1])
step("agent", "counter-melody",
     [cell(1, r, 1) for r in range(64) if cell(0, r, 1)[1:] != cell(1, r, 1)[1:]])

for r in range(64):
    for v in (0, 2, 3):
        if cell(0, r, v)[1:] != cell(1, r, v)[1:]:
            print("differs", cell(0, r, v), cell(1, r, v))

(here / "songs/duo-en-la-mineur.story.jsonl").write_text(
    "".join(json.dumps(line, separators=(",", ":")) + "\n" for line in lines))
