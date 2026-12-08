# Copyright 2026 Anud Inc.
# SPDX-License-Identifier: GPL-3.0-or-later
"""Tests for the optional inputs of the QA tools.

The parity specs (PARITY_SPECS) and the review notes and issue list
(QA_REVIEW) are optional. Every tool has to work with them and
without them, and qa/ci/reference.sh has to say so when a checkout that
should hold them does not.

The tests of the report tools read YAML and are skipped, by name, where the
YAML module is not installed; the others need only Python and bash. A machine
with the module (the workflow installs it) runs all of them.
"""
from __future__ import annotations

import importlib
import json
import os
import socket
import subprocess
import sys
import tempfile
import time
import unittest
from pathlib import Path
from unittest import mock

CI = Path(__file__).resolve().parent
QA = CI.parent
sys.path.insert(0, str(CI))
sys.path.insert(0, str(QA / "report"))
sys.path.insert(0, str(QA / "runner"))
import plan  # noqa: E402
import retest  # noqa: E402

try:
    import coverage  # noqa: E402
    import review  # noqa: E402
except ModuleNotFoundError as missing:
    # Only the YAML module may be absent; anything else is a real failure.
    if missing.name != "yaml":
        raise
    coverage = review = None

needs_yaml = unittest.skipIf(coverage is None, "the YAML module is not installed")


def with_env(module, **env):
    """`module` loaded again as it reads this environment at import."""
    with mock.patch.dict(os.environ, env):
        for name in ("PARITY_SPECS", "QA_REVIEW"):
            if name not in env:
                os.environ.pop(name, None)
        return importlib.reload(module)


@needs_yaml
class ReviewNotes(unittest.TestCase):
    def test_no_folder_gives_no_notes(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.dict(os.environ, {"QA_REVIEW": str(Path(d) / "absent")}):
            self.assertEqual(review.review_notes(), {})

    def test_an_empty_file_gives_no_notes(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.dict(os.environ, {"QA_REVIEW": d}):
            (Path(d) / "notes.yaml").write_text("")
            self.assertEqual(review.review_notes(), {})

    def test_notes_are_read_from_the_named_folder(self):
        with tempfile.TemporaryDirectory() as d, mock.patch.dict(os.environ, {"QA_REVIEW": d}):
            (Path(d) / "notes.yaml").write_text("card:\n- {check: C2, status: known, note: wraps}\n")
            self.assertEqual(review.review_notes(), {"card": [{"check": "C2", "status": "known", "note": "wraps"}]})

    def test_unset_falls_back_to_the_ignored_folder(self):
        with mock.patch.dict(os.environ):
            os.environ.pop("QA_REVIEW", None)
            self.assertEqual(review.review_folder(), QA / "review")
        with mock.patch.dict(os.environ, {"QA_REVIEW": ""}):
            self.assertEqual(review.review_folder(), QA / "review")


@needs_yaml
class CoverageSpecs(unittest.TestCase):
    def tearDown(self):
        with_env(coverage)

    def test_without_specs_the_report_leaves_parity_out(self):
        with tempfile.TemporaryDirectory() as d:
            cov = with_env(coverage, PARITY_SPECS=str(Path(d) / "absent"))
            self.assertEqual(cov.specs_for("card"), [])
            text = cov.report(cov.inventory(), {})
        self.assertNotIn("parity spec", text)
        self.assertNotIn(" P |", text)
        # That is the report kept in the repository.
        self.assertEqual(text, (QA / "coverage.md").read_text(encoding="utf-8"))

    def test_with_specs_the_report_counts_and_marks_them(self):
        with tempfile.TemporaryDirectory() as d:
            for name in ("card", "card-headers", "cardinal", "base-button"):
                (Path(d) / f"{name}.yaml").write_text("steps: []\n")
            cov = with_env(coverage, PARITY_SPECS=d)
            self.assertEqual(cov.specs_for("card"), ["card", "card-headers"])
            rows = cov.inventory()
            text = cov.report(rows, {})
        marked = {r["component"] for r in rows if r["specs"]}
        self.assertIn("card", marked)
        self.assertIn(f"- With a parity spec: {len(marked)}", text)
        self.assertIn("P, a parity spec.", text)
        self.assertRegex(text, r"\| card \| C1–C12( S)? P \|")

    def test_no_parity_leaves_present_specs_out(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "card.yaml").write_text("steps: []\n")
            out = Path(d) / "coverage.md"
            cov = with_env(coverage, PARITY_SPECS=d)
            with mock.patch.object(sys, "argv", ["coverage.py", "--no-parity", "--out", str(out)]):
                self.assertEqual(cov.main(), 0)
            self.assertEqual(cov.specs_for("card"), [])
            # With the specs present it is still the report kept in the repository.
            self.assertEqual(out.read_text(encoding="utf-8"), (QA / "coverage.md").read_text(encoding="utf-8"))

    def test_unset_falls_back_to_the_ignored_folder(self):
        self.assertEqual(with_env(coverage).SPECS, QA / "parity/specs")
        self.assertEqual(with_env(coverage, PARITY_SPECS="").SPECS, QA / "parity/specs")


class PlanSpecs(unittest.TestCase):
    def tearDown(self):
        with_env(plan)

    def parity(self, specs: str) -> str:
        done = subprocess.run([sys.executable, "-I", str(CI / "plan.py"), "parity"], input="card tabs base-button",
                              env={**os.environ, "PARITY_SPECS": specs}, capture_output=True, text=True, check=True)
        return done.stdout.strip()

    def test_only_stories_with_a_spec_get_a_parity_run(self):
        with tempfile.TemporaryDirectory() as d:
            (Path(d) / "card.yaml").write_text("steps: []\n")
            (Path(d) / "base-button.yaml").write_text("steps: []\n")
            self.assertEqual(self.parity(d), "card base-button")

    def test_without_specs_no_story_gets_one(self):
        with tempfile.TemporaryDirectory() as d:
            self.assertEqual(self.parity(str(Path(d) / "absent")), "")

    def test_unset_falls_back_to_the_ignored_folder(self):
        self.assertEqual(with_env(plan).SPECS, QA / "parity/specs")
        self.assertEqual(with_env(plan, PARITY_SPECS="/other").SPECS, Path("/other"))


class Retest(unittest.TestCase):
    def run_retest(self, issues: Path, out: Path):
        return subprocess.run([sys.executable, "-I", str(QA / "runner/retest.py"), "--issues", str(issues),
                               "--out", str(out)], capture_output=True, text=True)

    def test_a_missing_list_is_skipped_with_a_warning(self):
        with tempfile.TemporaryDirectory() as d:
            done = self.run_retest(Path(d) / "issues.json", Path(d) / "out")
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertIn("::warning::", done.stdout)
            self.assertIn("nothing was retested", done.stdout)
            self.assertFalse((Path(d) / "out").exists())

    def test_a_list_with_no_open_issue_passes_without_a_run(self):
        with tempfile.TemporaryDirectory() as d:
            issues = Path(d) / "issues.json"
            issues.write_text(json.dumps([{"number": 1, "slug": "card", "title": "t", "state": "closed"}]))
            done = self.run_retest(issues, Path(d) / "out")
            self.assertEqual(done.returncode, 0, done.stderr)
            self.assertIn("nothing to retest", done.stdout)
            self.assertFalse((Path(d) / "out").exists())

    def test_open_issues_are_judged_from_the_run(self):
        issues = [
            {"number": 1, "slug": "card", "title": "by check", "check": "C2"},
            {"number": 2, "slug": "card", "title": "by step", "check": "C4", "step": 2},
            {"number": 3, "slug": "tabs", "title": "no result", "check": "C2"},
            {"number": 4, "slug": "card", "title": "layout", "check": "manual"},
        ]
        results = {"checks": {"C2": {"status": "pass"}, "C4": {"status": "fail"}},
                   "steps": [{"n": 1, "pass": True}, {"n": 2, "pass": False}]}
        with tempfile.TemporaryDirectory() as d:
            out = Path(d) / "out"
            (out / "card").mkdir(parents=True)
            (out / "card/results.json").write_text(json.dumps(results))
            listed = Path(d) / "issues.json"
            listed.write_text(json.dumps(issues))
            argv = ["retest.py", "--issues", str(listed), "--out", str(out), "--sha", "abc"]
            # The stories are not run here: the results above stand in for them.
            with mock.patch.object(sys, "argv", argv), mock.patch.object(retest.subprocess, "run") as run, \
                    mock.patch("builtins.print"):
                self.assertEqual(retest.main(), 0)
            self.assertEqual(run.call_args[0][0][3:], ["run", "card", "tabs", "--out", str(out)])
            verdicts = {v["number"]: v["result"] for v in json.loads((out / "retest.json").read_text())}
        self.assertEqual(verdicts, {1: "fixed", 2: "still open", 3: "not run", 4: "needs a person"})


class ReferenceFiles(unittest.TestCase):
    def files(self, folder: Path):
        with tempfile.TemporaryDirectory() as d:
            env_file, out_file = Path(d) / "env", Path(d) / "out"
            done = subprocess.run(["bash", str(CI / "reference.sh"), "files", str(folder)], capture_output=True,
                                  text=True, env={**os.environ, "GITHUB_ENV": str(env_file),
                                                  "GITHUB_OUTPUT": str(out_file)})
            read = lambda p: p.read_text() if p.exists() else ""  # noqa: E731
            return done, read(env_file), read(out_file)

    def test_a_complete_checkout_points_the_tools_at_it(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            (root / "specs").mkdir()
            (root / "review").mkdir()
            (root / "specs/card.yaml").write_text("steps: []\n")
            (root / "review/notes.yaml").write_text("")
            (root / "review/issues.json").write_text("[]")
            done, env, out = self.files(root)
            self.assertEqual(done.returncode, 0, done.stdout)
            named = dict(line.split("=", 1) for line in env.splitlines())
            self.assertEqual(Path(named["PARITY_SPECS"]), root / "specs")
            self.assertEqual(Path(named["QA_REVIEW"]), root / "review")
            self.assertEqual(out.strip(), "files=ready")

    def test_a_checkout_without_some_warns_and_points_at_the_rest(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d).resolve()
            (root / "specs").mkdir()
            (root / "review").mkdir()
            (root / "review/notes.yaml").write_text("")
            done, env, out = self.files(root)
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertIn("::warning::", done.stdout)
            self.assertNotIn("::error::", done.stdout)
            self.assertIn("specs/*.yaml, review/issues.json", done.stdout)
            self.assertNotIn("notes.yaml", done.stdout)
            named = dict(line.split("=", 1) for line in env.splitlines())
            self.assertEqual(set(named), {"QA_REVIEW"})
            self.assertEqual(Path(named["QA_REVIEW"]), root / "review")
            self.assertEqual(out.strip(), "files=missing")

    def test_an_empty_or_absent_checkout_warns_and_points_nowhere(self):
        with tempfile.TemporaryDirectory() as d:
            for root in (Path(d), Path(d) / "absent"):
                done, env, out = self.files(root)
                self.assertEqual(done.returncode, 0, done.stdout)
                self.assertIn("specs/*.yaml, review/notes.yaml, review/issues.json", done.stdout)
                self.assertEqual(env, "")
                self.assertEqual(out.strip(), "files=missing")


class Store(unittest.TestCase):
    def test_without_a_bucket_nothing_is_stored_and_the_run_goes_on(self):
        with tempfile.TemporaryDirectory() as d:
            env = {k: v for k, v in os.environ.items() if not k.startswith("QA_STORE_")}
            done = subprocess.run(["bash", str(CI / "store.sh"), d, "runs/x"], env=env,
                                  stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertIn("::warning::QA_STORE_BUCKET is not set", done.stdout)
            self.assertNotIn("stored", done.stdout.replace("not stored", ""))

    def store(self, d: str, tool_script: str, **more):
        """store.sh with a stand-in for the storage command line on the path."""
        tool = Path(d) / "bin/aws"
        tool.parent.mkdir(exist_ok=True)
        tool.write_text(tool_script)
        tool.chmod(0o755)
        env = {k: v for k, v in os.environ.items()
               if not k.startswith(("QA_STORE_", "AWS_", "ACTIONS_ID_TOKEN_"))}
        env.update(QA_STORE_BUCKET="the-bucket-name", PATH=f"{tool.parent}{os.pathsep}{env['PATH']}", **more)
        return subprocess.run(["bash", str(CI / "store.sh"), d, "runs/x"], env=env,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)

    def test_the_log_names_the_folder_and_never_the_bucket(self):
        with tempfile.TemporaryDirectory() as d:
            done = self.store(d, "#!/bin/sh\nexit 0\n")
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertEqual(done.stdout.strip(), "stored under runs/x/")

    def test_the_named_region_is_handed_to_the_tool_and_none_is_made_up(self):
        said = '#!/bin/sh\n[ "$1" = sts ] && echo "region=${AWS_REGION:-none}" > "$SAID"\nexit 0\n'
        with tempfile.TemporaryDirectory() as d:
            seen = Path(d) / "seen"
            self.store(d, said, SAID=str(seen), QA_STORE_REGION="eu-north-1")
            self.assertEqual(seen.read_text().strip(), "region=eu-north-1")
            self.store(d, said, SAID=str(seen))
            self.assertEqual(seen.read_text().strip(), "region=none")

    def test_without_a_region_the_warning_says_so_and_the_run_goes_on(self):
        # What the tool prints when neither the variable nor the machine names a region.
        tool = ('#!/bin/sh\n[ -n "${AWS_REGION:-}" ] && exit 0\n'
                'echo "aws: [ERROR]: You must specify a region. You can also configure your region" >&2\nexit 253\n')
        with tempfile.TemporaryDirectory() as d:
            done = self.store(d, tool)
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertEqual(done.stdout.strip(), "::warning::no identity for the results bucket "
                             "(no region is set: set QA_STORE_REGION); results were not stored")
            done = self.store(d, tool, QA_STORE_REGION="eu-north-1")
            self.assertEqual(done.stdout.strip(), "stored under runs/x/")

    def test_a_role_that_cannot_be_assumed_is_named_by_its_error_code_only(self):
        tool = ('#!/bin/sh\necho "aws: [ERROR]: An error occurred (AccessDenied) when calling the '
                'AssumeRoleWithWebIdentity operation: Not authorized to perform sts:AssumeRoleWithWebIdentity '
                'on arn:aws:iam::123456789012:role/the-role-name" >&2\nexit 254\n')
        with tempfile.TemporaryDirectory() as d:
            done = self.store(d, tool, QA_STORE_REGION="eu-north-1")
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertEqual(done.stdout.strip(), "::warning::no identity for the results bucket (the service "
                             "answered AccessDenied to AssumeRoleWithWebIdentity); results were not stored")

    def test_missing_credentials_and_an_unknown_failure_each_have_their_cause(self):
        with tempfile.TemporaryDirectory() as d:
            done = self.store(d, '#!/bin/sh\necho "Unable to locate credentials. You can configure" >&2\nexit 253\n')
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertIn("(the machine has no credentials and no role was assumed: set QA_STORE_ROLE)", done.stdout)
            done = self.store(d, '#!/bin/sh\necho "broken: s3://the-bucket-name account 123456789012" >&2\nexit 1\n')
            self.assertEqual(done.returncode, 0, done.stdout)
            self.assertIn("(the storage tool gave no cause that can be shown here)", done.stdout)
            self.assertNotIn("the-bucket-name", done.stdout)
            self.assertNotIn("123456789012", done.stdout)

    def test_a_copy_that_fails_is_an_error_with_its_cause_and_without_the_bucket(self):
        denied = ('#!/bin/sh\n[ "$1" = s3 ] || exit 0\n'
                  'echo "upload failed: $4/a to $5a An error occurred (AccessDenied) when calling the PutObject '
                  'operation: User: arn:aws:sts::123456789012:assumed-role/the-role-name/qa is not authorized" >&2\n'
                  'exit 1\n')
        unreachable = ('#!/bin/sh\n[ "$1" = s3 ] || exit 0\n'
                       'echo "upload failed: Could not connect to the endpoint URL: '
                       '\\"https://the-bucket-name.s3.nowhere-1.amazonaws.com/runs/x/a\\"" >&2\nexit 1\n')
        with tempfile.TemporaryDirectory() as d:
            for tool, cause in ((denied, "the service answered AccessDenied to PutObject"),
                                (unreachable, "the service did not answer: check QA_STORE_REGION")):
                done = self.store(d, tool)
                self.assertEqual(done.returncode, 1, done.stdout)
                self.assertEqual(done.stdout.strip(), f"::error::the results could not be copied to runs/x/ ({cause})")


class ReferenceClean(unittest.TestCase):
    def test_the_server_in_a_folder_of_the_checkout_is_stopped_and_the_checkout_deleted(self):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d) / "checkout"
            harness = root / "inner/harness"
            harness.mkdir(parents=True)
            server = subprocess.Popen(["sleep", "60"])
            try:
                (harness / ".serve.pid").write_text(f"{server.pid}\n")
                done = subprocess.run(["bash", str(CI / "reference.sh"), "clean", str(harness), str(root)],
                                      capture_output=True, text=True)
                self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
                self.assertIsNotNone(server.wait(timeout=10))
                self.assertFalse(root.exists())
            finally:
                server.kill()

    def test_a_relative_folder_of_the_checkout_is_started_and_then_stopped(self):
        with socket.socket() as probe:
            probe.bind(("127.0.0.1", 0))
            port = probe.getsockname()[1]
        with tempfile.TemporaryDirectory() as d:
            harness = Path(d) / "checkout/inner/harness"
            harness.mkdir(parents=True)
            for name, body in (("setup.sh", "echo ready"),
                               ("serve.sh", 'exec python3 -m http.server "$1" --bind 127.0.0.1')):
                (harness / name).write_text(f"#!/usr/bin/env bash\n{body}\n")
                (harness / name).chmod(0o755)
            output = Path(d) / "output"
            env = {**os.environ, "PARITY_REF_URL": f"http://127.0.0.1:{port}", "GITHUB_OUTPUT": str(output)}

            def run(*args):
                return subprocess.run(["bash", str(CI / "reference.sh"), *args], cwd=d, env=env,
                                      capture_output=True, text=True)

            try:
                done = run("start", "checkout/inner/harness")
                self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
                self.assertEqual(output.read_text(), "harness=ready\n", done.stdout + done.stderr)
                self.assertEqual((harness / ".setup.log").read_text(), "ready\n")
                pid = int((harness / ".serve.pid").read_text())
                os.kill(pid, 0)
            finally:
                done = run("clean", "checkout/inner/harness", "checkout")
            self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
            self.assertFalse((Path(d) / "checkout").exists())
            for _ in range(50):
                with socket.socket() as probe:
                    if probe.connect_ex(("127.0.0.1", port)) != 0:
                        break
                time.sleep(0.1)
            else:
                self.fail("the server still answers after clean")

    def test_without_a_folder_the_checkout_dir_itself_is_deleted(self):
        with tempfile.TemporaryDirectory() as d:
            for root in (Path(d) / "checkout", Path(d) / "absent"):
                if root.name == "checkout":
                    (root / "specs").mkdir(parents=True)
                done = subprocess.run(["bash", str(CI / "reference.sh"), "clean", str(root)],
                                      capture_output=True, text=True)
                self.assertEqual(done.returncode, 0, done.stdout + done.stderr)
                self.assertFalse(root.exists())
            self.assertTrue(Path(d).exists())


if __name__ == "__main__":
    unittest.main()
