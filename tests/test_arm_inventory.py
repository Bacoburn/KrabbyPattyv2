"""Tests for scripts/arm_inventory.py, the table that keeps every rate attached to its arm."""

import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import arm_inventory  # noqa: E402


def write_summary(directory, name, model, program, max_tokens, tally, cases="dev.json", context="none", prompt="builtin"):
    directory = Path(directory) / name
    directory.mkdir(parents=True)
    path = directory / "run-summary.json"
    path.write_text(json.dumps({
        "runs": sum(tally.values()),
        "tally": tally,
        "identity": {"model": model, "program": program, "max_tokens": str(max_tokens), "cases": cases,
                     "context_sha256": context, "prompt_sha256": prompt},
    }))
    return path


class GroupingTest(unittest.TestCase):
    def test_arms_that_share_an_identity_are_pooled_and_others_are_not(self):
        with tempfile.TemporaryDirectory() as tmp:
            write_summary(tmp, "a", "m1", "csv_field_count.c", 8000, {"token_limit": 6})
            write_summary(tmp, "b", "m1", "csv_field_count.c", 8000, {"token_limit": 5, "build_failed": 1})
            write_summary(tmp, "c", "m1", "csv_field_count.c", 16000, {"token_limit": 2, "build_failed": 1})
            write_summary(tmp, "d", "m2", "csv_field_count.c", 8000, {"passed": 5})
            arms = [arm_inventory.load_arm(path) for path in arm_inventory.summary_paths([tmp])]
            groups = arm_inventory.group_arms(arms)
            self.assertEqual(len(groups), 3)
            rows = {key: arm_inventory.row_for(key, group) for key, group in groups.items()}
            pooled = rows[("m1", "csv_field_count.c", "8000", "dev.json", "none", "builtin")]
            self.assertEqual(pooled["arms"], 2)
            self.assertEqual(pooled["runs"], 12)
            self.assertEqual(pooled["passed"], 0)
            self.assertEqual(pooled["tally"], {"build_failed": 1, "token_limit": 11})
            higher = rows[("m1", "csv_field_count.c", "16000", "dev.json", "none", "builtin")]
            self.assertEqual(higher["runs"], 3, "a different cap is a different arm and must not pool")

    def test_a_summary_without_an_identity_block_still_appears(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp) / "old"
            directory.mkdir()
            (directory / "run-summary.json").write_text(json.dumps({"runs": 3, "tally": {"token_limit": 3}}))
            arms = [arm_inventory.load_arm(path) for path in arm_inventory.summary_paths([tmp])]
            self.assertEqual(arms[0]["model"], "unknown")
            self.assertEqual(arms[0]["program"], "old")
            self.assertEqual(arms[0]["runs"], 3)

    def test_the_rate_is_passes_over_runs_not_over_arms(self):
        with tempfile.TemporaryDirectory() as tmp:
            write_summary(tmp, "a", "m", "p.c", 8000, {"passed": 1, "token_limit": 3})
            arms = [arm_inventory.load_arm(path) for path in arm_inventory.summary_paths([tmp])]
            row = arm_inventory.row_for(("m", "p.c", "8000", "dev.json", "none", "builtin"), arm_inventory.group_arms(arms)[("m", "p.c", "8000", "dev.json", "none", "builtin")])
            self.assertEqual(row["runs"], 4)
            self.assertAlmostEqual(row["rate"], 0.25)


class FisherTest(unittest.TestCase):
    def test_a_perfect_separation_is_reported_with_its_own_p(self):
        odds, p = arm_inventory.fisher(5, 0, 0, 6)
        self.assertAlmostEqual(p, 0.0021645021645021645, places=12)
        self.assertEqual(odds, float("inf"))

    def test_no_separation_gives_p_of_one(self):
        odds, p = arm_inventory.fisher(1, 5, 2, 4)
        self.assertAlmostEqual(p, 1.0, places=9)
        self.assertAlmostEqual(odds, 0.4)

    def test_a_zero_cell_on_the_other_side_is_still_finite(self):
        odds, p = arm_inventory.fisher(0, 6, 3, 3)
        self.assertEqual(odds, 0.0)
        self.assertGreater(p, 0.0)
        self.assertLess(p, 1.0)


class CommandLineTest(unittest.TestCase):
    def test_fisher_does_not_also_demand_positional_roots(self):
        import contextlib
        import io

        with tempfile.TemporaryDirectory() as tmp:
            first = write_summary(tmp, "first", "m", "p.c", 8000, {"passed": 5})
            second = write_summary(tmp, "second", "m", "p.c", 8000, {"token_limit": 6})
            buffer = io.StringIO()
            with contextlib.redirect_stdout(buffer):
                status = arm_inventory.main(["--fisher", str(first), str(second)])
            self.assertEqual(status, 0)
            self.assertIn("5/5", buffer.getvalue())
            self.assertIn("0/6", buffer.getvalue())
            self.assertIn("odds ratio inf", buffer.getvalue())
            self.assertIn("p = 0.002", buffer.getvalue())


class TableTest(unittest.TestCase):
    def test_the_table_names_every_outcome_it_counted(self):
        rows = [{
            "model": "m", "program": "p.c", "max_tokens": "8000", "cases": "dev.json", "notes": "none", "prompt": "builtin",
            "arms": 1, "runs": 6, "passed": 1, "rate": 1 / 6,
            "tally": {"build_failed": 2, "passed": 1, "token_limit": 3},
        }]
        text = arm_inventory.format_table(rows)
        self.assertIn("build_failed 2", text)
        self.assertIn("token_limit 3", text)
        self.assertIn("0.167", text)


if __name__ == "__main__":
    unittest.main()


class ContextIsPartOfTheConditionTest(unittest.TestCase):
    """Two arms that differ only in the notes they were given are not one condition."""

    def arm(self, tmp, name, context):
        directory = Path(tmp) / name
        directory.mkdir()
        summary = directory / "run-summary.json"
        identity = {"model": "m", "program": "p.c", "cases": "dev.json", "max_tokens": "8000",
                    "context_sha256": context}
        summary.write_text(json.dumps({"runs": 1, "tally": {"passed": 1}, "identity": identity}))
        return arm_inventory.load_arm(summary)

    def test_arms_offered_different_notes_do_not_pool(self):
        with tempfile.TemporaryDirectory() as tmp:
            notes = self.arm(tmp, "notes", "a" * 64)
            bare = self.arm(tmp, "bare", "none")
            groups = arm_inventory.group_arms([notes, bare])
            self.assertEqual(len(groups), 2)
            rows = [arm_inventory.row_for(key, group) for key, group in groups.items()]
            self.assertEqual(sorted(row["notes"] for row in rows), ["none", "pin:aaaaaaaa"])

    def test_the_same_notes_digest_still_pools(self):
        with tempfile.TemporaryDirectory() as tmp:
            first = self.arm(tmp, "one", "b" * 64)
            second = self.arm(tmp, "two", "b" * 64)
            groups = arm_inventory.group_arms([first, second])
            self.assertEqual(len(groups), 1)
            self.assertEqual(next(iter(groups.values()))["arm_count"], 2)

    def test_the_table_prints_the_condition_beside_the_cap(self):
        with tempfile.TemporaryDirectory() as tmp:
            rows = [arm_inventory.row_for(key, group) for key, group
                    in arm_inventory.group_arms([self.arm(tmp, "bare", "none")]).items()]
            table = arm_inventory.format_table(rows)
            self.assertIn("notes", table.splitlines()[0])
            self.assertIn("none", table.splitlines()[2])


class PromptIsPartOfTheConditionTest(unittest.TestCase):
    """Two arms given different instructions are not one condition, even on the same notes."""

    def arm(self, tmp, name, prompt):
        directory = Path(tmp) / name
        directory.mkdir()
        summary = directory / "run-summary.json"
        identity = {"model": "m", "program": "p.c", "cases": "dev.json", "max_tokens": "8000",
                    "context_sha256": "none", "prompt_sha256": prompt}
        summary.write_text(json.dumps({"runs": 1, "tally": {"passed": 1}, "identity": identity}))
        return arm_inventory.load_arm(summary)

    def test_different_prompts_do_not_pool(self):
        with tempfile.TemporaryDirectory() as tmp:
            groups = arm_inventory.group_arms([self.arm(tmp, "a", "c" * 64), self.arm(tmp, "b", "builtin")])
            self.assertEqual(len(groups), 2)

    def test_the_same_prompt_still_pools(self):
        with tempfile.TemporaryDirectory() as tmp:
            groups = arm_inventory.group_arms([self.arm(tmp, "a", "builtin"), self.arm(tmp, "b", "builtin")])
            self.assertEqual(len(groups), 1)

    def test_the_table_names_the_prompt_beside_the_notes(self):
        with tempfile.TemporaryDirectory() as tmp:
            rows = [arm_inventory.row_for(key, group) for key, group
                    in arm_inventory.group_arms([self.arm(tmp, "a", "builtin")]).items()]
            header = arm_inventory.format_table(rows).splitlines()[0]
            self.assertIn("prompt", header)
            self.assertLess(header.index("notes"), header.index("prompt"))


class PromptBackfillTest(unittest.TestCase):
    """Older summaries have no prompt digest, but their recorded arguments still say what they got."""

    def summary(self, tmp, args):
        directory = Path(tmp) / "a"
        directory.mkdir()
        path = directory / "run-summary.json"
        path.write_text(json.dumps({
            "runs": 1, "tally": {"passed": 1}, "arm_args": args,
            "identity": {"model": "m", "program": "p.c", "cases": "dev.json", "max_tokens": "8000",
                         "context_sha256": "none"},
        }))
        return path

    def test_arguments_without_a_prompt_file_mean_the_built_in_prompt(self):
        with tempfile.TemporaryDirectory() as tmp:
            arm = arm_inventory.load_arm(self.summary(tmp, ["--model", "m", "--max-tokens", "8000"]))
            self.assertEqual(arm["prompt"], "builtin")

    def test_arguments_naming_a_prompt_that_is_gone_are_unknown_not_guessed(self):
        with tempfile.TemporaryDirectory() as tmp:
            arm = arm_inventory.load_arm(
                self.summary(tmp, ["--system-prompt-file", "docs/deleted-prompt.txt"]))
            self.assertEqual(arm["prompt"], "unknown")

    def test_arguments_naming_a_prompt_file_hash_it(self):
        import hashlib
        with tempfile.TemporaryDirectory() as tmp:
            prompt = Path(tmp) / "prompt.txt"
            prompt.write_text("translate carefully")
            arm = arm_inventory.load_arm(self.summary(tmp, ["--system-prompt-file", str(prompt)]))
            self.assertEqual(arm["prompt"], "p:" + hashlib.sha256(b"translate carefully").hexdigest()[:8])
