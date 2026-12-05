# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later

"""The parity video's layout, captions and step words, without a screen.

  python3 -m unittest qa/parity/test_video.py
"""
import sys
import unittest
from pathlib import Path

import yaml

sys.path.insert(0, str(Path(__file__).resolve().parent))
import video as V  # noqa: E402

AGENTIC = ["chat-thread", "tool-call-card", "streamed-answer", "prompt-composer", "model-picker"]
ACTIONS = {"click", "dblclick", "hover", "press", "release", "scroll", "key", "type", "tabstart", "wait"}


class Layout(unittest.TestCase):
    def test_halves_under_the_caption(self):
        lay = V.layout(1920, 1080, top=28, caption_h=96)
        self.assertEqual(lay["caption"], {"x": 0, "y": 28, "w": 1920, "h": 96})
        self.assertEqual(lay["ref"], {"x": 0, "y": 124, "w": 960, "h": 956})
        self.assertEqual(lay["ours"], {"x": 960, "y": 124, "w": 960, "h": 956})

    def test_odd_width_gives_ours_the_extra_pixel(self):
        lay = V.layout(1281, 800, top=0)
        self.assertEqual(lay["ref"]["w"] + lay["ours"]["w"], 1281)
        self.assertEqual(lay["ours"]["x"], lay["ref"]["w"])


class Captions(unittest.TestCase):
    def test_srt_times(self):
        self.assertEqual(V.srt_time(0), "00:00:00,000")
        self.assertEqual(V.srt_time(3723.4567), "01:02:03,457")
        self.assertEqual(V.srt_time(-1), "00:00:00,000")

    def test_cues_run_until_the_next(self):
        cues = [{"t": 0.0, "top": "1/5 Chat thread", "main": "At rest"},
                {"t": 2.5, "top": "", "main": "Step 1"}]
        out = V.srt(cues, 4.0)
        self.assertIn("1\n00:00:00,000 --> 00:00:02,500\n1/5 Chat thread\nAt rest\n", out)
        self.assertIn("2\n00:00:02,500 --> 00:00:04,000\nStep 1\n", out)

    def test_a_cue_never_ends_before_it_starts(self):
        out = V.srt([{"t": 5.0, "top": "", "main": "Done"}], 5.0)
        self.assertIn("00:00:05,000 --> 00:00:05,500", out)


class Words(unittest.TestCase):
    def test_describe(self):
        self.assertEqual(V.describe({"do": "click", "ours": {"name": "Retry"}}), "click “Retry”")
        self.assertEqual(V.describe({"do": "key", "key": ["Down", "Return"]}), "key Down Return")
        self.assertEqual(V.describe({"do": "wait", "seconds": 2}), "wait 2 s for the motion")
        self.assertEqual(V.describe({"do": "type", "text": "hi"}), "type “hi”")

    def test_summary_table(self):
        md = V.summary_md([{"slug": "card", "phase": "steps", "name": "open", "ref_ok": True, "ref_note": "",
                            "ours_ok": False, "ours_note": "nothing on screen"}])
        self.assertIn("| card | steps | open | ok | no: nothing on screen |", md)


class Specs(unittest.TestCase):
    def test_every_agentic_spec_plays(self):
        for slug in AGENTIC:
            spec = yaml.safe_load((V.SPECS / f"{slug}.yaml").read_text())
            self.assertTrue(spec["steps"], slug)
            kinds = {s["do"] for s in spec["steps"]}
            self.assertLessEqual(kinds, ACTIONS, slug)
            # Every component's video walks the keyboard and lets motion run.
            self.assertTrue(kinds & {"key", "tabstart"}, slug)
            for s in spec["steps"]:
                if s["do"] in ("click", "hover", "scroll"):
                    self.assertIn("ours", s, f"{slug}: {s['name']}")
                    self.assertIn("ref", s, f"{slug}: {s['name']}")


if __name__ == "__main__":
    unittest.main()
