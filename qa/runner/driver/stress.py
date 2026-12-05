# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""C7 content stress, automated.

Three stresses, each judged against the story's own look at 960 px so that a
layout that overlaps on purpose (a badge on an avatar, a popover) is not
flagged:

  narrow   the window at 320 and 280 px, below the narrowest supported width:
           nothing may reach past the window edge, and no two pieces of text
           may come to overlap that did not overlap at 960
  long     every text field on screen (up to MAX_FIELDS) gets a 160-character
           word with no break and then a long sentence of wide letters: the
           field and everything else must stay inside the window, and the app
           must not panic
  repeat   the window is shrunk and grown back five times in a row: the story
           must come back to the look it had, so no state is lost to a relayout

Fail: the app panics or exits. Warn: anything else found. The typed text is
selected and deleted again afterwards, so the scripted steps start clean.
"""
from __future__ import annotations

import time

from PIL import ImageChops, ImageFilter

NARROW = (320, 280)
MAX_FIELDS = 4
LONG_WORD = "Pneumonoultramicroscopicsilicovolcanoconiosis" * 4
LONG_WORDS = " ".join(["WWWWWWWW MMMMMMMM"] * 10)
EDITABLE = {"text", "entry", "password text", "terminal", "editbar", "document text", "spin button", "combo box"}
TEXTISH = {"label", "static", "text", "heading", "paragraph", "push button", "toggle button", "link",
           "list item", "menu item", "page tab", "check box", "radio button", "table cell", "caption"}
OVERLAP = 0.3
# Resizing must leave the story as it was, to within this many changed pixels;
# BLINK_S apart, two looks at rest show what moves on its own.
RESIZE_PX = 400
BLINK_S = 0.7


def _changes(a, b):
    """A mask of the pixels that differ between two screenshots, or None."""
    if a is None or b is None or a.size != b.size:
        return None
    return ImageChops.difference(a, b).convert("L").point(lambda v: 255 if v > 8 else 0)


def _leaves(nodes: list[dict]) -> list[dict]:
    """Named nodes with nothing named inside them: the pieces of text on screen."""
    out = []
    for i, n in enumerate(nodes):
        if not n.get("name") or n.get("w", 0) <= 1 or n.get("h", 0) <= 1:
            continue
        if n.get("role") not in TEXTISH:
            continue
        nxt = nodes[i + 1] if i + 1 < len(nodes) else None
        if nxt and nxt.get("depth", 0) > n.get("depth", 0) and any(
                m.get("name") for m in nodes[i + 1:i + 40] if m.get("depth", 0) > n.get("depth", 0)):
            continue
        out.append(n)
    return out


def _area(a, b) -> float:
    w = min(a["x"] + a["w"], b["x"] + b["w"]) - max(a["x"], b["x"])
    h = min(a["y"] + a["h"], b["y"] + b["h"]) - max(a["y"], b["y"])
    return max(0, w) * max(0, h)


def _inside(a, b) -> bool:
    return (a["x"] >= b["x"] - 1 and a["y"] >= b["y"] - 1 and a["x"] + a["w"] <= b["x"] + b["w"] + 1
            and a["y"] + a["h"] <= b["y"] + b["h"] + 1)


def collisions(nodes: list[dict]) -> set[tuple[str, str]]:
    """Pairs of text pieces that cover each other by more than OVERLAP of the smaller."""
    leaves = _leaves(nodes)
    out = set()
    for i, a in enumerate(leaves):
        for b in leaves[i + 1:]:
            if _inside(a, b) or _inside(b, a):
                continue
            smaller = min(a["w"] * a["h"], b["w"] * b["h"])
            if smaller and _area(a, b) > OVERLAP * smaller:
                out.add(tuple(sorted((a["name"][:40], b["name"][:40]))))
    return out


def _fields(nodes: list[dict], height: float) -> list[dict]:
    out = []
    for n in nodes:
        states = {s.lower() for s in n.get("states") or []}
        if n.get("role") not in EDITABLE and "editable" not in states:
            continue
        if "insensitive" in states or "read only" in states or n.get("w", 0) < 8 or n.get("h", 0) < 8:
            continue
        if n["y"] >= height or n["y"] + n["h"] <= 0:
            continue
        out.append(n)
    return out[:MAX_FIELDS]


def check(Q, app) -> dict:
    """Run the three stresses on an open story; returns the C7 result."""
    problems, detail = [], {}
    app.set_width(960)
    base = collisions(app.atspi())

    # narrow
    for w in NARROW:
        app.set_width(w)
        if not app.alive():
            return {"status": "fail", "note": f"the app exited at {w} px: " + "; ".join(Q.panic_lines(app.stderr_path)[:3])}
        nodes = app.atspi()
        over = Q.overflow_nodes(nodes, round(w * app.scale))
        new = sorted(collisions(nodes) - base)
        if over:
            detail[f"overflow_{w}"] = over[:6]
            problems.append(f"{len(over)} element(s) reach past the window edge at {w} px")
        if new:
            detail[f"overlap_{w}"] = [list(p) for p in new[:6]]
            problems.append(f"text overlaps at {w} px: " + ", ".join(" / ".join(p) for p in new[:3]))

    # long text in every field, at the narrowest supported width
    app.set_width(360)
    fields = _fields(app.atspi(), Q.HEIGHT * app.scale)
    typed = []
    for i, f in enumerate(fields):
        nodes = app.atspi()
        same = _fields(nodes, Q.HEIGHT * app.scale)
        f = same[i] if i < len(same) else f
        app.click_at(*Q.node_center(app, f))
        for text in (LONG_WORD, " " + LONG_WORDS):
            app.type(text)
        if not app.alive():
            return {"status": "fail", "note": f"the app exited after typing into {f.get('name') or f.get('role')}: "
                    + "; ".join(Q.panic_lines(app.stderr_path)[:3])}
        over = Q.overflow_nodes(app.atspi(), round(360 * app.scale))
        name = (f.get("name") or f.get("role") or "field")[:40]
        typed.append(name)
        if over:
            detail.setdefault("overflow_long_text", []).append({"field": name, "nodes": over[:4]})
            problems.append(f"long text in {name!r} pushes {len(over)} element(s) past the window edge")
        app.key("cmd+a" if Q.MAC else "ctrl+a", "BackSpace")
        app.key("Escape")

    # repeat: shrink and grow back
    app.set_width(960)
    app.hover_at(960 - 4, Q.HEIGHT - 4)
    look = app.grab()
    time.sleep(BLINK_S)
    # What changes on its own (a blinking caret, a clock) is not held against the story.
    noise = _changes(look, app.grab())
    for _ in range(5):
        app.send(f"size 320 {Q.HEIGHT}")
        time.sleep(0.05)
        app.send(f"size 960 {Q.HEIGHT}")
    app.settle()
    after = app.grab()
    if not app.alive():
        return {"status": "fail", "note": "the app exited while the window was resized: "
                + "; ".join(Q.panic_lines(app.stderr_path)[:3])}
    moved = _changes(look, after)
    if moved is not None:
        if noise is not None:
            moved = ImageChops.subtract(moved, noise.filter(ImageFilter.MaxFilter(9)))
        count = moved.histogram()[255]
        if count >= RESIZE_PX:
            detail["resize_changed"] = {"box": list(moved.getbbox() or ()), "pixels": count}
            problems.append("the story looks different after the window shrinks and grows back")

    done = f"fits at {' and '.join(map(str, NARROW))} px"
    done += f", long text in {len(typed)} field(s)" if typed else ", no text fields"
    done += ", survives repeated resizing"
    return {"status": "warn" if problems else "pass", "note": "; ".join(problems) or done,
            "fields": typed, **detail}
