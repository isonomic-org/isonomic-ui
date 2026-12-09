# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""The QA gallery's story list (`qa-gallery --list`), as slug -> story name.

Each line is `story<TAB>name<TAB>file`, the file being the story's file under
the gallery's `src/stories/`. The parity fixtures come last, prefixed
`parity/`; they are not stories of the gallery.
"""
from __future__ import annotations

from pathlib import PurePosixPath

PARITY = "parity/"


def rows(stdout: str) -> list[list[str]]:
    """The listed stories, as [name] or [name, file], parity fixtures left out."""
    out = [line.split("\t")[1:] for line in stdout.splitlines() if line.startswith("story\t")]
    return [row for row in out if row and not row[0].startswith(PARITY)]


def slugs(rows: list[list[str]], extra_stems: list[str], screens: int, slugify) -> dict[str, str]:
    """slug -> name: `base-<name>` for the gallery's own stories, the file's
    name for a story of `stories/extra`, screens left out.

    With files listed, each story is placed by its file, so a story added,
    moved or without a file never shifts the others. An older gallery lists
    names only; then base stories come first, one story per file in
    `stories/extra` in file-name order, then the screens.
    """
    found: dict[str, str] = {}
    if rows and all(len(row) > 1 for row in rows):
        for name, file in ((row[0], row[1]) for row in rows):
            if file.startswith("screens/"):
                continue
            if file.startswith("extra/"):
                found[PurePosixPath(file).stem.replace("_", "-")] = name
            else:
                found["base-" + slugify(name)] = name
        return found
    names = [row[0] for row in rows]
    names = names[: len(names) - screens]
    split = len(names) - len(extra_stems)
    for name in names[:split]:
        found["base-" + slugify(name)] = name
    for stem, name in zip(extra_stems, names[split:]):
        found[stem.replace("_", "-")] = name
    return found
