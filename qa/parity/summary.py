#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Write qa/parity/REPORT.md: every component's parity diff score and QA
verdicts, worst first.

  python3 parity/summary.py [--stories FILE] [--parity DIR] [--qa DIR] [--out FILE] [--note TEXT]

--stories is the story list (`qa-runner -- list`, one slug per line); without
it the gallery is asked. --parity is a parity.py output directory
(compare.json per slug, theme and width), --qa a qa-runner output directory
(results.json per slug).

The diff score of a component is the share of its pixels that differ from
the reference (diff.pixels, CIEDE2000 outside text and antialiased edges),
averaged over the look at rest and every judged step, at every theme and
width it was played at, in per cent, with the number of judged comparisons
that failed beside it. A component without a
reference, or whose reference was not served, has no score; it is ranked by
its QA findings instead (fails, then warnings, then controls missing a cursor,
hover or pressed state).
"""
from __future__ import annotations

import argparse
import json
import statistics
import sys
from pathlib import Path

import yaml

HERE = Path(__file__).resolve().parent
QA = HERE.parent
CHECKS = ["C1", "C2", "C3", "C4", "C5", "C6", "C7", "C8", "C9", "C10", "C11"]
MARK = {"pass": "ok", "warn": "warn", "fail": "FAIL", "info": "info", None: "-"}


def stories(path: str | None) -> list[str]:
    if path:
        return [s.strip() for s in Path(path).read_text().splitlines() if s.strip() and not s.startswith("parity/")]
    sys.path.insert(0, str(QA / "runner/driver"))
    import qa_driver as Q
    return Q.story_slugs()


def spec_of(slug: str) -> dict | None:
    p = HERE / "specs" / f"{slug}.yaml"
    return (yaml.safe_load(p.read_text()) or {}) if p.exists() else None


def script_of(slug: str) -> dict | None:
    p = QA / "scripts" / f"{slug}.yaml"
    return (yaml.safe_load(p.read_text()) or {}) if p.exists() else None


def variants(slug: str) -> list[str]:
    """The slug's spec and its variant specs (card, card-headers)."""
    out = []
    for p in sorted((HERE / "specs").glob(f"{slug}*.yaml")):
        spec = yaml.safe_load(p.read_text()) or {}
        if p.stem == slug or (spec.get("variant") and p.stem.startswith(slug + "-")):
            out.append(p.stem)
    return out


def parity_score(parity: Path | None, names: list[str]) -> dict | None:
    if parity is None:
        return None
    fracs, failed, judged, runs = [], 0, 0, 0
    for name in names:
        for cmp_path in sorted((parity / name).glob("*/compare.json")):
            data = json.loads(cmp_path.read_text())
            if data.get("reference", "") is None:
                continue
            runs += 1
            for c in [(data.get("initial") or {}).get("checks")] + [st.get("checks") for st in data.get("steps", [])]:
                c = c or {}
                if not c:
                    continue
                judged += 1
                failed += c.get("status") == "fail"
                frac = (c.get("pixels") or {}).get("frac")
                if frac is not None:
                    fracs.append(frac)
    if not runs:
        return None
    return {"score": round(statistics.mean(fracs) * 100, 2) if fracs else None, "failed": failed,
            "judged": judged, "runs": runs}


def qa_result(qa: Path | None, slug: str) -> dict | None:
    if qa is None:
        return None
    p = qa / slug / "results.json"
    return json.loads(p.read_text()) if p.exists() else None


def row(slug: str, refs: dict, parity: Path | None, qa: Path | None) -> dict:
    spec, script = spec_of(slug), script_of(slug)
    names = variants(slug)
    res = qa_result(qa, slug)
    checks = (res or {}).get("checks", {})
    statuses = {c: (checks.get(c) or {}).get("status") for c in CHECKS}
    c5 = checks.get("C5") or {}
    gaps = {k: len(c5.get(k) or []) for k in ("no_cursor", "no_hover", "no_pressed")}
    ref = spec.get("reference", slug) if spec else refs.get(slug)
    return {"slug": slug, "reference": ref, "spec": bool(spec), "spec_steps": len((spec or {}).get("steps") or []),
            "draft": (spec or {}).get("draft"), "variants": len(names), "script": bool(script),
            "script_steps": len((script or {}).get("steps") or []), "parity": parity_score(parity, names),
            "qa": statuses if res else None, "gaps": gaps if res else None,
            "fails": sum(1 for v in statuses.values() if v == "fail"),
            "warns": sum(1 for v in statuses.values() if v == "warn"),
            "steps_failed": sum(1 for s in (res or {}).get("steps", []) if not s.get("pass")),
            "missing": {k: c5.get(k) or [] for k in ("no_cursor", "no_hover", "no_pressed")},
            "notes": {c: (checks.get(c) or {}).get("note", "") for c in ("C5", "C7") if checks.get(c)}}


def worst_first(r: dict):
    p = r["parity"] or {}
    g = r["gaps"] or {}
    return (-(p.get("score") or -1), -p.get("failed", 0), -r["fails"], -r["warns"], -r["steps_failed"],
            -sum(g.values()), r["slug"])


def render(rows: list[dict], note: str) -> str:
    n = len(rows)
    with_ref = [r for r in rows if r["reference"]]
    scored = [r for r in rows if r["parity"] and r["parity"]["score"] is not None]
    ran = [r for r in rows if r["qa"]]
    lines = ["# Parity and QA report", "",
             "Written by `qa/parity/summary.py`. Every component of the gallery, worst first: by parity",
             "diff score where the reference was played, then by QA findings.", ""]
    if note:
        lines += [note, ""]
    lines += ["## Counts", "", "| | Count |", "| --- | ---: |",
              f"| Components (gallery stories) | {n} |",
              f"| With a parity spec | {sum(r['spec'] for r in rows)} |",
              f"| With a behaviour script | {sum(r['script'] for r in rows)} |",
              f"| Mapped to a reference | {len(with_ref)} |",
              f"| Of those, spec still drafted from our side only | {sum(1 for r in with_ref if r['draft'] == 'ours-only')} |",
              f"| No reference counterpart (spec plays our side alone) | {n - len(with_ref)} |",
              f"| With a parity diff score from this run | {len(scored)} |",
              f"| QA checks run in this run | {len(ran)} |"]
    if ran:
        for c in CHECKS:
            st = [r["qa"].get(c) for r in ran]
            lines.append(f"| {c}: pass / warn / fail / not run | {st.count('pass')} / {st.count('warn')} / "
                         f"{st.count('fail')} / {sum(1 for s in st if s in (None, 'info'))} |")
        gaps = [r["gaps"] for r in ran]
        lines.append(f"| Controls keeping the arrow cursor (C5) | {sum(g['no_cursor'] for g in gaps)} |")
        lines.append(f"| Controls with no visible hover state (C5) | {sum(g['no_hover'] for g in gaps)} |")
        lines.append(f"| Controls with no visible pressed state (C5) | {sum(g['no_pressed'] for g in gaps)} |")
        lines.append(f"| Scripted steps that failed | {sum(r['steps_failed'] for r in ran)} |")
    lines += ["", "## Components, worst first", "",
              "Score: share of pixels that differ from the reference, in per cent (failed steps / judged steps).",
              "QA: C1 to C11 in order (ok, warn, FAIL, info, - for not run). Gaps: controls without a cursor /",
              "hover / pressed state.", "",
              "| # | Component | Reference | Spec steps | Script steps | Score | QA | Failed steps | Gaps |",
              "| ---: | --- | --- | ---: | ---: | --- | --- | ---: | --- |"]
    for i, r in enumerate(sorted(rows, key=worst_first), 1):
        p = r["parity"]
        if p and p["score"] is not None:
            score = f"{p['score']:.2f}% ({p['failed']}/{p['judged']})"
        elif not r["reference"]:
            score = "no reference"
        else:
            score = "not played"
        qa = " ".join(MARK.get(r["qa"].get(c), "?") for c in CHECKS) if r["qa"] else "not run"
        g = r["gaps"]
        gaps = f"{g['no_cursor']} / {g['no_hover']} / {g['no_pressed']}" if g else "-"
        lines.append(f"| {i} | {r['slug']} | {r['reference'] or '-'} | {r['spec_steps']} | {r['script_steps']} | "
                     f"{score} | {qa} | {r['steps_failed'] if r['qa'] else '-'} | {gaps} |")
    lacking = [r for r in sorted(rows, key=worst_first) if r["qa"] and any(r["missing"].values())]
    if lacking:
        lines += ["", "## Controls missing a cursor, hover or pressed state", "",
                  "From C5: every interactive element needs a pointer cursor and a visible hover and pressed",
                  "state. Up to six controls are named per gap.", "",
                  "| Component | Arrow cursor | No hover state | No pressed state |", "| --- | --- | --- | --- |"]
        for r in lacking:
            cells = []
            for k in ("no_cursor", "no_hover", "no_pressed"):
                names = list(dict.fromkeys(r["missing"][k]))
                cell = ", ".join(n.replace("|", "/") for n in names[:6])
                cells.append(cell + (f" and {len(names) - 6} more" if len(names) > 6 else "") or "-")
            lines.append(f"| {r['slug']} | " + " | ".join(cells) + " |")
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--stories")
    ap.add_argument("--parity")
    ap.add_argument("--qa")
    ap.add_argument("--out", default=str(HERE / "REPORT.md"))
    ap.add_argument("--note", default="", help="a paragraph on how this run was made")
    a = ap.parse_args()
    refs = yaml.safe_load((HERE / "references.yaml").read_text()) or {}
    rows = [row(s, refs, Path(a.parity) if a.parity else None, Path(a.qa) if a.qa else None)
            for s in stories(a.stories)]
    Path(a.out).write_text(render(rows, a.note))
    print(f"wrote {a.out}: {len(rows)} components", file=sys.stderr)


if __name__ == "__main__":
    main()
