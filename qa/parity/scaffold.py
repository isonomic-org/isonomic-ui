# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Draft a parity spec from both sides' accessibility trees.

  python3 parity/scaffold.py <slug> [--reference <name>] [--ref-root <css>] [--write]

Reads the reference's accessibility tree (its roles and accessible names, as
the browser computes them) and ours, pairs their interactive parts with
diff.match_parts, and drafts the steps a person would check: point at each
part, open what opens, tick what ticks, walk Tab from the top, and the arrow,
Enter and Escape keys where either side has a list, menu or grid. Every target
comes from the live tree on its side, so it resolves when the draft is made;
reference parts with no counterpart on ours are listed as notes. The draft is a
start for review, not a finished spec: steps that change data (delete, send,
clear) are kept but commented out.

Without --write the draft is printed; with it, specs/<slug>.yaml is written
unless it already exists.

--ours-only drafts from our tree alone, for when the reference harness is not
served or the reference has no counterpart. With --all it covers every gallery
story without a spec: one listed in references.yaml keeps its reference and is
marked `draft: ours-only`, so `--all --redraft` replaces it with a two-sided
draft once the harness is up; any other gets `reference: null`, and parity.py
plays it on our side alone.
"""
from __future__ import annotations

import argparse
import asyncio
import os
import tempfile
import time
from pathlib import Path

import yaml

import diff as D
import parity as P

Q = P.Q
# Roles worth a step, as the browser names them.
POINT = {"button", "link", "checkbox", "radio", "switch", "tab", "option", "menuitem", "menuitemcheckbox",
         "menuitemradio", "treeitem", "row", "gridcell", "combobox", "textbox", "searchbox", "slider",
         "spinbutton"}
CLICK = {"button", "checkbox", "radio", "switch", "tab", "option", "menuitem", "menuitemcheckbox",
         "menuitemradio", "treeitem", "link"}
LISTS = {"listbox", "menu", "menubar", "grid", "tree", "tablist", "radiogroup"}
RISKY = ("delete", "remove", "clear", "send", "submit", "discard", "reset", "sign out", "log out", "pay")
MAX_POINT = 12
MAX_CLICK = 10
MAX_TABS = 12


async def ref_tree(slug: str, spec: dict) -> dict:
    """Interactive nodes of the reference: role, accessible name, box, and how
    many nodes share that role and name (for the index)."""
    from playwright.async_api import async_playwright
    async with async_playwright() as p:
        b = await p.chromium.launch(executable_path=os.environ.get("PARITY_BROWSER") or None, args=["--no-sandbox"])
        pg = await b.new_page(viewport={"width": 960, "height": P.REC_H})
        await P.open_reference(pg, spec, slug, "light")
        await pg.wait_for_timeout(int(spec.get("load_wait_ms", 600)))
        cdp = await pg.context.new_cdp_session(pg)
        ax = (await cdp.send("Accessibility.getFullAXTree"))["nodes"]
        nodes, lists, seen = [], set(), {}
        for n in ax:
            if n.get("ignored"):
                continue
            role = (n.get("role") or {}).get("value", "")
            name = ((n.get("name") or {}).get("value") or "").strip()
            if role in LISTS:
                lists.add(role)
            if role not in POINT or not name:
                continue
            k = (role, name)
            idx = seen.get(k, 0)
            seen[k] = idx + 1
            loc = pg.get_by_role(role, name=name, exact=True).nth(idx)
            try:
                box = await loc.bounding_box(timeout=1000)
            except Exception:  # noqa: BLE001
                box = None
            if not box or box["width"] < 2 or box["height"] < 2:
                continue
            nodes.append({"role": role, "name": name, "index": idx, "x": round(box["x"]), "y": round(box["y"]),
                          "w": round(box["width"]), "h": round(box["height"])})
        # Count the reference's own tab stops from the top.
        await pg.mouse.click(2, 2)
        stops, first = 0, None
        for _ in range(MAX_TABS + 1):
            await pg.keyboard.press("Tab")
            f = await pg.evaluate("document.activeElement && document.activeElement !== document.body"
                                  " ? document.activeElement.outerHTML.slice(0, 200) : null")
            if f is None or f == first:
                break
            first = first or f
            stops += 1
        await b.close()
    return {"nodes": nodes, "lists": sorted(lists), "tab_stops": stops}


def ours_tree(slug: str, spec: dict) -> list[dict]:
    out = Path(tempfile.gettempdir()) / f"scaffold-{slug}"
    out.mkdir(parents=True, exist_ok=True)
    app = Q.App(spec.get("story", slug), "light", 960, out)
    try:
        app.set_theme("light")
        time.sleep(float(spec.get("load_wait_ms", 600)) / 1000)
        return [n for n in app.atspi() if n.get("w") and n.get("name")]
    finally:
        app.close()


def short(text: str, limit: int = 40) -> str:
    """A step name: the part's name cut at a word boundary."""
    if len(text) <= limit:
        return text
    return text[:limit].rsplit(" ", 1)[0].rstrip(",.:;")


def ref_target(n: dict) -> dict:
    t = {"role": n["role"], "name": n["name"], "exact": True}
    if n["index"]:
        t["index"] = n["index"]
    return t


def ours_target(n: dict, ours: list[dict]) -> dict:
    same = [o for o in ours if o.get("name") == n["name"]]
    return {"name": n["name"]} if len(same) == 1 else {"contains": n["name"], "index": same.index(n)}


def draft(slug: str, spec: dict) -> tuple[list[dict], list[str]]:
    ref = asyncio.run(ref_tree(slug, spec))
    ours = ours_tree(slug, spec)
    pairs = D.match_parts(ref["nodes"], ours)
    steps, notes = [], []
    paired = {id(r) for r, _ in pairs}
    for r in ref["nodes"]:
        if id(r) not in paired:
            notes.append(f"no counterpart on ours for {r['role']} {r['name']!r}")
    for r, o in pairs[:MAX_POINT]:
        steps.append({"name": f"point at {short(r['name'])}", "do": "hover", "ref": ref_target(r),
                      "ours": ours_target(o, ours)})
    clicks = [(r, o) for r, o in pairs if r["role"] in CLICK][:MAX_CLICK]
    for r, o in clicks:
        step = {"name": f"press {short(r['name'])}", "do": "click", "ref": ref_target(r), "ours": ours_target(o, ours)}
        if any(w in r["name"].lower() for w in RISKY):
            step["_risky"] = True
        steps.append(step)
    if ref["tab_stops"]:
        steps.append({"name": "first Tab stop", "do": "tabstart"})
        for i in range(2, min(ref["tab_stops"], MAX_TABS) + 1):
            steps.append({"name": f"Tab stop {i}", "do": "key", "key": "Tab"})
    ours_lists = {"list box", "menu", "menu bar", "table", "tree", "tree table", "page tab list"}
    if ref["lists"] or any(o.get("role") in ours_lists for o in ours):
        for k, label in (("Down", "Down moves"), ("Down", "Down again"), ("Up", "Up moves back"),
                         ("Return", "Enter picks"), ("Escape", "Escape")):
            steps.append({"name": label, "do": "key", "key": k})
    return steps, notes


# Our AT-SPI roles that take a press, and those that hold a list the arrows move in.
OURS_CLICK = {"push button", "toggle button", "check box", "radio button", "page tab", "menu item", "link",
              "list item", "tree item", "combo box", "check menu item", "radio menu item"}
OURS_POINT = OURS_CLICK | {"text", "entry", "slider", "spin button", "table cell", "table row"}
OURS_LISTS = {"list box", "list", "menu", "menu bar", "table", "tree", "tree table", "page tab list"}


def draft_ours(slug: str, spec: dict) -> tuple[list[dict], list[str]]:
    """Steps from our tree alone: point at each part, press what presses, walk Tab."""
    out = Path(tempfile.gettempdir()) / f"scaffold-{slug}"
    out.mkdir(parents=True, exist_ok=True)
    app = Q.App(spec.get("story", slug), "light", 960, out)
    try:
        if not app.wid:
            raise RuntimeError("no window appeared")
        app.set_theme("light")
        time.sleep(float(spec.get("load_wait_ms", 600)) / 1000)
        nodes = [n for n in app.atspi() if n.get("w") and n.get("h") and 0 <= n.get("y", -1) < Q.HEIGHT]
        tree = app.tree()
    finally:
        app.close()
    stops = (tree[0].get("frame", {}) if tree else {}).get("tab_stop_count", 0) or 0
    named = [n for n in nodes if n.get("name")]
    point = [n for n in named if n.get("role") in OURS_POINT or {a.lower() for a in n.get("actions") or []} & {"click"}]
    seen, parts = set(), []
    for n in point:
        if n["name"] not in seen:
            seen.add(n["name"])
            parts.append(n)
    steps = [{"name": f"point at {short(n['name'])}", "do": "hover", "ours": ours_target(n, named)}
             for n in parts[:MAX_POINT]]
    for n in [n for n in parts if n.get("role") in OURS_CLICK or "click" in {a.lower() for a in n.get("actions") or []}][:MAX_CLICK]:
        step = {"name": f"press {short(n['name'])}", "do": "click", "ours": ours_target(n, named)}
        if any(w in n["name"].lower() for w in RISKY):
            step["_risky"] = True
        steps.append(step)
    if stops:
        steps.append({"name": "first Tab stop", "do": "tabstart"})
        for i in range(2, min(stops, MAX_TABS) + 1):
            steps.append({"name": f"Tab stop {i}", "do": "key", "key": "Tab"})
    if any(n.get("role") in OURS_LISTS for n in nodes):
        for k, label in (("Down", "Down moves"), ("Down", "Down again"), ("Up", "Up moves back"),
                         ("Return", "Enter picks"), ("Escape", "Escape")):
            steps.append({"name": label, "do": "key", "key": k})
    return steps, []


def render(slug: str, spec: dict, steps: list[dict], notes: list[str]) -> str:
    ours_only = spec.get("draft") == "ours-only" or spec.get("reference", slug) is None
    lines = ["# Copyright 2026 Anud Inc.", "# SPDX-License-Identifier: GPL-3.0-or-later"]
    if spec.get("reference", slug) is None:
        lines += [f"# Parity script: {slug.replace('-', ' ')}. The reference has no counterpart, so it is",
                  "# played on our side alone, for its shots, motion, focus and breakpoints."]
    else:
        lines.append(f"# Parity script: {slug.replace('-', ' ')} against the reference.")
    if ours_only:
        lines.append("# Drafted by scaffold.py --ours-only from our accessibility tree; review before relying on it.")
        if spec.get("reference", slug) is not None:
            lines.append("# Redraft with scaffold.py --all --redraft once the reference harness is served.")
    else:
        lines.append("# Drafted by scaffold.py from both accessibility trees; review before relying on it.")
    lines += [f"# note: {n}" for n in notes]
    head = {"component": slug, "reference": spec.get("reference", slug)}
    for k in ("variant", "story", "ref_root", "draft"):
        if spec.get(k):
            head[k] = spec[k]
    lines += yaml.safe_dump(head, sort_keys=False).rstrip().splitlines()
    lines.append("steps:")
    for s in steps:
        risky = s.pop("_risky", False)
        flow = yaml.safe_dump(s, default_flow_style=True, sort_keys=False, width=400).strip()
        lines.append(("  # changes data, check the order before enabling: " if risky else "  ") + f"- {flow}")
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("slug", nargs="?", help="our story's slug")
    ap.add_argument("--all", action="store_true", help="every pair in references.yaml that has no spec yet")
    ap.add_argument("--reference", help="the reference's name in the harness, if not the slug")
    ap.add_argument("--ref-root", help="CSS selector of the component's root in the reference page")
    ap.add_argument("--variant", help="the reference demo's variant, by the name its docs give it")
    ap.add_argument("--story", help="the gallery story to show ours, if not the slug (e.g. parity/<name>)")
    ap.add_argument("--write", action="store_true")
    ap.add_argument("--ours-only", action="store_true", help="draft from our tree alone (no harness needed)")
    ap.add_argument("--redraft", action="store_true", help="with --all, also replace drafts marked ours-only")
    ap.add_argument("--only", nargs="+", help="with --all, only these slugs")
    a = ap.parse_args()
    Q.ensure_display()
    Q.ensure_a11y()
    os.environ["DISPLAY"] = Q.DISPLAY
    if a.all:
        refs = yaml.safe_load((P.HERE / "references.yaml").read_text())
        if a.ours_only:
            pairs = [(slug, refs.get(slug)) for slug in Q.story_slugs()]
        else:
            pairs = list(refs.items())
        if a.only:
            pairs = [(slug, ref) for slug, ref in pairs if slug in a.only]
        todo = [(slug, ref) for slug, ref in pairs if not (P.SPECS / f"{slug}.yaml").exists()
                or (a.redraft and not a.ours_only and is_ours_draft(P.SPECS / f"{slug}.yaml"))]
        Q.log(f"drafting {len(todo)} specs")
        for slug, ref in todo:
            spec = {"reference": ref}
            if a.ours_only and ref:
                spec["draft"] = "ours-only"
            try:
                one(slug, spec, True, a.ours_only, overwrite=a.redraft and not a.ours_only)
            except Exception as e:  # noqa: BLE001
                Q.log(f"{slug}: could not draft ({str(e).splitlines()[0][:160] if str(e) else type(e).__name__})")
        return
    if not a.slug:
        ap.error("give a slug or --all")
    spec = {"reference": a.reference or a.slug}
    for k in ("ref_root", "variant", "story"):
        if getattr(a, k):
            spec[k] = getattr(a, k)
    if a.ours_only:
        spec["draft"] = "ours-only"
    one(a.slug, spec, a.write, a.ours_only)


def is_ours_draft(path: Path) -> bool:
    try:
        return (yaml.safe_load(path.read_text()) or {}).get("draft") == "ours-only"
    except (OSError, yaml.YAMLError):
        return False


def one(slug: str, spec: dict, write: bool, ours_only: bool = False, overwrite: bool = False):
    steps, notes = draft_ours(slug, spec) if ours_only else draft(slug, spec)
    text = render(slug, spec, steps, notes)
    dest = P.SPECS / f"{slug}.yaml"
    if write and (overwrite or not dest.exists()):
        dest.write_text(text)
        Q.log(f"wrote {dest.name} ({len(steps)} steps, {len(notes)} notes)")
    else:
        if write:
            Q.log(f"{dest} exists; printing the draft instead")
        print(text)


if __name__ == "__main__":
    main()
