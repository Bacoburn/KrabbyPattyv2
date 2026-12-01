import json
import tempfile
import unittest
from pathlib import Path

import scripts.contract_gap as cg


CONTRACT = """Expose the following Rust interface.

```rust
pub fn frame_stats(input: &[u8]) -> Option<(usize, u32)>
```

Return None on truncation.
"""


class HelperNameTest(unittest.TestCase):
    def test_reads_the_name_out_of_the_code_block(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "contract.md"
            path.write_text(CONTRACT)
            self.assertEqual(cg.helper_name(path), "frame_stats")

    def test_a_contract_that_names_no_function_is_none(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "contract.md"
            path.write_text("Print the answer on one line.\n")
            self.assertIsNone(cg.helper_name(path))


class VisibilityTest(unittest.TestCase):
    def test_public(self):
        self.assertEqual(cg.visibility("pub fn frame_stats(x: &[u8]) {}", "frame_stats"), "exposes")

    def test_private(self):
        self.assertEqual(cg.visibility("fn frame_stats(x: &[u8]) {}", "frame_stats"), "private")

    def test_restricted_publicity_counts_as_public(self):
        self.assertEqual(cg.visibility("pub(crate) fn frame_stats() {}", "frame_stats"), "exposes")

    def test_absent(self):
        self.assertEqual(cg.visibility("fn main() {}", "frame_stats"), "absent")

    def test_a_mention_in_a_comment_is_not_a_declaration(self):
        self.assertEqual(cg.visibility("// fn frame_stats is gone\nfn main() {}", "frame_stats"), "absent")

    def test_the_name_must_match_whole(self):
        self.assertEqual(cg.visibility("pub fn frame_stats_extra() {}", "frame_stats"), "absent")


class PartitionTest(unittest.TestCase):
    def test_counts_add_up_to_the_candidates(self):
        sources = ["pub fn frame_stats() {}", "fn frame_stats() {}", "fn main() {}"]
        counts = cg.partition(sources, "frame_stats")
        self.assertEqual(counts, {"exposes": 1, "private": 1, "absent": 1})


class CollectTest(unittest.TestCase):
    def test_one_row_per_arm_over_its_passing_runs_only(self):
        with tempfile.TemporaryDirectory() as tmp:
            arm = Path(tmp) / "control-24"
            arm.mkdir()
            contract = Path(tmp) / "contract.md"
            contract.write_text(CONTRACT)
            (arm / "candidate-1.rs").write_text("fn frame_stats() {}\nfn main() {}")
            (arm / "candidate-2.rs").write_text("pub fn frame_stats() {}\nfn main() {}")
            (arm / "candidate-3.rs").write_text("fn main() {}\n")
            summary = {
                "arm_args": ["--contract", str(contract)],
                "rows": [
                    {"run": 1, "outcome": "passed", "candidate": str(arm / "candidate-1.rs")},
                    {"run": 2, "outcome": "passed", "candidate": str(arm / "candidate-2.rs")},
                    {"run": 3, "outcome": "build_failed", "candidate": str(arm / "candidate-3.rs")},
                ],
            }
            (arm / "run-summary.json").write_text(json.dumps(summary))
            row = cg.collect(arm)
            self.assertEqual(row, ("control-24", 2, 2, 1, 1, 0))

    def test_an_arm_without_a_summary_is_skipped(self):
        with tempfile.TemporaryDirectory() as tmp:
            self.assertIsNone(cg.collect(Path(tmp)))


class FormatTest(unittest.TestCase):
    def test_the_header_and_every_row_fit(self):
        text = cg.format_table([("an-arm-with-a-long-name", 6, 6, 1, 5, 0)])
        lines = text.splitlines()
        self.assertEqual(len(lines), 3)
        self.assertTrue(all(len(line) <= len(lines[0]) for line in lines))
        self.assertEqual(lines[1], "-" * len(lines[0]))
        # The first column starts every row at the same offset, which is what makes the table readable.
        self.assertTrue(lines[0].startswith("arm"))
        self.assertTrue(lines[2].startswith("an-arm-with-a-long-name"))


if __name__ == "__main__":
    unittest.main()
