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

    def test_a_marker_with_no_body_is_an_error_not_a_silent_skip(self):
        # The pattern needs at least one content line, so adjacent tags used to be skipped without a word
        # while the run still reported that every block matched.
        text = "<!-- generated:grades -->\n<!-- /generated -->"
        with self.assertRaises(SystemExit):
            sync_doc_tables.render(text, generators()[0])

    def test_a_placeholder_body_is_rewritten_normally(self):
        text = "<!-- generated:grades -->\nplaceholder\n<!-- /generated -->"
        rendered, changes = sync_doc_tables.render(text, generators()[0])
        self.assertEqual(len(changes), 1)
        self.assertIn("\nfresh table\n", rendered)

    def test_an_unknown_generator_name_is_an_error_not_a_silent_skip(self):
        text = "<!-- generated:who_knows -->\nx\n<!-- /generated -->"
        with self.assertRaises(SystemExit):
            sync_doc_tables.render(text, generators()[0])

    def test_the_generator_runs_once_per_block(self):
        sync_doc_tables.render(DOC, generators()[0])
        generator_set, calls = generators()
        sync_doc_tables.render(DOC, generator_set)
        self.assertEqual(calls, ["grades", "inventory"])


class SalvageTableTest(unittest.TestCase):
    def test_a_missing_replay_report_is_an_error_rather_than_an_empty_table(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(SystemExit):
                sync_doc_tables.salvage_table(artifact_pattern=str(Path(tmp) / "*"))

    def test_the_block_is_registered(self):
        self.assertIn("salvage", sync_doc_tables.GENERATORS)


class ContextTableTest(unittest.TestCase):
    def test_a_missing_arm_is_an_error_rather_than_a_short_table(self):
        with tempfile.TemporaryDirectory() as tmp:
            with self.assertRaises(SystemExit):
                sync_doc_tables.context_table(artifact_pattern=str(Path(tmp) / "*"))

    def test_the_block_is_registered(self):
        self.assertIn("context", sync_doc_tables.GENERATORS)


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


class ContentsTest(unittest.TestCase):
    DOC = """intro

## Contents

<!-- generated:toc -->
- stale
<!-- /generated -->

## First section

### Nested `code` heading

```
## not a heading, this is inside a fence
```

## Second: with punctuation!
"""

    def test_every_section_and_subsection_is_listed_in_order(self):
        lines = sync_doc_tables.toc_block(self.DOC).splitlines()
        self.assertEqual(lines, [
            "- [First section](#first-section)",
            "  - [Nested code heading](#nested-code-heading)",
            "- [Second: with punctuation!](#second-with-punctuation)",
        ])

    def test_a_heading_inside_a_code_fence_is_not_listed(self):
        self.assertNotIn("not a heading", sync_doc_tables.toc_block(self.DOC))

    def test_the_contents_heading_does_not_list_itself(self):
        self.assertNotIn("(#contents)", sync_doc_tables.toc_block(self.DOC))

    def test_a_new_heading_makes_the_document_drift(self):
        generators_ = {"toc": sync_doc_tables.toc_block}
        before, _ = sync_doc_tables.render(self.DOC, generators_)
        grown = before.replace("## Second: with punctuation!", "## Added later\n\n## Second: with punctuation!")
        again, changes = sync_doc_tables.render(grown, generators_)
        self.assertEqual(len(changes), 1, "the block no longer matches once a heading is added")
        self.assertIn("- [Added later](#added-later)", again)

    def test_a_document_with_no_headings_is_an_error_rather_than_an_empty_list(self):
        with self.assertRaises(SystemExit):
            sync_doc_tables.toc_block("intro" + chr(10) + "no headings here")
