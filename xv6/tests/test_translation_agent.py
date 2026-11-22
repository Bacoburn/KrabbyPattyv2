from io import BytesIO, StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from translator import CandidateError
from xv6.tests.boot_smoke import SmokeFailure
from xv6.translation import agent


class TranslationAgentTest(unittest.TestCase):
    def test_dirlookup_kernel_failure_does_not_save_candidate(self):
        with TemporaryDirectory() as directory:
            output = Path(directory) / "fs.rs"
            args = SimpleNamespace(
                function="dirlookup", checkout=Path("."), count=1, seed=42,
                candidate=None, output=output, kernel_check=True, kernel_timeout=None,
                qemu_path="qemu", rustc="rustc",
            )
            with (
                patch.object(agent, "c_reference"),
                patch.object(agent, "compile_reference"),
                patch.object(agent, "oracle"),
                patch.object(agent, "generate", return_value="candidate source"),
                patch.object(agent, "compare_cases") as compare,
                patch.object(agent.mixed_kernel, "check_kernel", side_effect=SmokeFailure("boot failed")),
                patch("sys.stdout", new_callable=StringIO),
            ):
                with self.assertRaisesRegex(SmokeFailure, "boot failed"):
                    agent.translate(args)
                compare.assert_called_once()
                self.assertFalse(output.exists())

    def test_generation_defaults_to_fs_source_without_overwriting(self):
        with TemporaryDirectory() as directory:
            destination = Path(directory) / "fs.rs"
            with (
                patch("sys.argv", ["agent", "upstream", "--model", "ornith"]),
                patch.object(agent, "DEFAULT_OUTPUT", destination),
                patch.object(agent, "translate") as translate,
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 0)
                self.assertEqual(translate.call_args.args[0].output, destination)
                destination.write_text("existing translation")
                with self.assertRaises(SystemExit) as error:
                    agent.main()
                self.assertEqual(error.exception.code, 2)
                self.assertIn("output already exists", stderr.getvalue())
                self.assertEqual(destination.read_text(), "existing translation")
                self.assertEqual(translate.call_count, 1)

    def test_planner_brief_is_reused_across_translator_repairs(self):
        args = SimpleNamespace(
            function="skipelem", model="ornith", planner_model="qwen", endpoint="http://localhost/v1",
            model_timeout=10, attempts=2, reasoning_effort="none", max_tokens=2048,
        )
        original = "static char *skipelem(char *path, char *name) { return 0; }"
        brief = "Keep the original path slice and advance an integer cursor."
        replies = [
            BytesIO(json.dumps({"choices": [{"message": {"content": content}}]}).encode())
            for content in (brief, "bad Rust", "corrected Rust")
        ]
        with (
            patch("translator.urlopen", side_effect=replies) as send,
            patch.object(agent, "compile_candidate", side_effect=[CandidateError("compiler failure"), None]),
            patch.object(agent, "compare_cases") as compare,
            patch("sys.stderr", new_callable=StringIO),
        ):
            self.assertEqual(agent.generate(args, Path("."), original, agent.SKIPELEM_CASES, b""), "corrected Rust\n")

        plan, first, retry = [json.loads(call.args[0].data) for call in send.call_args_list]
        self.assertEqual([plan["model"], first["model"], retry["model"]], ["qwen", "ornith", "ornith"])
        self.assertIn(original, plan["messages"][1]["content"])
        self.assertNotIn("reasoning_effort", plan)
        self.assertNotIn("max_tokens", plan)
        self.assertEqual(first["reasoning_effort"], "none")
        self.assertEqual(first["max_tokens"], 2048)
        self.assertIn(original, first["messages"][1]["content"])
        self.assertIn(brief, first["messages"][1]["content"])
        self.assertEqual(first["messages"], retry["messages"][:2])
        self.assertIn("compiler failure", retry["messages"][-1]["content"])
        compare.assert_called_once_with(Path("."), agent.SKIPELEM_CASES, b"", "explicit", "skipelem")
