#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Parity video: the reference and our component side by side on a real
screen, driven step by step, recorded with on-screen captions.

  python3 parity/video.py <slug>... --out DIR [--themes light dark]

For every slug, with its spec in specs/<slug>.yaml:

  1. both sides at rest;
  2. every interactive part, paired by role and name as states.py pairs them,
     hovered, pressed and released away from it (so nothing is clicked);
  3. both sides reloaded, then every step of the spec played on both at once:
     clicks, hovers, keys, typing and the waits that let motion run;
  4. the keyboard path: Tab from the first stop, Shift+Tab back, with the
     focused element of each side named in the caption;
  5. the same at rest and on the keyboard path in every further theme.

Screen layout: a caption bar across the top, the reference in a browser
window on the left half, our gallery window on the right half. Input reaches
both through their own event dispatch (the browser's protocol and the
gallery's stdin), so the real pointer and keyboard are never used.

The whole screen is recorded (the system capture device on macOS, the X
server's own on Linux). Writes <out>/agentic-parity.mp4 (captions also as a soft
subtitle track), <out>/captions.srt, <out>/steps.json and <out>/summary.md.
Run on a dedicated CI machine only: it puts windows on the real screen.
"""
from __future__ import annotations

import argparse
import asyncio
import json
import os
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
SPECS = HERE / "specs"
CAPTION_H = 96  # caption bar height, logical pixels
MENU_BAR = int(os.environ.get("PARITY_VIDEO_TOP", "28" if sys.platform == "darwin" else "0"))
READ_S = 0.9  # how long a caption shows before its action, so it can be read
HOVER_S = 0.8
PRESS_S = 0.5
KEY_S = 0.7
REST_S = 2.0
MAX_PARTS = 10
TAB_STOPS = 10

ARIA_ROLE = {"push button": "button", "toggle button": "button", "check box": "checkbox",
             "radio button": "radio", "menu item": "menuitem", "page tab": "tab", "entry": "textbox",
             "text": "textbox", "combo box": "combobox", "list item": "listitem", "spin button": "spinbutton"}

CAPTION_HTML = """<!doctype html><html><head><meta charset="utf-8"><style>
html,body{margin:0;height:100%;background:#111;color:#f4f4f4;font:16px -apple-system,system-ui,sans-serif}
#bar{display:flex;flex-direction:column;justify-content:center;height:100%;padding:0 24px;box-sizing:border-box}
#top{font-size:15px;color:#9aa;letter-spacing:.02em}
#main{font-size:26px;font-weight:600;margin-top:4px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
#sides{display:flex;justify-content:space-between;font-size:14px;color:#9aa;margin-top:4px}
</style></head><body><div id="bar"><div id="top"></div><div id="main"></div>
<div id="sides"><span>&larr; reference</span><span id="note"></span><span>ours &rarr;</span></div></div>
<script>window.__cap=(t,m,n)=>{top_.textContent=t;main_.textContent=m;note_.textContent=n||''};
const top_=document.getElementById('top'),main_=document.getElementById('main'),note_=document.getElementById('note');</script>
</body></html>"""


# ---------------------------------------------------------------- pure helpers

def layout(screen_w: int, screen_h: int, top: int = MENU_BAR, caption_h: int = CAPTION_H) -> dict:
    """Where each window goes, in logical pixels: the caption bar across the
    top, then the reference on the left half and ours on the right half."""
    half = screen_w // 2
    body_y = top + caption_h
    body_h = max(screen_h - body_y, 200)
    return {"caption": {"x": 0, "y": top, "w": screen_w, "h": caption_h},
            "ref": {"x": 0, "y": body_y, "w": half, "h": body_h},
            "ours": {"x": half, "y": body_y, "w": screen_w - half, "h": body_h}}


def srt_time(t: float) -> str:
    ms = max(0, round(t * 1000))
    h, ms = divmod(ms, 3_600_000)
    m, ms = divmod(ms, 60_000)
    s, ms = divmod(ms, 1000)
    return f"{h:02d}:{m:02d}:{s:02d},{ms:03d}"


def srt(cues: list[dict], end: float) -> str:
    """Subtitles from caption changes: each cue lasts until the next one starts."""
    out = []
    for i, c in enumerate(cues):
        stop = cues[i + 1]["t"] if i + 1 < len(cues) else end
        if stop <= c["t"]:
            stop = c["t"] + 0.5
        text = c["main"] if not c.get("top") else f"{c['top']}\n{c['main']}"
        out.append(f"{i + 1}\n{srt_time(c['t'])} --> {srt_time(stop)}\n{text}\n")
    return "\n".join(out)


def describe(step: dict) -> str:
    """A step's action in words, for its caption."""
    do = step["do"]
    tgt = step.get("ours") or step.get("ref") or step.get("target") or {}
    what = tgt.get("name") or tgt.get("contains") or tgt.get("text") or tgt.get("label") or ""
    if do == "key":
        keys = step["key"] if isinstance(step["key"], list) else [step["key"]]
        return "key " + " ".join(keys)
    if do == "type":
        return f"type “{step['text']}”"
    if do == "wait":
        return f"wait {float(step['seconds']):g} s for the motion"
    if do == "tabstart":
        return "Tab from outside to the first stop"
    return f"{do} “{what}”" if what else do


def summary_md(results: list[dict]) -> str:
    lines = ["| Component | Phase | Step | Reference | Ours |", "| --- | --- | --- | --- | --- |"]
    for r in results:
        ref = "ok" if r.get("ref_ok") else f"no: {r.get('ref_note', '')[:60]}"
        ours = "ok" if r.get("ours_ok") else f"no: {r.get('ours_note', '')[:60]}"
        lines.append(f"| {r['slug']} | {r['phase']} | {r['name']} | {ref} | {ours} |")
    return "\n".join(lines) + "\n"


def screen_size() -> tuple[int, int]:
    """The main screen in logical pixels."""
    env = os.environ.get("PARITY_VIDEO_SCREEN")
    if env:
        w, h = env.lower().split("x")
        return int(w), int(h)
    if sys.platform == "darwin":
        try:
            from Quartz import CGDisplayBounds, CGMainDisplayID
            b = CGDisplayBounds(CGMainDisplayID())
            return int(b.size.width), int(b.size.height)
        except Exception:  # noqa: BLE001
            pass
    return 1920, 1080


# ---------------------------------------------------------------- recording

class ScreenRecording:
    """The whole screen at 30 frames a second."""

    def __init__(self, path: Path, size: tuple[int, int]):
        self.path = path
        if sys.platform == "darwin":
            src = ["-f", "avfoundation", "-capture_cursor", "0", "-framerate", "30",
                   "-i", os.environ.get("PARITY_SCREEN", "Capture screen 0") + ":none"]
        else:
            src = ["-f", "x11grab", "-framerate", "30", "-video_size", f"{size[0]}x{size[1]}",
                   "-i", os.environ.get("DISPLAY", ":99") + "+0,0"]
        self.proc = subprocess.Popen(
            ["ffmpeg", "-loglevel", "error", "-y", *src, "-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2",
             "-c:v", "libx264", "-preset", "veryfast", "-crf", "24", "-pix_fmt", "yuv420p",
             "-movflags", "+faststart", str(path)],
            stdin=subprocess.PIPE, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)
        # The capture device takes a moment to deliver its first frame.
        time.sleep(1.5)
        self.t0 = time.time()

    def stop(self) -> str:
        try:
            self.proc.stdin.write(b"q")
            self.proc.stdin.flush()
        except (BrokenPipeError, OSError):
            pass
        try:
            _, err = self.proc.communicate(timeout=60)
        except subprocess.TimeoutExpired:
            self.proc.kill()
            _, err = self.proc.communicate()
        return (err or b"").decode("utf-8", "replace")


def add_subtitles(video: Path, captions: Path) -> bool:
    """Put the captions in the file as a soft subtitle track as well."""
    tmp = video.with_suffix(".sub.mp4")
    r = subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-i", str(video), "-i", str(captions),
                        "-map", "0:v", "-map", "1:s", "-c:v", "copy", "-c:s", "mov_text",
                        "-metadata:s:s:0", "language=eng", "-movflags", "+faststart", str(tmp)],
                       capture_output=True)
    if r.returncode == 0 and tmp.exists():
        tmp.replace(video)
        return True
    tmp.unlink(missing_ok=True)
    return False


# ---------------------------------------------------------------- the run

class Session:
    def __init__(self, out: Path, lay: dict):
        self.out, self.lay = out, lay
        self.cues: list[dict] = []
        self.results: list[dict] = []
        self.t0 = time.time()
        self.cap = None

    async def caption(self, top: str, main: str, note: str = ""):
        self.cues.append({"t": time.time() - self.t0, "top": top, "main": main})
        if self.cap is not None:
            try:
                await self.cap.evaluate("([t, m, n]) => window.__cap(t, m, n)", [top, main, note])
            except Exception:  # noqa: BLE001
                pass

    def record(self, slug, phase, name, ref, ours):
        (ref_ok, ref_note), (ours_ok, ours_note) = ref, ours
        self.results.append({"slug": slug, "phase": phase, "name": name, "t": round(time.time() - self.t0, 2),
                             "ref_ok": ref_ok, "ref_note": ref_note, "ours_ok": ours_ok, "ours_note": ours_note})


async def place(ctx_page, box: dict):
    """Move a browser page's window to a box on the screen."""
    cdp = await ctx_page.context.new_cdp_session(ctx_page)
    win = await cdp.send("Browser.getWindowForTarget")
    await cdp.send("Browser.setWindowBounds", {"windowId": win["windowId"], "bounds": {"windowState": "normal"}})
    await cdp.send("Browser.setWindowBounds", {"windowId": win["windowId"], "bounds": {
        "left": box["x"], "top": box["y"], "width": box["w"], "height": box["h"]}})


async def ref_try(coro) -> tuple[bool, str]:
    try:
        await coro
        return True, ""
    except Exception as e:  # noqa: BLE001
        return False, str(e).splitlines()[0][:160] if str(e) else type(e).__name__


def ours_try(fn, *a) -> tuple[bool, str]:
    try:
        r = fn(*a)
        if isinstance(r, tuple):
            return bool(r[0]), r[1]
        return True, ""
    except Exception as e:  # noqa: BLE001
        return False, str(e)[:160]


async def both(ref_coro, ours_fn, *ours_args):
    """One action on both sides at the same moment."""
    return await asyncio.gather(ref_try(ref_coro), asyncio.to_thread(ours_try, ours_fn, *ours_args))


async def ref_focus_name(pg) -> str:
    try:
        f = await pg.evaluate(S.FOCUS_JS)
        return (f or {}).get("name") or (f or {}).get("role") or "nothing"
    except Exception:  # noqa: BLE001
        return "?"


def ours_focus_name(app) -> str:
    f = Q.focused(app)
    return ((f or {}).get("label") or (f or {}).get("role") or "nothing") if f else "nothing"


async def component(sess: Session, k: int, total: int, slug: str, spec: dict, themes: list[str], ref_pg, ok_ref: bool):
    lay = sess.lay
    title = slug if str(spec.get("story", "")).startswith("parity/") else Q.story_name(slug)
    head = f"{k}/{total}  {title}"
    width = lay["ours"]["w"]
    out = sess.out / slug
    out.mkdir(parents=True, exist_ok=True)
    theme = themes[0]
    await sess.caption(head, f"{title}: reference on the left, ours on the right", f"theme {theme}")

    async def load_ref(th):
        if not ok_ref:
            await ref_pg.set_content("<p style='font:20px system-ui;padding:24px'>Reference harness not available</p>")
            return
        await ref_pg.emulate_media(color_scheme="dark" if th == "dark" else "light")
        await P.open_reference(ref_pg, spec, slug, th)
        await ref_pg.evaluate("document.fonts.ready")
        await ref_pg.wait_for_timeout(int(spec.get("load_wait_ms", 600)))
        await ref_pg.mouse.move(lay["ref"]["w"] - 4, lay["ref"]["h"] - 4)

    def open_ours(th):
        app = Q.App(spec.get("story", slug), th, width, out, at=(lay["ours"]["x"], lay["ours"]["y"]))
        app.set_theme(th)
        return app

    ref_load, app = await asyncio.gather(ref_try(load_ref(theme)), asyncio.to_thread(open_ours, theme))
    park = (width - 4, Q.HEIGHT - 4)
    try:
        sess.record(slug, "load", f"open in {theme}", ref_load, (app.alive(), "" if app.alive() else "gallery exited"))
        await sess.caption(head, f"At rest, {theme} theme")
        await asyncio.sleep(REST_S)

        # -- 2. hover and press every interactive part
        ref_parts = []
        if ok_ref:
            try:
                ref_parts = await ref_pg.evaluate(P.PARTS_JS, spec.get("ref_root", "#stage > *"))
            except Exception:  # noqa: BLE001
                ref_parts = []
        our_parts = await asyncio.to_thread(app.atspi)
        sc = app.scale or 1.0
        pairs = D.match_parts(ref_parts, our_parts, None, None, sc)
        pairs = [(r, o) for r, o in pairs if S.interactive(r) or S.interactive(o)][:MAX_PARTS]
        if not pairs:
            # Nothing pairs (no reference, or different names): our parts alone.
            pairs = [(None, o) for o in our_parts if S.interactive(o) and o.get("name") and o.get("w", 0) > 0][:MAX_PARTS]
        for i, (r, o) in enumerate(pairs, 1):
            name = (o.get("name") or (r or {}).get("name") or "")[:60]
            ox, oy = round((o["x"] + o["w"] / 2) / sc), round((o["y"] + o["h"] / 2) / sc)
            rx, ry = (round(r["x"] + r["w"] / 2), round(r["y"] + r["h"] / 2)) if r else (None, None)
            await sess.caption(head, f"States {i}/{len(pairs)}: hover “{name}”", "hover")
            await asyncio.sleep(READ_S / 2)
            res = await both(ref_pg.mouse.move(rx, ry) if r else asyncio.sleep(0), app.send, f"move {ox} {oy}")
            await asyncio.sleep(HOVER_S)
            await sess.caption(head, f"States {i}/{len(pairs)}: press “{name}”", "pressed")

            async def ref_press():
                if r:
                    await ref_pg.mouse.down()

            await both(ref_press(), app.send, f"down {ox} {oy}")
            await asyncio.sleep(PRESS_S)

            async def ref_release():
                if r:
                    await ref_pg.mouse.move(lay["ref"]["w"] - 4, lay["ref"]["h"] - 4, steps=4)
                    await ref_pg.mouse.up()

            def ours_release():
                app.send(f"move {park[0]} {park[1]}")
                app.send(f"up {park[0]} {park[1]}")

            await both(ref_release(), ours_release)
            sess.record(slug, "states", f"hover and press {name}",
                        res[0] if r else (False, "no matching part in the reference"), res[1])
            await asyncio.sleep(0.3)

        # -- 3. the spec's steps, from a fresh start on both sides
        await sess.caption(head, "Reset both sides for the scripted steps")
        app.close()
        ref_load, app = await asyncio.gather(ref_try(load_ref(theme)), asyncio.to_thread(open_ours, theme))
        steps = spec["steps"]
        for i, step in enumerate(steps, 1):
            await sess.caption(head, f"Step {i}/{len(steps)}: {step['name']}", describe(step))
            await asyncio.sleep(READ_S)
            res = await both(P.ref_act(ref_pg, step) if ok_ref else asyncio.sleep(0), P.ours_act, app, step)
            await asyncio.sleep(int(step.get("watch_ms", P.SETTLE_MS)) / 1000)
            sess.record(slug, "steps", step["name"], res[0] if ok_ref else (False, "no reference"), res[1])

        # -- 4 and 5. the keyboard path in every theme
        for n, th in enumerate(themes):
            if n:
                await sess.caption(head, f"Switch to the {th} theme")
                app.close()
                ref_load, app = await asyncio.gather(ref_try(load_ref(th)), asyncio.to_thread(open_ours, th))
                sess.record(slug, "load", f"open in {th}", ref_load, (app.alive(), ""))
                await sess.caption(head, f"At rest, {th} theme")
                await asyncio.sleep(REST_S)
            await keyboard_path(sess, head, slug, th, ref_pg, app, ok_ref)
    finally:
        app.close()


async def keyboard_path(sess, head, slug, theme, ref_pg, app, ok_ref):
    keys = ["tabstart"] + ["Tab"] * (TAB_STOPS - 1) + ["shift+Tab", "shift+Tab"]
    for i, k in enumerate(keys, 1):
        step = {"do": "tabstart"} if k == "tabstart" else {"do": "key", "key": k}
        label = "Tab to the first stop" if k == "tabstart" else ("Shift+Tab back" if k.startswith("shift") else "Tab")
        await sess.caption(head, f"Keyboard {i}/{len(keys)} ({theme}): {label}", "keyboard")
        await asyncio.sleep(READ_S / 2)
        res = await both(P.ref_act(ref_pg, step) if ok_ref else asyncio.sleep(0), P.ours_act, app, step)
        await asyncio.sleep(0.25)
        rf = await ref_focus_name(ref_pg) if ok_ref else "-"
        of = await asyncio.to_thread(ours_focus_name, app)
        await sess.caption(head, f"Keyboard {i}/{len(keys)} ({theme}): {label}",
                           f"focus: {rf[:40]}  |  {of[:40]}")
        await asyncio.sleep(KEY_S)
        sess.record(slug, f"keyboard-{theme}", f"{label} -> ref: {rf[:50]} / ours: {of[:50]}",
                    res[0] if ok_ref else (False, "no reference"), res[1])


async def run(slugs: list[str], out: Path, themes: list[str], ref_ready: bool) -> int:
    from playwright.async_api import async_playwright
    sw, sh = screen_size()
    lay = layout(sw, sh)
    # Our window's content, less a title bar, fits the body of the screen.
    Q.HEIGHT = max(lay["ours"]["h"] - 32, 200)
    specs = {s: P.yaml.safe_load((SPECS / f"{s}.yaml").read_text()) for s in slugs}
    sess = Session(out, lay)
    async with async_playwright() as p:
        b = await p.chromium.launch(headless=False, executable_path=os.environ.get("PARITY_BROWSER") or None,
                                    args=["--font-render-hinting=none", "--hide-scrollbars", "--disable-infobars",
                                          f"--window-position={lay['ref']['x']},{lay['ref']['y']}",
                                          f"--window-size={lay['ref']['w']},{lay['ref']['h']}"])
        cap_ctx = await b.new_context(no_viewport=True)
        sess.cap = await cap_ctx.new_page()
        await sess.cap.set_content(CAPTION_HTML)
        await place(sess.cap, lay["caption"])
        ref_ctx = await b.new_context(no_viewport=True)
        ref_pg = await ref_ctx.new_page()
        await place(ref_pg, lay["ref"])
        await sess.caption("Agentic components", "Reference and ours, side by side", "starting")
        rec = ScreenRecording(out / "agentic-parity.mp4", (sw, sh))
        sess.t0 = rec.t0
        sess.cues.clear()
        await sess.caption("Agentic components", "Reference on the left, ours on the right",
                           f"{len(slugs)} components")
        await asyncio.sleep(2.5)
        try:
            for k, slug in enumerate(slugs, 1):
                try:
                    await component(sess, k, len(slugs), slug, specs[slug], themes, ref_pg, ref_ready)
                except Exception as e:  # noqa: BLE001
                    Q.log(f"   {slug}: {e}")
                    sess.record(slug, "error", str(e)[:120], (False, ""), (False, ""))
            await sess.caption("Agentic components", "Done")
            await asyncio.sleep(1.5)
        finally:
            end = time.time() - sess.t0
            err = rec.stop()
            if err.strip():
                Q.log(f"screen recorder: {err.strip()[-400:]}")
            await b.close()
    cap_path = out / "captions.srt"
    cap_path.write_text(srt(sess.cues, end))
    video = out / "agentic-parity.mp4"
    subs = video.exists() and add_subtitles(video, cap_path)
    (out / "steps.json").write_text(json.dumps({"slugs": slugs, "themes": themes, "layout": lay,
                                                "reference": ref_ready, "subtitle_track": bool(subs),
                                                "cues": sess.cues, "steps": sess.results}, indent=1))
    (out / "summary.md").write_text(summary_md(sess.results))
    ok = video.exists() and video.stat().st_size > 0
    Q.log(f"video: {video} ({video.stat().st_size if ok else 0} bytes), {len(sess.cues)} captions")
    return 0 if ok else 1


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("slugs", nargs="+")
    ap.add_argument("--out", default=str(HERE.parent / "out-video"))
    ap.add_argument("--themes", nargs="+", default=["light", "dark"])
    ap.add_argument("--no-reference", action="store_true", help="record ours only, with a note on the left")
    a = ap.parse_args()
    for s in a.slugs:
        if not (SPECS / f"{s}.yaml").exists():
            sys.exit(f"no parity spec for {s} in {SPECS}")
    out = Path(a.out)
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)
    Q.ensure_display()
    Q.ensure_a11y()
    sys.exit(asyncio.run(run(a.slugs, out, a.themes, not a.no_reference)))


def load_tools():
    """The parity runner, its judge and the state matrix, which need the
    imaging libraries; loaded only for a real run, so the helpers above can be
    tested anywhere."""
    global P, D, S, Q
    sys.path.insert(0, str(HERE))
    import parity as P  # noqa: E402
    import diff as D  # noqa: E402
    import states as S  # noqa: E402
    Q = P.Q


P = D = S = Q = None

if __name__ == "__main__":
    load_tools()
    main()
