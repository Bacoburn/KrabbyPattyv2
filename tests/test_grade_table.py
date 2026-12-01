"""Tests for scripts/grade_table.py: fixture resolution, caching, and pooling arithmetic.

No compilation happens here. The grader is injected, so these tests describe how the table is built
rather than what rustc said about a candidate.
"""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import grade_table  # noqa: E402


def write_arm(root, name, model="m", program="checked_divide.c", max_tokens="8000", cases="dev.json",
              tally=None, arm_args=None):
    directory = Path(root) / name
    directory.mkdir(parents=True)
    summary = directory / "run-summary.json"
    summary.write_text(json.dumps({
        "runs": sum((tally or {"passed": 1}).values()),
        "tally": tally or {"passed": 1},
        "identity": {"model": model, "program": program, "max_tokens": max_tokens, "cases": cases},
        "arm_args": arm_args or ["--model", model, "--contract", f"examples/C_source_files/{Path(program).stem}/contract.md"],
    }))
    return summary


def fake_grade(runs=1, dev=1, both=1, contract=1):
    return {"counts": {"runs": runs, "distinct": runs, "dev_runs": dev, "dev_distinct": dev,
                       "both_runs": both, "both_distinct": both,
                       "contract_checked": 1, "contract_programs": 1,
                       "contract_runs": contract, "contract_distinct": contract}}


class ResolveTest(unittest.TestCase):
    def test_the_fixture_comes_from_the_identity_block_not_from_the_directory_name(self):
        with tempfile.TemporaryDirectory() as tmp:
            summary = write_arm(tmp, "some-arm-dir", program="csv_field_count.c", cases="dev.json")
            arm, reason = grade_table.resolve(summary)
            self.assertIsNone(reason)
            self.assertEqual(arm["stem"], "csv_field_count")
            self.assertEqual(arm["dev"].name, "dev.json")
            self.assertEqual(arm["source"].name, "csv_field_count.c")

    def test_an_arm_without_an_identity_block_is_skipped_with_a_reason(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp) / "old"
            directory.mkdir()
            summary = directory / "run-summary.json"
            summary.write_text(json.dumps({"runs": 2, "tally": {"token_limit": 2}}))
            arm, reason = grade_table.resolve(summary)
            self.assertIsNone(arm)
            self.assertIn("identity", reason)

    def test_a_fixture_with_no_source_on_disk_is_reported_not_guessed(self):
        with tempfile.TemporaryDirectory() as tmp:
            summary = write_arm(tmp, "arm", program="does_not_exist.c")
            arm, reason = grade_table.resolve(summary)
            self.assertIsNone(arm)
            self.assertIn("missing", reason)


class CacheTest(unittest.TestCase):
    def test_a_second_call_reads_the_cache_and_runs_no_grader(self):
        with tempfile.TemporaryDirectory() as tmp:
            summary = write_arm(tmp, "arm")
            arm, _ = grade_table.resolve(summary)
            calls = []

            def runner(a):
                calls.append(a["summary"])
                return fake_grade(), None

            first, status = grade_table.cached_grade(arm, runner=runner)
            self.assertEqual(status, "graded")
            second, status = grade_table.cached_grade(arm, runner=runner)
            self.assertEqual(status, "cached")
            self.assertEqual(first, second)
            self.assertEqual(len(calls), 1)

    def test_editing_the_summary_invalidates_its_cache(self):
        with tempfile.TemporaryDirectory() as tmp:
            summary = write_arm(tmp, "arm", tally={"passed": 1})
            arm, _ = grade_table.resolve(summary)
            calls = []

            def runner(a):
                calls.append(a["summary"])
                return fake_grade(), None

            grade_table.cached_grade(arm, runner=runner)
            data = json.loads(summary.read_text())
            data["tally"] = {"passed": 2}
            summary.write_text(json.dumps(data))
            arm, _ = grade_table.resolve(summary)
            _, status = grade_table.cached_grade(arm, runner=runner)
            self.assertEqual(status, "graded")
            self.assertEqual(len(calls), 2)

    def test_a_grader_failure_is_reported_and_writes_no_cache(self):
        with tempfile.TemporaryDirectory() as tmp:
            summary = write_arm(tmp, "arm")
            arm, _ = grade_table.resolve(summary)
            grade, error = grade_table.cached_grade(arm, runner=lambda a: (None, "rustc missing"))
            self.assertIsNone(grade)
            self.assertIn("rustc", error)
            self.assertFalse((arm["summary"].parent / "grade.json").exists())


class PoolingTest(unittest.TestCase):
    def test_counts_pool_within_an_identity_and_not_across_caps(self):
        records = [
            {"model": "m", "stem": "p", "max_tokens": "8000", "notes": "none", "prompt": "builtin", "grade": fake_grade(runs=3, dev=1, both=1, contract=1)},
            {"model": "m", "stem": "p", "max_tokens": "8000", "notes": "none", "prompt": "builtin", "grade": fake_grade(runs=6, dev=0, both=0, contract=0)},
            {"model": "m", "stem": "p", "max_tokens": "16000", "notes": "none", "prompt": "builtin", "grade": fake_grade(runs=2, dev=2, both=2, contract=2)},
        ]
        groups = grade_table.aggregate(records)
        self.assertEqual(groups[("m", "p", "8000", "none", "builtin")]["runs"], 9)
        self.assertEqual(groups[("m", "p", "8000", "none", "builtin")]["dev_runs"], 1)
        self.assertEqual(groups[("m", "p", "8000", "none", "builtin")]["arms"], 2)
        self.assertEqual(groups[("m", "p", "16000", "none", "builtin")]["dev_runs"], 2)

    def test_the_table_prints_a_dash_for_a_split_the_arm_never_checked(self):
        groups = {("m", "p", "8000", "none", "builtin"): {"runs": 2, "dev_runs": 0, "both_runs": 0, "contract_checked": 0,
                                       "contract_runs": 0, "arms": 1}}
        text = grade_table.format_table(groups)
        self.assertIn("0/2", text)
        self.assertIn("-", text)


class ContextIsPartOfThePoolingKeyTest(unittest.TestCase):
    def test_two_contexts_under_one_cap_stay_separate_rows(self):
        record = {"model": "m", "stem": "p", "max_tokens": "8000", "notes": "pin:aaaaaaaa", "prompt": "builtin",
                  "grade": {"counts": {"runs": 1, "dev_runs": 1, "both_runs": 1, "contract_checked": 1,
                                       "contract_runs": 1}}}
        bare = {**record, "notes": "none"}
        groups = grade_table.aggregate([record, bare])
        self.assertEqual(len(groups), 2)
        table = grade_table.format_table(groups)
        self.assertIn("notes", table.splitlines()[0])


class PromptIsPartOfThePoolingKeyTest(unittest.TestCase):
    def test_two_prompts_under_one_cap_stay_separate_rows(self):
        record = {"model": "m", "stem": "p", "max_tokens": "8000", "notes": "none", "prompt": "builtin",
                  "grade": {"counts": {"runs": 1, "dev_runs": 1, "both_runs": 1, "contract_checked": 1,
                                       "contract_runs": 1}}}
        groups = grade_table.aggregate([record, {**record, "prompt": "p:cccccccc"}])
        self.assertEqual(len(groups), 2)


if __name__ == "__main__":
    unittest.main()
