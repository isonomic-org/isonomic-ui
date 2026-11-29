# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""Checks ax_probe's tree walk against a fake accessibility API, so it runs on any
platform: python3 -m unittest qa/runner/probe/test_ax_probe.py"""
import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import ax_probe  # noqa: E402


class El:
    def __init__(self, role, pos=None, size=None, children=(), sub=None, **attrs):
        self.a = {"AXRole": role, "AXSubrole": sub, "AXPosition": pos, "AXSize": size,
                  "AXChildren": list(children), **attrs}
        self.done = []


class FakeAX:
    def __init__(self, windows):
        self.root = El("AXApplication", AXTitle="qa-gallery", AXWindows=windows, children=windows)
        self.root.a["AXChildren"] = windows

    def trusted(self):
        return True

    def app(self, pid):
        return self.root

    def get(self, el, attr):
        return el.a.get(attr)

    def point(self, el, attr):
        return el.a.get(attr)

    def size(self, el, attr):
        return el.a.get(attr)

    def actions(self, el):
        return ["AXPress"] if el.a["AXRole"] in ("AXButton", "AXCheckBox") else []

    def perform(self, el, action):
        el.done.append(action)
        return True


def sample():
    btn = El("AXButton", (140, 228), (54, 20), AXTitle="Clear all", AXEnabled=True)
    box = El("AXCheckBox", (110, 300), (127, 35), AXTitle="Status: Paid", AXValue=1, AXEnabled=True, AXFocused=True)
    content = El("AXGroup", (100, 228), (800, 600), children=[btn, box])
    win = El("AXWindow", (100, 200), (800, 628), children=[content])
    return FakeAX([win]), btn, box


class TreeTest(unittest.TestCase):
    def test_boxes_are_relative_to_the_content_area(self):
        ax, _, _ = sample()
        nodes = {n["name"]: n for n in ax_probe.tree(ax, 1)}
        self.assertEqual((nodes["Clear all"]["x"], nodes["Clear all"]["y"]), (40, 0))
        self.assertEqual((nodes["Status: Paid"]["w"], nodes["Status: Paid"]["h"]), (127, 35))

    def test_roles_and_states_use_the_linux_names(self):
        ax, _, _ = sample()
        nodes = {n["name"]: n for n in ax_probe.tree(ax, 1)}
        self.assertEqual(nodes["Clear all"]["role"], "push button")
        paid = nodes["Status: Paid"]
        self.assertEqual(paid["role"], "check box")
        for s in ("checked", "focused", "enabled", "focusable"):
            self.assertIn(s, paid["states"])
        self.assertEqual(ax_probe.tree(ax, 1)[0]["role"], "application")

    def test_subrole_wins(self):
        self.assertEqual(ax_probe.role_name("AXRadioButton", "AXTabButton"), "page tab")
        self.assertEqual(ax_probe.role_name("AXSomethingNew", None), "somethingnew")


if __name__ == "__main__":
    unittest.main()
