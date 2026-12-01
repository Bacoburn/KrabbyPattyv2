import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import error_shape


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


def failed(code=None, run=1):
    row = {"run": run, "outcome": "build_failed", "first_error_code": code}
    row["build_detail"] = {"error_code": code} if code else None
    return row


class ErrorShapeTest(unittest.TestCase):
    def test_codes_are_counted_and_ordered_by_frequency(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [
                failed("E0599", 1), failed("E0599", 2), failed("E0277", 3)])
            arm = error_shape.read_arm(path)
            self.assertEqual(arm["build_failed"], 3)
            self.assertEqual(list(arm["codes"].items()), [("E0599", 2), ("E0277", 1)])

    def test_a_failure_with_no_recorded_code_is_unparsed_not_dropped(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [failed(None, 1), failed("E0308", 2)])
            arm = error_shape.read_arm(path)
            self.assertEqual(arm["codes"].get("unparsed"), 1)
            self.assertEqual(arm["build_failed"], 2, "the denominator counts every failed build")

    def test_a_passing_arm_shows_no_codes(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = write_summary(Path(tmp) / "arm", [{"run": 1, "outcome": "passed"}])
            arm = error_shape.read_arm(path)
            self.assertEqual(arm["build_failed"], 0)
            table = error_shape.format_table([arm])
            self.assertTrue(table.rstrip().endswith("-"), table)

    def test_two_arms_sharing_a_condition_are_told_apart_by_name(self):
        with tempfile.TemporaryDirectory() as tmp:
            first = write_summary(Path(tmp) / "with-notes", [failed("E0599")])
            second = write_summary(Path(tmp) / "no-notes", [failed("E0425")])
            rows = sorted((error_shape.read_arm(first), error_shape.read_arm(second)),
                          key=lambda r: (r["model"], r["program"], r["cap"], r["arm_name"]))
            table = error_shape.format_table(rows)
            self.assertIn("with-notes", table)
            self.assertIn("no-notes", table)
            self.assertLess(table.index("no-notes"), table.index("with-notes"),
                            "equal conditions must order by arm name so a rerun prints the same table")

    def test_an_empty_root_is_an_error_rather_than_an_empty_table(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertEqual(error_shape.main([tmp]), 2)


if __name__ == "__main__":
    unittest.main()
