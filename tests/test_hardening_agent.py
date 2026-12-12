from io import BytesIO, StringIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from urllib.error import URLError

from examples.C_source_files import agent, check
from translator import CommandTimeoutError, Result, TranslationError, run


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
            self.assertIn("Preserve the public Rust interface", calls[3]["messages"][-1]["content"])
            self.assertIn("## Diagnostics", calls[3]["messages"][-1]["content"])
            self.assertIn("window differs from specification", calls[3]["messages"][-1]["content"])
            self.assertIn("primary timed out. Switching to fallback", stderr.getvalue())
            self.assertEqual(self.kani_sources, ["fn main() {}\n", WINDOW])
            bundle = Path(directory) / "range_window"
            self.assertEqual((bundle / "range_window.rs").read_text(), WINDOW)
            self.assertEqual((bundle / "translation-brief.md").read_text(), "Use checked slice bounds.\n")
            self.assertTrue((bundle / "kani-report.log").read_bytes().endswith(PASSED.stdout))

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

    def test_proof_failures_exhaust_five_default_attempts_without_saving_a_bundle(self):
        candidates = [WINDOW] * 5
        self.kani_results = [FAILED] * len(candidates)
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "range_window", "--output-dir", directory]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", *candidates)) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 1)
            self.assertEqual(send.call_count, 6)
            self.assertEqual(self.kani_sources, candidates)
            self.assertIn("attempt 1/5 failed. Requesting a repair.", stderr.getvalue())
            self.assertIn("attempt 5/5 failed. Translation attempts exhausted.", stderr.getvalue())
            self.assertIn("window differs from specification", stderr.getvalue())
            self.assertFalse((Path(directory) / "range_window").exists())

    def test_kani_timeout_saves_pending_candidate_for_rerun(self):
        self.kani_results = [CommandTimeoutError("timed out after 1s"), PASSED]
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "range_window", "--output-dir", directory, "--kani-timeout", "1"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", WINDOW)) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 1)
            self.assertEqual(send.call_count, 2)
            self.assertIn("Kani timed out after 1s", stderr.getvalue())
            self.assertNotIn("Requesting a repair", stderr.getvalue())
            output = Path(directory)
            pending = output / ".pending" / "range_window"
            self.assertEqual((pending / "range_window.rs").read_text(), WINDOW)
            self.assertEqual((pending / "kani-report.log").read_text(), "Kani: timed out after 1s\n")
            self.assertFalse((output / "range_window").exists())

            argv[-1:] = ["300", "--kani-solver", "z3"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen") as send,
                patch("sys.stdout", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
            send.assert_not_called()
            self.assertFalse(pending.exists())
            self.assertEqual(self.kani_sources, [WINDOW, WINDOW])
            report = (output / "range_window" / "kani-report.log").read_bytes()
            self.assertIn(b"Kani solver: z3", report)
            self.assertTrue(report.endswith(PASSED.stdout))

    def test_kani_missing_success_verdict_consumes_an_attempt(self):
        self.kani_results = [
            Result(0, b"No proof harnesses found.\n", b""),
            PASSED,
        ]
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "--kani", "range_window", "--output-dir", directory, "--attempts", "2"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", WINDOW, WINDOW)) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
            self.assertEqual(self.kani_sources, [WINDOW, WINDOW])
            requests = [json.loads(call.args[0].data) for call in send.call_args_list]
            self.assertIn("Kani finished without a successful proof verdict", requests[2]["messages"][-1]["content"])
            report = Path(directory) / "range_window" / "kani-report.log"
            self.assertTrue(report.read_bytes().endswith(PASSED.stdout))

    def test_recheck_updates_existing_reports(self):
        examples = {"atomic_work_index": ATOMIC_CLAIM, "range_window": WINDOW}
        self.kani_results = [PASSED] * len(examples)
        with tempfile.TemporaryDirectory() as directory:
            for name, source in examples.items():
                bundle = Path(directory) / name
                bundle.mkdir()
                (bundle / f"{name}.rs").write_text(source)
            argv = ["check", *examples, "--output-dir", directory]
            with patch("sys.argv", argv), patch("sys.stdout", new_callable=StringIO):
                self.assertEqual(check.main(), 0)
            for name in examples:
                report = Path(directory) / name / "kani-report.log"
                self.assertTrue(report.read_bytes().endswith(PASSED.stdout))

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
            planner, translator = [json.loads(call.args[0].data) for call in send.call_args_list]
            example = check.ROOT / "atomic_work_index"
            contract = (example / "contract.md").read_text(encoding="utf-8").rstrip()
            source = (example / "atomic_work_index.c").read_text(encoding="utf-8").rstrip()
            planner_input = planner["messages"][1]["content"]
            self.assertEqual(planner_input, f"## Rust contract\n{contract}\n\n## Original C\n{source}")
            self.assertEqual(translator["messages"][1]["content"], f"{planner_input}\n\n## Translation brief\nPlan.")
            instructions = planner["messages"][0]["content"]
            self.assertIn("## Step-by-step implementation", instructions)
            self.assertIn("## Rust ownership and safety decisions", instructions)
            self.assertIn("## Boundary cases and verification", instructions)
            self.assertIn("Use the Rust contract for exact public signatures", translator["messages"][0]["content"])
            self.assertEqual(self.kani_sources, [ATOMIC_CLAIM])
            report = Path(directory) / "atomic_work_index" / "kani-report.log"
            self.assertTrue(report.read_bytes().endswith(PASSED.stdout))

    def test_all_bundled_c_examples_have_proofs_and_contracts(self):
        for example in check.select_examples([]):
            with self.subTest(example=example.name):
                self.assertTrue((example / "contract.md").is_file())
                self.assertIsNotNone(check.proof_path(example))

    def test_batch_selection_accepts_spaces_commas_and_repeated_exclusions(self):
        argv = ["agent", "range_window, atomic_work_index", "--exclude", "range_window",
                "parallel_sum", "atomic_work_index", "--exclude", "bitmap_flags,csv_field_count"]
        with patch("sys.argv", argv), patch.object(agent, "run_batch", return_value=0) as batch:
            self.assertEqual(agent.main(), 0)
        selected = batch.call_args.args[0]
        self.assertEqual([example.name for example in selected], ["atomic_work_index", "parallel_sum"])

    def test_default_batch_skips_excluded_examples(self):
        names = {example.name for example in check.select_examples([])}
        argv = ["agent", "--exclude", "atomic_work_index,range_window"]
        with patch("sys.argv", argv), patch.object(agent, "run_batch", return_value=0) as batch:
            self.assertEqual(agent.main(), 0)
        selected = batch.call_args.args[0]
        self.assertEqual({example.name for example in selected}, names - {"atomic_work_index", "range_window"})

    def test_named_corpora_select_examples_and_use_their_own_output_dirs(self):
        for name in ("mem_ownership_lifetimes", "buf_ptr_str", "arith_and_err"):
            with self.subTest(corpus=name):
                corpus = check.ROOT.parent / name
                argv = ["agent", "--corpus", name]
                with patch("sys.argv", argv), patch.object(agent, "run_batch", return_value=0) as batch:
                    self.assertEqual(agent.main(), 0)
                selected, args = batch.call_args.args
                self.assertEqual(len(selected), 40)
                self.assertEqual(args.output_dir, corpus / "generated-kani")
                for example in selected:
                    self.assertEqual(example.parent, corpus)
                    self.assertTrue((example / "contract.md").is_file())
                    self.assertIsNotNone(check.proof_path(example))

    def test_memory_corpus_rechecks_named_translation(self):
        corpus = check.ROOT.parent / "mem_ownership_lifetimes"
        name = "uaf_lookup"
        argv = ["check", "--corpus", corpus.name, name]
        with patch("sys.argv", argv), patch.object(check, "recheck_example") as recheck:
            self.assertEqual(check.main(), 0)
        recheck.assert_called_once_with(
            corpus / name, corpus / "generated-kani" / name / f"{name}.rs",
            "rustc", corpus / name / "proof.rs", timeout=check.KANI_TIMEOUT, solver=None,
        )

    def test_batch_selection_rejects_empty_or_unknown_names(self):
        for names, exclude, message in (
            (["range_window,"], [], "empty example name"),
            ([], ["typo"], "unknown example names"),
            (["range_window"], ["range_window"], "no examples left"),
        ):
            with self.subTest(names=names, exclude=exclude):
                with self.assertRaisesRegex(ValueError, message):
                    check.select_examples(names, exclude=exclude)

    def test_new_example_drafts_proof_before_translation_and_reuses_it(self):
        source = "pub fn identity(value: i32) -> i32 { value }\nfn main() {}\n"
        contract = "Expose pub fn identity(value: i32) -> i32 and return its argument."
        proof = """#![forbid(unsafe_code)]
#[path = "candidate.rs"]
mod candidate;
#[kani::proof]
fn verify() {
    let value: i32 = kani::any();
    assert_eq!(candidate::identity(value), value);
}
"""
        self.kani_results = [PASSED]
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            example = root / "identity"
            example.mkdir()
            (example / "identity.c").write_text("int identity(int value) { return value; }\n")
            output = root / "generated"
            argv = ["agent", "identity", "--kani", "--output-dir", str(output)]
            with (
                patch("sys.argv", argv),
                patch.object(check, "ROOT", root),
                patch("translator.urlopen", side_effect=model_replies(contract, proof, "Use the identity.", source)) as send,
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            requests = [json.loads(call.args[0].data) for call in send.call_args_list]
            self.assertEqual(len(requests), 4)
            self.assertIn("kani::any()", requests[1]["messages"][0]["content"])
            self.assertIn(contract, requests[3]["messages"][1]["content"])
            self.assertIn("using model-drafted proof", stdout.getvalue())
            self.assertIn(contract, (example / "contract.md").read_text())
            self.assertIn(proof.rstrip(), (example / "proof.rs").read_text())
            bundle = output / "identity"
            self.assertEqual((bundle / "identity.rs").read_text(), source)
            self.assertIn(b"drafted by the planning model", (bundle / "kani-report.log").read_bytes())

            with (
                patch("sys.argv", argv),
                patch.object(check, "ROOT", root),
                patch("translator.urlopen", side_effect=AssertionError("unexpected model request")),
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            self.assertIn("already verified. Skipping.", stdout.getvalue())
            self.assertEqual(self.kani_sources, [source])

            (example / "proof.rs").write_text(proof + "\n")
            self.kani_results = [PASSED]
            with (
                patch("sys.argv", argv),
                patch.object(check, "ROOT", root),
                patch("translator.urlopen", side_effect=AssertionError("unexpected model request")),
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            self.assertIn("existing candidate passed the Kani proof", stdout.getvalue())
            self.assertEqual(self.kani_sources, [source, source])

    def test_batch_resumes_failed_and_incomplete_outputs(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            complete = output / "atomic_work_index"
            complete.mkdir()
            (complete / "atomic_work_index.rs").write_text(ATOMIC_CLAIM)
            (complete / "translation-brief.md").write_text("Claim one slot.\n")
            (complete / "kani-report.log").write_bytes(PASSED.stdout)

            failed = output / "range_window"
            failed.mkdir()
            (failed / "range_window.rs").write_text("fn main() {}\n")
            (failed / "translation-brief.md").write_text("Use slice bounds.\n")
            (failed / "kani-report.log").write_bytes(FAILED.stdout)
            incomplete = output / "parallel_sum"
            incomplete.mkdir()
            (incomplete / "translation-brief.md").write_text("Previous brief.\n")

            self.kani_results = [FAILED, PASSED, PASSED]
            argv = ["agent", "atomic_work_index", "range_window", "parallel_sum",
                    "--output-dir", directory]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan window.", "Plan sum.", WINDOW, WINDOW)) as send,
                patch("sys.stdout", new_callable=StringIO) as stdout,
                patch("sys.stderr", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
            self.assertEqual(send.call_count, 4)
            self.assertIn("atomic_work_index: already verified. Skipping.", stdout.getvalue())
            self.assertEqual((complete / "kani-report.log").read_bytes(), PASSED.stdout)
            self.assertEqual((failed / "range_window.rs").read_text(), WINDOW)
            self.assertEqual((incomplete / "parallel_sum.rs").read_text(), WINDOW)
            previous = next((output / ".previous").glob("range_window-*/range_window/range_window.rs"))
            self.assertEqual(previous.read_text(), "fn main() {}\n")

            verified_sources = list(self.kani_sources)
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=AssertionError("unexpected model request")),
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            self.assertIn("Skipped 3 already verified.", stdout.getvalue())
            self.assertEqual(self.kani_sources, verified_sources)

    def test_translation_with_harness_still_rejects_unsafe_rust(self):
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

    def test_report_only_command_rejects_a_source_without_a_harness(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            example = root / "new_example"
            example.mkdir()
            (example / "new_example.c").write_text("int main(void) { return 0; }\n")
            with (
                patch("sys.argv", ["check", "new_example"]),
                patch.object(check, "ROOT", root),
                patch.object(check, "recheck_example") as recheck,
                patch("sys.stderr", new_callable=StringIO) as stderr,
                self.assertRaises(SystemExit) as error,
            ):
                check.main()
            self.assertEqual(error.exception.code, 2)
            self.assertIn("no Kani proof harness for new_example", stderr.getvalue())
            recheck.assert_not_called()
