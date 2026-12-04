#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
"""The machines the component QA workflow runs on, and a guard on them.

  runners.py machines [--first]     the self-hosted machines as a JSON list: the
                                    repository variable QA_RUNNERS (env MACHINES)
                                    if set, else machines.json, the cloud Mac fleet
  runners.py check                  fail if a QA workflow would use GitHub's macOS
                                    machines, or a listed machine is not self-hosted

Every macOS job runs on the project's own cloud Mac runners, which cost no
Actions minutes. Linux and Windows run on GitHub's machines (free for a
public repository) unless a self-hosted machine for them is listed.
"""
from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
WORKFLOWS = [REPO / ".github/workflows/component-qa.yml", REPO / ".github/workflows/qa.yml"]
HOSTED_MAC = re.compile(r"runs-on:\s*\[?\s*['\"]?macos-", re.I)


def machines() -> list[dict]:
    raw = (os.environ.get("MACHINES") or "").strip()
    if raw and raw != "[]":
        return json.loads(raw)
    return json.loads((HERE / "machines.json").read_text())


def problems(listed: list[dict]) -> list[str]:
    out = []
    for m in listed:
        labels = m.get("labels") or []
        if "self-hosted" not in labels:
            out.append(f"machine {m.get('name')!r} is not self-hosted: {labels}")
        if not m.get("name") or m.get("os") not in ("macos", "linux", "windows"):
            out.append(f"machine {m!r} needs a name and an os of macos, linux or windows")
    for wf in WORKFLOWS:
        if not wf.exists():
            continue
        for n, line in enumerate(wf.read_text().splitlines(), 1):
            if HOSTED_MAC.search(line):
                out.append(f"{wf.relative_to(REPO)}:{n} uses GitHub's macOS machines; use the project's Mac runners")
    return out


def main(argv: list[str]) -> int:
    cmd = argv[1] if len(argv) > 1 else ""
    listed = machines()
    if cmd == "machines":
        print(json.dumps(listed[:1] if "--first" in argv else listed))
        return 0
    if cmd == "check":
        bad = problems(listed)
        for b in bad:
            print("::error::" + b)
        if not bad:
            print(f"{len(listed)} self-hosted machine(s); no QA job uses GitHub's macOS machines")
        return 1 if bad else 0
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
