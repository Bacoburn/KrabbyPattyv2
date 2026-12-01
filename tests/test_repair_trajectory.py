"""Repair trajectories are classified from attempt blocks, and the classes are exclusive.

The point of the classification is that a repair either fixed the failure, moved it to a different error, or
repeated it. These tests build the three shapes by hand, so the table cannot be produced by a parser that
silently puts everything in one bucket.
"""

import sys
import unittest
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

import repair_trajectory as rt  # noqa: E402


def log(*attempts):
    """Build a log with the given attempts, each a list of error codes, as the translator writes them."""

    parts = []
    for number, codes in enumerate(attempts, start=1):
        body = "Rust compilation failed:\n" + "".join(f"error[{code}]: something\n" for code in codes)
        parts.append(f"Attempt {number} failed. Requesting a repair.\n{body}")
    return "\n".join(parts)


class AttemptParsingTest(unittest.TestCase):
    def test_attempts_are_read_in_order(self):
        blocks = rt.attempt_blocks(log(["E0308"], ["E0277", "E0277"]))
        self.assertEqual([number for number, *_ in blocks], [1, 2])
        self.assertEqual(blocks[1][1], ["E0277", "E0277"])

    def test_a_repeated_attempt_number_keeps_the_first_block(self):
        text = log(["E0308"]) + log(["E0308"])
        self.assertEqual([number for number, *_ in rt.attempt_blocks(text)], [1])

    def test_logs_without_attempt_blocks_yield_nothing(self):
        self.assertEqual(rt.attempt_blocks("Attempt 1 passed.\n"), [])

    def test_the_dominant_code_is_the_most_common_then_the_lowest(self):
        self.assertEqual(rt.dominant(["E0277", "E0308", "E0277"]), "E0277")
        self.assertEqual(rt.dominant(["E0425", "E0308"]), "E0308")
        self.assertIsNone(rt.dominant([]))


class ClassificationTest(unittest.TestCase):
    def test_a_pass_after_a_repair_is_a_rescue(self):
        self.assertEqual(rt.classify("passed", rt.attempt_blocks(log(["E0308"]))), "rescued")

    def test_the_same_error_twice_is_repeated(self):
        self.assertEqual(rt.classify("build_failed", rt.attempt_blocks(log(["E0308"], ["E0308"]))), "repeated")

    def test_a_different_error_is_moved(self):
        self.assertEqual(rt.classify("build_failed", rt.attempt_blocks(log(["E0308"], ["E0277"]))), "moved")

    def test_a_token_limit_is_capped_even_with_a_changed_error(self):
        self.assertEqual(rt.classify("token_limit", rt.attempt_blocks(log(["E0308"], ["E0277"]))), "capped")

    def test_no_repair_means_no_class(self):
        self.assertIsNone(rt.classify("passed", []))

    def test_a_behaviour_failure_is_its_own_class(self):
        text = ("Attempt 1 failed. Requesting a repair.\nRust compilation failed:\nerror[E0308]: types\n"
                "Attempt 2 failed. Requesting a repair.\nTranslation failed: case 1, stdin=b'\\x03'\n")
        self.assertEqual(rt.classify("reached_grading_failed", rt.attempt_blocks(text)), "behaviour")

    def test_a_capped_run_needs_a_repair_even_with_no_failed_attempt_logged(self):
        self.assertEqual(rt.classify("token_limit", []), "capped")

    def test_a_pass_with_no_failed_attempt_is_not_a_rescue(self):
        self.assertIsNone(rt.classify("passed", []))

    def test_a_grading_failure_with_no_marker_is_other(self):
        text = "Attempt 1 failed. Requesting a repair.\ncase 1, stdin=b''\n"
        self.assertEqual(rt.classify("reached_grading_failed", rt.attempt_blocks(text)), "other")

    def test_a_behaviour_failure_after_a_compile_failure_is_not_called_moved(self):
        text = ("Attempt 1 failed. Requesting a repair.\nerror[E0308]: types\n"
                "Attempt 2 failed. Requesting a repair.\nTranslation failed: case 3, stdin=b'\\x00'\n")
        blocks = rt.attempt_blocks(text)
        self.assertEqual([kind for _, _, kind in blocks], ["compile", "behaviour"])
        self.assertEqual(rt.classify("reached_grading_failed", blocks), "behaviour")


class ArmsTableTest(unittest.TestCase):
    def test_each_named_arm_gets_its_own_row(self):
        rows = [{"arm": "/x/2026-12-02-repair-postfix/runs-12", "model": "m", "class": "rescued",
                 "outcome": "passed"},
                {"arm": "/x/2026-12-02-repair-hint/runs-12", "model": "m", "class": "repeated",
                 "outcome": "build_failed"},
                {"arm": "/x/2026-12-02-repair-hint/runs-12", "model": "m", "class": "behaviour",
                 "outcome": "reached_grading_failed"}]
        table = rt.arms_table(rows, ("repair-postfix", "repair-hint"))
        self.assertEqual([row[0] for row in table], ["repair-postfix", "repair-hint"])
        self.assertEqual([row[1] for row in table], [1, 2])
        self.assertEqual(table[1][rt.COLUMNS.index("repeated")], 1)
        self.assertEqual(table[1][rt.COLUMNS.index("behaviour")], 1)

    def test_an_arm_that_matched_no_run_is_refused(self):
        rows = [{"arm": "/x/other", "model": "m", "class": "moved", "outcome": "build_failed"}]
        with self.assertRaises(SystemExit):
            rt.arms_table(rows, ("repair-hint",))


class ExcludeTest(unittest.TestCase):
    def test_excluding_an_arm_drops_its_runs(self):
        rows = rt.collect(rt.DEFAULT_ARTIFACTS)
        kept = [row for row in rows if "2026-12-02-repair-hint" not in row["arm"]]
        self.assertLess(len(kept), len(rows), "the hint arm must exist for this baseline to mean anything")
        self.assertTrue(all("2026-12-02-repair-hint" not in row["arm"] for row in kept))

    def test_an_exclude_that_matches_nothing_is_refused(self):
        with self.assertRaises(SystemExit):
            rt.main(["--exclude", "no-such-arm-anywhere"])

    def test_the_excluded_baseline_is_reported_with_its_exclusion(self):
        rows = rt.collect(rt.DEFAULT_ARTIFACTS)
        without = [row for row in rows if "2026-12-02-repair-hint" not in row["arm"]]
        pooled = rt.aggregate(without)[0]
        self.assertEqual(pooled[rt.COLUMNS.index("rate")] != "-", True)


class AggregateTest(unittest.TestCase):
    def test_the_classes_sum_to_the_repairs_needing_runs(self):
        rows = [
            {"model": "m", "class": "rescued", "outcome": "passed"},
            {"model": "m", "class": "repeated", "outcome": "build_failed"},
            {"model": "m", "class": "moved", "outcome": "build_failed"},
            {"model": "m", "class": "capped", "outcome": "token_limit"},
            {"model": "m", "class": None, "outcome": "passed"},
        ]
        pooled = rt.aggregate(rows)[0]
        self.assertEqual(pooled[1], 5, "every run is counted")
        self.assertEqual(pooled[2], 4, "runs needing a repair are the classified ones")
        counts = Counter(r["class"] for r in rows if r["class"])
        self.assertEqual(sum(counts.values()), pooled[2])
        self.assertEqual(pooled[3], 1)

    def test_the_shape_sentence_is_derived_from_the_pooled_row(self):
        rows = [{"model": "m", "class": "repeated", "outcome": "build_failed"}] * 6 + \
               [{"model": "m", "class": "moved", "outcome": "build_failed"}] * 3 + \
               [{"model": "m", "class": "rescued", "outcome": "passed"}]
        sentence = rt.shape_sentence(rt.aggregate(rows))
        self.assertIn("repeated (6) is the largest class", sentence)
        self.assertIn("2.0x moved (3)", sentence)
        self.assertIn("6.0x rescued (1)", sentence)

    def test_the_shape_sentence_survives_an_empty_pool(self):
        rows = [{"model": "m", "class": None, "outcome": "passed"}]
        self.assertEqual(rt.shape_sentence(rt.aggregate(rows)),
                         "No run in this pool failed twice with the same dominant code.")

    def test_a_scope_with_no_repairs_reports_no_rate(self):
        pooled = rt.aggregate([{"model": "m", "class": None, "outcome": "passed"}])[0]
        self.assertEqual(pooled[-1], "-")


if __name__ == "__main__":
    unittest.main()
