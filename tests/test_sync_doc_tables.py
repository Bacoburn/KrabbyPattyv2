"""Tests for scripts/sync_doc_tables.py: a document's numbers are checked against a generator."""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "scripts"))

import sync_doc_tables  # noqa: E402

DOC = """intro

<!-- generated:grades -->
old table
<!-- /generated -->

prose between blocks

<!-- generated:inventory -->
also old
<!-- /generated -->

end
"""


def generators(value="fresh table"):
    calls = []

    def make(name):
        def generate():
            calls.append(name)
            return value
        return generate

    return {"grades": make("grades"), "inventory": make("inventory")}, calls


class RenderTest(unittest.TestCase):
    def test_every_block_is_replaced_between_its_markers(self):
        rendered, changes = sync_doc_tables.render(DOC, generators()[0])
        self.assertEqual(len(changes), 2)
        self.assertIn("<!-- generated:grades -->\nfresh table\n<!-- /generated -->", rendered)
        self.assertIn("prose between blocks", rendered)
        self.assertNotIn("old table", rendered)

    def test_a_document_that_already_matches_reports_no_change(self):
        current = "<!-- generated:grades -->\nfresh table\n<!-- /generated -->"
        rendered, changes = sync_doc_tables.render(current, generators()[0])
        self.assertEqual(changes, [])
        self.assertEqual(rendered, current)

    def test_a_block_drifting_by_one_character_is_still_drift(self):
        near = "<!-- generated:grades -->\nfresh table \n<!-- /generated -->"
        _, changes = sync_doc_tables.render(near, generators()[0])
        self.assertEqual(len(changes), 1)
        self.assertEqual(changes[0][0], "grades")

    def test_an_unknown_generator_name_is_an_error_not_a_silent_skip(self):
        text = "<!-- generated:who_knows -->\nx\n<!-- /generated -->"
        with self.assertRaises(SystemExit):
            sync_doc_tables.render(text, generators()[0])

    def test_the_generator_runs_once_per_block(self):
        sync_doc_tables.render(DOC, generators()[0])
        generator_set, calls = generators()
        sync_doc_tables.render(DOC, generator_set)
        self.assertEqual(calls, ["grades", "inventory"])


class CommandTest(unittest.TestCase):
    def test_check_mode_exits_one_on_drift_and_leaves_the_file_alone(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "doc.md"
            path.write_text(DOC)
            status = sync_doc_tables.main([str(path)], generators=generators()[0])
            self.assertEqual(status, 1)
            self.assertEqual(path.read_text(), DOC)

    def test_write_mode_rewrites_then_check_mode_is_clean(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "doc.md"
            path.write_text(DOC)
            self.assertEqual(sync_doc_tables.main([str(path), "--write"], generators=generators()[0]), 0)
            written = path.read_text()
            self.assertNotIn("old table", written)
            self.assertEqual(sync_doc_tables.main([str(path)], generators=generators()[0]), 0)

    def test_a_document_with_no_generated_blocks_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / "doc.md"
            path.write_text("just prose\n")
            self.assertEqual(sync_doc_tables.main([str(path)], generators=generators()[0]), 2)


if __name__ == "__main__":
    unittest.main()
