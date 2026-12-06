#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
"""Coverage report: every component, the story that tests it and how far.

  coverage.py                                  print the report (Markdown)
  coverage.py --no-parity --out qa/coverage.md write the copy kept in the repository
  coverage.py --check                          exit 1 unless every component is covered
  coverage.py --results all/                   add a run's verdicts: one sub-folder per machine,
                                               each with <slug>/results.json (the CI artifacts)
  coverage.py --json coverage.json             also write the rows as JSON
  coverage.py --no-parity                      leave the parity specs out, present or not

The committed qa/coverage.md is written without the parity specs, so it is the
same whether or not a local copy of them exists: always regenerate it with
`--no-parity`. The plan job of the Component QA workflow compares the two.

The inventory is read from the sources, so it needs no build and no screen:

- every module of `crates/component` (lib.rs), and the pieces of the modules
  listed under `pieces:` in qa/coverage.yaml (the data grid's header, rows,
  cells, resize bands and so on, each one of them);
- every component file of `crates/extra`;
- every gallery story, from `crates/gallery/src/gallery.rs` and the story
  files' titles, with the component modules each story's code uses.

A component is covered when a story shows it. Every story gets C1 to C12 on
every machine of the Component QA workflow, C12 being the interaction states
(hover, pressed, cursor, focus, disabled, keyboard), so a covered component
has all of them; its own script (qa/scripts) and parity spec (PARITY_SPECS)
add the stated behaviour and the side-by-side checks. Modules that draw
nothing (theme, history, sizing and the like) are listed under `exempt:` in
qa/coverage.yaml with the reason, and are not counted.
"""
from __future__ import annotations

import argparse
import json
import os
import re
import sys
from pathlib import Path

import yaml

QA = Path(__file__).resolve().parent.parent
REPO = QA.parent
BASE = REPO / "crates/component/src"
EXTRA = REPO / "crates/extra/src"
STORIES = REPO / "crates/gallery/src/stories"
GALLERY_RS = REPO / "crates/gallery/src/gallery.rs"
CONFIG = QA / "coverage.yaml"
# Parity specs are an optional input; without them the report leaves parity out.
SPECS = Path(os.environ.get("PARITY_SPECS") or QA / "parity/specs")
# False with --no-parity: the report is written as if there were no specs.
USE_SPECS = True
FACETS = ("hover", "pressed", "cursor", "focus", "disabled", "keyboard")
CHECKS = ["C1", "C2", "C3", "C4", "C5", "C6", "C8", "C9", "C10", "C12"]
MARK = {"pass": "✅", "warn": "⚠️", "fail": "❌", "info": "ℹ️", "n/a": "–", None: "·"}


def slugify(name: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


# ---------------------------------------------------------------- inventory


def base_modules() -> list[str]:
    lib = (BASE / "lib.rs").read_text()
    return sorted(set(re.findall(r"^\s*(?:pub(?:\(crate\))?\s+)?mod\s+([a-z0-9_]+)\s*;", lib, re.M)))


def extra_components() -> list[str]:
    return sorted(p.stem for p in EXTRA.glob("*.rs") if p.stem not in ("lib", "common", "mod"))


def story_types() -> dict[str, dict]:
    """Story type name -> {title, file, source} for every base story."""
    out = {}
    for p in STORIES.rglob("*.rs"):
        rel = p.relative_to(STORIES).parts
        if rel[0] in ("extra", "screens"):
            continue
        text = p.read_text(errors="replace")
        for m in re.finditer(r"impl\s+(?:[\w:]+::)?Story\s+for\s+(\w+)\s*\{(.{0,400}?)fn title\(\)\s*->\s*&'static str\s*"
                             r"\{\s*\"([^\"]+)\"", text, re.S):
            src = text
            if len(rel) > 1:
                # A story kept in its own folder: the whole folder is its code.
                src = "\n".join(q.read_text(errors="replace") for q in p.parent.glob("*.rs"))
            out[m[1]] = {"title": m[3], "file": str(p.relative_to(REPO)), "source": src}
    return out


def base_stories() -> list[dict]:
    """The gallery's own stories, in gallery order, with the component modules each uses."""
    types = story_types()
    order = re.findall(r"StoryContainer::panel::<(\w+)>", GALLERY_RS.read_text())
    out = []
    for t in order:
        info = types.get(t)
        if info is None:
            continue
        out.append({"slug": "base-" + slugify(info["title"]), "title": info["title"], "file": info["file"],
                    "uses": modules_used(info["source"]), "stem": Path(info["file"]).stem.removesuffix("_story")})
    return out


def modules_used(src: str) -> set[str]:
    """Component modules a story names: `component::x`, and `x::` inside `use ...component::{...}`."""
    used = set(re.findall(r"component::([a-z_][a-z0-9_]*)", src))
    for block in re.findall(r"component::\{(.*?)\};", src, re.S):
        used |= set(re.findall(r"\b([a-z_][a-z0-9_]*)::", block))
    return used


def load_config() -> dict:
    return yaml.safe_load(CONFIG.read_text()) if CONFIG.exists() else {}


def have_specs() -> bool:
    return USE_SPECS and SPECS.is_dir()


def specs_for(slug: str) -> list[str]:
    if not have_specs():
        return []
    return sorted(p.stem for p in SPECS.glob("*.yaml") if p.stem == slug or p.stem.startswith(slug + "-"))


def inventory() -> list[dict]:
    cfg = load_config()
    exempt = cfg.get("exempt") or {}
    overrides = cfg.get("stories") or {}
    pieces = cfg.get("pieces") or {}
    notes = cfg.get("notes") or {}
    stories = base_stories()
    by_slug = {s["slug"]: s for s in stories}
    rows = []

    def stories_for(module: str, piece: str | None = None) -> list[str]:
        key = f"{module}/{piece}" if piece else module
        if key in overrides:
            return list(overrides[key])
        name = piece or module
        direct = [s["slug"] for s in stories if s["stem"] == name]
        if direct:
            return direct
        if piece:
            # A piece is shown by the stories of its module.
            return stories_for(module)
        return [s["slug"] for s in stories if module in s["uses"]]

    for m in base_modules():
        if m in exempt:
            rows.append({"component": m, "crate": "component", "kind": "exempt", "reason": exempt[m], "stories": []})
            continue
        rows.append({"component": m, "crate": "component", "kind": "component", "stories": stories_for(m),
                     "parts": notes.get(m)})
        for piece, what in (pieces.get(m) or {}).items():
            rows.append({"component": f"{m}/{piece}", "crate": "component", "kind": "piece", "parts": what,
                         "stories": stories_for(m, piece)})
    for c in extra_components():
        slug = c.replace("_", "-")
        has = (STORIES / "extra" / f"{c}.rs").exists()
        rows.append({"component": c, "crate": "extra", "kind": "component", "stories": [slug] if has else []})
    known = set(by_slug) | {p.stem.replace("_", "-") for p in (STORIES / "extra").glob("*.rs")}
    unknown = sorted({s for v in overrides.values() for s in v} - known)
    if unknown:
        # A story renamed or removed: say so rather than quietly losing coverage.
        print("qa/coverage.yaml names stories that do not exist: " + ", ".join(unknown), file=sys.stderr)
    for r in rows:
        r["stories"] = [s for s in r["stories"] if s in known]
        r["scripts"] = [s for s in r["stories"] if (QA / "scripts" / f"{s}.yaml").exists()]
        r["specs"] = [x for s in r["stories"] for x in specs_for(s)]
        r["covered"] = r["kind"] == "exempt" or bool(r["stories"])
    return rows


# ---------------------------------------------------------------- results


def load_results(root: Path | None) -> dict[str, dict[str, dict]]:
    """machine -> slug -> results.json, from a folder of per-machine output folders."""
    if root is None or not root.exists():
        return {}
    out: dict[str, dict[str, dict]] = {}
    for p in sorted(root.rglob("results.json")):
        slug = p.parent.name
        machine = p.parent.parent.relative_to(root).parts[0] if p.parent.parent != root else "run"
        # The shards of one platform are one machine: qa-linux-3 is linux.
        machine = re.sub(r"^(linux|windows)-\d+$", r"\1", machine.removeprefix("qa-"))
        try:
            out.setdefault(machine, {})[slug] = json.loads(p.read_text())
        except json.JSONDecodeError:
            continue
    return out


def worst(values) -> str | None:
    order = {None: -1, "n/a": 0, "info": 1, "pass": 2, "warn": 3, "fail": 4}
    vals = [v for v in values if v is not None]
    return max(vals, key=lambda v: order.get(v, 0)) if vals else None


def tested(row: dict, results: dict) -> dict:
    """Per check and per C12 facet, the worst status over the row's stories and every machine."""
    checks, facets, machines = {}, {}, set()
    for machine, by_slug in results.items():
        for s in row["stories"]:
            res = by_slug.get(s)
            if not res:
                continue
            machines.add(machine)
            for c in CHECKS:
                checks[c] = worst([checks.get(c), (res.get("checks", {}).get(c) or {}).get("status")])
            for f in FACETS:
                st = ((res.get("interaction") or {}).get("facets", {}).get(f) or {}).get("status")
                facets[f] = worst([facets.get(f), st])
    return {"checks": checks, "facets": facets, "machines": sorted(machines)}


# ---------------------------------------------------------------- report


def report(rows: list[dict], results: dict) -> str:
    counted = [r for r in rows if r["kind"] != "exempt"]
    covered = [r for r in counted if r["covered"]]
    pct = 100.0 * len(covered) / max(1, len(counted))
    scripted = sum(1 for r in counted if r["scripts"])
    parity = sum(1 for r in counted if r["specs"])
    lines = [
        "# Component test coverage",
        "",
        "Written by `qa/report/coverage.py`; do not edit by hand. Every story runs C1 to C12 on every",
        "machine of the Component QA workflow (`.github/workflows/component-qa.yml`): the cloud Mac",
        "runners, Linux and Windows. C12 is the interaction check: hover, pressed, cursor, focus,",
        "disabled and keyboard for every interactive part, data grid rows, cells and headers included.",
        "",
        f"- Components and pieces: {len(counted)} ({len(rows) - len(counted)} modules exempt: they draw nothing)",
        f"- Covered by a story, so by C1 to C12: **{len(covered)} of {len(counted)} ({pct:.0f}%)**",
        f"- With their own script (C4, C5): {scripted}",
    ]
    if have_specs():
        lines.append(f"- With a parity spec: {parity}")
    if results:
        lines.append(f"- Results from: {', '.join(sorted(results))}")
    if results:
        lines += ["", "Marks: ✅ pass, ⚠️ warning to review, ❌ fail, ℹ️ not judged, – nothing to test,",
                  "· not run on any machine.", ""]
        lines += table_with_results(counted, results)
    else:
        lines += ["", "Tests: C1–C12 run on the story in every Component QA run; S, its own script"
                  + ("; P, a parity spec." if have_specs() else "."),
                  "The run's own copy of this report, with each check's and each C12",
                  "facet's verdict on every machine, is `coverage.md` in the run's summary.", ""]
        lines += static_tables(counted)
    exempt = [r for r in rows if r["kind"] == "exempt"]
    if exempt:
        lines += ["", "## Exempt modules", "", "| Module | Why |", "|---|---|"]
        lines += [f"| {r['component']} | {r['reason']} |" for r in exempt]
    return "\n".join(lines) + "\n"


def tests_cell(r: dict) -> str:
    if not r["covered"]:
        return "❌ no story"
    return " ".join(["C1–C12"] + (["S"] if r["scripts"] else []) + (["P"] if r["specs"] else []))


def static_tables(counted: list[dict]) -> list[str]:
    """Without results: one table per crate, kept short."""
    base = [r for r in counted if r["crate"] == "component"]
    extra = [r for r in counted if r["crate"] == "extra"]
    lines = ["## crates/component", "", "| Component | Story | Tests |", "|---|---|---|"]
    for r in base:
        name = r["component"] + (f" ({r['parts']})" if r["kind"] == "piece" and r.get("parts") else "")
        stories = ", ".join(r["stories"][:3]) + (" …" if len(r["stories"]) > 3 else "")
        lines.append(f"| {name} | {stories} | {tests_cell(r)} |")
    lines += ["", "## crates/extra", "", "Each component's story has its name, with `-` for `_`.", "",
              "| Component | Tests |", "|---|---|"]
    lines += [f"| {r['component']} | {tests_cell(r)} |" for r in extra]
    notes = [r for r in base if r["kind"] == "component" and r.get("parts")]
    if notes:
        lines += ["", "## Notes", ""] + [f"- {r['component']}: {r['parts']}" for r in notes]
    return lines


def table_with_results(counted: list[dict], results: dict) -> list[str]:
    head = ["Component", "Story", "Tests", "C1–C11"] + [f.capitalize() for f in FACETS] + ["Machines"]
    lines = ["| " + " | ".join(head) + " |", "|" + "---|" * len(head)]
    for r in counted:
        t = tested(r, results)
        stories = ", ".join(r["stories"][:3]) + (" …" if len(r["stories"]) > 3 else "")
        name = r["component"] + (f" ({r['parts']})" if r["kind"] == "piece" and r.get("parts") else "")
        if not r["covered"]:
            cells = [name, "", tests_cell(r), "❌"] + ["❌"] * len(FACETS) + [""]
        else:
            auto = MARK[worst(t["checks"].get(c) for c in CHECKS if c != "C12")]
            cells = [name, stories, tests_cell(r), auto, *(MARK[t["facets"].get(f)] for f in FACETS),
                     ", ".join(t["machines"])]
        lines.append("| " + " | ".join(cells) + " |")
    return lines


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--out")
    ap.add_argument("--json")
    ap.add_argument("--results")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--no-parity", action="store_true")
    a = ap.parse_args()
    if a.no_parity:
        global USE_SPECS
        USE_SPECS = False
    rows = inventory()
    results = load_results(Path(a.results)) if a.results else {}
    text = report(rows, results)
    if a.out:
        Path(a.out).write_text(text, encoding="utf-8")
    elif not a.check:
        sys.stdout.write(text)
    if a.json:
        Path(a.json).write_text(json.dumps(rows, indent=1), encoding="utf-8")
    missing = [r["component"] for r in rows if not r["covered"]]
    if a.check:
        if missing:
            print(f"{len(missing)} component(s) have no story, so no QA: " + ", ".join(missing), file=sys.stderr)
            return 1
        print(f"every one of {sum(1 for r in rows if r['kind'] != 'exempt')} components and pieces has a story")
    return 0


if __name__ == "__main__":
    sys.exit(main())
