# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""State matrix: every interactive part of a component, at rest, hovered,
pressed and keyboard-focused, on both sides.

  python3 parity/states.py <slug> [<slug> ...] [--themes light dark] [--widths 960] [--out DIR]

Parts are paired with diff.match_parts on the initial screen. For each pair and
state the part's pixels are cropped on both sides and compared (diff.colours),
and so is how far each side moves away from its own rest look: a reference
that changes on hover against ours that does not is a missing hover state, the
kind of gap colour checks alone never see. Focus comes from a Tab walk from the
top on both sides, which also gives the two tab orders to compare. The
reference's cursor is read at each hovered part. Writes states.json per run.
"""
from __future__ import annotations

import argparse
import asyncio
import json
import os
import time
from io import BytesIO
from pathlib import Path

import numpy as np
import yaml
from PIL import Image

import diff as D
import parity as P

Q = P.Q
INTERACTIVE = D.ROLE_FAMILIES["action"] | D.ROLE_FAMILIES["choice"] | D.ROLE_FAMILIES["input"]
STATES = ("hover", "pressed", "focus")
MAX_PARTS = 24
TAB_LIMIT = 40
# A part "changed" when more than CHANGED_FRAC of its pixels moved by more than
# a just-noticeable ΔE from its own rest look. A mean would miss a faint hover
# fill spread over a whole row.
NOTICEABLE_DE = 1.0
CHANGED_FRAC = 0.05
STATE_SETTLE_MS = 350

CURSOR_JS = r"""
([x, y]) => { const el = document.elementFromPoint(x, y); return el ? getComputedStyle(el).cursor : null; }
"""
FOCUS_JS = r"""
() => {
  const el = document.activeElement;
  if (!el || el === document.body) return null;
  const r = el.getBoundingClientRect();
  const name = (el.getAttribute('aria-label') || el.innerText || el.value || '').trim().replace(/\s+/g, ' ').slice(0, 80);
  return { role: el.getAttribute('role') || el.tagName.toLowerCase(), name,
           x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) };
}
"""


def crop(img: Image.Image, p: dict, pad: int = 4) -> np.ndarray:
    x0, y0 = max(int(p["x"]) - pad, 0), max(int(p["y"]) - pad, 0)
    return np.asarray(img.crop((x0, y0, min(int(p["x"] + p["w"]) + pad, img.width),
                                min(int(p["y"] + p["h"]) + pad, img.height))).convert("RGB"))


def changed(a: np.ndarray, b: np.ndarray) -> tuple[float, float]:
    """Share of pixels that moved by more than a just-noticeable ΔE, and how
    strongly the moved ones moved (their median ΔE)."""
    h, w = min(a.shape[0], b.shape[0]), min(a.shape[1], b.shape[1])
    if h < 2 or w < 2:
        return 0.0, 0.0
    d = D.de2000(D.to_lab(a[:h, :w]), D.to_lab(b[:h, :w]))
    moved = d > NOTICEABLE_DE
    return float(moved.mean()), float(np.median(d[moved])) if moved.any() else 0.0


def centre(p: dict) -> tuple[int, int]:
    """A part's centre in logical pixels (part boxes are in device pixels)."""
    return round((p["x"] + p["w"] / 2) / P.SCALE), round((p["y"] + p["h"] / 2) / P.SCALE)


def interactive(p: dict) -> bool:
    return (p.get("role") or "").lower() in INTERACTIVE


# ---------------------------------------------------------------- reference

async def reference(slug: str, spec: dict, theme: str, width: int, pairs_for) -> dict:
    from playwright.async_api import async_playwright
    out = {"crops": {}, "cursor": {}, "tabs": []}
    async with async_playwright() as p:
        b = await p.chromium.launch(executable_path=os.environ.get("PARITY_BROWSER") or None,
                                    args=["--no-sandbox", "--font-render-hinting=none"])
        pg = await b.new_page(viewport={"width": width, "height": P.REC_H}, device_scale_factor=P.SCALE,
                              color_scheme="dark" if theme == "dark" else "light")
        await pg.goto(f"{P.REF_URL}/?c={spec.get('reference', slug)}&theme={theme}")
        await pg.wait_for_function("window.__ready === true")
        await pg.evaluate("document.fonts.ready")
        await pg.wait_for_timeout(int(spec.get("load_wait_ms", 600)))
        park = (width - 4, P.REC_H - 4)
        await pg.mouse.move(*park)

        async def shot() -> Image.Image:
            return Image.open(BytesIO(await pg.screenshot())).convert("RGB")

        rest = await shot()
        out["parts"] = P.scale_parts(await pg.evaluate(P.PARTS_JS, spec.get("ref_root", "#stage > *")))
        out["box"] = Q.content_box(rest)
        out["rest"] = rest
        pairs = pairs_for(out)
        for k, (r, _) in enumerate(pairs):
            out["crops"][(k, "rest")] = crop(await shot(), r)
            x, y = centre(r)
            await pg.mouse.move(x, y)
            await pg.wait_for_timeout(STATE_SETTLE_MS)
            out["cursor"][k] = await pg.evaluate(CURSOR_JS, [x, y])
            out["crops"][(k, "hover")] = crop(await shot(), r)
            await pg.mouse.down()
            await pg.wait_for_timeout(STATE_SETTLE_MS)
            out["crops"][(k, "pressed")] = crop(await shot(), r)
            # Leave before letting go, so the press does not become a click.
            await pg.mouse.move(*park)
            await pg.mouse.up()
            await pg.wait_for_timeout(STATE_SETTLE_MS)
        # Tab walk from the top of the page.
        await pg.mouse.click(2, 2)
        for _ in range(TAB_LIMIT):
            await pg.keyboard.press("Tab")
            await pg.wait_for_timeout(STATE_SETTLE_MS)
            f = await pg.evaluate(FOCUS_JS)
            if f is not None:
                f = P.scale_parts([f])[0]
            if f is None or (out["tabs"] and f == out["tabs"][0]["node"]):
                break
            out["tabs"].append({"node": f, "crop": crop(await shot(), f)})
        await b.close()
    return out


# ---------------------------------------------------------------- ours

def ours(slug: str, spec: dict, theme: str, width: int, outdir: Path, pairs) -> dict:
    out = {"crops": {}, "tabs": []}
    app = Q.App(slug, theme, width, outdir)
    try:
        app.set_theme(theme)
        time.sleep(float(spec.get("load_wait_ms", 600)) / 1000)
        park = (width - 4, P.REC_H - 4)
        app.settle()
        for k, (_, o) in enumerate(pairs):
            out["crops"][(k, "rest")] = crop(app.grab(), o)
            x, y = centre(o)
            app.send(f"move {x} {y}")
            app.settle()
            out["crops"][(k, "hover")] = crop(app.grab(), o)
            app.send(f"down {x} {y}")
            app.settle()
            out["crops"][(k, "pressed")] = crop(app.grab(), o)
            app.send(f"move {park[0]} {park[1]}")
            app.send(f"up {park[0]} {park[1]}")
            app.settle()
        app.send("blur")
        app.send("tabstart")
        app.settle()
        for i in range(TAB_LIMIT):
            if i:
                app.send("key tab")
                app.settle()
            f = next((n for n in app.atspi() if "focused" in (n.get("states") or []) and n.get("w")), None)
            if f is None or (out["tabs"] and (f["name"], f["x"], f["y"]) == tuple(
                    out["tabs"][0]["node"][k] for k in ("name", "x", "y"))):
                break
            node = {k: f.get(k) for k in ("role", "name", "x", "y", "w", "h")}
            out["tabs"].append({"node": node, "crop": crop(app.grab(), node)})
    finally:
        app.close()
    return out


def ours_rest(slug: str, spec: dict, theme: str, width: int, outdir: Path) -> dict:
    app = Q.App(slug, theme, width, outdir)
    try:
        app.set_theme(theme)
        time.sleep(float(spec.get("load_wait_ms", 600)) / 1000)
        img = app.grab()
        parts = [n for n in app.atspi() if n.get("w")]
    finally:
        app.close()
    return {"rest": img, "parts": parts, "box": Q.content_box(img) if img else None}


# ---------------------------------------------------------------- judge

def as_box(b) -> dict | None:
    return {"x": b[0], "y": b[1], "w": b[2] - b[0], "h": b[3] - b[1]} if b else None


def judge_state(ref_rest, ref_state, our_rest, our_state) -> dict:
    (ref_moved, ref_de), (our_moved, our_de) = changed(ref_rest, ref_state), changed(our_rest, our_state)
    row = {"ref_change": round(ref_moved, 3), "our_change": round(our_moved, 3),
           "ref_strength": round(ref_de, 1), "our_strength": round(our_de, 1)}
    c = D.colours(ref_state, our_state)
    row["colour_de"] = c.get("max_de")
    st = c["status"]
    if ref_moved > CHANGED_FRAC and our_moved < CHANGED_FRAC / 2:
        st, row["note"] = "fail", "the reference changes, ours does not"
    elif our_moved > CHANGED_FRAC and ref_moved < CHANGED_FRAC / 2:
        st, row["note"] = "fail", "ours changes, the reference does not"
    elif min(ref_moved, our_moved) > CHANGED_FRAC and min(ref_de, our_de) < 0.5 * max(ref_de, our_de):
        st = D.worst(st, "fail")
        row["note"] = (f"ours changes far less (ΔE {our_de:.1f} against {ref_de:.1f})" if our_de < ref_de
                       else f"ours changes far more (ΔE {our_de:.1f} against {ref_de:.1f})")
    row["status"] = st
    return row


def save_strip(crops: list[np.ndarray], dest: Path) -> str:
    """Rest, hover, pressed side by side: reference on top, ours below."""
    w = max(c.shape[1] for c in crops) + 6
    h = max(c.shape[0] for c in crops) + 6
    cols = len(crops) // 2
    sheet = Image.new("RGB", (w * cols, h * 2), (255, 0, 255))
    for i, c in enumerate(crops):
        sheet.paste(Image.fromarray(c), ((i // 2) * w, (i % 2) * h))
    sheet.save(dest)
    return str(dest)


def tab_order(ref_tabs: list[dict], our_tabs: list[dict]) -> dict:
    rn = [t["node"]["name"] for t in ref_tabs]
    on = [t["node"]["name"] for t in our_tabs]
    steps = []
    for i in range(max(len(rn), len(on))):
        a, b = (rn[i] if i < len(rn) else None), (on[i] if i < len(on) else None)
        same = bool(a and b and (D._words(a) <= D._words(b) or D._words(b) <= D._words(a)))
        row = {"n": i + 1, "ref": a, "ours": b, "same": same}
        if same:
            row["focus_ring"] = D.colours(ref_tabs[i]["crop"], our_tabs[i]["crop"]).get("status")
        steps.append(row)
    bad = sum(1 for s in steps if not s["same"])
    return {"status": "pass" if not bad else "fail", "differ": bad, "steps": steps}


def run(slug: str, theme: str, width: int, out_root: Path) -> dict:
    spec = yaml.safe_load((P.SPECS / f"{slug}.yaml").read_text())
    tag = f"{theme}-{width}" + (f"@{P.SCALE:g}x" if P.SCALE != 1 else "")
    out = out_root / slug / f"states-{tag}"
    out.mkdir(parents=True, exist_ok=True)
    mine = ours_rest(slug, spec, theme, width, out)
    holder = {}

    def pairs_for(ref):
        pairs = D.match_parts(ref["parts"], mine["parts"], as_box(ref["box"]), as_box(mine["box"]))
        pairs = [(r, o) for r, o in pairs if interactive(r) or interactive(o)][:MAX_PARTS]
        holder["pairs"] = pairs
        return pairs

    ref = asyncio.run(reference(slug, spec, theme, width, pairs_for))
    pairs = holder.get("pairs", [])
    us = ours(slug, spec, theme, width, out, pairs)
    rows = []
    for k, (r, o) in enumerate(pairs):
        # Each side's rest look is taken right before its own hover, in the same session.
        rr, orr = ref["crops"][(k, "rest")], us["crops"][(k, "rest")]
        row = {"name": r["name"][:60], "role": r.get("role"), "cursor": ref["cursor"].get(k), "states": {}}
        strip = [rr, orr]
        for s in ("hover", "pressed"):
            a, b = ref["crops"].get((k, s)), us["crops"].get((k, s))
            if a is not None and b is not None:
                row["states"][s] = judge_state(rr, a, orr, b)
                strip += [a, b]
        row["image"] = save_strip(strip, out / f"part-{k:02d}.png")
        row["status"] = D.worst(*(v["status"] for v in row["states"].values())) if row["states"] else "polish"
        rows.append(row)
    tabs = tab_order(ref["tabs"], us["tabs"])
    res = {"slug": slug, "theme": theme, "width": width, "scale": P.SCALE, "parts": rows, "tabs": tabs,
           "status": D.worst(tabs["status"], *(r["status"] for r in rows)) if rows else tabs["status"]}
    (out / "states.json").write_text(json.dumps(res, indent=1, default=str))
    return res


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("slugs", nargs="+")
    ap.add_argument("--themes", nargs="+", default=["light", "dark"])
    ap.add_argument("--widths", nargs="+", type=int, default=P.WIDTHS)
    ap.add_argument("--scale", type=float, default=P.SCALE)
    ap.add_argument("--out", default=str(P.HERE.parent / "out-parity"))
    a = ap.parse_args()
    P.set_scale(a.scale)
    Q.ensure_display()
    Q.ensure_a11y()
    os.environ["DISPLAY"] = Q.DISPLAY
    for slug in a.slugs:
        for theme in a.themes:
            for width in a.widths:
                Q.log(f"== {slug} {theme}-{width}: state matrix")
                res = run(slug, theme, width, Path(a.out))
                for r in res["parts"]:
                    bits = ", ".join(f"{s} {v['status']}" + (f" ({v['note']})" if v.get("note") else "")
                                     for s, v in r["states"].items())
                    Q.log(f"   {r['status']:6} {r['name'][:36]:36} cursor={r['cursor']}  {bits}")
                t = res["tabs"]
                Q.log(f"   tab order: {t['status']}, {t['differ']} of {len(t['steps'])} stops differ")


if __name__ == "__main__":
    main()
