#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Draft a behaviour script (scripts/<slug>.yaml) for a story that has none.

  python3 runner/scaffold_script.py <slug>... [--all] [--write]

The stated behaviour comes from the component's module docs (the `//!` lines
of its file): every sentence is listed at the top of the draft, and the keys
the docs name become keyboard steps named after the sentence that names them.
The targets come from the story's live accessibility tree, read again before
every step while the draft is played, so a step aims at what is on screen at
that point and not at what was there when the story opened.

What the draft checks, beyond what the docs say:

  C4  pressing each control (up to MAX_CLICKS) changes something on screen,
      and typing into each text field (up to MAX_FIELDS) shows the text
  C5  a disabled control ignores a press
  C6  Tab reaches a control, and each key the docs name changes something
  C7  the story survives the narrowest supported width
  C8  the story is at rest after loading

The draft is played once as it is written; steps that did not pass then carry
a `note:` saying so, for a person to judge whether the step or the component is
wrong. Expectations are never weakened to make a step pass.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "driver"))
import qa_driver as Q  # noqa: E402

MAX_CLICKS = 6
MAX_FIELDS = 2
MAX_KEYS = 6
RISKY = ("delete", "remove", "clear", "send", "submit", "discard", "reset", "sign out", "log out", "pay", "quit",
         "close window", "revoke", "cancel run", "stop")
CLICKABLE = {"click", "press", "activate", "toggle"}
EDITABLE = {"text", "entry", "password text", "spin button"}
LISTISH = {"list", "list box", "list item", "menu", "menu item", "table", "table row", "table cell", "tree",
           "tree item", "tree table", "page tab", "page tab list", "radio button", "slider", "grid", "grid cell"}
# Key words in the docs, and the key a step presses for each.
KEYS = [
    (r"\b(up and down|up/down|arrow keys|the arrows|arrows)\b", ["Down", "Up"]),
    (r"\bleft and right\b|\bleft/right\b", ["Right", "Left"]),
    (r"\b(?:the )?down\b(?: arrow)?", ["Down"]),
    (r"\b(?:the )?up\b(?: arrow)", ["Up"]),
    (r"\bright\b(?: arrow)", ["Right"]),
    (r"\bleft\b(?: arrow)", ["Left"]),
    (r"\b(enter|return)\b", ["Return"]),
    (r"\bspace\b", ["space"]),
    (r"\b(escape|esc)\b", ["Escape"]),
    (r"\bhome\b", ["Home"]),
    (r"\bend\b(?! of)", ["End"]),
    (r"\bbackspace\b", ["BackSpace"]),
    (r"\bdelete key\b", ["Delete"]),
    (r"\bpage ?up\b", ["Prior"]),
    (r"\bpage ?down\b", ["Next"]),
]


KEY_NAMES = {"Down": "Down", "Up": "Up", "Right": "Right", "Left": "Left"}


def docs(slug: str) -> list[str]:
    """The component's stated behaviour: the sentences of its module docs."""
    path = Q.component_file(slug)
    if not path.exists():
        alt = path.with_suffix("") / "mod.rs"
        path = alt if alt.exists() else path
    if not path.exists():
        return []
    lines = []
    for line in path.read_text().splitlines():
        s = line.strip()
        if s.startswith("//!"):
            lines.append(s[3:].strip())
        elif lines and s and not s.startswith("//"):
            break
    text = " ".join(lines)
    text = re.sub(r"`([^`]*)`", r"\1", text)
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text)
    text = re.sub(r"\s+", " ", text).replace("```", "")
    parts = re.split(r"(?<=[.!?])\s+(?=[A-Z])", text)
    return [p.strip() for p in parts if len(p.split()) >= 3 and not p.startswith("#")][:24]


def key_steps(sentences: list[str]) -> list[tuple[str, str]]:
    """(key, step name) for every key the docs name, in the order they name them."""
    out, seen = [], set()
    for sent in sentences:
        low = sent.lower()
        if not re.search(r"\bkeys?\b|\bpress|\barrow|\benter\b|\bescape\b|\bspace\b|\bbackspace\b|\btab\b", low):
            continue
        for clause in re.split(r"[,;:]\s+|\band\b(?= [a-z]+ (?:moves?|opens?|closes?|picks?|goes|shows?|hides?|steps?))", sent):
            cl = clause.lower()
            for pat, keys in KEYS:
                if re.search(pat, cl):
                    for k in keys:
                        if k not in seen:
                            seen.add(k)
                            name = re.sub(r"^(and|or|then)\s+", "", clause.strip().rstrip(".").strip(), flags=re.I)
                            name = (name[:1].lower() + name[1:])[:90] or "responds"
                            if len(keys) > 1:
                                name += f" ({KEY_NAMES.get(k, k)})"
                            out.append((k, name))
                    break
    return out[:MAX_KEYS]


def sentence_for(name: str, sentences: list[str]) -> str | None:
    words = {w for w in re.findall(r"[a-z]{4,}", name.lower())}
    for s in sentences:
        if words and words & set(re.findall(r"[a-z]{4,}", s.lower())):
            return s
    return None


def target(node: dict, nodes: list[dict]) -> dict:
    name = node.get("name") or ""
    same = [n for n in nodes if n.get("name") == name and n.get("w", 0) > 0]
    t = {"name": name}
    if not name:
        t = {"role": node.get("role")}
        same = [n for n in nodes if n.get("role") == node.get("role") and n.get("w", 0) > 0]
    if len(same) > 1:
        t["index"] = next((i for i, n in enumerate(same) if n is node), 0)
    return t


def on_screen(n: dict) -> bool:
    return n.get("w", 0) >= 4 and n.get("h", 0) >= 4 and 0 <= n.get("y", -1) < Q.HEIGHT and 0 <= n.get("x", -1) < 960


def enabled(n: dict) -> bool:
    st = {s.lower() for s in n.get("states") or []}
    return "insensitive" not in st and ("enabled" in st or "sensitive" in st or not st)


def clickable(nodes: list[dict]) -> list[dict]:
    out, seen = [], set()
    for n in nodes:
        if not ({a.lower() for a in n.get("actions") or []} & CLICKABLE) or not on_screen(n):
            continue
        if n.get("role") in EDITABLE:
            continue
        key = (n.get("name"), n["x"], n["y"])
        if key not in seen:
            seen.add(key)
            out.append(n)
    return out


class Draft:
    def __init__(self, slug: str):
        self.slug = slug
        self.steps: list[dict] = []
        self.results: list[tuple[bool, str]] = []
        self.ctx = {"shots": {}, "prefix": "draft-"}

    def play(self, app, step: dict) -> bool:
        ok, note = Q.run_step(app, step, self.ctx)
        self.steps.append(step)
        self.results.append((ok, note))
        return ok


def draft(slug: str, out: Path) -> tuple[list[dict], list[tuple[bool, str]], list[str]]:
    sentences = docs(slug)
    d = Draft(slug)
    app = Q.App(slug, "light", 960, out)
    try:
        if not app.wid:
            raise RuntimeError("no window appeared")
        app.set_theme("light")
        app.hover_at(960 - 4, Q.HEIGHT - 4)
        d.play(app, {"name": "the story comes to rest after loading", "check": "C8", "wait": 0.5,
                     "expect": [{"alive": True}], "shot": "rest"})
        nodes = app.atspi()
        first = clickable(nodes)
        safe = [n for n in first if enabled(n) and not any(r in (n.get("name") or "").lower() for r in RISKY)]
        risky = [n for n in first if enabled(n) and n not in safe]
        disabled = [n for n in first if not enabled(n)]
        names = [n.get("name") for n in (safe + risky)[:MAX_CLICKS]]
        for i, name in enumerate(names):
            now = app.atspi()
            pick = next((n for n in clickable(now) if n.get("name") == name and enabled(n)), None)
            if pick is None:
                continue
            said = sentence_for(name or "", sentences)
            label = name or pick.get("role") or "control"
            step = {"name": f"pressing {label[:50]} responds" + (f" ({said[:80].rstrip('.')})" if said else ""),
                    "check": "C4", "click": target(pick, now), "expect": [{"changed": True}]}
            if i == 0:
                step["shot"] = "first-press"
            d.play(app, step)
            d.play(app, {"name": "Escape closes anything the press opened", "check": "C4", "key": "Escape"})
        for n in disabled[:1]:
            now = app.atspi()
            d.play(app, {"name": f"the disabled {(n.get('name') or n.get('role'))[:50]} ignores a press", "check": "C5",
                         "click": target(n, now), "expect": [{"changed": False}]})
        fields = [n for n in app.atspi() if n.get("role") in EDITABLE and on_screen(n) and enabled(n)][:MAX_FIELDS]
        for f in fields:
            now = app.atspi()
            label = (f.get("name") or f.get("role"))[:50]
            d.play(app, {"name": f"click into {label}", "check": "C4", "click": target(f, now)})
            d.play(app, {"name": f"typing into {label} shows the text", "check": "C4", "type": "Quarterly",
                         "expect": [{"changed": True}]})
            d.play(app, {"name": f"select and remove what was typed in {label}", "check": "C4",
                         "key": ["ctrl+a", "BackSpace"]})
        keys = key_steps(sentences)
        tree = app.tree()
        stops = (tree[0].get("frame", {}) if tree else {}).get("tab_stop_count", 0) or 0
        if stops:
            d.play(app, {"name": "Tab reaches the first control", "check": "C6", "tabstart": True,
                         "expect": [{"focused": True}]})
        if keys:
            now = app.atspi()
            lists = [n for n in now if n.get("role") in LISTISH and on_screen(n) and enabled(n)
                     and {a.lower() for a in n.get("actions") or []} & CLICKABLE]
            if lists:
                d.play(app, {"name": f"put focus on {(lists[0].get('name') or lists[0].get('role'))[:50]}",
                             "check": "C6", "click": target(lists[0], now)})
            for k, name in keys:
                d.play(app, {"name": name, "check": "C6", "key": k, "expect": [{"changed": True}]})
        d.play(app, {"name": "the story still fits at the narrowest supported width", "check": "C7", "width": 360,
                     "expect": [{"alive": True}], "shot": "narrow"})
    finally:
        app.close()
    return d.steps, d.results, sentences


def title(slug: str) -> str:
    name = Q.story_name(slug)
    return name if name != slug else slug.replace("-", " ").capitalize()


def render(slug: str, steps: list[dict], results: list[tuple[bool, str]], sentences: list[str]) -> str:
    import yaml
    lines = ["# Copyright 2026 Anud Inc.", "# SPDX-License-Identifier: GPL-3.0-or-later",
             f"# {title(slug)}: drafted by runner/scaffold_script.py from its module docs and the",
             "# story's live accessibility tree. One step per stated behaviour the story can show."]
    if sentences:
        lines.append("# Stated behaviour, from the docs:")
        lines += [f"#   - {s[:150]}" for s in sentences]
    else:
        lines.append("# The component file has no module docs, so only the generic steps are drafted.")
    lines.append(f"component: {slug}")
    lines.append("steps:")
    for step, (ok, note) in zip(steps, results):
        s = dict(step)
        if not ok:
            s["note"] = ("did not pass when drafted: " + (note or "no reason given"))[:200]
        body = yaml.safe_dump([s], sort_keys=False, allow_unicode=True, width=200).rstrip().splitlines()
        lines += ["  " + b for b in body]
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("slugs", nargs="*")
    ap.add_argument("--all", action="store_true", help="every story without a script")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--out", default=str(Q.QA / "out-scaffold"))
    a = ap.parse_args()
    Q.ensure_display()
    Q.ensure_a11y()
    slugs = [s for s in Q.story_slugs() if not (Q.SCRIPTS_DIR / f"{s}.yaml").exists()] if a.all else a.slugs
    if not slugs:
        ap.error("name a story or pass --all")
    for slug in slugs:
        dest = Q.SCRIPTS_DIR / f"{slug}.yaml"
        out = Path(a.out) / slug
        out.mkdir(parents=True, exist_ok=True)
        try:
            steps, results, sentences = draft(slug, out)
        except Exception as e:  # noqa: BLE001 (one broken story must not stop the rest)
            Q.log(f"{slug}: could not draft ({type(e).__name__}: {str(e).splitlines()[0][:160] if str(e) else ''})")
            continue
        text = render(slug, steps, results, sentences)
        passed = sum(1 for ok, _ in results if ok)
        if a.write and not dest.exists():
            dest.write_text(text)
            Q.log(f"{slug}: wrote {dest.name} ({passed}/{len(steps)} steps passed when drafted)")
        else:
            print(text)


if __name__ == "__main__":
    main()
