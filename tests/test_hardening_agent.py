from io import BytesIO, StringIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from urllib.error import URLError

from examples.C_source_files import agent, check
from translator import Result, TranslationError, run


WINDOW = """pub fn sample_window(start: i64, count: i64) -> Option<&'static [i32]> {
    static SAMPLES: [i32; 6] = [10, 20, 30, 40, 50, 60];
    let start = usize::try_from(start).ok()?;
    let count = usize::try_from(count).ok()?;
    SAMPLES.get(start..start.checked_add(count)?)
}
fn main() {}
"""
ATOMIC_CLAIM = """use std::sync::atomic::{AtomicUsize, Ordering};

pub fn claim_square(next: &AtomicUsize, count: usize) -> Option<(usize, usize)> {
    let index = next.fetch_add(1, Ordering::Relaxed);
    (index < count).then(|| (index, index * index))
}
fn main() {}
"""
PASSED = Result(0, b"VERIFICATION:- SUCCESSFUL\n", b"")
FAILED = Result(1, b"SUMMARY:\nFailed Checks: window differs from specification\n", b"")


def model_replies(*texts):
    return [
        BytesIO(json.dumps({"choices": [{"message": {"content": text}}]}).encode())
        for text in texts
    ]


class HardeningAgentTest(unittest.TestCase):
    def setUp(self):
        self.kani_results = []
        self.kani_sources = []
        installed = patch.object(check.shutil, "which", return_value="/usr/bin/kani")
        tools = patch.object(check, "run", side_effect=self.run_tool)
        installed.start()
        tools.start()
        self.addCleanup(installed.stop)
        self.addCleanup(tools.stop)

    def run_tool(self, command, cwd, **kwargs):
        if command[0] != "env":
            return run(command, cwd, **kwargs)
        self.kani_sources.append((cwd / "candidate.rs").read_text())
        result = self.kani_results.pop(0)
        if isinstance(result, TranslationError):
            raise result
        return result

    def test_translation_timeout_reuses_brief_and_repairs_on_fallback(self):
        brief, wrong, fixed = model_replies("Use checked slice bounds.", "fn main() {}", WINDOW)
        self.kani_results = [FAILED, PASSED]
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "--hardening", "--kani", "range_window", "--output-dir", directory,
                    "--attempts", "2", "--planner-model", "planner", "--model", "primary",
                    "--fallback-model", "fallback"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=[
                    brief, URLError(TimeoutError("timed out")), wrong, fixed,
                ]) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 0)
            calls = [json.loads(call.args[0].data) for call in send.call_args_list]
            self.assertEqual([call["model"] for call in calls],
                             ["planner", "primary", "fallback", "fallback"])
            self.assertIn("pub fn sample_window", calls[0]["messages"][1]["content"])
            self.assertEqual(calls[1]["messages"], calls[2]["messages"])
            self.assertEqual(calls[2]["messages"], calls[3]["messages"][:2])
            self.assertIn("window differs from specification", calls[3]["messages"][-1]["content"])
            self.assertIn("primary timed out. Switching to fallback", stderr.getvalue())
            self.assertEqual(self.kani_sources, ["fn main() {}\n", WINDOW])
            bundle = Path(directory) / "range_window"
            self.assertEqual((bundle / "range_window.rs").read_text(), WINDOW)
            self.assertEqual((bundle / "translation-brief.md").read_text(), "Use checked slice bounds.\n")
            self.assertEqual((bundle / "kani-report.log").read_bytes(), PASSED.stdout)

    def test_missing_io_trait_import_is_fixed_before_verification(self):
        source = WINDOW.replace("fn main() {}", r"""fn main() {
    let mut bytes = Vec::new();
    let _ = std::io::stdin().lock().read_until(b'\n', &mut bytes);
}""")
        self.kani_results = [PASSED]
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "range_window", "--output-dir", directory, "--attempts", "1"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", source)) as send,
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            self.assertEqual(send.call_count, 2)
            self.assertIn("applying a rustc suggestion", stdout.getvalue())
            candidate = Path(directory) / "range_window" / "range_window.rs"
            self.assertEqual(candidate.read_text(), self.kani_sources[0])
            self.assertIn("use std::io::BufRead;", candidate.read_text())

    def test_proof_failures_exhaust_attempts_without_saving_a_bundle(self):
        self.kani_results = [FAILED, FAILED]
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "range_window", "--output-dir", directory, "--attempts", "2"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", WINDOW, WINDOW)) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 1)
            self.assertEqual(send.call_count, 3)
            self.assertEqual(self.kani_sources, [WINDOW, WINDOW])
            self.assertIn("attempt 1/2 failed. Requesting a repair.", stderr.getvalue())
            self.assertIn("attempt 2/2 failed. Translation attempts exhausted.", stderr.getvalue())
            self.assertIn("window differs from specification", stderr.getvalue())
            self.assertFalse((Path(directory) / "range_window").exists())

    def test_kani_timeout_and_missing_success_verdict_consume_attempts(self):
        self.kani_results = [
            TranslationError("timed out after 120s"),
            Result(0, b"No proof harnesses found.\n", b""),
            PASSED,
        ]
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "--kani", "range_window", "--output-dir", directory, "--attempts", "3"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", WINDOW, WINDOW, WINDOW)) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
            self.assertEqual(self.kani_sources, [WINDOW, WINDOW, WINDOW])
            requests = [json.loads(call.args[0].data) for call in send.call_args_list]
            self.assertIn("Kani: timed out after 120s", requests[2]["messages"][-1]["content"])
            self.assertIn("Kani finished without a successful proof verdict", requests[3]["messages"][-1]["content"])
            report = Path(directory) / "range_window" / "kani-report.log"
            self.assertEqual(report.read_bytes(), PASSED.stdout)

    def test_recheck_updates_existing_reports(self):
        examples = {"atomic_work_index": ATOMIC_CLAIM, "range_window": WINDOW}
        self.kani_results = [PASSED] * len(examples)
        with tempfile.TemporaryDirectory() as directory:
            for name, source in examples.items():
                bundle = Path(directory) / name
                bundle.mkdir()
                (bundle / f"{name}.rs").write_text(source)
            argv = ["check", "--output-dir", directory]
            with patch("sys.argv", argv), patch("sys.stdout", new_callable=StringIO):
                self.assertEqual(check.main(), 0)
            for name in examples:
                report = Path(directory) / name / "kani-report.log"
                self.assertEqual(report.read_bytes(), PASSED.stdout)

    def test_atomic_work_index_accepts_kani_and_supplies_the_contract(self):
        self.kani_results = [PASSED]
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "atomic_work_index", "--kani", "--output-dir", directory]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", ATOMIC_CLAIM)) as send,
                patch("sys.stdout", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
            requests = [json.loads(call.args[0].data) for call in send.call_args_list]
            for request in requests:
                self.assertIn("pub fn claim_square", request["messages"][1]["content"])
            self.assertEqual(self.kani_sources, [ATOMIC_CLAIM])
            report = Path(directory) / "atomic_work_index" / "kani-report.log"
            self.assertEqual(report.read_bytes(), PASSED.stdout)

    def test_source_only_example_compiles_and_rechecks_without_kani(self):
        source = "fn main() { std::thread::spawn(|| {}).join().unwrap(); }\n"
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "parallel_sum", "--output-dir", directory]
            with (
                patch("sys.argv", argv),
                patch.object(check.shutil, "which", return_value=None),
                patch("translator.urlopen", side_effect=model_replies("Use a scoped worker.", source)) as send,
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            requests = [json.loads(call.args[0].data) for call in send.call_args_list]
            self.assertIn("sum_chunk", requests[0]["messages"][1]["content"])
            self.assertNotIn("Rust interface for Kani", requests[1]["messages"][1]["content"])
            self.assertIn("passed Rust compilation only", stdout.getvalue())
            bundle = Path(directory) / "parallel_sum"
            self.assertEqual((bundle / "parallel_sum.rs").read_text(), source)
            self.assertEqual((bundle / "translation-brief.md").read_text(), "Use a scoped worker.\n")
            self.assertFalse((bundle / "kani-report.log").exists())

            with (
                patch("sys.argv", argv),
                patch.object(check.shutil, "which", return_value=None),
                patch("translator.urlopen", side_effect=AssertionError("unexpected model request")),
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            self.assertIn("existing candidate passed Rust compilation only", stdout.getvalue())
            self.assertEqual(self.kani_sources, [])

    def test_source_only_example_still_rejects_unsafe_rust(self):
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "parallel_sum", "--output-dir", directory, "--attempts", "1"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", "fn main() { unsafe {} }")),
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 1)
            self.assertIn("unsafe", stderr.getvalue())
            self.assertFalse((Path(directory) / "parallel_sum").exists())

    def test_explicit_proof_requirement_rejects_sources_without_harnesses(self):
        for command, operation in ((agent, "run_batch"), (check, "recheck_example")):
            with self.subTest(command=command.__name__):
                with (
                    patch("sys.argv", ["hardening", "--kani", "range_window", "growing_queue"]),
                    patch.object(command, operation) as run_examples,
                    patch("sys.stderr", new_callable=StringIO) as stderr,
                    self.assertRaises(SystemExit) as error,
                ):
                    command.main()
                self.assertEqual(error.exception.code, 2)
                self.assertIn("no Kani proof harness for growing_queue", stderr.getvalue())
                run_examples.assert_not_called()
