#!/usr/bin/env python3
# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""The review notes the reports read: findings from looking at screenshots.

They are kept outside this repository. QA_REVIEW names their folder; without
it the folder is qa/review, which git ignores. With no notes the reports are
built from the results alone.
"""
from __future__ import annotations

import os
from pathlib import Path

import yaml

QA = Path(__file__).resolve().parent.parent


def review_folder() -> Path:
    return Path(os.environ.get("QA_REVIEW") or QA / "review")


def review_notes() -> dict:
    """Findings by slug, or nothing when there are no notes."""
    path = review_folder() / "notes.yaml"
    return (yaml.safe_load(path.read_text()) or {}) if path.exists() else {}
