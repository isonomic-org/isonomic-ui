#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Parity QA: play one interaction script against the reference web component
and against our GPUI component, capture the same evidence on both sides, and
write a side-by-side comparison.

  python3.12 parity.py run <slug>... [--out DIR] [--themes light dark] [--widths 960]

Per step and per side it records:
  * a screenshot of the component once it is at rest, cropped to its box
  * when motion started and stopped after the action (from frame differences
    in a recording: the browser's screencast for the reference, a screen recording for ours)
  * the reference's declared animations and transitions (property, duration,
    delay, easing) from document.getAnimations()
  * the visible text, which element has focus, and the accessible names and roles

The reference is served by a harness kept outside the repository; point PARITY_REF_URL
at it (default http://127.0.0.1:5173). PARITY_BROWSER may name a browser binary.
Specs live in qa/parity/specs/<slug>.yaml.
"""
from __future__ import annotations

import argparse
import asyncio
import json
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

import yaml
from PIL import Image, ImageChops

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "runner/driver"))
import qa_driver as Q  # noqa: E402
import diff as D  # noqa: E402

REF_URL = os.environ.get("PARITY_REF_URL", "http://127.0.0.1:5173")
SPECS = HERE / "specs"
REC_H = 900  # recorded height; stories sit at the top of the window
SETTLE_MS = 1600  # how long to watch for motion after each action
# Device pixels per CSS / logical pixel on both sides (--scale). Screenshots and
# part boxes are in device pixels; sizes in the report are in logical pixels.
SCALE = float(os.environ.get("PARITY_SCALE", "1"))
# The widths every component is checked at, unless --widths says otherwise.
WIDTHS = [360, 768, 1024, 1440, 1920]


def scale_parts(parts: list[dict]) -> list[dict]:
    """Reference DOM boxes (CSS pixels) to device pixels."""
    if SCALE != 1.0:
        for p in parts:
            for k in ("x", "y", "w", "h"):
                p[k] = round(p[k] * SCALE)
    return parts

KEYMAP = {"Down": "ArrowDown", "Up": "ArrowUp", "Left": "ArrowLeft", "Right": "ArrowRight",
          "Return": "Enter", "space": "Space", "Escape": "Escape", "Tab": "Tab", "Home": "Home",
          "End": "End", "shift+Tab": "Shift+Tab", "BackSpace": "Backspace"}

# Runs in the reference page: logs every animation and transition as it starts,
# against step markers on the same clock.
ANIM_HOOK = r"""
(() => {
  const seen = new WeakSet();
  window.__anims = []; window.__marks = [];
  window.__inputs = [];
  window.__mark = (n) => window.__marks.push({ step: n, t: performance.now(), wall: performance.timeOrigin + performance.now() });
  for (const ev of ["pointerdown", "pointerover", "keydown"])
    addEventListener(ev, () => window.__inputs.push({ ev, t: performance.now(), wall: performance.timeOrigin + performance.now() }), true);
  const describe = (el) => {
    if (!el || !el.tagName) return "";
    const cls = (el.className && el.className.baseVal !== undefined) ? el.className.baseVal : (el.className || "");
    const txt = (el.innerText || "").trim().split("\n")[0].slice(0, 40);
    return el.tagName.toLowerCase() + (cls ? "." + String(cls).trim().split(/\s+/).join(".") : "") + (txt ? ` “${txt}”` : "");
  };
  const tick = () => {
    for (const a of document.getAnimations()) {
      if (seen.has(a)) continue; seen.add(a);
      const t = a.effect && a.effect.getComputedTiming ? a.effect.getComputedTiming() : {};
      const kf = a.effect && a.effect.getKeyframes ? a.effect.getKeyframes() : [];
      const props = [...new Set(kf.flatMap(k => Object.keys(k).filter(p => !["offset","computedOffset","easing","composite"].includes(p))))];
      window.__anims.push({
        t: performance.now(), kind: a.constructor.name,
        name: a.transitionProperty || a.animationName || props.join(","),
        props, target: describe(a.effect && a.effect.target),
        duration: typeof t.duration === "number" ? Math.round(t.duration) : String(t.duration),
        delay: Math.round(t.delay || 0), iterations: t.iterations, easing: (a.effect.getTiming().easing) || "",
        keyframes: kf.slice(0, 3).map(k => { const o = {}; for (const p of props) if (k[p] !== undefined) o[p] = String(k[p]).slice(0, 60); return o; }),
      });
    }
    requestAnimationFrame(tick);
  };
  requestAnimationFrame(tick);
})();
"""

# Visible text with its box, and the focused element, in the reference page.
SNAPSHOT_JS = r"""
(sel) => {
  const stage = document.querySelector(sel) || document.querySelector('#stage > *');
  const r = stage.getBoundingClientRect();
  const texts = [];
  const walker = document.createTreeWalker(stage, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const n = walker.currentNode; const s = n.textContent.trim();
    if (!s) continue;
    const el = n.parentElement; const cs = getComputedStyle(el);
    if (cs.visibility === 'hidden' || cs.display === 'none' || +cs.opacity === 0) continue;
    const range = document.createRange(); range.selectNodeContents(n); const b = range.getBoundingClientRect();
    if (b.width === 0 || b.height === 0) continue;
    let clipped = false;
    for (let a = el; a && a !== document.body; a = a.parentElement) {
      const as = getComputedStyle(a);
      if (+as.opacity === 0) { clipped = true; break; }
      if (as.overflow !== 'visible' || as.overflowY !== 'visible') {
        const ar = a.getBoundingClientRect();
        if (b.bottom <= ar.top + 1 || b.top >= ar.bottom - 1 || b.right <= ar.left + 1 || b.left >= ar.right - 1) { clipped = true; break; }
      }
    }
    if (clipped) continue;
    texts.push({ text: s, x: Math.round(b.x - r.x), y: Math.round(b.y - r.y), w: Math.round(b.width), h: Math.round(b.height),
      size: cs.fontSize, weight: cs.fontWeight, color: cs.color });
  }
  const f = document.activeElement;
  const focus = f && f !== document.body ? { tag: f.tagName.toLowerCase(), role: f.getAttribute('role') || '',
    name: (f.getAttribute('aria-label') || f.innerText || '').trim().split('\n')[0].slice(0, 60) } : null;
  return { box: { x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height) }, texts, focus };
}
"""


# Every named or interactive element of the component, with its box in page
# coordinates, so each part can be matched to the same part on our side.
PARTS_JS = r"""
(sel) => {
  const stage = document.querySelector(sel) || document.querySelector('#stage > *');
  const want = 'button, a[href], input, select, textarea, summary, [role], [aria-label], [tabindex], img, svg[aria-label], label';
  const out = [];
  for (const el of [stage, ...stage.querySelectorAll(want)]) {
    const root = el === stage;
    const r = el.getBoundingClientRect();
    if (r.width < 2 || r.height < 2) continue;
    const cs = getComputedStyle(el);
    if (cs.visibility === 'hidden' || cs.display === 'none' || +cs.opacity === 0) continue;
    const labelled = el.getAttribute('aria-labelledby');
    const name = (el.getAttribute('aria-label') || (labelled && document.getElementById(labelled)?.innerText) ||
      el.getAttribute('alt') || el.getAttribute('title') || (el.labels && el.labels[0]?.innerText) ||
      el.innerText || el.value || '').trim().replace(/\s+/g, ' ').slice(0, 80);
    out.push({ root, role: el.getAttribute('role') || el.tagName.toLowerCase(), name,
      x: Math.round(r.x), y: Math.round(r.y), w: Math.round(r.width), h: Math.round(r.height),
      radius: cs.borderTopLeftRadius, border: cs.borderTopWidth, bg: cs.backgroundColor, color: cs.color,
      font: `${cs.fontWeight} ${cs.fontSize}/${cs.lineHeight} ${cs.fontFamily.split(',')[0]}`,
      padding: [cs.paddingTop, cs.paddingRight, cs.paddingBottom, cs.paddingLeft].join(' ') });
  }
  return out;
}
"""


# ---------------------------------------------------------------- motion from frames

def motion_spans(frames: list[tuple[float, Image.Image]], box, threshold=6):
    """[(t, changed_fraction)] between consecutive frames inside box."""
    out = []
    prev = None
    for t, img in frames:
        g = img.crop(box) if box else img
        if g.mode != "L":
            g = g.convert("L")
        if prev is not None:
            d = ImageChops.difference(g, prev).point(lambda v: 255 if v > threshold else 0)
            if d.getbbox():
                hist = d.histogram()
                frac = hist[255] / (g.width * g.height)
            else:
                frac = 0.0
            out.append((t, frac))
        prev = g
    return out


def motion_after(spans, t_action, window_ms=SETTLE_MS, min_frac=0.0002):
    """First and last moment of motion within the window after an action, in ms."""
    hits = [t for t, f in spans if t_action <= t <= t_action + window_ms / 1000 and f >= min_frac]
    if not hits:
        return None
    return {"start_ms": round((hits[0] - t_action) * 1000), "end_ms": round((hits[-1] - t_action) * 1000),
            "frames": len(hits)}


# ---------------------------------------------------------------- reference side

async def run_reference(slug: str, spec: dict, theme: str, width: int, out: Path) -> dict:
    from playwright.async_api import async_playwright
    out.mkdir(parents=True, exist_ok=True)
    res = {"side": "reference", "theme": theme, "width": width, "steps": []}
    async with async_playwright() as p:
        b = await p.chromium.launch(executable_path=os.environ.get("PARITY_BROWSER") or None, args=["--no-sandbox", "--font-render-hinting=none"])
        ctx = await b.new_context(viewport={"width": width, "height": REC_H}, device_scale_factor=SCALE,
                                  color_scheme="dark" if theme == "dark" else "light")
        pg = await ctx.new_page()
        await pg.add_init_script(ANIM_HOOK)
        await open_reference(pg, spec, slug, theme)
        await pg.evaluate("document.fonts.ready")
        await pg.wait_for_timeout(int(spec.get("load_wait_ms", 600)))
        # Park the pointer away from the component, as the gallery does.
        await pg.mouse.move(width - 4, REC_H - 4)

        cdp = await ctx.new_cdp_session(pg)
        frames: list[tuple[float, bytes]] = []
        clock = {"wall0": None, "mono0": None}

        def on_frame(ev):
            frames.append((ev["metadata"]["timestamp"], ev["data"]))
            asyncio.ensure_future(cdp.send("Page.screencastFrameAck", {"sessionId": ev["sessionId"]}))
        cdp.on("Page.screencastFrame", on_frame)
        await cdp.send("Page.startScreencast", {"format": "png", "everyNthFrame": 1, "maxWidth": int(width * SCALE), "maxHeight": int(REC_H * SCALE)})

        async def snapshot(name):
            snap = await pg.evaluate(SNAPSHOT_JS, spec.get("ref_root", "#stage > *"))
            snap["layout_box"] = snap.pop("box")
            # Crop by ink, exactly as on our side, so the two crops measure the same thing.
            from io import BytesIO
            full = Image.open(BytesIO(await pg.screenshot())).convert("RGB")
            bb = Q.content_box(full)
            path = out / f"{name}.png"
            if bb:
                pad = 8
                x0, y0, x1, y1 = bb
                full.crop((max(x0 - pad, 0), max(y0 - pad, 0), min(x1 + pad, full.width), min(y1 + pad, full.height))).save(path)
                snap["box"] = {"x": x0, "y": y0, "w": x1 - x0, "h": y1 - y0}
            else:
                full.save(path)
                snap["box"] = None
            try:
                aria = await pg.locator("#stage").aria_snapshot()
            except Exception as e:  # noqa: BLE001
                aria = f"(no aria snapshot: {e})"
            snap["shot"] = str(path)
            snap["aria"] = aria
            snap["parts"] = scale_parts(await pg.evaluate(PARTS_JS, spec.get("ref_root", "#stage > *")))
            return snap

        res["initial"] = await snapshot("00-initial")
        for i, step in enumerate(spec["steps"], 1):
            rec = {"n": i, "name": step["name"], "ok": True, "note": ""}
            await pg.evaluate(f"window.__mark({i})")
            t_action = time.time()
            try:
                await ref_act(pg, step)
            except Exception as e:  # noqa: BLE001
                rec["ok"], rec["note"] = False, f"could not act on the reference: {str(e).splitlines()[0][:200]}"
            await pg.wait_for_timeout(int(step.get("watch_ms", SETTLE_MS)))
            rec["t_action"] = t_action
            snap = await snapshot(f"{i:02d}")
            rec.update(snap)
            res["steps"].append(rec)

        await cdp.send("Page.stopScreencast")
        anims = await pg.evaluate("window.__anims")
        marks = await pg.evaluate("window.__marks")
        inputs = await pg.evaluate("window.__inputs")
        await b.close()

    # Attach declared animations to the step whose mark precedes them, and time
    # each step from the moment its input reached the page.
    for st in res["steps"]:
        m = next((m for m in marks if m["step"] == st["n"]), None)
        nxt = next((m for m in marks if m["step"] == st["n"] + 1), None)
        if m:
            step = spec["steps"][st["n"] - 1]
            want = {"click": "pointerdown", "hover": "pointerover", "key": "keydown", "tabstart": "keydown"}.get(step["do"])
            hit = next((e for e in inputs if want and e["ev"] == want and e["t"] >= m["t"]
                        and (nxt is None or e["t"] < nxt["t"])), None)
            st["t_action"] = (hit or m)["wall"] / 1000
            m = dict(m, t=(hit or m)["t"])
            st["animations"] = [dict(a, at_ms=round(a["t"] - m["t"])) for a in anims
                                if a["t"] >= m["t"] and (nxt is None or a["t"] < nxt["t"])]
    # Motion timing from the screencast (timestamps are wall-clock seconds).
    from io import BytesIO
    import base64
    decoded = ((t, Image.open(BytesIO(base64.b64decode(d))).convert("L")) for t, d in frames)
    spans = motion_spans(decoded, None)
    for st in res["steps"]:
        st["motion"] = motion_after(spans, st["t_action"], st_watch(spec, st))
    res["frame_count"] = len(frames)
    return res


def st_watch(spec, st):
    step = spec["steps"][st["n"] - 1]
    return int(step.get("watch_ms", SETTLE_MS))


async def ref_act(pg, step: dict):
    do = step["do"]
    tgt = step.get("ref") or step.get("target") or {}

    def loc():
        if "css" in tgt:
            return pg.locator(tgt["css"]).nth(tgt.get("index", 0))
        if "role" in tgt:
            return pg.get_by_role(tgt["role"], name=tgt.get("name"), exact=tgt.get("exact", False)).nth(tgt.get("index", 0))
        if "label" in tgt:
            return pg.get_by_label(tgt["label"]).nth(tgt.get("index", 0))
        if "text" in tgt:
            return pg.get_by_text(tgt["text"], exact=tgt.get("exact", False)).nth(tgt.get("index", 0))
        raise ValueError(f"no reference target in {step}")

    if do == "click":
        await loc().click(timeout=3000)
    elif do == "dblclick":
        await loc().dblclick(timeout=3000)
    elif do in ("press", "release"):
        box = await loc().bounding_box(timeout=3000)
        await pg.mouse.move(box["x"] + box["width"] / 2, box["y"] + box["height"] / 2)
        await (pg.mouse.down() if do == "press" else pg.mouse.up())
    elif do == "scroll":
        await loc().hover(timeout=3000)
        await pg.mouse.wheel(step.get("dx", 0), step.get("dy", 0))
    elif do == "hover":
        await loc().hover(timeout=3000)
    elif do == "key":
        keys = step["key"] if isinstance(step["key"], list) else [step["key"]]
        for k in keys:
            await pg.keyboard.press(KEYMAP.get(k, k))
    elif do == "type":
        await pg.keyboard.type(str(step["text"]), delay=20)
    elif do == "tabstart":
        await pg.evaluate("document.activeElement && document.activeElement.blur()")
        await pg.mouse.click(2, 2)  # body, outside the component
        await pg.keyboard.press("Tab")
    elif do == "wait":
        await pg.wait_for_timeout(int(float(step["seconds"]) * 1000))
    else:
        raise ValueError(f"unknown action {do}")


# ---------------------------------------------------------------- our side

class Recorder:
    """60 fps recording of the top of the gallery window."""

    def __init__(self, width: int, path: Path, app: "Q.App | None" = None):
        self.path = path
        self.size = (width, REC_H)
        if Q.MAC:
            # The screen through the system capture device, cropped to the window's
            # content. Needs the Screen Recording permission for the runner.
            win = {}
            if app is not None:
                r = subprocess.run([Q.PY, "-I", str(Q.PROBE), "window", str(app.proc.pid)],
                                   capture_output=True, text=True)
                win = json.loads(r.stdout or "null") or {}
            sc = getattr(app, "scale", 1.0) or 1.0
            x, y = int(win.get("x", 0) * sc), int(win.get("y", 0) * sc) + getattr(app, "title_bar", 0)
            w, h = int(width * sc) // 2 * 2, int(REC_H * sc) // 2 * 2
            self.size = (w, h)
            src = ["-f", "avfoundation", "-capture_cursor", "0", "-framerate", "60",
                   "-i", os.environ.get("PARITY_SCREEN", "Capture screen 0") + ":none",
                   "-vf", f"crop={w}:{h}:{x}:{y}"]
        elif Q.WIN:
            # The desktop through the system capture device, at the window's client area.
            win = {}
            if app is not None:
                r = subprocess.run([Q.PY, "-I", str(Q.PROBE), "window", str(app.proc.pid)],
                                   capture_output=True, text=True)
                win = json.loads(r.stdout or "null") or {}
            sc = win.get("scale") or getattr(app, "scale", 1.0) or 1.0
            w, h = int(width * sc) // 2 * 2, int(REC_H * sc) // 2 * 2
            self.size = (w, h)
            src = ["-f", "gdigrab", "-draw_mouse", "0", "-framerate", "60", "-offset_x", str(win.get("x", 0)),
                   "-offset_y", str(win.get("y", 0)), "-video_size", f"{w}x{h}", "-i", "desktop"]
        else:
            w, h = int(width * SCALE), int(REC_H * SCALE)
            self.size = (w, h)
            src = ["-f", "x11grab", "-framerate", "60", "-video_size", f"{w}x{h}", "-i", f"{Q.DISPLAY}+0,0"]
        self.proc = subprocess.Popen(
            ["ffmpeg", "-loglevel", "error", "-y", "-use_wallclock_as_timestamps", "1", *src,
             "-c:v", "libx264", "-preset", "ultrafast", "-crf", "16", "-pix_fmt", "yuv444p",
             "-copyts", "-fps_mode", "passthrough", str(path)],
            stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        time.sleep(0.6)
        self.t0 = 0.0  # frame timestamps are wall-clock seconds

    def stop(self):
        try:
            self.proc.stdin.write(b"q")
            self.proc.stdin.flush()
        except BrokenPipeError:
            pass
        self.proc.wait(15)

    def spans(self):
        """Motion per frame, streamed: [(wall-clock t, changed fraction)]. Half size, grayscale."""
        probe = subprocess.run(["ffprobe", "-v", "error", "-select_streams", "v:0", "-show_entries", "frame=pts_time",
                                "-of", "csv=p=0", str(self.path)], capture_output=True, text=True)
        times = [float(x.strip(",")) for x in probe.stdout.split() if x.strip(",").strip()]
        w0, h0 = self.size
        w, h = w0 // 2, h0 // 2
        proc = subprocess.Popen(["ffmpeg", "-loglevel", "error", "-i", str(self.path), "-vf", f"scale={w}:{h}",
                                 "-f", "rawvideo", "-pix_fmt", "gray", "-"], stdout=subprocess.PIPE)
        frames = ((times[i], Image.frombytes("L", (w, h), buf))
                  for i, buf in enumerate(iter(lambda: proc.stdout.read(w * h), b"")) if i < len(times) and len(buf) == w * h)
        out = motion_spans(frames, None)
        proc.wait()
        return out


GALLERY_KEYS = Q.GALLERY_KEYS
gallery_key = Q.gallery_key


def ours_act(app: "Q.App", step: dict) -> tuple[bool, str, float | None]:
    """Play one step through the gallery's own event dispatch (no OS input), so
    the same step runs the same way on every platform. Returns (ok, note, input time)."""
    do = step["do"]
    if do in ("click", "hover", "press", "release", "dblclick", "scroll"):
        tgt = dict(step.get("ours") or step.get("target") or {})
        if "text" in tgt:
            tgt = {"contains": tgt["text"]}
        n = Q.find_node(app, tgt)
        if n is None:
            return False, f"nothing on screen matches {tgt}", None
        x, y = Q.node_center(app, n)
        app.send(f"move {x} {y}")
        t = time.time()
        if do == "click":
            app.send(f"click {x} {y}")
        elif do == "dblclick":
            app.send(f"click {x} {y} 1")
            app.send(f"click {x} {y} 2")
        elif do == "press":
            app.send(f"down {x} {y}")
        elif do == "release":
            app.send(f"up {x} {y}")
        elif do == "scroll":
            app.send(f"scroll {x} {y} {step.get('dx', 0)} {step.get('dy', 0)}")
        return True, "", t
    if do == "key":
        keys = step["key"] if isinstance(step["key"], list) else [step["key"]]
        t = time.time()
        for k in keys:
            app.send(f"key {gallery_key(k)}")
        return True, "", t
    if do == "type":
        t = time.time()
        app.send(f"type {step['text']}")
        return True, "", t
    if do == "tabstart":
        app.send("blur")
        app.settle()
        t = time.time()
        app.send("tabstart")
        return True, "", t
    if do == "wait":
        time.sleep(float(step["seconds"]))
        return True, "", None
    return False, f"unknown action {do}", None


def ours_snapshot(app: "Q.App", name: str, out: Path) -> dict:
    img = app.grab()
    rec_h = int(REC_H * SCALE)
    box = Q.content_box(img.crop((0, 0, img.width, rec_h))) if img else None
    snap = {"box": None, "texts": [], "focus": None}
    if img and box:
        pad = 8
        x0, y0, x1, y1 = box
        crop = (max(x0 - pad, 0), max(y0 - pad, 0), min(x1 + pad, img.width), min(y1 + pad, rec_h))
        p = out / f"{name}.png"
        img.crop(crop).save(p)
        snap["shot"] = str(p)
        snap["box"] = {"x": x0, "y": y0, "w": x1 - x0, "h": y1 - y0}
        snap["ocr"] = Q.ocr(img.crop(crop)) if hasattr(Q, "ocr") else ""
    nodes = app.atspi()
    snap["a11y"] = [{"role": n.get("role"), "name": n.get("name"), "x": n.get("x"), "y": n.get("y"), "w": n.get("w"),
                     "h": n.get("h"), "focused": n.get("focused")} for n in nodes if n.get("name") or n.get("focused")]
    f = Q.focused(app)
    snap["focus"] = {"role": f.get("role"), "name": f.get("label")} if f else None
    return snap


CALIBRATIONS = 4


def calibration_probes(app: "Q.App", theme: str) -> list[float]:
    """Flip the theme a few times before the steps. A theme flip redraws the
    whole window on the next frame, so the delay to its first recorded frame
    is the harness's own input and capture delay."""
    other = "dark" if theme == "light" else "light"
    times = []
    time.sleep(0.3)
    for i in range(CALIBRATIONS):
        times.append(time.time())
        app.send(f"theme {other if i % 2 == 0 else theme}")
        time.sleep(0.35)
    if CALIBRATIONS % 2:
        app.send(f"theme {theme}")
    app.settle()
    return times


def input_lag(spans, probes: list[float], frame_s: float = 1 / 60) -> float:
    """The median delay from a probe to the first frame that changed a lot,
    less one frame (the reference's timings include one frame of rendering too)."""
    lags = []
    for t in probes:
        hit = next((ts for ts, f in spans if ts >= t and f > 0.2), None)
        if hit is not None and hit - t < 0.3:
            lags.append(hit - t)
    if not lags:
        return 0.0
    return max(0.0, statistics.median(lags) - frame_s)


def run_ours(slug: str, spec: dict, theme: str, width: int, out: Path) -> dict:
    out.mkdir(parents=True, exist_ok=True)
    res = {"side": "ours", "theme": theme, "width": width, "steps": []}
    app = Q.App(spec.get("story", slug), theme, width, out)
    app._t_input = None
    try:
        app.set_theme(theme)  # the start-up flag alone does not reach every story
        time.sleep(float(spec.get("load_wait_ms", 600)) / 1000)
        res["initial"] = ours_snapshot(app, "00-initial", out)
        rec = Recorder(width, out / "recording.mkv", app)
        probes = calibration_probes(app, theme)
        ctx = {"shots": {}, "prefix": ""}
        for i, step in enumerate(spec["steps"], 1):
            r = {"n": i, "name": step["name"]}
            t_action = time.time()
            try:
                ok, note, t_in = ours_act(app, step)
            except Exception as e:  # noqa: BLE001
                ok, note, t_in = False, f"error: {e}", None
            r["ok"], r["note"] = ok, note
            app._t_input = t_in
            r["t_action"] = app._t_input or t_action
            remain = int(step.get("watch_ms", SETTLE_MS)) / 1000 - (time.time() - t_action)
            if remain > 0:
                time.sleep(remain)
            r.update(ours_snapshot(app, f"{i:02d}", out))
            res["steps"].append(r)
        rec.stop()
        spans = rec.spans()
        frames = spans
        lag = input_lag(spans, probes)
        res["input_lag_ms"] = round(lag * 1000)
        for st in res["steps"]:
            # Time from our input to its first frame on screen, minus what the
            # harness itself adds (stdin, capture), so both sides start fair.
            st["t_action"] += lag
            st["motion"] = motion_after(spans, st["t_action"], st_watch(spec, st))
        res["frame_count"] = len(frames)
    finally:
        app.close()
    return res


# ---------------------------------------------------------------- comparison

def compare(slug: str, spec: dict, ref: dict, ours: dict) -> dict:
    steps = []
    for i, step in enumerate(spec["steps"]):
        r = ref["steps"][i]
        o = ours["steps"][i]
        rt = [t["text"] for t in r.get("texts", [])]
        ref_words = {w.strip(".,:;·()").lower() for t in rt for w in t.split() if len(w) > 1}
        our_words = {w.strip(".,:;·()").lower() for w in (o.get("ocr") or "").split() if len(w) > 1}
        diff = None
        try:
            a = Image.open(r["shot"]).convert("RGB")
            b = Image.open(o["shot"]).convert("RGB")
            diff = side_by_side(a, b, Path(o["shot"]).with_name(f"{i + 1:02d}-vs.png"))
        except Exception:  # noqa: BLE001
            pass
        rm, om = r.get("motion"), o.get("motion")
        checks = None
        if step["do"] in TARGETED and not (step.get("ref") or step.get("target")):
            # A draft from our side alone has no reference target yet: the step
            # is shown, but not judged, until the spec is redrafted.
            r = dict(r, note="no reference target in this draft")
        elif r.get("shot") and o.get("shot"):
            try:
                checks = D.judge_step(r["shot"], o["shot"], r.get("box"), o.get("box"), SCALE, rm, om,
                                      ref_texts=r.get("texts"))
                checks["parts"] = D.parts(r.get("parts") or [], r.get("box"), r["shot"],
                                          o.get("a11y") or [], o.get("box"), o["shot"], SCALE)
                checks["status"] = D.worst(checks["status"], checks["parts"]["status"])
                heat = checks["pixels"].pop("heatmap", None)
                if heat is not None:
                    hp = Path(o["shot"]).with_name(f"{i + 1:02d}-heat.png")
                    heat.save(hp)
                    checks["pixels"]["heatmap"] = str(hp)
            except Exception as e:  # noqa: BLE001
                checks = {"status": "fail", "error": str(e)[:200]}
        if checks is not None:
            if not (r.get("ok") and o.get("ok")):
                checks["status"] = "fail"
            rf, of = r.get("focus"), o.get("focus")
            if step["do"] in ("key", "tabstart"):
                rw = set(((rf or {}).get("name") or "").lower().replace(",", " ").split())
                ow = set(((of or {}).get("name") or "").lower().replace(",", " ").split())
                same = bool(rw and ow and (rw <= ow or ow <= rw)) or (not rf and not of)
                checks["focus"] = {"status": "pass" if same else "fail", "ref": rf, "ours": of}
                checks["status"] = D.worst(checks["status"], checks["focus"]["status"])
        steps.append({
            "checks": checks,
            "n": i + 1, "name": step["name"], "do": step["do"],
            "ref_ok": r.get("ok"), "ours_ok": o.get("ok"), "ref_note": r.get("note"), "ours_note": o.get("note"),
            "ref_box": r.get("box"), "ours_box": o.get("box"),
            "ref_motion": rm, "ours_motion": om,
            "ref_anims": [{k: a[k] for k in ("kind", "name", "target", "duration", "delay", "easing", "at_ms")}
                          for a in r.get("animations", []) if a.get("iterations") != float("inf") and a.get("duration") != "auto"][:40],
            "ref_focus": r.get("focus"), "ours_focus": o.get("focus"),
            "missing_words": sorted(ref_words - our_words)[:40],
            "extra_words": sorted(our_words - ref_words)[:40],
            "vs": diff,
        })
    rest = None
    ri, oi = ref.get("initial") or {}, ours.get("initial") or {}
    if ri.get("shot") and oi.get("shot"):
        # The look at rest, before any step: the one comparison every spec has.
        try:
            rest = D.judge_step(ri["shot"], oi["shot"], ri.get("box"), oi.get("box"), SCALE, None, None,
                                ref_texts=ri.get("texts"))
            heat = rest["pixels"].pop("heatmap", None)
            if heat is not None:
                hp = Path(oi["shot"]).with_name("00-heat.png")
                heat.save(hp)
                rest["pixels"]["heatmap"] = str(hp)
        except Exception as e:  # noqa: BLE001
            rest = {"status": "fail", "error": str(e)[:200]}
    return {"slug": slug, "theme": ref["theme"], "width": ref["width"], "scale": SCALE, "steps": steps,
            "initial": {"checks": rest, "ref_box": ref["initial"]["box"], "ours_box": ours["initial"]["box"],
                        "ref_aria": ref["initial"].get("aria"), "ours_a11y": ours["initial"].get("a11y"),
                        "ref_texts": ref["initial"].get("texts")}}


# Steps that act on one part, so need a target on each side.
TARGETED = {"click", "dblclick", "press", "release", "scroll", "hover"}


def has_reference(spec: dict) -> bool:
    """Whether a spec names a reference. `reference: null` marks a component the
    reference has no counterpart for; its spec is played on our side alone."""
    return "reference" not in spec or bool(spec["reference"])


def ours_only(slug: str, spec: dict, ours: dict) -> dict:
    """compare.json for a spec with no reference: our steps, with nothing judged."""
    steps = [{"checks": None, "n": i + 1, "name": step["name"], "do": step["do"], "ref_ok": None,
              "ours_ok": o.get("ok"), "ref_note": "no reference", "ours_note": o.get("note"),
              "ours_box": o.get("box"), "ours_motion": o.get("motion"), "ours_focus": o.get("focus")}
             for i, (step, o) in enumerate(zip(spec["steps"], ours["steps"]))]
    return {"slug": slug, "theme": ours["theme"], "width": ours["width"], "scale": SCALE, "reference": None,
            "steps": steps, "initial": {"ours_box": ours["initial"]["box"], "ours_a11y": ours["initial"].get("a11y")}}


def side_by_side(a: Image.Image, b: Image.Image, dest: Path) -> str:
    """Reference | ours | difference of the two laid on the same origin."""
    w, h = max(a.width, b.width), max(a.height, b.height)
    bg = a.getpixel((a.width - 1, a.height - 1))
    A = Image.new("RGB", (w, h), bg); A.paste(a, (0, 0))
    B = Image.new("RGB", (w, h), bg); B.paste(b, (0, 0))
    d = ImageChops.difference(A, B).convert("L").point(lambda v: min(255, v * 3))
    heat = Image.merge("RGB", (d, Image.new("L", (w, h), 0), Image.new("L", (w, h), 0)))
    sheet = Image.new("RGB", (w * 3 + 32, h), (128, 128, 128))
    sheet.paste(A, (0, 0)); sheet.paste(B, (w + 16, 0)); sheet.paste(heat, (2 * w + 32, 0))
    sheet.save(dest)
    return str(dest)


# ---------------------------------------------------------------- width sweep


def signature(box) -> object:
    """What counts as one layout: the component's height, to 4 px. Wrapping,
    collapsing and stacking all change it; plain stretching does not."""
    return None if not box else round(box[3] - box[1]) // 4


async def sweep_reference(slug: str, spec: dict, widths: list[int]) -> list[tuple[int, object]]:
    from io import BytesIO
    from playwright.async_api import async_playwright
    out = []
    async with async_playwright() as p:
        b = await p.chromium.launch(executable_path=os.environ.get("PARITY_BROWSER") or None,
                                    args=["--no-sandbox", "--font-render-hinting=none"])
        pg = await b.new_page(viewport={"width": widths[0], "height": REC_H}, device_scale_factor=SCALE)
        await open_reference(pg, spec, slug, "light")
        await pg.evaluate("document.fonts.ready")
        for w in widths:
            await pg.set_viewport_size({"width": w, "height": REC_H})
            await pg.wait_for_timeout(120)
            img = Image.open(BytesIO(await pg.screenshot())).convert("RGB")
            out.append((w, signature(Q.content_box(img))))
        await b.close()
    return out


def sweep_ours(slug: str, spec: dict, widths: list[int]) -> list[tuple[int, object]]:
    out = []
    app = Q.App(spec.get("story", slug), "light", widths[0], Path(tempfile.mkdtemp()))
    try:
        time.sleep(float(spec.get("load_wait_ms", 600)) / 1000)
        for w in widths:
            app.send(f"size {w} {REC_H}")
            app.settle()
            img = app.grab()
            cw, ch = int(w * SCALE), int(REC_H * SCALE)
            out.append((w, signature(Q.content_box(img.crop((0, 0, min(cw, img.width), ch)))) if img else None))
    finally:
        app.close()
    return out


# ---------------------------------------------------------------- main

def ref_url(spec: dict, slug: str, theme: str) -> str:
    """The reference page for a spec: its name, and its variant if it has one."""
    from urllib.parse import urlencode
    q = {"c": spec.get("reference", slug), "theme": theme}
    if spec.get("variant"):
        q["v"] = spec["variant"]
    # A demo that plays a scripted sequence on its own (a refresh, a stream)
    # is held at its starting state, so only our steps change it.
    if spec.get("autoplay") is False:
        q["autoplay"] = "0"
    return f"{REF_URL}/?{urlencode(q)}"


async def open_reference(pg, spec: dict, slug: str, theme: str):
    """Load the reference and wait until it says it is ready. The page may
    forward to another page of the harness first, so the wait is retried."""
    await pg.goto(ref_url(spec, slug, theme))
    for _ in range(3):
        try:
            await pg.wait_for_function("window.__ready === true", timeout=20000)
            return
        except Exception as e:  # noqa: BLE001
            if "destroyed" not in str(e) and "navigation" not in str(e).lower():
                raise
            await pg.wait_for_load_state()


def set_scale(scale: float):
    """Render both sides at this scale. Ours: GPUI's X11 scale override on
    Linux; on macOS and Windows the display's own scale is used and must match."""
    global SCALE
    SCALE = float(scale)
    os.environ["PARITY_SCALE"] = str(SCALE)
    if not Q.NATIVE:
        os.environ["GPUI_X11_SCALE_FACTOR"] = str(SCALE)


def main():
    ap = argparse.ArgumentParser()
    sub = ap.add_subparsers(dest="cmd", required=True)
    r = sub.add_parser("run")
    r.add_argument("slugs", nargs="+")
    r.add_argument("--out", default=str(HERE.parent / "out-parity"))
    r.add_argument("--themes", nargs="+", default=["light", "dark"])
    r.add_argument("--widths", nargs="+", type=int, default=WIDTHS)
    r.add_argument("--scale", type=float, default=SCALE,
                   help="device pixels per logical pixel on both sides (default 1, or PARITY_SCALE)")
    sw = sub.add_parser("sweep", help="find layout breakpoints on both sides by stepping the width")
    sw.add_argument("slugs", nargs="+")
    sw.add_argument("--out", default=str(HERE.parent / "out-parity"))
    sw.add_argument("--from", dest="lo", type=int, default=320)
    sw.add_argument("--to", dest="hi", type=int, default=1600)
    sw.add_argument("--step", type=int, default=8)
    a = ap.parse_args()
    set_scale(getattr(a, "scale", SCALE))
    if a.cmd == "sweep":
        Q.ensure_display()
        Q.ensure_a11y()
        os.environ["DISPLAY"] = Q.DISPLAY
        for slug in a.slugs:
            spec = yaml.safe_load((SPECS / f"{slug}.yaml").read_text())
            widths = list(range(a.lo, a.hi + 1, a.step))
            Q.log(f"== {slug}: width sweep {a.lo}-{a.hi} by {a.step}")
            ours = sweep_ours(slug, spec, widths)
            if has_reference(spec):
                ref = asyncio.run(sweep_reference(slug, spec, widths))
                lay = D.layout(ref, ours)
            else:
                ref, lay = [], {"status": "info", "ref": None, "ours": D.breakpoints(ours)}
            res = {"slug": slug, "ref": ref, "ours": ours, "layout": lay}
            dest = Path(a.out) / slug
            dest.mkdir(parents=True, exist_ok=True)
            (dest / "sweep.json").write_text(json.dumps(res, indent=1, default=str))
            lay = res["layout"]
            Q.log(f"   {lay['status']}: reference breaks at {lay['ref']}, ours at {lay['ours']}")
        return
    Q.ensure_display()
    Q.ensure_a11y()
    os.environ["DISPLAY"] = Q.DISPLAY
    for slug in a.slugs:
        spec = yaml.safe_load((SPECS / f"{slug}.yaml").read_text())
        for theme in a.themes:
            for width in a.widths:
                tag = f"{theme}-{width}" + (f"@{SCALE:g}x" if SCALE != 1 else "")
                base = Path(a.out) / slug / tag
                if base.exists():
                    shutil.rmtree(base)
                if not has_reference(spec):
                    # No reference to hold ours against: record our side alone, so
                    # its shots, motion and focus still go into the report.
                    Q.log(f"== {slug} {tag}: ours only (no reference)")
                    ours = run_ours(slug, spec, theme, width, base / "ours")
                    cmp = ours_only(slug, spec, ours)
                    (base / "ours.json").write_text(json.dumps(ours, indent=1, default=str))
                    (base / "compare.json").write_text(json.dumps(cmp, indent=1, default=str))
                    continue
                Q.log(f"== {slug} {tag}: reference")
                ref = asyncio.run(run_reference(slug, spec, theme, width, base / "ref"))
                Q.log(f"== {slug} {tag}: ours")
                ours = run_ours(slug, spec, theme, width, base / "ours")
                cmp = compare(slug, spec, ref, ours)
                (base / "ref.json").write_text(json.dumps(ref, indent=1, default=str))
                (base / "ours.json").write_text(json.dumps(ours, indent=1, default=str))
                (base / "compare.json").write_text(json.dumps(cmp, indent=1, default=str))
                for s in cmp["steps"]:
                    Q.log(f"   {s['n']:>2} {s['name'][:40]:40} ref:{'ok' if s['ref_ok'] else 'FAIL'} ours:{'ok' if s['ours_ok'] else 'FAIL'}"
                          f" motion ref={fmt(s['ref_motion'])} ours={fmt(s['ours_motion'])}")


def fmt(m):
    return "-" if not m else f"{m['start_ms']}–{m['end_ms']}ms"


if __name__ == "__main__":
    main()
