"""Every fixture in the checkout must be passable by its own reference, on both splits.

A fixture added without a proven reference makes every arm result about it unreadable: a zero could be the
model or the fixture. `scripts/check_fixture.py` answers that question for one fixture at a time, and this
runs it over the whole directory so a new family cannot land unchecked.
"""

import sys
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO / "scripts"))

import check_fixture  # noqa: E402


class EveryFixtureIsPassableTest(unittest.TestCase):
    def test_each_fixture_has_a_reference_that_passes_both_splits(self):
        fixture_root = REPO / "tests" / "fixtures"
        fixtures = sorted(p for p in fixture_root.iterdir() if (p / "dev.json").exists())
        self.assertGreaterEqual(len(fixtures), 4, "the program denominator should not shrink")
        for fixture in fixtures:
            source = REPO / "examples" / "C_source_files" / fixture.name / f"{fixture.name}.c"
            with self.subTest(fixture=fixture.name):
                self.assertTrue(source.exists(), f"{fixture.name} has a fixture but no C source")
                self.assertTrue((fixture / "reference.rs").exists(), f"{fixture.name} has no reference")
                for split in ("dev", "holdout"):
                    verdict, detail = check_fixture.grade(
                        fixture / "reference.rs", fixture / f"{split}.json", source)
                    self.assertEqual(verdict, "pass", f"{fixture.name} {split}: {detail}")
                dev = set(check_fixture.stdin_collection(fixture / "dev.json"))
                holdout = set(check_fixture.stdin_collection(fixture / "holdout.json"))
                self.assertFalse(dev & holdout, f"{fixture.name} leaks a dev case into the held-out split")


if __name__ == "__main__":
    unittest.main()
