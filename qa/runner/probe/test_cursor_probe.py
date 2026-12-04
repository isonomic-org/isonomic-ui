# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Checks cursor_probe's naming without a screen, so it runs on any platform:
python3 -m unittest qa/runner/probe/test_cursor_probe.py"""
import os
import sys
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import cursor_probe as C  # noqa: E402


class Names(unittest.TestCase):
    def test_x_names_map_to_kinds(self):
        self.assertEqual(C.kind_for_x_name("pointer"), "pointing_hand")
        self.assertEqual(C.kind_for_x_name("hand2"), "pointing_hand")
        self.assertEqual(C.kind_for_x_name("xterm"), "ibeam")
        self.assertEqual(C.kind_for_x_name("col-resize"), "resize_lr")
        self.assertEqual(C.kind_for_x_name("left_ptr"), "arrow")
        self.assertIsNone(C.kind_for_x_name(""))

    def test_every_mapped_kind_is_a_known_kind(self):
        for table in (C.X_NAMES, C.WIN_IDS, C.MAC_CURSORS):
            for kind in table.values():
                self.assertIn(kind, C.KINDS)

    def test_fingerprint_is_stable_and_marked(self):
        self.assertEqual(C.fingerprint(b"abc"), C.fingerprint(b"abc"))
        self.assertTrue(C.fingerprint(b"abc").startswith("other:"))
        self.assertNotEqual(C.fingerprint(b"abc"), C.fingerprint(b"abd"))

    def test_pointer_moves_only_on_ci_machines(self):
        with mock.patch.dict(os.environ, {"QA_CURSOR_POINTER": ""}):
            self.assertFalse(C.pointer_allowed())
        with mock.patch.dict(os.environ, {"QA_CURSOR_POINTER": "1"}):
            self.assertTrue(C.pointer_allowed())


if __name__ == "__main__":
    unittest.main()
