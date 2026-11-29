#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Build the parity page from out-parity/<slug>/<theme>-<width>/compare.json.

  python3.12 report.py [--out DIR]   ->  DIR/report/index.html (one self-contained page)

Each step is judged on four things, and anything that differs is flagged:
  look    the at-rest crops differ by more than a few pixels in size, or visibly in content
  motion  the reference animates (100 ms or more) and ours finishes in under half that time,
          or ours animates where the reference does not
  focus   after a keyboard step, the focused element is not the same one
  action  a step could be played on one side but not the other
"""
from __future__ import annotations

import argparse
import base64
import html
import json
import os
from io import BytesIO
from pathlib import Path

from PIL import Image, ImageChops

HERE = Path(__file__).resolve().parent
MAXW = int(os.environ.get("PARITY_IMG_MAXW", "1100"))
Q = int(os.environ.get("PARITY_IMG_Q", "70"))
KEY_STEPS = {"key", "tabstart"}


def img64(path: str, maxw=MAXW) -> str:
    im = Image.open(path).convert("RGB")
    if im.width > maxw:
        im = im.resize((maxw, round(im.height * maxw / im.width)), Image.LANCZOS)
    buf = BytesIO()
    im.save(buf, "JPEG", quality=Q, optimize=True)
    return "data:image/jpeg;base64," + base64.b64encode(buf.getvalue()).decode()


def pixel_diff(ref_png: str, ours_png: str) -> float:
    a = Image.open(ref_png).convert("L")
    b = Image.open(ours_png).convert("L")
    w, h = max(a.width, b.width), max(a.height, b.height)
    bg = a.getpixel((a.width - 1, a.height - 1))
    A = Image.new("L", (w, h), bg); A.paste(a, (0, 0))
    B = Image.new("L", (w, h), bg); B.paste(b, (0, 0))
    d = ImageChops.difference(A, B).point(lambda v: 255 if v > 24 else 0)
    return d.histogram()[255] / (w * h)


def norm(s: str) -> str:
    return "".join(ch for ch in (s or "").lower() if ch.isalnum())


def judge(s: dict) -> list[tuple[str, str]]:
    out = []
    if s["ref_ok"] and not s["ours_ok"]:
        out.append(("action", f"Could not be played on ours: {s['ours_note']}"))
    if s["ours_ok"] and not s["ref_ok"]:
        out.append(("action", f"Could not be played on the reference: {s['ref_note']}"))
    rb, ob = s.get("ref_box"), s.get("ours_box")
    if rb and ob:
        dw, dh = ob["w"] - rb["w"], ob["h"] - rb["h"]
        if abs(dw) > 4 or abs(dh) > 4:
            out.append(("look", f"Size {ob['w']}×{ob['h']} against {rb['w']}×{rb['h']} ({dw:+d}, {dh:+d} px)"))
    if s.get("pixels") is not None and s["pixels"] > 0.04:
        out.append(("look", f"{s['pixels'] * 100:.0f}% of the pixels differ at rest"))
    rm, om = s.get("ref_motion"), s.get("ours_motion")
    rdur = (rm["end_ms"] - rm["start_ms"]) if rm else 0
    odur = (om["end_ms"] - om["start_ms"]) if om else 0
    declared = max([a["duration"] + a["delay"] for a in s.get("ref_anims", []) if isinstance(a["duration"], int)] or [0])
    if max(rdur, declared) >= 100 and odur < 0.5 * max(rdur, declared):
        what = sorted({a["name"] for a in s.get("ref_anims", []) if isinstance(a["duration"], int) and a["duration"] >= 100})
        out.append(("motion", f"The reference animates for about {max(rdur, declared)} ms ({', '.join(what) or 'frames change'}); "
                              f"ours {'changes in a single step' if odur < 34 else f'takes {odur} ms'}"))
    elif odur >= 150 and max(rdur, declared) < 50:
        out.append(("motion", f"Ours moves for {odur} ms; the reference does not move"))
    if s["do"] in KEY_STEPS:
        rf, of = s.get("ref_focus"), s.get("ours_focus")
        # Same element when every word of one name appears in the other ("Remove Overdue" / "Remove filter Overdue").
        rw = set((rf or {}).get("name", "").lower().replace(",", " ").split())
        ow = set((of or {}).get("name", "").lower().replace(",", " ").split())
        same = bool(rw and ow and (rw <= ow or ow <= rw))
        if bool(rf) != bool(of) or (rf and of and not same):
            out.append(("focus", f"Focus on the reference: {fmt_focus(rf)}; on ours: {fmt_focus(of)}"))
    return out


def fmt_focus(f):
    if not f:
        return "nothing"
    return f"“{(f.get('name') or '').strip()[:60]}”" + (f" ({f['role']})" if f.get("role") else "")


def fmt_motion(m):
    return "none" if not m else f"{m['start_ms']}–{m['end_ms']} ms after the input"


def anim_rows(anims):
    seen, rows = set(), []
    for a in anims:
        if not isinstance(a["duration"], int) or a["duration"] < 60:
            continue
        k = (a["name"], a["duration"], a["easing"], a["target"][:40])
        if k in seen:
            continue
        seen.add(k)
        rows.append(f"<tr><td>{html.escape(a['name'])}</td><td>{a['duration']} ms</td><td>{a['delay']} ms</td>"
                    f"<td><code>{html.escape(a['easing'])}</code></td><td>{html.escape(a['target'][:70])}</td></tr>")
    if not rows:
        return ""
    return ("<table class=anim><tr><th>Reference animates</th><th>Duration</th><th>Delay</th><th>Easing</th><th>Element</th></tr>"
            + "".join(rows) + "</table>")


def chip(lab) -> str:
    if not lab:
        return ""
    return f"<span class=origin>{lab.get('icon', '')}<span>{html.escape(lab['text'])}</span></span>"


def build(out_dir: Path, origins: dict | None = None) -> Path:
    labels = (origins or {}).get("labels", {})
    ref_lab, ours_lab = labels.get("extra"), labels.get("base")
    runs = sorted(out_dir.glob("*/*/compare.json"))
    comps: dict[str, list] = {}
    for p in runs:
        c = json.loads(p.read_text())
        for s in c["steps"]:
            base = p.parent
            rp, op = base / "ref" / f"{s['n']:02d}.png", base / "ours" / f"{s['n']:02d}.png"
            s["pixels"] = pixel_diff(str(rp), str(op)) if rp.exists() and op.exists() else None
            s["flags"] = judge(s)
            s["_vs"] = s.get("vs")
        c["_base"] = p.parent
        comps.setdefault(c["slug"], []).append(c)

    total_flags = {}
    parts = []
    for slug, runs_ in comps.items():
        counts = {}
        for c in runs_:
            for s in c["steps"]:
                for k, _ in s["flags"]:
                    counts[k] = counts.get(k, 0) + 1
        total_flags[slug] = counts
        sec = [f"<section id='{slug}'><h2>{html.escape(slug.replace('-', ' ').capitalize())} {chip(ref_lab)}</h2>"]
        for c in runs_:
            base = c["_base"]
            sc = f" at {c['scale']:g}x" if c.get('scale', 1) != 1 else ""
            sec.append(f"<h3>{c['theme'].capitalize()} theme, {c['width']} px wide{sc}</h3>")
            init_r, init_o = base / "ref" / "00-initial.png", base / "ours" / "00-initial.png"
            if init_r.exists() and init_o.exists():
                sec.append("<div class=pair><figure><figcaption>Reference, at start</figcaption>"
                           f"<img src='{img64(str(init_r), 560)}'></figure><figure><figcaption>Ours, at start</figcaption>"
                           f"<img src='{img64(str(init_o), 560)}'></figure></div>")
            for s in c["steps"]:
                flags = s["flags"]
                checks = s.get("checks") or {}
                verdict = checks.get("status") or ("fail" if flags else "pass")
                cls = {"pass": "step ok", "polish": "step polish"}.get(verdict, "step bad")
                sec.append(f"<div class='{cls}'><h4>{s['n']}. {html.escape(s['name'])} "
                           f"<span class=tag>{VERDICT.get(verdict, verdict)}</span></h4>")
                if checks:
                    sec.append(checks_table(checks))
                    sec.append(parts_table(checks.get("parts")))
                if flags:
                    sec.append("<ul class=flags>" + "".join(
                        f"<li><b>{k}</b> {html.escape(v)}</li>" for k, v in flags) + "</ul>")
                sec.append("<table class=facts>"
                           f"<tr><th></th><th>Reference {chip(ref_lab)}</th><th>Ours</th></tr>"
                           f"<tr><td>Motion</td><td>{fmt_motion(s.get('ref_motion'))}</td><td>{fmt_motion(s.get('ours_motion'))}</td></tr>"
                           f"<tr><td>Size at rest</td><td>{box(s.get('ref_box'))}</td><td>{box(s.get('ours_box'))}</td></tr>"
                           f"<tr><td>Focus</td><td>{html.escape(fmt_focus(s.get('ref_focus')))}</td><td>{html.escape(fmt_focus(s.get('ours_focus')))}</td></tr>"
                           "</table>")
                sec.append(anim_rows(s.get("ref_anims", [])))
                heat = (checks.get("pixels") or {}).get("heatmap")
                if heat and Path(heat).exists():
                    sec.append("<figure class=vs><figcaption>Pixel check on ours: red differs, amber is an antialiased "
                               f"edge, text is left out</figcaption><img src='{img64(heat, 560)}'></figure>")
                if s.get("_vs") and Path(s["_vs"]).exists():
                    sec.append(f"<figure class=vs><figcaption>Reference · ours · difference (red)</figcaption>"
                               f"<img src='{img64(s['_vs'])}'></figure>")
                sec.append("</div>")
        sec.append(states_html(out_dir / slug))
        sec.append("</section>")
        parts.append("".join(sec))

    summary = "".join(
        f"<tr><td><a href='#{slug}'>{html.escape(slug.replace('-', ' ').capitalize())}</a></td>"
        + "".join(f"<td>{cnt.get(k, 0)}</td>" for k in ("look", "motion", "focus", "action")) + "</tr>"
        for slug, cnt in total_flags.items())
    page = f"""<!DOCTYPE html><html><head><meta charset=utf-8><title>Isonomic UI parity against the reference</title>
<style>
body{{font:14px/1.5 "IBM Plex Sans",system-ui,sans-serif;margin:0;background:#fafafa;color:#171717}}
main{{max-width:1180px;margin:0 auto;padding:32px 24px 80px}}
h1{{font-size:24px;margin:0 0 4px}} h2{{font-size:20px;margin:48px 0 8px;border-top:1px solid #e5e5e5;padding-top:24px}}
h3{{font-size:15px;margin:24px 0 8px;color:#525252}} h4{{font-size:14px;margin:0 0 6px}}
p.lede{{color:#525252;max-width:760px}}
table{{border-collapse:collapse}} td,th{{text-align:left;padding:4px 10px;border-bottom:1px solid #eee;vertical-align:top}}
.summary td:not(:first-child),.summary th:not(:first-child){{text-align:right}}
.step{{background:#fff;border:1px solid #e5e5e5;border-radius:10px;padding:14px 16px;margin:12px 0}}
.step.bad{{border-color:#f3c3b5}} .tag{{font-size:12px;font-weight:500;border-radius:99px;padding:1px 8px;margin-left:6px}}
.bad .tag{{background:#fde7df;color:#a13207}} .ok .tag{{background:#e3f4e8;color:#1d6b35}}
.step.polish{{border-color:#f1dca6}} .polish .tag{{background:#fdf3d8;color:#7a5400}}
.checks{{margin:4px 0 8px;font-size:13px}} .checks td{{padding:3px 10px}} .v-pass{{color:#1d6b35}} .v-polish{{color:#7a5400}} .v-fail{{color:#a13207;font-weight:600}}
.parts{{margin:0 0 8px;font-size:12px;border-collapse:collapse}} .parts td,.parts th{{padding:2px 8px;border-bottom:1px solid #e0e0e0;text-align:left}}
.flags{{margin:4px 0 8px;padding-left:18px}} .flags b{{display:inline-block;min-width:56px;color:#a13207}}
.facts td:first-child{{color:#737373}} .anim{{margin-top:8px;font-size:12.5px}} code{{font:12px "IBM Plex Mono",monospace}}
figure{{margin:10px 0 0}} figcaption{{font-size:12px;color:#737373;margin-bottom:4px}} img{{max-width:100%;border:1px solid #eee;border-radius:6px}}
.pair{{display:flex;gap:16px}} .pair figure{{flex:1}}
.origin{{display:inline-flex;align-items:center;gap:4px;font:500 11px/1 "IBM Plex Sans",system-ui,sans-serif;color:#6b6b76;border:1px solid #e4e4e9;border-radius:99px;padding:3px 7px 3px 5px;vertical-align:3px;white-space:nowrap}}
.origin svg{{width:12px;height:12px}}
</style></head><body><main>
<h1>Isonomic UI parity against the reference</h1>
<p class=lede>Each component is played step by step on the reference{(' ' + chip(ref_lab)) if ref_lab else ''} and on ours with the same script. For every step
the page shows both at rest, the difference between them, how long each side moves after the input, and what the
reference declares for its animations. Steps that differ are marked. Times are measured from the moment the input
reaches each side; both sides are recorded at 60 frames a second, so anything under about 34 ms is a single frame.</p>
<table class=summary><tr><th>Component</th><th>Look</th><th>Motion</th><th>Focus</th><th>Action</th></tr>{summary}</table>
{''.join(parts)}
</main></body></html>"""
    dest = out_dir / "report" / "index.html"
    dest.parent.mkdir(parents=True, exist_ok=True)
    dest.write_text(page)
    return dest


VERDICT = {"pass": "matches", "polish": "close", "fail": "differs"}
CHECK_NAMES = {"geometry": "Size", "parts": "Parts", "pixels": "Pixels", "colour": "Colour", "text": "Text",
               "motion": "Motion", "focus": "Focus"}


def check_detail(name: str, c: dict) -> str:
    if name == "geometry":
        return c.get("note") or f"{c['ours'][0]} × {c['ours'][1]} against {c['ref'][0]} × {c['ref'][1]} ({c['dw']:+}, {c['dh']:+} px)"
    if name == "pixels":
        return c.get("note") or f"{c['frac'] * 100:.2f}% differ outside text, {c['aa_frac'] * 100:.2f}% antialiased edges, largest ΔE {c['max_de']}"
    if name == "colour":
        worst_ = max(c.get("pairs", []), key=lambda p: p["de"], default=None)
        return c.get("note") or (f"largest ΔE {c['max_de']} ({worst_['ref']} against {worst_['ours']})" if worst_ else "")
    if name == "text":
        bits = []
        if c.get("missing"):
            bits.append("missing " + ", ".join(c["missing"][:4]))
        if c.get("extra"):
            bits.append("extra " + ", ".join(c["extra"][:4]))
        if c.get("moved"):
            bits.append("in another order " + ", ".join(c["moved"][:4]))
        return "; ".join(bits) or f"{c.get('rows', 0)} rows, row height within {c.get('line_height_px', 0)} px"
    if name == "motion":
        if c.get("note"):
            return c["note"]
        e = f", easing gap {c['easing_gap']}" if "easing_gap" in c else ""
        return f"ours {c['ours_ms']} ms against {c['ref_ms']} ms, starts {c['start_gap_ms']:+} ms{e}"
    if name == "parts":
        bad = sum(1 for r in c.get("rows", []) if r["status"] == "fail")
        sx, sy = c.get("shift", [0, 0])
        bits = [f"{c.get('matched', 0)} matched, {bad} differ"]
        if sx or sy:
            bits.append(f"everything shifted {sx:+} x, {sy:+} y px")
        if c.get("unmatched"):
            bits.append("not found on ours: " + ", ".join(c["unmatched"][:5]))
        return "; ".join(bits)
    if name == "focus":
        return f"reference {fmt_focus(c.get('ref'))}, ours {fmt_focus(c.get('ours'))}"
    return ""


def checks_table(checks: dict) -> str:
    rows = []
    for k, label in CHECK_NAMES.items():
        c = checks.get(k)
        if not isinstance(c, dict):
            continue
        st = c.get("status", "")
        rows.append(f"<tr><td>{label}</td><td class=v-{st}>{VERDICT.get(st, st)}</td>"
                    f"<td>{html.escape(check_detail(k, c))}</td></tr>")
    return "<table class=checks>" + "".join(rows) + "</table>"


def parts_table(c: dict) -> str:
    """One row per matched part: sizes, its own move after the shared shift, colour gap."""
    rows = [r for r in (c or {}).get("rows", []) if r["status"] != "pass"]
    if not rows:
        return ""
    out = ["<table class=parts><tr><th>Part</th><th></th><th>Reference</th><th>Ours</th><th>Moved</th><th>ΔE</th></tr>"]
    for r in rows:
        mv = f"{r.get('dx', 0):+}, {r.get('dy', 0):+}" if "dx" in r else "—"
        out.append(f"<tr><td>{html.escape(r['name'])}</td><td class=v-{r['status']}>{VERDICT.get(r['status'], '')}</td>"
                   f"<td>{r['ref'][0]} × {r['ref'][1]}</td><td>{r['ours'][0]} × {r['ours'][1]}</td>"
                   f"<td>{mv}</td><td>{r.get('colour_de', '—')}</td></tr>")
    return "".join(out) + "</table>"


def states_html(slug_dir: Path) -> str:
    """The state matrix runs of one component (states.py), if any."""
    out = []
    for p in sorted(slug_dir.glob("states-*/states.json")):
        d = json.loads(p.read_text())
        out.append(f"<h3>States, {d['theme']} theme, {d['width']} px wide{' at %gx' % d['scale'] if d.get('scale', 1) != 1 else ''} "
                   f"<span class='tag v-{d['status']}'>{VERDICT.get(d['status'], d['status'])}</span></h3>")
        out.append("<table class=parts><tr><th>Part</th><th></th><th>Cursor</th><th>Hover</th><th>Pressed</th></tr>")
        for r in d["parts"]:
            cells = []
            for s in ("hover", "pressed"):
                v = r["states"].get(s)
                cells.append("<td>—</td>" if not v else
                             f"<td class=v-{v['status']}>{VERDICT.get(v['status'], '')}"
                             f"{' · ' + html.escape(v['note']) if v.get('note') else ''}"
                             f" <small>(ΔE {v.get('colour_de', '—')})</small></td>")
            out.append(f"<tr><td>{html.escape(r['name'])}</td><td class=v-{r['status']}>{VERDICT.get(r['status'], '')}</td>"
                       f"<td>{html.escape(str(r.get('cursor') or '—'))}</td>{''.join(cells)}</tr>")
        out.append("</table>")
        bad = [r for r in d["parts"] if r["status"] == "fail" and r.get("image") and Path(r["image"]).exists()]
        for r in bad[:8]:
            out.append(f"<figure class=vs><figcaption>{html.escape(r['name'])}: rest, hover, pressed. "
                       f"Reference on top, ours below</figcaption><img src='{img64(r['image'], 560)}'></figure>")
        t = d["tabs"]
        out.append("<table class=parts><tr><th>Tab</th><th>Reference focuses</th><th>Ours focuses</th><th>Focus ring</th></tr>")
        for st in t["steps"]:
            cls = "" if st["same"] else " class=v-fail"
            out.append(f"<tr{cls}><td>{st['n']}</td><td>{html.escape(st['ref'] or '—')}</td>"
                       f"<td>{html.escape(st['ours'] or '—')}</td>"
                       f"<td>{VERDICT.get(st.get('focus_ring'), '—')}</td></tr>")
        out.append("</table>")
    return "".join(out)


def box(b):
    return "—" if not b else f"{b['w']} × {b['h']} px"


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", default=str(HERE.parent / "out-parity"))
    ap.add_argument("--origins", default="", help="JSON file outside the repo naming design sources (see report/build_report.py)")
    a = ap.parse_args()
    d = build(Path(a.out), json.loads(Path(a.origins).read_text()) if a.origins else None)
    print(d, f"{d.stat().st_size / 1e6:.1f} MB")
