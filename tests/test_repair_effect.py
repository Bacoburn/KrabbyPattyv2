import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import repair_effect


def write_summary(directory, rows, model="m", attempts="3"):
    directory = Path(directory)
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / "run-summary.json"
    path.write_text(json.dumps({
        "runs": len(rows),
        "tally": {},
        "arm_args": ["--model", model, "--attempts", attempts],
        "identity": {"model": model, "program": "p.c", "cases": "dev.json", "max_tokens": "8000"},
        "rows": rows,
    }))
    return path


def run(repairs, outcome, number=1):
    return {"run": number, "outcome": outcome, "repairs": repairs}


class RepairEffectTest(unittest.TestCase):
    def test_a_run_that_passed_after_a_repair_is_counted_as_rescued(self):
        with tempfile.TemporaryDirectory() as tmp:
            arm = repair_effect.read_arm(write_summary(Path(tmp) / "a", [
                run(1, "passed", 1), run(0, "passed", 2), run(2, "build_failed", 3)]))
            self.assertEqual(arm["needing_repair"], 2)
            self.assertEqual(arm["rescued"], 1)
            self.assertEqual(arm["rate"], 0.5, "the denominator is runs that needed a repair")

    def test_a_run_that_passed_first_time_is_not_a_rescue(self):
        with tempfile.TemporaryDirectory() as tmp:
            arm = repair_effect.read_arm(write_summary(Path(tmp) / "a", [run(0, "passed")]))
            self.assertEqual(arm["needing_repair"], 0)
            self.assertIsNone(arm["rate"], "no repaired run means no rate, not a zero")

    def test_the_attempts_setting_is_read_from_the_recorded_command(self):
        with tempfile.TemporaryDirectory() as tmp:
            arm = repair_effect.read_arm(write_summary(Path(tmp) / "a", [run(0, "passed")], attempts="2"))
            self.assertEqual(arm["attempts"], "2")

    def test_an_arm_with_no_recorded_attempts_is_unknown_not_guessed(self):
        with tempfile.TemporaryDirectory() as tmp:
            directory = Path(tmp) / "a"
            directory.mkdir()
            path = directory / "run-summary.json"
            path.write_text(json.dumps({"runs": 1, "arm_args": ["--model", "m"],
                                        "identity": {"model": "m", "program": "p.c"},
                                        "rows": [run(1, "passed")]}))
            self.assertEqual(repair_effect.read_arm(path)["attempts"], "unknown")

    def test_pooling_sums_the_counts_and_not_the_rates(self):
        arms = [
            {"model": "a", "runs": 5, "needing_repair": 1, "rescued": 1},
            {"model": "b", "runs": 5, "needing_repair": 100, "rescued": 10},
        ]
        pooled = repair_effect.pool(arms)
        self.assertEqual((pooled["needing_repair"], pooled["rescued"]), (101, 11))
        self.assertAlmostEqual(pooled["rate"], 11 / 101)
        self.assertNotAlmostEqual(pooled["rate"], (1 + 10) / 2, msg="a mean of rates would be wrong")

    def test_a_model_scope_selects_only_its_arms(self):
        arms = [
            {"model": "a", "runs": 5, "needing_repair": 4, "rescued": 2},
            {"model": "b", "runs": 9, "needing_repair": 2, "rescued": 1},
        ]
        scope = repair_effect.pool(arms, "a")
        self.assertEqual((scope["arms"], scope["runs"], scope["rescued"]), (1, 5, 2))

    def test_the_table_prints_a_dash_rather_than_a_rate_of_zero_for_no_repairs(self):
        row = {"model": "m", "program": "p.c", "cap": "8000", "arm_name": "a", "attempts": "3",
               "runs": 5, "needing_repair": 0, "rescued": 0, "rate": None}
        self.assertTrue(repair_effect.format_arm_table([row]).rstrip().endswith("-"))

    def test_an_empty_root_is_an_error(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(repair_effect.main([tmp]), 2)


if __name__ == "__main__":
    unittest.main()
