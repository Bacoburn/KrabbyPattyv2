from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import Mock, patch

from example_projects.planner import translation_plan
from translator import TranslationError


class ProjectPlannerTest(unittest.TestCase):
    def test_plan_cache_refreshes_after_a_prompt_change(self):
        args = SimpleNamespace(planner_model="planner", planner_reasoning_effort="none", planner_max_tokens=None)
        announce = Mock()
        with TemporaryDirectory() as directory:
            path = Path(directory) / "translation-brief.md"
            path.write_text("Plan from the previous workflow.\n", encoding="utf-8")
            with patch("example_projects.planner.request_completion", side_effect=[
                "## Instructions\nFirst plan", TranslationError("server failed"), "## Instructions\nRevised plan",
            ]) as request:
                result = translation_plan(args, path, prompt="original", context="C", announce=announce)
                self.assertEqual(result, "## Instructions\nFirst plan")
                self.assertEqual(translation_plan(args, path, prompt="original", context="C", announce=announce), result)
                self.assertEqual(request.call_count, 1)
                previous = path.read_text(encoding="utf-8")
                with self.assertRaisesRegex(TranslationError, "server failed"):
                    translation_plan(args, path, prompt="more detail", context="C", announce=announce)
                self.assertEqual(path.read_text(encoding="utf-8"), previous)
                revised = translation_plan(args, path, prompt="more detail", context="C", announce=announce)
                self.assertEqual(revised, "## Instructions\nRevised plan")
                self.assertEqual(announce.call_count, 3)
