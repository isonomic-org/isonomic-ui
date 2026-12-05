#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
"""List the references that qa/parity/references.yaml and the research
inventory ask for and that src/refs/ does not hold yet.

  python3 -I coverage.py [--repo <isonomic-ui checkout>]

Exits 1 when any mapped reference is missing; proposed ones are listed only.
"""
from __future__ import annotations

import argparse
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", help="default: the nearest folder above holding qa/parity/references.yaml")
    a = ap.parse_args()
    repo = Path(a.repo) if a.repo else next(
        (p for p in HERE.parents if (p / "qa/parity/references.yaml").exists()), HERE)
    have = {p.parent.name for p in (HERE / "src/refs").glob("*/index.*")}
    mapped = set()
    refs = repo / "qa/parity/references.yaml"
    if refs.exists():
        for line in refs.read_text().splitlines():
            m = re.match(r"^[a-z0-9-]+:\s*([a-z0-9-]+)\s*$", line)
            if m:
                mapped.add(m[1])
    proposed = set()
    tsv = repo / "qa/research/ui/components/features.tsv"
    if tsv.exists():
        for line in tsv.read_text().splitlines()[1:]:
            cells = line.split("\t")
            if cells[8] == "proposed":
                proposed.add(cells[7])
    lost = sorted(mapped - have)
    todo = sorted(proposed - have)
    print(f"{len(have)} references present; {len(lost)} mapped missing; {len(todo)} proposed to build")
    for name in lost:
        print(f"missing  {name}")
    for name in todo:
        print(f"proposed {name}")
    return 1 if lost else 0


if __name__ == "__main__":
    sys.exit(main())
