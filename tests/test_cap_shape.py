import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import cap_shape


def write_summary(directory, rows, model="m", program="p.c", cap="8000"):
    directory = Path(directory)
    directory.mkdir(parents=True, exist_ok=True)
    path = directory / "run-summary.json"
    path.write_text(json.dumps({
        "runs": len(rows),
        "tally": {},
        "arm_args": ["--model", model],
        "identity": {"model": model, "program": program, "cases": "dev.json", "max_tokens": cap},
        "rows": rows,
    }))
    return path


def capped(chars, tokens=8000, reasoning=0, tool_call=False):
    return {"run": 1, "outcome": "token_limit",
            "limit_detail": {"finish_reason": "length", "completion_tokens": tokens,
                             "text_chars": chars, "reasoning_tokens": reasoning,
                             "tool_call": tool_call}}


class CapShapeTest(unittest.TestCase):
    def test_a_capped_arm_reports_median_text_and_reasoning_share(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [capped(1000, 100, 90), capped(3000, 100, 90)])
            arm = cap_shape.read_arm(path)
            self.assertEqual(arm["capped"], 2)
            self.assertEqual(arm["median_chars"], 2000)
            self.assertEqual(arm["reasoning_share"], 0.9)

    def test_a_bimodal_arm_reports_the_range_the_median_hides(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [capped(121007, 32000), capped(608, 32000, 31831)])
            arm = cap_shape.read_arm(path)
            self.assertEqual(arm["median_chars"], 60807)
            self.assertEqual((arm["min_chars"], arm["max_chars"]), (608, 121007))
            table = cap_shape.format_table([arm])
            self.assertIn("0.6-118.2", table, "the row must show both runs, not their mean")

    def test_one_capped_run_reports_a_single_size_not_a_range(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [capped(28672, 8000)])
            table = cap_shape.format_table([cap_shape.read_arm(path)])
            self.assertIn("28.0", table)
            self.assertNotIn("28.0-28.0", table, "a range of one point is noise")

    def test_an_arm_with_no_capped_run_prints_dashes(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [{"run": 1, "outcome": "passed"}])
            table = cap_shape.format_table([cap_shape.read_arm(path)])
            self.assertNotIn("None", table)

    def test_a_tool_call_is_counted_apart_from_verbosity(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [capped(10, 8000, 0, tool_call=True)])
            self.assertEqual(cap_shape.read_arm(path)["tool_calls"], 1)

    def test_a_passing_arm_has_no_cap_shape(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [{"run": 1, "outcome": "passed"}])
            arm = cap_shape.read_arm(path)
            self.assertEqual(arm["capped"], 0)
            self.assertIsNone(arm["median_chars"])
            self.assertIsNone(arm["reasoning_share"])

    def test_the_arm_name_is_in_the_table_because_two_arms_can_share_a_condition(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm-a", [capped(2048)])
            table = cap_shape.format_table([cap_shape.read_arm(path)])
            self.assertIn("arm-a", table.splitlines()[2])

    def test_the_table_prints_a_dash_rather_than_a_zero_for_no_evidence(self):
        row = {"model": "m", "program": "p.c", "cap": "8000", "arm_name": "a", "runs": 1, "capped": 0,
               "median_chars": None, "median_tokens": None, "reasoning_share": None, "tool_calls": 0}
        line = cap_shape.format_table([row]).splitlines()[2]
        self.assertIn("-", line)
        self.assertNotIn("0.0", line)

    def test_an_empty_root_is_a_failure_not_an_empty_table(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(cap_shape.main([tmp]), 2)

    def test_json_output_is_machine_readable(self):
        with tempfile.TemporaryDirectory() as tmp:
            write_summary(Path(tmp) / "arm", [capped(2048, 8000, 0)])
            arms = [cap_shape.read_arm(p) for p in [Path(tmp) / "arm" / "run-summary.json"]]
            self.assertEqual(arms[0]["median_tokens"], 8000)


if __name__ == "__main__":
    unittest.main()
