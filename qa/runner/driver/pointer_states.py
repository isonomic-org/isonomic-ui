# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""The automatic part of C5: every control shows a pointer cursor, a hover
state and a pressed state.

For each control the accessibility tree offers a click action on (up to
MAX_CONTROLS), with the pointer parked away from the story first:

  cursor   the server's cursor over the control differs from the resting
           arrow (runner/probe/cursor_probe.py; Linux only, where the pointer
           is a real X pointer)
  hover    pointing at the control visibly changes its own pixels
  pressed  holding the button down visibly changes them again

The press is released away from the control, so nothing is activated. A
control the press opens or changes anyway is put back with Escape. Disabled
controls are not judged: they are meant to show none of the three.
"""
from __future__ import annotations

import json
import subprocess
import time
from pathlib import Path

from PIL import Image, ImageChops

MAX_CONTROLS = 24
# A state is visible when at least this many pixels of the control (and at
# least VISIBLE_FRAC of it) move by more than VISIBLE_DELTA on any channel:
# a faint fill over a whole row counts, one antialiased pixel does not.
VISIBLE_DELTA = 6
VISIBLE_PX = 12
VISIBLE_FRAC = 0.004
PAD = 3
CURSOR_PROBE = Path(__file__).resolve().parent.parent / "probe/cursor_probe.py"
DISABLED = {"insensitive"}


def controls(nodes: list[dict], width: int, height: int) -> list[dict]:
    """Enabled, on-screen nodes with a click action, outermost first, one per box."""
    out, seen = [], set()
    for n in nodes:
        acts = {a.lower() for a in n.get("actions") or []}
        if not acts & {"click", "press", "activate", "toggle"}:
            continue
        states = {s.lower() for s in n.get("states") or []}
        if states & DISABLED or ("enabled" not in states and "sensitive" not in states and states):
            continue
        if n.get("w", 0) < 4 or n.get("h", 0) < 4:
            continue
        if n["x"] + n["w"] <= 0 or n["x"] >= width or n["y"] + n["h"] <= 0 or n["y"] >= height:
            continue
        key = (n["x"], n["y"], n["w"], n["h"])
        if key in seen:
            continue
        seen.add(key)
        out.append(n)
    return out[:MAX_CONTROLS]


def changed(a: Image.Image | None, b: Image.Image | None, box: tuple[int, int, int, int]) -> int:
    """How many pixels inside box differ visibly between a and b."""
    if a is None or b is None:
        return 0
    x0, y0, x1, y1 = box
    x1, y1 = min(x1, a.width, b.width), min(y1, a.height, b.height)
    if x1 <= x0 or y1 <= y0:
        return 0
    d = ImageChops.difference(a.crop((x0, y0, x1, y1)), b.crop((x0, y0, x1, y1))).convert("L")
    return sum(d.point(lambda v: 255 if v > VISIBLE_DELTA else 0).histogram()[255:])


def visible(count: int, box: tuple[int, int, int, int]) -> bool:
    area = max(1, (box[2] - box[0]) * (box[3] - box[1]))
    return count >= VISIBLE_PX and count >= VISIBLE_FRAC * area


def cursor(Q) -> dict | None:
    if Q.NATIVE:
        return None
    r = subprocess.run([Q.PY, "-I", str(CURSOR_PROBE), Q.DISPLAY], capture_output=True, text=True, timeout=10)
    try:
        return json.loads(r.stdout or "null")
    except json.JSONDecodeError:
        return None


def _press(Q, app, x: int, y: int, down: bool):
    if Q.NATIVE:
        app.send(f"{'down' if down else 'up'} {x} {y}")
    else:
        sx, sy = round(x * app.scale), round(y * app.scale)
        subprocess.run(["xdotool", "mousemove", "--window", app.wid, str(sx), str(sy),
                        "mousedown" if down else "mouseup", "1"], capture_output=True)


def _park(Q, app):
    app.hover_at(app.width - 4, Q.HEIGHT - 4)


def check(Q, app) -> dict:
    """Hover and press every control; returns the C5 automatic result."""
    _park(Q, app)
    nodes = app.atspi()
    todo = controls(nodes, app.width * app.scale, Q.HEIGHT * app.scale)
    rest_cursor = cursor(Q)
    rest = app.grab()
    rows, no_cursor, no_hover, no_press = [], [], [], []
    for n in todo:
        label = n.get("name") or n.get("description") or n.get("role") or "control"
        cx, cy = Q.node_center(app, n)
        box = (max(n["x"] - PAD, 0), max(n["y"] - PAD, 0), n["x"] + n["w"] + PAD, n["y"] + n["h"] + PAD)
        app.hover_at(cx, cy)
        hovered = app.grab()
        cur = cursor(Q)
        _press(Q, app, cx, cy, True)
        app.settle(quiet=0.12, timeout=1.5)
        pressed = app.grab()
        # Release away from the control so its click does not fire.
        _press(Q, app, app.width - 4, Q.HEIGHT - 4, False)
        h, p = changed(rest, hovered, box), changed(hovered, pressed, box)
        row = {"name": label[:60], "role": n.get("role"), "hover_px": h, "pressed_px": p,
               "hover": visible(h, box), "pressed": visible(p, box) or visible(changed(rest, pressed, box), box)}
        if rest_cursor and cur:
            row["cursor"] = cur["hash"] != rest_cursor["hash"]
        rows.append(row)
        if row.get("cursor") is False:
            no_cursor.append(row["name"])
        if not row["hover"]:
            no_hover.append(row["name"])
        if not row["pressed"]:
            no_press.append(row["name"])
        _park(Q, app)
        now = app.grab()
        if rest is not None and now is not None and ImageChops.difference(rest, now).getbbox():
            # The press opened or changed something: put it back, then take the
            # new look as the rest look, whatever Escape left.
            app.key("Escape")
            time.sleep(0.1)
            rest = app.grab()
    problems = []
    if no_cursor:
        problems.append(f"{len(no_cursor)} control(s) keep the arrow cursor: " + ", ".join(no_cursor[:5]))
    if no_hover:
        problems.append(f"{len(no_hover)} control(s) show no hover state: " + ", ".join(no_hover[:5]))
    if no_press:
        problems.append(f"{len(no_press)} control(s) show no pressed state: " + ", ".join(no_press[:5]))
    cursor_note = "" if rest_cursor else " (cursor not readable here)"
    return {"status": "warn" if problems else ("pass" if rows else "info"),
            "note": "; ".join(problems) or (f"all {len(rows)} control(s) show a cursor, a hover and a pressed state"
                                            + cursor_note if rows else "no clickable controls on screen"),
            "controls": rows, "no_cursor": no_cursor, "no_hover": no_hover, "no_pressed": no_press}
