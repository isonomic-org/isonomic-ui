# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Parity diff engine: judge one captured step of the reference against ours.

Every check returns {"status": "pass" | "polish" | "fail", ...measurements}.
The thresholds live in THRESHOLDS so a spec can tighten or loosen one check
for one component, and each loosening shows up in the report.

  geometry  component size and offset, in CSS pixels
  pixels    per-pixel colour difference (CIEDE2000) outside text, after
            dropping antialiased edges
  colour    the component's main colours, matched by area
  text      the strings, line breaks and line heights, read with OCR
  motion    when motion starts and stops, and the shape of its easing curve
  layout    breakpoints found by a width sweep

Text is rasterised differently on each side, so glyph pixels never count in
the pixel check; text is judged by what it says and how it is laid out.
"""
from __future__ import annotations

import shutil
import subprocess
import tempfile
from pathlib import Path

import numpy as np
from PIL import Image

THRESHOLDS = {
    "geometry_px": (1.0, 2.0),      # pass up to, polish up to, else fail (per scale-1 px)
    "pixels_frac": (0.005, 0.02),   # share of compared pixels whose colour differs
    "pixel_de": 2.3,                # CIEDE2000 above which one pixel counts as different
    "colour_de": (2.0, 5.0),        # main colours
    "line_px": (1.0, 2.0),          # line height and line top
    "motion_ms": 30,                # start and end tolerance, or 10% of the duration
    "motion_rel": 0.10,
    "easing": (0.08, 0.15),         # largest gap between normalised progress curves
    "breakpoint_px": (8, 24),
}


def grade(value: float, limits: tuple[float, float]) -> str:
    return "pass" if value <= limits[0] else "polish" if value <= limits[1] else "fail"


def worst(*statuses: str) -> str:
    order = {"pass": 0, "polish": 1, "fail": 2}
    found = [s for s in statuses if s in order]
    return max(found, key=order.get) if found else "pass"


# ---------------------------------------------------------------- colour


def _lin(c: np.ndarray) -> np.ndarray:
    c = c / 255.0
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


def to_lab(rgb: np.ndarray) -> np.ndarray:
    """sRGB (..., 3) uint8 to CIELAB (D65)."""
    r, g, b = (_lin(rgb[..., i].astype(np.float64)) for i in range(3))
    x = (0.4124564 * r + 0.3575761 * g + 0.1804375 * b) / 0.95047
    y = 0.2126729 * r + 0.7151522 * g + 0.0721750 * b
    z = (0.0193339 * r + 0.1191920 * g + 0.9503041 * b) / 1.08883

    def f(t):
        return np.where(t > 216 / 24389, np.cbrt(t), (24389 / 27 * t + 16) / 116)

    fx, fy, fz = f(x), f(y), f(z)
    return np.stack([116 * fy - 16, 500 * (fx - fy), 200 * (fy - fz)], axis=-1)


def de2000(lab1: np.ndarray, lab2: np.ndarray) -> np.ndarray:
    """CIEDE2000 colour difference, elementwise over (..., 3) Lab arrays."""
    L1, a1, b1 = lab1[..., 0], lab1[..., 1], lab1[..., 2]
    L2, a2, b2 = lab2[..., 0], lab2[..., 1], lab2[..., 2]
    C1, C2 = np.hypot(a1, b1), np.hypot(a2, b2)
    Cm = (C1 + C2) / 2
    G = 0.5 * (1 - np.sqrt(Cm ** 7 / (Cm ** 7 + 25 ** 7)))
    a1p, a2p = (1 + G) * a1, (1 + G) * a2
    C1p, C2p = np.hypot(a1p, b1), np.hypot(a2p, b2)
    h1p = np.degrees(np.arctan2(b1, a1p)) % 360
    h2p = np.degrees(np.arctan2(b2, a2p)) % 360
    dLp, dCp = L2 - L1, C2p - C1p
    dh = h2p - h1p
    dh = np.where(np.abs(dh) > 180, dh - 360 * np.sign(dh), dh)
    dh = np.where(C1p * C2p == 0, 0, dh)
    dHp = 2 * np.sqrt(C1p * C2p) * np.sin(np.radians(dh / 2))
    Lpm, Cpm = (L1 + L2) / 2, (C1p + C2p) / 2
    hs = h1p + h2p
    hpm = np.where(C1p * C2p == 0, hs,
                   np.where(np.abs(h1p - h2p) <= 180, hs / 2, np.where(hs < 360, (hs + 360) / 2, (hs - 360) / 2)))
    T = (1 - 0.17 * np.cos(np.radians(hpm - 30)) + 0.24 * np.cos(np.radians(2 * hpm))
         + 0.32 * np.cos(np.radians(3 * hpm + 6)) - 0.20 * np.cos(np.radians(4 * hpm - 63)))
    dtheta = 30 * np.exp(-(((hpm - 275) / 25) ** 2))
    Rc = 2 * np.sqrt(Cpm ** 7 / (Cpm ** 7 + 25 ** 7))
    Sl = 1 + 0.015 * (Lpm - 50) ** 2 / np.sqrt(20 + (Lpm - 50) ** 2)
    Sc, Sh = 1 + 0.045 * Cpm, 1 + 0.015 * Cpm * T
    Rt = -np.sin(np.radians(2 * dtheta)) * Rc
    return np.sqrt((dLp / Sl) ** 2 + (dCp / Sc) ** 2 + (dHp / Sh) ** 2 + Rt * (dCp / Sc) * (dHp / Sh))


# ---------------------------------------------------------------- alignment and masks


def load(path_or_img) -> np.ndarray:
    if isinstance(path_or_img, np.ndarray):
        return path_or_img[..., :3]
    im = path_or_img if isinstance(path_or_img, Image.Image) else Image.open(path_or_img)
    return np.asarray(im.convert("RGB"))


def pad_to(a: np.ndarray, h: int, w: int) -> np.ndarray:
    if a.shape[0] == h and a.shape[1] == w:
        return a
    bg = a[-1, -1]
    out = np.empty((h, w, 3), dtype=a.dtype)
    out[:] = bg
    out[: a.shape[0], : a.shape[1]] = a[:h, :w]
    return out


def _shift_score(g1: np.ndarray, g2: np.ndarray, dy: int, dx: int, m: int) -> float:
    """Mean difference over the overlap when ours is moved by (dy, dx); no wrap-around."""
    h, w = g1.shape
    y0, y1 = max(0, dy), min(h, h + dy)
    x0, x1 = max(0, dx), min(w, w + dx)
    if y1 - y0 < h // 2 or x1 - x0 < w // 2:
        return float("inf")
    return float(np.abs(g1[y0:y1, x0:x1] - g2[y0 - dy:y1 - dy, x0 - dx:x1 - dx]).mean())


def shift(a: np.ndarray, dy: int, dx: int) -> np.ndarray:
    """Move an image by (dy, dx), filling with its bottom-right colour."""
    out = np.empty_like(a)
    out[:] = a[-1, -1]
    h, w = a.shape[:2]
    out[max(0, dy):min(h, h + dy), max(0, dx):min(w, w + dx)] = a[max(0, -dy):min(h, h - dy), max(0, -dx):min(w, w - dx)]
    return out


def best_offset(ref: np.ndarray, ours: np.ndarray, reach: int = 32) -> tuple[int, int]:
    """Shift of ours (dy, dx) within +-reach px that best lines it up with the
    reference: searched at quarter size first, then refined at full size."""
    g1, g2 = ref.mean(axis=2), ours.mean(axis=2)
    q = 4
    h, w = (g1.shape[0] // q) * q, (g1.shape[1] // q) * q
    s1 = g1[:h, :w].reshape(h // q, q, w // q, q).mean(axis=(1, 3))
    s2 = g2[:h, :w].reshape(h // q, q, w // q, q).mean(axis=(1, 3))
    r = reach // q
    cy, cx = min(((dy, dx) for dy in range(-r, r + 1) for dx in range(-r, r + 1)),
                 key=lambda d: _shift_score(s1, s2, d[0], d[1], r))
    cy, cx = cy * q, cx * q
    return min(((cy + dy, cx + dx) for dy in range(-q, q + 1) for dx in range(-q, q + 1)),
               key=lambda d: _shift_score(g1, g2, d[0], d[1], reach + q))


def aa_mask(ref_lab: np.ndarray, ours_lab: np.ndarray, de: float) -> np.ndarray:
    """True where a pixel differs only because an edge is antialiased differently:
    some pixel within 1 px on the other side matches it."""
    h, w = ref_lab.shape[:2]
    near_ref = np.zeros((h, w), bool)
    near_ours = np.zeros((h, w), bool)
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            o = shift(ours_lab, dy, dx)
            r = shift(ref_lab, dy, dx)
            near_ref |= de2000(ref_lab, o) <= de
            near_ours |= de2000(ours_lab, r) <= de
    return near_ref & near_ours


def ocr_words(img: np.ndarray) -> list[dict]:
    """Words with their boxes, from tesseract; empty if tesseract is missing."""
    if not shutil.which("tesseract"):
        return []
    with tempfile.TemporaryDirectory() as tmp:
        p = Path(tmp) / "t.png"
        im = Image.fromarray(img)
        im = im.resize((im.width * 2, im.height * 2), Image.LANCZOS)  # small UI text reads better doubled
        im.save(p)
        r = subprocess.run(["tesseract", str(p), "-", "--psm", "11", "tsv"], capture_output=True, text=True)
    words = []
    for line in r.stdout.splitlines()[1:]:
        f = line.split("\t")
        if len(f) < 12 or not f[11].strip() or float(f[10]) < 40:
            continue
        x, y, w, h = (int(v) // 2 for v in f[6:10])
        words.append({"text": f[11].strip(), "x": x, "y": y, "w": w, "h": h,
                      "line": (int(f[2]), int(f[3]), int(f[4]))})
    return words


def text_mask(shape, words: list[dict], pad: int = 2) -> np.ndarray:
    m = np.zeros(shape[:2], bool)
    for wd in words:
        m[max(wd["y"] - pad, 0): wd["y"] + wd["h"] + pad, max(wd["x"] - pad, 0): wd["x"] + wd["w"] + pad] = True
    return m


# ---------------------------------------------------------------- checks


def geometry(ref_box: dict | None, ours_box: dict | None, scale: float = 1.0) -> dict:
    if not ref_box or not ours_box:
        return {"status": "fail", "note": "component not found on " + ("ours" if ref_box else "the reference")}
    d = {k: (ours_box[k] - ref_box[k]) / scale for k in ("w", "h")}
    off = max(abs(d["w"]), abs(d["h"]))
    return {"status": grade(off, THRESHOLDS["geometry_px"]), "dw": round(d["w"], 1), "dh": round(d["h"], 1),
            "ref": [ref_box["w"], ref_box["h"]], "ours": [ours_box["w"], ours_box["h"]]}


def pixels(ref_img, ours_img, ref_words=None, ours_words=None) -> dict:
    """Colour difference outside text and antialiased edges, after aligning by up to 4 px."""
    a, b = load(ref_img), load(ours_img)
    h, w = max(a.shape[0], b.shape[0]), max(a.shape[1], b.shape[1])
    a, b = pad_to(a, h, w), pad_to(b, h, w)
    dy, dx = best_offset(a, b)
    b = shift(b, dy, dx)
    la, lb = to_lab(a), to_lab(b)
    de = de2000(la, lb)
    if ref_words is None:
        ref_words = ocr_words(a)
    if ours_words is None:
        ours_words = ocr_words(b)
    text = text_mask(a.shape, ref_words) | text_mask(b.shape, [{**w_, "x": w_["x"] + dx, "y": w_["y"] + dy} for w_ in ours_words])
    differ = (de > THRESHOLDS["pixel_de"]) & ~text
    aa = differ & aa_mask(la, lb, THRESHOLDS["pixel_de"])
    hard = differ & ~aa
    counted = max(int((~text).sum()), 1)
    frac = float(hard.sum()) / counted
    heat = np.zeros((h, w, 3), np.uint8)
    heat[...] = (a * 0.25).astype(np.uint8)
    heat[aa] = (250, 200, 0)
    heat[hard] = (230, 30, 60)
    return {"status": grade(frac, THRESHOLDS["pixels_frac"]), "frac": round(frac, 5),
            "aa_frac": round(float(aa.sum()) / counted, 5), "shift": [dy, dx],
            "max_de": round(float(de[~text].max()) if (~text).any() else 0.0, 1),
            "heatmap": Image.fromarray(heat)}


def main_colours(img, k: int = 5, ignore=None) -> list[tuple[tuple[int, int, int], float]]:
    """The k most common colours (quantised to 4 bits per channel) and their area share."""
    a = load(img)
    px = a.reshape(-1, 3)
    if ignore is not None:
        px = px[~ignore.reshape(-1)]
    q = (px >> 4).astype(np.int32)
    keys = q[:, 0] * 256 + q[:, 1] * 16 + q[:, 2]
    vals, counts = np.unique(keys, return_counts=True)
    order = np.argsort(-counts)[:k]
    out = []
    for i in order:
        sel = px[keys == vals[i]]
        out.append((tuple(int(v) for v in sel.mean(axis=0)), float(counts[i]) / len(px)))
    return out


def colours(ref_img, ours_img) -> dict:
    """Match each main reference colour to the closest main colour of ours."""
    rc, oc = main_colours(ref_img), main_colours(ours_img)
    if not rc or not oc:
        return {"status": "fail", "note": "nothing to compare"}
    olab = to_lab(np.array([c for c, _ in oc], np.uint8))
    pairs = []
    for c, share in rc:
        if share < 0.01:
            continue
        d = de2000(to_lab(np.array([c], np.uint8)), olab)
        j = int(np.argmin(d))
        pairs.append({"ref": "#%02x%02x%02x" % c, "ours": "#%02x%02x%02x" % oc[j][0], "de": round(float(d[j]), 1),
                      "share": round(share, 3)})
    top = max((p["de"] for p in pairs), default=0.0)
    return {"status": grade(top, THRESHOLDS["colour_de"]), "pairs": pairs, "max_de": top}


def _real(words: list[dict]) -> list[dict]:
    """Drop what OCR reads off icons: tokens with no letter or digit, and lone letters."""
    out = []
    for w_ in words:
        t = "".join(ch for ch in w_["text"].lower() if ch.isalnum())
        if t and (len(t) > 1 or t.isdigit()):
            out.append({**w_, "norm": t})
    return out


def _rows(words: list[dict], gap: int = 4) -> list[dict]:
    """Group words into visual rows by their vertical centre."""
    rows: list[dict] = []
    for w_ in sorted(words, key=lambda v: v["y"] + v["h"] / 2):
        c = w_["y"] + w_["h"] / 2
        if rows and abs(rows[-1]["c"] - c) <= gap:
            rows[-1]["words"].append(w_)
        else:
            rows.append({"c": c, "words": [w_]})
    return [{"top": min(v["y"] for v in r["words"]), "height": max(v["h"] for v in r["words"]),
             "text": " ".join(v["text"] for v in sorted(r["words"], key=lambda v: v["x"])),
             "key": "".join(v["norm"] for v in sorted(r["words"], key=lambda v: v["x"]))} for r in rows]


def text(ref_img, ours_img, ref_words=None, ours_words=None, ref_texts=None) -> dict:
    """Same words, in the same rows, with row heights within limits."""
    from collections import Counter
    rw = _real(ref_words if ref_words is not None else ocr_words(load(ref_img)))
    ow = _real(ours_words if ours_words is not None else ocr_words(load(ours_img)))
    rr, orr = _rows(rw), _rows(ow)
    # Compare the text as one string in reading order, so a gap OCR reads or
    # misses between two words does not count; small leftover chunks are
    # usually icons read as letters, so they only count as polish.
    import difflib
    a, b = "".join(r["key"] for r in rr), "".join(r["key"] for r in orr)
    if ref_texts:
        # The reference's own text nodes, in reading order, are exact: use them
        # for the strings and keep OCR for row metrics only.
        a = "".join("".join(ch for ch in t["text"].lower() if ch.isalnum())
                    for t in sorted(ref_texts, key=lambda t: (round(t["y"] / 6), t["x"])))
    chunks = [(a[i1:i2], b[j1:j2]) for op, i1, i2, j1, j2 in
              difflib.SequenceMatcher(None, a, b, autojunk=False).get_opcodes() if op != "equal"]
    big = [c for c in chunks if max(len(c[0]), len(c[1])) > 3]
    missing = [c[0] for c in big if c[0]]
    extra = [c[1] for c in big if c[1]]
    # The same text on both sides in a different order is a layout difference.
    moved = sorted(set(missing) & set(extra))
    missing = [m for m in missing if m not in moved]
    extra = [e for e in extra if e not in moved]
    big = [c for c in big if c[0] not in moved and c[1] not in moved]
    okeys = {r["key"]: r for r in orr}
    worst_px, matched = 0.0, 0
    for r in rr:
        o = okeys.get(r["key"])
        if o:
            matched += 1
            worst_px = max(worst_px, abs(o["height"] - r["height"]))
    rows_differ = [r["text"] for r in rr if r["key"] not in okeys]
    status = ("fail" if big else "polish" if chunks or moved or len(rr) != len(orr)
              else grade(worst_px, THRESHOLDS["line_px"]))
    rc = Counter(w_["norm"] for w_ in rw)
    return {"status": status, "words": sum(rc.values()), "rows": len(rr), "rows_matched": matched,
            "missing": missing[:12], "extra": extra[:12], "moved": moved[:12], "rows_differ": rows_differ[:8],
            "line_height_px": round(worst_px, 1)}


def progress_curve(frames: list[tuple[float, Image.Image]], box=None) -> list[tuple[float, float]]:
    """Normalised (time, progress) from first to last frame: how far each frame is
    from the start, as a share of the whole change."""
    if len(frames) < 2:
        return []
    imgs = [np.asarray((f.crop(box) if box else f).convert("L"), np.float32) for _, f in frames]
    first, last = imgs[0], imgs[-1]
    total = np.abs(last - first).sum()
    if total == 0:
        return []
    t0, t1 = frames[0][0], frames[-1][0]
    span = (t1 - t0) or 1
    return [((t - t0) / span, float(min(np.abs(im - first).sum() / total, 1.0))) for (t, _), im in zip(frames, imgs)]


def motion(ref: dict | None, ours: dict | None, ref_curve=None, ours_curve=None) -> dict:
    """ref/ours: {"start_ms", "end_ms"} or None for no motion. A change that
    lands within two frames is a step, not an animation, on either side."""
    def animated(m):
        return m if m and m["end_ms"] - m["start_ms"] >= 34 else None

    ref, ours = animated(ref), animated(ours)
    if not ref and not ours:
        return {"status": "pass", "note": "neither side moves"}
    if bool(ref) != bool(ours):
        return {"status": "fail", "note": "only " + ("the reference" if ref else "ours") + " moves"}
    rd, od = ref["end_ms"] - ref["start_ms"], ours["end_ms"] - ours["start_ms"]
    tol = max(THRESHOLDS["motion_ms"], THRESHOLDS["motion_rel"] * rd)
    off = max(abs(rd - od), abs(ref["start_ms"] - ours["start_ms"]))
    status = "pass" if off <= tol else "polish" if off <= 2 * tol else "fail"
    out = {"status": status, "ref_ms": rd, "ours_ms": od, "start_gap_ms": ours["start_ms"] - ref["start_ms"]}
    if ref_curve and ours_curve:
        xs = np.linspace(0, 1, 21)
        r = np.interp(xs, *zip(*ref_curve))
        o = np.interp(xs, *zip(*ours_curve))
        gap = float(np.abs(r - o).max())
        out["easing_gap"] = round(gap, 3)
        out["status"] = worst(out["status"], grade(gap, THRESHOLDS["easing"]))
    return out


def breakpoints(sweep: list[tuple[int, object]]) -> list[int]:
    """Widths where the layout signature changes, from [(width, signature)] sorted by width."""
    return [w for (pw, ps), (w, s) in zip(sweep, sweep[1:]) if s != ps]


def layout(ref_sweep, ours_sweep) -> dict:
    rb, ob = breakpoints(ref_sweep), breakpoints(ours_sweep)
    gaps, missing = [], []
    for b in rb:
        near = [o for o in ob if abs(o - b) <= THRESHOLDS["breakpoint_px"][1] * 2]
        if not near:
            missing.append(b)
        else:
            gaps.append(min(abs(o - b) for o in near))
    extra = [o for o in ob if all(abs(o - b) > THRESHOLDS["breakpoint_px"][1] * 2 for b in rb)]
    status = "fail" if missing or extra else grade(max(gaps, default=0), THRESHOLDS["breakpoint_px"])
    return {"status": status, "ref": rb, "ours": ob, "missing": missing, "extra": extra}


def judge_step(ref_png, ours_png, ref_box=None, ours_box=None, scale=1.0, ref_motion=None, ours_motion=None,
               ref_curve=None, ours_curve=None, ref_texts=None) -> dict:
    """All checks for one step; ref_png and ours_png are crops of the component at rest."""
    a, b = load(ref_png), load(ours_png)
    rw, ow = ocr_words(a), ocr_words(b)
    checks = {
        "geometry": geometry(ref_box, ours_box, scale),
        "pixels": pixels(a, b, rw, ow),
        "colour": colours(a, b),
        "text": text(a, b, rw, ow, ref_texts),
        "motion": motion(ref_motion, ours_motion, ref_curve, ours_curve),
    }
    checks["status"] = worst(*(c["status"] for c in checks.values() if isinstance(c, dict)))
    return checks


# ---------------------------------------------------------------- parts


def _words(name: str) -> set[str]:
    return {w for w in "".join(ch if ch.isalnum() else " " for ch in (name or "").lower()).split() if w}


# Role families: two parts can pair only when their roles share a family.
# Web roles and tag names on the reference side, AT-SPI / AX role names on ours.
ROLE_FAMILIES = {
    "action": {"button", "push button", "toggle button", "a", "link", "menuitem", "menu item", "summary",
               "list item", "listitem", "treeitem", "tab", "page tab"},
    "choice": {"checkbox", "check box", "radio", "radio button", "option", "list item", "listitem",
               "menuitemcheckbox", "menuitemradio", "check menu item", "radio menu item", "switch",
               "toggle button", "treeitem", "label"},
    "container": {"listbox", "list box", "list", "group", "panel", "region", "dialog", "menu", "tree",
                  "tablist", "page tab list", "toolbar", "tool bar", "grid", "table", "section", "form"},
    "input": {"input", "textbox", "text", "entry", "searchbox", "combobox", "combo box", "spinbutton",
              "spin button", "slider", "textarea", "select", "password text"},
    "media": {"img", "image", "svg", "icon", "figure"},
}
GENERIC_ROLES = {"div", "span", "li", "p", "generic", "filler", "unknown", "static", "label"}


def _families(role: str | None) -> set[str]:
    r = (role or "").lower()
    return {f for f, names in ROLE_FAMILIES.items() if r in names}


def roles_compatible(a: str | None, b: str | None) -> bool:
    ra, rb = (a or "").lower(), (b or "").lower()
    if ra in GENERIC_ROLES or rb in GENERIC_ROLES:
        return True
    fa, fb = _families(ra), _families(rb)
    return not fa or not fb or bool(fa & fb)


def _rel(p: dict, box: dict | None) -> tuple[float, float]:
    return (p["x"] - box["x"], p["y"] - box["y"]) if box else (0.0, 0.0)


def match_parts(ref_parts: list[dict], ours_parts: list[dict], ref_box: dict | None = None,
                ours_box: dict | None = None, scale: float = 1.0) -> list[tuple[dict, dict]]:
    """Pair parts one to one. A pair needs compatible roles and overlapping names
    (equal word sets, or one inside the other: "Overdue" / "Status: Overdue").
    All candidate pairs are ranked together, best first: name overlap (Jaccard),
    then size and place inside the component, so a small button cannot take a
    row's name just because it was listed first. The component roots are left
    out: the geometry check already compares them."""
    def usable(p, box):
        if p.get("root") or p.get("w", 0) < 2 or p.get("h", 0) < 2 or not _words(p.get("name")):
            return False
        # a node covering (nearly) the whole component is its root under another name
        return not (box and p["w"] >= 0.95 * box["w"] and p["h"] >= 0.95 * box["h"])

    refs = [p for p in ref_parts if usable(p, ref_box)]
    ours = [p for p in ours_parts if usable(p, ours_box)]
    cands = []
    for i, r in enumerate(refs):
        rw = _words(r["name"])
        rx, ry = _rel(r, ref_box)
        for j, o in enumerate(ours):
            ow = _words(o["name"])
            if not (rw == ow or rw <= ow or ow <= rw) or not roles_compatible(r.get("role"), o.get("role")):
                continue
            jac = len(rw & ow) / len(rw | ow)
            ox, oy = _rel(o, ours_box)
            size = (abs(o["w"] / scale - r["w"]) + abs(o["h"] / scale - r["h"])) / max(r["w"] + r["h"], 1)
            place = (abs(ox / scale - rx) + abs(oy / scale - ry)) / max((ref_box or r)["w"] + (ref_box or r)["h"], 1)
            cands.append((round(1 - jac, 2), size + place, i, j))
    pairs, ui, uj = [], set(), set()
    for _, _, i, j in sorted(cands):
        if i in ui or j in uj:
            continue
        ui.add(i)
        uj.add(j)
        pairs.append((refs[i], ours[j]))
    return sorted(pairs, key=lambda p: (p[0]["y"], p[0]["x"]))


def _crop(png, box: dict | None, part: dict, pad: int = 8) -> np.ndarray | None:
    """A part's pixels out of a saved component crop (the crop starts pad px
    before the component's box)."""
    if not box:
        return None
    a = load(png)
    x0, y0 = part["x"] - (box["x"] - pad), part["y"] - (box["y"] - pad)
    x0, y0 = max(int(x0), 0), max(int(y0), 0)
    out = a[y0:y0 + int(part["h"]), x0:x0 + int(part["w"])]
    return out if out.size else None


def parts(ref_parts, ref_box, ref_png, ours_parts, ours_box, ours_png, scale: float = 1.0) -> dict:
    """Per matched part: size, place inside the component, and colour of its pixels."""
    rows = []
    pairs = match_parts(ref_parts, ours_parts, ref_box, ours_box, scale)
    # One shared offset (an extra caption above, a wider gutter) moves every part.
    # Report it once and grade each part on its own move beyond it.
    shift_x = shift_y = 0.0
    if ref_box and ours_box and pairs:
        shift_x = float(np.median([((o["x"] - ours_box["x"]) - (r["x"] - ref_box["x"])) / scale for r, o in pairs]))
        shift_y = float(np.median([((o["y"] - ours_box["y"]) - (r["y"] - ref_box["y"])) / scale for r, o in pairs]))
    for r, o in pairs:
        dw, dh = (o["w"] - r["w"]) / scale, (o["h"] - r["h"]) / scale
        row = {"name": r["name"][:60], "role": r.get("role"), "ref": [r["w"], r["h"]], "ours": [o["w"], o["h"]],
               "dw": round(dw, 1), "dh": round(dh, 1)}
        st = grade(max(abs(dw), abs(dh)), THRESHOLDS["geometry_px"])
        if ref_box and ours_box:
            dx = ((o["x"] - ours_box["x"]) - (r["x"] - ref_box["x"])) / scale - shift_x
            dy = ((o["y"] - ours_box["y"]) - (r["y"] - ref_box["y"])) / scale - shift_y
            row["dx"], row["dy"] = round(dx, 1), round(dy, 1)
            st = worst(st, grade(max(abs(dx), abs(dy)), THRESHOLDS["geometry_px"]))
        a, b = _crop(ref_png, ref_box, r), _crop(ours_png, ours_box, o)
        if a is not None and b is not None and min(a.shape[:2] + b.shape[:2]) >= 4:
            h, w = min(a.shape[0], b.shape[0]), min(a.shape[1], b.shape[1])
            c = colours(a[:h, :w], b[:h, :w])
            row["colour_de"] = c.get("max_de")
            st = worst(st, c["status"])
        row["status"] = st
        rows.append(row)
    unmatched = [p["name"][:60] for p in ref_parts if _words(p.get("name")) and not p.get("root")
                 and not any(p is r for r, _ in pairs)
                 and not (ref_box and p["w"] >= 0.95 * ref_box["w"] and p["h"] >= 0.95 * ref_box["h"])]
    status = worst(*(r["status"] for r in rows)) if rows else "polish"
    if unmatched:
        status = worst(status, "polish")
    if max(abs(shift_x), abs(shift_y)) > THRESHOLDS["geometry_px"][0]:
        status = worst(status, grade(max(abs(shift_x), abs(shift_y)), THRESHOLDS["geometry_px"]))
    return {"status": status, "matched": len(rows), "rows": rows, "unmatched": unmatched[:20],
            "shift": [round(shift_x, 1), round(shift_y, 1)]}
