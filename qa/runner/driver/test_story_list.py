# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""The story list's slugs, without a gallery:
python3 -m unittest qa/runner/driver/test_story_list.py"""
import re
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import story_list  # noqa: E402


def slugify(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-")


LIST = "\n".join([
    "a log line",
    "story\tButton\tbutton_story.rs",
    "story\tApproval card\textra/approval_card.rs",
    "story\tCommand palette\textra/command_palette.rs",
    "story\tChat screen\tscreens/chat.rs",
    "story\tparity/card",
])


class StoryList(unittest.TestCase):
    def test_files_place_each_story_and_parity_fixtures_are_left_out(self):
        rows = story_list.rows(LIST)
        self.assertEqual([r[0] for r in rows], ["Button", "Approval card", "Command palette", "Chat screen"])
        found = story_list.slugs(rows, ["approval_card", "command_palette"], 1, slugify)
        self.assertEqual(found, {"base-button": "Button", "approval-card": "Approval card",
                                 "command-palette": "Command palette"})

    def test_an_extra_story_without_its_file_shifts_nothing(self):
        # One more file in stories/extra than stories listed: by place, every
        # later story would take its neighbour's slug; by file, none does.
        rows = story_list.rows(LIST)
        found = story_list.slugs(rows, ["approval_card", "audit_log", "command_palette"], 1, slugify)
        self.assertEqual(found["approval-card"], "Approval card")
        self.assertEqual(found["command-palette"], "Command palette")

    def test_an_older_gallery_is_read_by_place(self):
        rows = story_list.rows("story\tButton\nstory\tApproval card\nstory\tChat screen\nstory\tparity/x")
        found = story_list.slugs(rows, ["approval_card"], 1, slugify)
        self.assertEqual(found, {"base-button": "Button", "approval-card": "Approval card"})
