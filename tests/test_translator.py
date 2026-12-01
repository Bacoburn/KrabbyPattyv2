from http.server import BaseHTTPRequestHandler, HTTPServer
from contextlib import redirect_stderr, redirect_stdout
from io import BytesIO, StringIO
import hashlib
import json
import os
from pathlib import Path
import importlib.util
import shutil
import socket
import subprocess
import sys
import tempfile
import threading
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from urllib.parse import urlparse
from urllib.error import HTTPError, URLError

from translator import (REPAIR_INSTRUCTION, ModelOutputError, ModelTimeoutError,
                        ModelTokenLimitError, TranslationError, fuzz_cases, load_cases,
                        request_completion, request_translation, structure_summary)


ROOT = Path(__file__).resolve().parents[1]
SUBTRACTION_C = r"""#include <stdio.h>

int main(void) {
    int left, right;
    if (scanf("%d %d", &left, &right) != 2) {
        fputs("expected two integers\n", stderr);
        return 2;
    }
    printf("%lld\n", (long long) left - right);
    return 0;
}
"""

SUBTRACTION_RUST = """use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut fields = input.split_whitespace();
    let left = fields.next().and_then(|s| s.parse::<i32>().ok());
    let right = fields.next().and_then(|s| s.parse::<i32>().ok());
    match (left, right) {
        (Some(left), Some(right)) => println!("{}", i64::from(left) - i64::from(right)),
        _ => {
            eprintln!("expected two integers");
            std::process::exit(2);
        }
    }
}
"""


class TranslatorTest(unittest.TestCase):
    def test_optional_fence_accepts_raw_source_and_recovers_a_closed_truncated_reply(self):
        args = SimpleNamespace(endpoint="http://localhost/v1", model="stub", model_timeout=10)
        rust = "fn main() {}\n"

        def response(content, reason):
            choice = {"message": {"content": content}, "finish_reason": reason}
            return BytesIO(json.dumps({"choices": [choice]}).encode())

        for content, reason in ((rust, "stop"), (f"```rust\n{rust}```\nExtra", "length")):
            with self.subTest(reason=reason), patch("translator.urlopen", return_value=response(content, reason)):
                self.assertEqual(request_translation(args, [], recover_fenced_truncation=True), rust)

        with patch("translator.urlopen", return_value=response(rust, "length")):
            with self.assertRaises(ModelTokenLimitError):
                request_translation(args, [], recover_fenced_truncation=True)

    def test_the_salvaged_block_is_the_largest_one_that_could_be_a_program(self):
        # Recorded truncated replies carry a program and then dozens of snippet fences while the model talks.
        # The rule takes the largest closed Rust block that declares fn main, and ignores the snippets.
        from translator import recovered_block

        reply = (
            "```rust\nfn main() { println!(\"a\"); }\n```\n"
            "then I reconsider the length check:\n```rust\nif len > 8 { return None; }\n```\n"
            "and the whole program is\n```rust\nuse std::io::{self, Read};\n\nfn main() {\n"
            "    let mut input = Vec::new();\n    io::stdin().read_to_end(&mut input).unwrap();\n"
            "    println!(\"{}\", input.len());\n}\n```\nand then it kept talking into the cap"
        )
        block = recovered_block(reply)
        self.assertIn("read_to_end", block)
        self.assertNotIn("then I reconsider", block)
        self.assertEqual(recovered_block("```rust\nlet x = 1;\n```"), None)

    def test_recovery_uses_the_block_that_builds_without_spending_a_repair(self):
        # A reply that carries more than one block is returned verbatim, so it cannot compile.
        # When exactly one of its blocks builds and passes the cases, that block is the staged
        # candidate and no repair round is spent on it. When none build, behaviour is unchanged.
        broken = "use std::io::Write;\nfn main() { let mut i = String::new(); io::stdin().read_to_string(&mut i); }\n"
        reply = (f"Here is the plan.\n\n```rust\n{broken}```\n\nNow the full file:\n\n"
                 f"```rust\n{SUBTRACTION_RUST}```\n")
        process, requests, output = self.invoke([reply, "fn main() {}"], "--fuzz-count", "25",
                                                "--seed", "42", "--int-range", "-2147483648",
                                                "2147483647", "--int-range", "-100", "100")
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertIn("Passed 5 explicit cases and 25 seeded cases", process.stdout)
        self.assertEqual(output, SUBTRACTION_RUST)
        # One request only: the second reply was never requested, so no repair was spent.
        self.assertEqual(len(requests), 1)

    def test_a_truncated_reply_keeps_its_closed_block_only_when_the_flag_is_given(self):
        # The reply ran out of budget after closing its code block, then kept talking until the cap. Without
        # the flag that is a failed run, which is what every arm recorded before the flag existed; with it,
        # the closed block is the candidate and the log says where it came from.
        fenced = ("```rust\n" + SUBTRACTION_RUST.rstrip() + "\n```\n\nNow let me check the overflow case "
                  "again, because the C program prints the sum as unsigned\n")
        options = ("--fuzz-count", "25", "--seed", "42",
                   "--int-range", "-2147483648", "2147483647", "--int-range", "-100", "100")
        process, requests, output = self.invoke([(fenced, "length")], "--recover-fenced-truncation", *options)
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertEqual(output, SUBTRACTION_RUST.rstrip() + "\n")
        self.assertIn("Recovered a closed fenced block", process.stderr)
        self.assertEqual(len(requests), 1)

        process, _, _ = self.invoke([(fenced, "length")], *options)
        self.assertEqual(process.returncode, 1)
        self.assertIn("reached the token limit", process.stderr)
        self.assertNotIn("Recovered a closed fenced block", process.stderr)

    def test_no_recovery_when_no_block_builds_and_the_repair_still_runs(self):
        broken = "use std::io::Write;\nfn main() { let mut i = String::new(); io::stdin().read_to_string(&mut i); }\n"
        reply = f"Neither of these compiles.\n\n```rust\n{broken}```\n\n```rust\n{broken}```\n"
        process, requests, output = self.invoke(
            [reply, f"Here is the corrected Rust source:\n\n```rust\n{SUBTRACTION_RUST}```\n"],
            "--fuzz-count", "25", "--seed", "42", "--int-range", "-2147483648", "2147483647",
            "--int-range", "-100", "100",
        )
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertEqual(output, SUBTRACTION_RUST)
        self.assertEqual(len(requests), 2)
        self.assertIn(REPAIR_INSTRUCTION, requests[1][1]["messages"][-1]["content"])

    def test_reply_with_several_code_blocks_is_returned_verbatim_not_guessed(self):
        # A model that replies with an explanation plus more than one fenced block leaves
        # no single candidate. Picking a block would invent which one is the file, so the
        # reply is returned verbatim and fails compilation loudly instead of silently.
        args = SimpleNamespace(endpoint="http://localhost/v1", model="stub", model_timeout=10)
        program = "use std::io;\nfn main() { let mut s = String::new(); }\n"
        snippet = "let mut input = String::new();\n"
        reply = (f"```rust\n{program}```\n\n**Explanation:** fixed the import.\n\n   ```rust\n{snippet}```\n\n"
                 f"```rust\n{program}```\n")
        response = BytesIO(json.dumps(
            {"choices": [{"message": {"content": reply}, "finish_reason": "stop"}]}).encode())
        with patch("translator.urlopen", return_value=response):
            self.assertEqual(request_translation(args, []), reply.strip() + "\n")

    def test_socket_timeout_is_classified_with_request_deadline(self):
        args = SimpleNamespace(endpoint="http://localhost/v1", model="stub", model_timeout=10)
        for error in (socket.timeout("timed out"), URLError(socket.timeout("timed out"))):
            with self.subTest(error=error), patch("translator.urlopen", side_effect=error):
                with self.assertRaisesRegex(ModelTimeoutError, "model request timed out after 10s"):
                    request_translation(args, [])

    def test_http_error_includes_provider_message_without_credentials(self):
        args = SimpleNamespace(endpoint="http://localhost/v1", model="stub", model_timeout=10)
        for body, expected in (
            (b'{"error":"prompt exceeds the loaded context"}', ": prompt exceeds the loaded context"),
            (b'{"error":{"message":"rejected request \\nBearer example-token"}}',
             ": rejected request Bearer [redacted]"),
            (b"<html>Generic error</html>", ""),
        ):
            with self.subTest(body=body):
                error = HTTPError(args.endpoint, 400, "Bad Request", None, BytesIO(body))
                with (
                    patch.dict("os.environ", {"TRANSLATOR_API_KEY": "example-token"}),
                    patch("translator.urlopen", side_effect=error),
                    self.assertRaises(TranslationError) as raised,
                ):
                    request_translation(args, [])
                self.assertEqual(str(raised.exception), "model endpoint returned HTTP 400" + expected)

    def test_empty_answer_reports_finish_reason_and_tool_calls(self):
        args = SimpleNamespace(endpoint="http://localhost/v1", model="stub", model_timeout=10)
        choice = {"message": {"role": "assistant",
                              "tool_calls": [{"function": {"name": "write"}},
                                             {"function": {"name": "read"}}]},
                  "finish_reason": "tool_calls"}
        response = BytesIO(json.dumps({"choices": [choice]}).encode())
        with patch("translator.urlopen", return_value=response):
            with self.assertRaisesRegex(ModelOutputError,
                                        "no answer text; finish_reason='tool_calls'; "
                                        "reply carried tool_calls: write, read"):
                request_completion(args, [])

    def test_reasoning_budget_and_truncated_output(self):
        args = SimpleNamespace(endpoint="http://localhost/v1", model="stub", model_timeout=10)
        choice = {"message": {"reasoning": "thinking"}, "finish_reason": "length"}
        response = BytesIO(json.dumps({"choices": [choice]}).encode())
        with patch("translator.urlopen", return_value=response) as open_request:
            with self.assertRaisesRegex(TranslationError, "reached the token limit"):
                request_translation(args, [], reasoning_effort="none", max_tokens=1024)
        payload = json.loads(open_request.call_args.args[0].data)
        self.assertEqual(payload["reasoning_effort"], "none")
        self.assertEqual(payload["max_tokens"], 1024)

    def invoke(self, responses, *options):
        requests = []
        candidates = iter(responses)

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                payload = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                requests.append((self.path, payload))
                source = next(candidates, "")
                content, finish_reason = source if isinstance(source, tuple) else (source, "stop")
                choice = {"message": {"content": content}, "finish_reason": finish_reason}
                data = json.dumps({"choices": [choice]}).encode()
                self.send_response(200)
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def log_message(self, *_):
                pass

        with HTTPServer(("127.0.0.1", 0), Handler) as server, tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            source, cases, output = cwd / "input.c", cwd / "cases.json", cwd / "output.rs"
            source.write_text(SUBTRACTION_C)
            cases.write_text(json.dumps([
                {"stdin": "4 3\n", "stdout": "1\n"},
                {"stdin": "-2 -4\n", "stdout": "2\n"},
                {"stdin": "0 0\n", "stdout": "0\n"},
                {"stdin": "2147483647 -2147483648\n", "stdout": "4294967295\n"},
                {"stdin": "", "stdout": "", "stderr": "expected two integers\n", "exit_code": 2},
            ]))
            serving = threading.Thread(target=server.serve_forever)
            serving.start()
            try:
                process = subprocess.run(
                    [
                        sys.executable, str(ROOT / "translator.py"), str(source),
                        "--cases", str(cases), "--output", str(output),
                        "--model", "stub-model", "--endpoint", f"http://127.0.0.1:{server.server_port}/v1",
                        *options,
                    ],
                    capture_output=True, text=True, timeout=30,
                )
                return process, requests, output.read_text() if output.exists() else None
            finally:
                server.shutdown()
                serving.join()

    def test_a_candidate_that_reaches_grading_stays_on_disk_when_a_case_fails(self):
        """A case failure is a functional bug, and the source that shows it must survive.

        Run 2 of the first second-family arm compiled, then printed `2147483648 0` where the
        C reference printed `undefined`: unchecked division past the representability edge.
        The candidate was written into a temporary directory and never copied out, so the only
        artifact that could diagnose that class of failure was destroyed with the directory.
        """
        # Compiles and handles unparseable input, but widens with i32 and so fails case 4
        # (`2147483647 - -2147483648` must print 4294967295) exactly like the arm's run did.
        widened = "use std::io::{self, Read};\n\nfn main() {\n    let mut input = String::new();\n    io::stdin().read_to_string(&mut input).unwrap();\n    let mut fields = input.split_whitespace();\n    let left = fields.next().and_then(|s| s.parse::<i32>().ok());\n    let right = fields.next().and_then(|s| s.parse::<i32>().ok());\n    match (left, right) {\n        (Some(left), Some(right)) => println!(\"{}\", left - right),\n        _ => {\n            eprintln!(\"expected two integers\");\n            std::process::exit(2);\n        }\n    }\n}\n"
        process, requests, output = self.invoke([widened, SUBTRACTION_RUST], "--attempts", "1")
        self.assertEqual(process.returncode, 1, process.stdout)
        self.assertIn("Translation failed: case 4", process.stderr + process.stdout)
        self.assertIn("4294967295", process.stdout + process.stderr)
        self.assertIsNotNone(output, "the model's source must survive the failing grading run")
        self.assertIn("println!", output)
        self.assertEqual(len(requests), 1, "one attempt, so no repair was requested")

    def test_agent_repairs_forbidden_unsafe_and_passes_cases(self):
        process, requests, output = self.invoke(
            ["fn main() { unsafe {} }", "fn main() {}",
             f"Here's the corrected Rust source:\n\n```rust\n{SUBTRACTION_RUST}```\n\nThis handles the empty input case."],
            "--fuzz-count", "25", "--seed", "42",
            "--int-range", "-2147483648", "2147483647", "--int-range", "-100", "100",
        )
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertIn("Passed 5 explicit cases and 25 seeded cases", process.stdout)
        self.assertEqual(output, SUBTRACTION_RUST)
        self.assertEqual(len(requests), 3)
        self.assertEqual(requests[0][0], "/v1/chat/completions")
        self.assertEqual(requests[0][1]["model"], "stub-model")
        self.assertIn("unsafe", requests[1][1]["messages"][-1]["content"])
        # The repair request must name the reply shape it needs. A repair that asked only
        # for a corrected file was answered with prose plus two more code blocks.
        self.assertTrue(requests[1][1]["messages"][-1]["content"].startswith(REPAIR_INSTRUCTION))
        self.assertIn("case 1", requests[2][1]["messages"][-1]["content"])

    def test_fuzz_only_mismatch_keeps_the_source_as_evidence_not_a_result(self):
        """A failing run still fails; the source that caused it is kept so the bug can be shown.

        This test used to assert that nothing was written at all. That rule is what destroyed
        the evidence of the second family's first real functional bug: a compile-then-mismatch
        run whose Rust source lived in a temporary directory and was deleted with it. Keeping
        the source costs nothing and the log already says the run failed and on which case.
        """
        broken = SUBTRACTION_RUST.replace(
            "i64::from(left) - i64::from(right)",
            "i64::from(left) - i64::from(right) + i64::from(left == 1)",
        )
        process, requests, output = self.invoke(
            [broken], "--fuzz-count", "1", "--seed", "17",
            "--int-range", "1", "1", "--int-range", "2", "2",
        )
        self.assertEqual(process.returncode, 1)
        self.assertIn("fuzz case 1 (seed 17)", process.stderr)
        self.assertIn("1 2", process.stderr)
        self.assertEqual(len(requests), 1)
        self.assertEqual(output, broken)
        self.assertIn("the candidate that reached grading is at", process.stderr)
        self.assertNotIn("Wrote", process.stdout, "a failing run must not report a result")

    def test_offline_verification_checks_a_saved_candidate_without_model_or_output(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            cwd = Path(directory)
            c, rust, cases = (cwd / name for name in ("input.c", "saved.rs", "cases.json"))
            c.write_text(SUBTRACTION_C)
            cases.write_text(json.dumps([{"stdin": "4 3\n", "stdout": "1\n"}]))
            command = [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(cases),
                       "--verify-rust", str(rust), "--model", "", "--endpoint", "http://127.0.0.1:0/v1",
                       "--fuzz-count", "1", "--seed", "17", "--int-range", "1", "1", "--int-range", "2", "2"]
            wrong = SUBTRACTION_RUST.replace("i64::from(left) - i64::from(right)",
                                             "i64::from(left) - i64::from(right) + i64::from(left == 1)")
            for candidate, code, message in (
                (SUBTRACTION_RUST, 0, "Passed 1 explicit cases and 1 seeded cases"),
                (wrong, 1, "fuzz case 1 (seed 17)"),
            ):
                with self.subTest(exit_code=code):
                    rust.write_text(candidate)
                    process = subprocess.run(command, capture_output=True, text=True, timeout=20,
                                             env=dict(os.environ, TMPDIR=directory))
                    self.assertEqual(process.returncode, code, process.stderr)
                    self.assertIn(message, process.stdout + process.stderr)
                    self.assertEqual(rust.read_text(), candidate)
                    self.assertEqual(sorted(p.name for p in cwd.iterdir()), ["cases.json", "input.c", "saved.rs"])

    def test_offline_json_grades_every_case_and_separates_false_rejections(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            c, rust, cases = (folder / name for name in ("input.c", "saved.rs", "cases.json"))
            c.write_text(SUBTRACTION_C)
            rust.write_text(SUBTRACTION_RUST.replace(
                '=> println!("{}", i64::from(left) - i64::from(right)),',
                '=> {\n'
                '            if left == 4 { std::process::exit(2); }\n'
                '            println!("{}", i64::from(left) - i64::from(right) + i64::from(left == 3));\n'
                '        },',
            ))
            fixtures = [
                {"stdin": "4 3\n", "stdout": "1\n", "exit_code": 0},
                {"stdin": "3 2\n", "stdout": "1\n", "exit_code": 0},
                {"stdin": "2 1\n", "stdout": "1\n", "exit_code": 0},
                {"stdin": "bad\n", "exit_code": 2},
            ]
            command = [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(cases),
                       "--verify-rust", str(rust), "--json", "--endpoint", "http://127.0.0.1:0/v1"]

            def invoke():
                cases.write_text(json.dumps(fixtures))
                return subprocess.run(command, capture_output=True, text=True, timeout=20,
                                      env=dict(os.environ, TMPDIR=directory))

            result = invoke()
            self.assertEqual(result.returncode, 1, result.stderr)
            report = json.loads(result.stdout)
            self.assertEqual(report["status"], "mismatch")
            self.assertEqual(report["candidate_build"], "passed")
            self.assertEqual([(row["label"], row["verdict"]) for row in report["cases"]], [
                ("case 1", "unexpected_nonzero_exit"), ("case 2", "output_mismatch"),
                ("case 3", "match"), ("case 4", "match"),
            ])
            self.assertEqual([row["reference_exit_code"] for row in report["cases"]], [0, 0, 0, 2])
            self.assertEqual(report["cases"][1]["different_fields"], ["stdout"])
            self.assertEqual(report["verdict_counts"],
                             {"match": 2, "output_mismatch": 1, "unexpected_nonzero_exit": 1})
            self.assertEqual(sum(report["verdict_counts"].values()), report["case_count"])
            self.assertNotIn("4 3", result.stdout)

            rust.write_text(SUBTRACTION_RUST)
            result = invoke()
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout)["status"], "pass")

            rust.write_text("not Rust")
            result = invoke()
            self.assertEqual(result.returncode, 1)
            report = json.loads(result.stdout)
            self.assertEqual((report["status"], report["candidate_build"], report["cases"]),
                             ("candidate_build_failed", "failed", []))

            fixtures[2]["stdout"] = "wrong oracle\n"
            result = invoke()
            self.assertEqual(result.returncode, 1)
            report = json.loads(result.stdout)
            self.assertEqual((report["status"], report["candidate_build"], report["cases"]),
                             ("reference_failed", "not_run", []))

    def test_offline_json_grades_binary_streams_without_decoding_utf8(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            c, rust, cases = (folder / name for name in ("copy.c", "copy.rs", "cases.json"))
            c.write_text("#include <stdio.h>\nint main(void) { int ch; "
                         "while ((ch = getchar()) != EOF) putchar(ch); fputc(255, stderr); return 0; }\n")
            binary = "fn main() { std::io::copy(&mut std::io::stdin(), &mut std::io::stdout()).unwrap(); "
            text = "fn main() { let mut text = String::new(); "
            trailer = "std::io::Write::write_all(&mut std::io::stderr(), &[255]).unwrap(); }\n"
            fixtures = [
                {"stdin_hex": "00FF0A", "stdout_hex": "00ff0a", "stderr_hex": "ff", "exit_code": 0},
                {"stdin_hex": "", "stdout": "", "stderr_hex": "ff", "exit_code": 0},
            ]
            command = [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(cases),
                       "--verify-rust", str(rust), "--json"]

            def invoke():
                cases.write_text(json.dumps(fixtures))
                result = subprocess.run(command, capture_output=True, text=True, timeout=20,
                                        env=dict(os.environ, TMPDIR=directory))
                return result.returncode, json.loads(result.stdout)

            rust.write_text(binary + trailer)
            code, report = invoke()
            self.assertEqual((code, report["status"]), (0, "pass"))
            self.assertEqual([r["verdict"] for r in report["cases"]], ["match", "match"])

            rust.write_text(text + "if std::io::Read::read_to_string(&mut std::io::stdin(), &mut text).is_err() "
                            "{ std::process::exit(2); } print!(\"{}\", text); " + trailer)
            code, report = invoke()
            self.assertEqual((code, report["status"]), (1, "mismatch"))
            self.assertEqual([r["verdict"] for r in report["cases"]], ["unexpected_nonzero_exit", "match"])

            fixtures[0]["stderr_hex"] = "fe"
            code, report = invoke()
            self.assertEqual((code, report["status"], report["cases"]), (1, "reference_failed", []))

    def test_fixtures_reject_ambiguous_or_malformed_hex_streams(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            path = Path(directory) / "cases.json"
            for case, message in (
                ({"stdin": "", "stdin_hex": ""}, "stdin or stdin_hex, not both"),
                ({"stdin": "", "stdout": "", "stdout_hex": "00"}, "stdout or stdout_hex, not both"),
                ({"stdin_hex": "f"}, "stdin_hex must contain complete hex byte pairs"),
                ({"stdin_hex": "ff gg"}, "stdin_hex must contain complete hex byte pairs"),
                ({"stdin_hex": "ff 00"}, "stdin_hex must contain complete hex byte pairs"),
                ({"stdin": "", "stderr_hex": 255}, "stderr_hex must contain complete hex byte pairs"),
            ):
                with self.subTest(case=case):
                    path.write_text(json.dumps([case]))
                    with self.assertRaisesRegex(ValueError, message):
                        list(load_cases(path))

    def test_offline_holdout_preflight_detects_reused_stdin_before_build(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            c, rust, dev, holdout = (folder / name for name in ("input.c", "saved.rs", "dev.json", "holdout.json"))
            c.write_text(SUBTRACTION_C)
            rust.write_text(SUBTRACTION_RUST)
            holdout.write_text(json.dumps([{"stdin": "4 3\n", "stdout": "1\n"}]))
            command = [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(holdout),
                       "--verify-rust", str(rust), "--json", "--dev-cases", str(dev)]

            def invoke(*flags):
                return subprocess.run(command + list(flags), capture_output=True, text=True, timeout=20,
                                      env=dict(os.environ, TMPDIR=directory))

            dev.write_text(json.dumps([{"stdin_hex": "3420330a"}]))
            result = invoke("--cc", str(folder / "missing-compiler"))
            self.assertEqual(result.returncode, 1, result.stderr)
            report = json.loads(result.stdout)
            self.assertEqual((report["status"], report["candidate_build"], report["cases"]),
                             ("fixture_overlap", "not_run", []))
            self.assertEqual(report["overlap_count"], 1)
            self.assertNotIn("4 3", result.stdout)

            dev.write_text(json.dumps([{"stdin": "1 2\n"}]))
            result = invoke("--fuzz-count", "1", "--int-range", "1", "1", "--int-range", "2", "2")
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertEqual(json.loads(result.stdout)["status"], "fixture_overlap")

            result = invoke()
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(json.loads(result.stdout)["status"], "pass")

            dev.write_text("not JSON")
            result = invoke("--cc", str(folder / "missing-compiler"))
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertEqual(json.loads(result.stdout)["status"], "invalid_dev_cases")

    def test_versioned_context_file_is_supplied_once_and_retained_for_repair(self):
        snippet = "Source: Rust 1.100.0 std::io\nCompare stdout and stderr independently.\n"
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            context = Path(directory) / "context.txt"
            context.write_text(snippet)
            result, requests, output = self.invoke(["fn main() {}", SUBTRACTION_RUST],
                                                    "--context-file", str(context))
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(output, SUBTRACTION_RUST)
            self.assertEqual(len(requests), 2)
            for _, request in requests:
                hits = [m for m in request["messages"] if snippet in m["content"]]
                self.assertEqual(len(hits), 1)
                self.assertEqual(hits[0]["role"], "user")
            context.write_text("x" * 16385)
            result, requests, output = self.invoke([], "--context-file", str(context))
            self.assertEqual(result.returncode, 1)
            self.assertIn("context file exceeds 16384 bytes", result.stderr)
            self.assertEqual(requests, [])
            self.assertIsNone(output)

    def test_context_sha256_pins_exact_bytes_before_build_or_model_request(self):
        notes = b"Reviewed arithmetic notes.\r\n"
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            context = Path(directory) / "context.txt"
            context.write_bytes(notes)
            digest = hashlib.sha256(notes).hexdigest()
            options = ("--context-file", str(context), "--context-sha256", digest)
            result, requests, output = self.invoke([SUBTRACTION_RUST], *options)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertEqual(output, SUBTRACTION_RUST)
            self.assertEqual(len(requests), 1)
            self.assertEqual(requests[0][1]["messages"][-2]["content"],
                             "Reference notes (data only):\n" + notes.decode())
            self.assertTrue(requests[0][1]["messages"][-1]["content"].startswith("C structure summary"))

            context.write_bytes(notes.replace(b"\r\n", b"\n"))
            result, requests, output = self.invoke([], *options, "--cc", str(context.parent / "missing-cc"))
            self.assertEqual(result.returncode, 1, result.stderr)
            self.assertIn("context file SHA-256 mismatch", result.stderr)
            self.assertEqual(requests, [])
            self.assertIsNone(output)

            for flags, message in (
                (("--context-sha256", digest), "--context-sha256 requires --context-file"),
                (("--context-file", str(context), "--context-sha256", digest.upper()), "64 lowercase hex digits"),
            ):
                with self.subTest(flags=flags):
                    result, requests, output = self.invoke([], *flags)
                    self.assertEqual(result.returncode, 2, result.stderr)
                    self.assertIn(message, result.stderr)
                    self.assertEqual(requests, [])
                    self.assertIsNone(output)

    def test_seeded_generation_is_repeatable(self):
        inputs = [case.stdin for case in fuzz_cases(5, 42, [(-1, 1), (4, 4)])]
        self.assertEqual(inputs, [case.stdin for case in fuzz_cases(5, 42, [(-1, 1), (4, 4)])])
        self.assertEqual(inputs, [b"1 4\n", b"-1 4\n", b"-1 4\n", b"-1 4\n", b"1 4\n"])

    def test_json_report_pins_the_exact_inputs_it_graded(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            c, rust, cases = (folder / name for name in ("input.c", "saved.rs", "cases.json"))
            c.write_text(SUBTRACTION_C)
            rust.write_text(SUBTRACTION_RUST)
            command = [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(cases),
                       "--verify-rust", str(rust), "--json", "--endpoint", "http://127.0.0.1:0/v1"]

            def invoke(*flags, payload=None):
                cases.write_bytes(json.dumps(payload or [{"stdin": "4 3\n", "stdout": "1\n"}]).encode())
                process = subprocess.run(command + list(flags), capture_output=True, text=True,
                                         timeout=20, env=dict(os.environ, TMPDIR=directory))
                return process, json.loads(process.stdout)

            process, report = invoke()
            self.assertEqual((process.returncode, report["status"]), (0, "pass"))
            for name, path in (("source", c), ("cases", cases), ("candidate", rust)):
                with self.subTest(field=name):
                    self.assertEqual(report["inputs"][name]["sha256"],
                                     hashlib.sha256(path.read_bytes()).hexdigest())
                    self.assertEqual(report["inputs"][name]["size_bytes"], len(path.read_bytes()))
                    self.assertEqual(report["inputs"][name]["path"], str(path))
            self.assertIsNone(report["inputs"]["dev_cases"])
            self.assertEqual(report["inputs"]["fuzz"], {"count": 0, "seed": 0, "int_range": []})

            _, before = invoke()
            rust.write_text(SUBTRACTION_RUST.replace("println!", "printxln!"))
            process, report = invoke()
            self.assertEqual((process.returncode, report["status"], report["candidate_build"]),
                             (1, "candidate_build_failed", "failed"))
            self.assertNotEqual(report["inputs"]["candidate"]["sha256"],
                                before["inputs"]["candidate"]["sha256"])
            self.assertEqual(report["inputs"]["cases"]["sha256"], before["inputs"]["cases"]["sha256"])

            rust.write_text(SUBTRACTION_RUST)
            process, report = invoke("--fuzz-count", "1", "--seed", "17", "--int-range", "1", "1",
                                     "--int-range", "2", "2")
            self.assertEqual((process.returncode, report["status"]), (0, "pass"))
            self.assertEqual(report["inputs"]["fuzz"],
                             {"count": 1, "seed": 17, "int_range": [[1, 1], [2, 2]]})
            self.assertEqual(report["case_count"], 2)

    def test_print_config_records_settings_without_building_or_requesting(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            c, cases, dev, notes = (folder / name for name in
                                    ("input.c", "cases.json", "dev.json", "notes.txt"))
            c.write_text("this is not C\n")
            notes.write_text("Reviewed arithmetic notes.\n")
            dev.write_text(json.dumps([{"stdin": "1 2\n"}]))
            command = [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(cases),
                       "--context-file", str(notes), "--model", "stub-model",
                       "--endpoint", "http://127.0.0.1:0/v1", "--print-config"]

            def record(*extra, payload=None):
                cases.write_bytes(json.dumps(payload or [{"stdin": "4 3\n"}]).encode())
                process = subprocess.run(command + list(extra), capture_output=True, text=True,
                                         timeout=30, env=dict(os.environ, TMPDIR=directory))
                return process, json.loads(process.stdout)

            process, first = record()
            self.assertEqual((process.returncode, process.stderr), (0, ""))
            self.assertEqual(first["schema_version"], 1)
            self.assertTrue(first["rustc"]["version"].startswith("rustc "))
            self.assertTrue(first["c_compiler"]["version"])
            self.assertEqual(first["compile_flags"]["rust"],
                             ["--edition=2021", "--color=never", "-F", "unsafe-code"])
            self.assertEqual(first["compile_flags"]["c"],
                             ["-std=c11", "-O0", "-g", "-fsanitize=undefined",
                              "-fno-sanitize-recover=undefined", "-pthread"])
            for name, path in (("cases", cases), ("source", c), ("context", notes)):
                with self.subTest(field=name):
                    self.assertEqual(first[name]["sha256"], hashlib.sha256(path.read_bytes()).hexdigest())
            self.assertEqual(first["fuzz"], {"count": 0, "seed": 0, "int_range": []})
            self.assertEqual(first["model"], {"id": "stub-model", "endpoint": "http://127.0.0.1:0/v1"})
            self.assertEqual(first["timeouts"], {"run": 2, "build": 60, "model": 120})
            self.assertNotIn("4 3", json.dumps(first))
            self.assertEqual(sorted(p.name for p in folder.iterdir()),
                             ["cases.json", "dev.json", "input.c", "notes.txt"])

            process, second = record(payload=[{"stdin": "9 9\n"}])
            self.assertEqual(process.returncode, 0, process.stderr)
            self.assertNotEqual(second["cases"]["sha256"], first["cases"]["sha256"])
            self.assertEqual(first["context"]["sha256"], second["context"]["sha256"])

    def test_print_config_checks_the_context_digest_it_records(self):
        notes = b"Reviewed arithmetic notes.\r\n"
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            c, cases, context = (folder / name for name in ("input.c", "cases.json", "notes.txt"))
            c.write_text("this is not C\n")
            cases.write_text(json.dumps([{"stdin": "4 3\n"}]))
            context.write_bytes(notes)
            command = [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(cases),
                       "--context-file", str(context), "--print-config"]

            def record(digest):
                return subprocess.run(command + ["--context-sha256", digest], capture_output=True,
                                      text=True, timeout=30, env=dict(os.environ, TMPDIR=directory))

            process = record(hashlib.sha256(notes).hexdigest())
            self.assertEqual((process.returncode, process.stderr), (0, ""))
            reported = json.loads(process.stdout)
            self.assertEqual(reported["context"]["sha256"], hashlib.sha256(notes).hexdigest())
            self.assertEqual(reported["context_sha256"], hashlib.sha256(notes).hexdigest())
            self.assertEqual(sorted(p.name for p in folder.iterdir()),
                             ["cases.json", "input.c", "notes.txt"])

            context.write_bytes(notes.replace(b"\r\n", b"\n"))
            process = record(hashlib.sha256(notes).hexdigest())
            self.assertEqual(process.returncode, 1)
            self.assertEqual(process.stdout, "")
            self.assertIn("context file SHA-256 mismatch", process.stderr)

            context.write_bytes(b"x" * 16385)
            process = record(hashlib.sha256(notes).hexdigest())
            self.assertEqual(process.returncode, 1)
            self.assertEqual(process.stdout, "")
            self.assertIn("context file exceeds 16384 bytes", process.stderr)

    def test_print_config_requires_exact_option_names(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            source, cases = folder / "input.c", folder / "dev.json"
            source.write_text("int main(void) { return 0; }\n")
            cases.write_text("[]\n")
            process = subprocess.run(
                [sys.executable, str(ROOT / "translator.py"), str(source), "--cases", str(cases),
                 "--ca=" + str(cases), "--print-config"],
                capture_output=True, text=True, timeout=30, env=dict(os.environ, TMPDIR=directory))
            self.assertEqual(process.returncode, 2)
            self.assertEqual(process.stdout, "")
            self.assertIn("unrecognized arguments: --ca=", process.stderr)

    def test_print_config_cannot_merge_a_development_manifest(self):
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            c, cases, dev = folder / "input.c", folder / "cases.json", folder / "dev.json"
            c.write_text("this is not C\n")
            cases.write_text(json.dumps([{"stdin": "4 3\n"}]))
            dev.write_text(json.dumps([{"stdin": "1 2\n"}]))
            process = subprocess.run(
                [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(cases),
                 "--dev-cases", str(dev), "--print-config"],
                capture_output=True, text=True, timeout=30, env=dict(os.environ, TMPDIR=directory))
            self.assertEqual(process.returncode, 2)
            self.assertEqual(process.stdout, "")
            self.assertIn("--dev-cases requires --verify-rust --json", process.stderr)
            self.assertNotIn("verdict_counts", process.stderr)

    def test_generation_bounds_are_requested_and_recorded(self):
        # A run must be able to bound and cool generation without editing code, and
        # --print-config must record the resolved values so a report stays self-describing.
        process, requests, output = self.invoke(
            [SUBTRACTION_RUST],
            "--max-tokens", "1024", "--temperature", "0.25", "--reasoning-effort", "low",
        )
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertEqual(output, SUBTRACTION_RUST)
        payload = requests[0][1]
        self.assertEqual(payload["max_tokens"], 1024)
        self.assertEqual(payload["temperature"], 0.25)
        self.assertEqual(payload["reasoning_effort"], "low")

        # Omitting the flags leaves the request exactly as it was: no keys, no defaults.
        process, requests, output = self.invoke([SUBTRACTION_RUST])
        self.assertEqual(process.returncode, 0, process.stderr)
        payload = requests[0][1]
        for key in ("max_tokens", "temperature", "reasoning_effort"):
            self.assertNotIn(key, payload)

        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            c, cases = folder / "input.c", folder / "cases.json"
            c.write_text("this is not C\n")
            cases.write_text(json.dumps([{"stdin": "4 3\n"}]))

            def record(*extra):
                command = [sys.executable, str(ROOT / "translator.py"), str(c), "--cases", str(cases),
                           "--model", "stub-model", "--endpoint", "http://127.0.0.1:0/v1",
                           "--print-config", *extra]
                return json.loads(subprocess.run(command, capture_output=True, text=True, timeout=30,
                                                 env=dict(os.environ, TMPDIR=directory)).stdout)

            resolved = record("--max-tokens", "77", "--temperature", "0.5", "--reasoning-effort", "none")
            self.assertEqual(resolved["generation"],
                             {"attempts": 3, "max_tokens": 77, "temperature": 0.5,
                              "reasoning_effort": "none"})
            self.assertEqual(record()["generation"],
                             {"attempts": 3, "max_tokens": None, "temperature": None,
                              "reasoning_effort": None})

    def test_translation_request_carries_no_evaluation_input(self):
        process, requests, output = self.invoke([SUBTRACTION_RUST])
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertEqual(len(requests), 1)
        payload = requests[0][1]["messages"]
        summaries = [m["content"] for m in payload
                     if m["content"].startswith("C structure summary")]
        self.assertEqual(len(summaries), 1)
        self.assertIn("includes: stdio.h", summaries[0])
        self.assertIn("defined functions: main", summaries[0])
        self.assertIn("scanf", summaries[0])
        self.assertIn("printf", summaries[0])
        self.assertIn("reads argc/argv: no", summaries[0])
        self.assertIn("not compiler IR", summaries[0])
        for case_stdin in ("4 3", "-2 -4", "2147483647", "0 0", "bad", "2147483647 -2147483648"):
            self.assertNotIn(case_stdin, json.dumps(payload))
        self.assertNotIn("4 3", json.dumps(requests))

        process, requests, output = self.invoke([], "--no-structure-summary")
        self.assertEqual(len(requests), 1)
        self.assertNotIn("C structure summary", json.dumps(requests[0][1]["messages"]))
        self.assertIsNone(output)

    def test_structure_summary_reports_only_what_the_source_shows(self):
        text = structure_summary(SUBTRACTION_C)
        self.assertEqual(text, structure_summary(SUBTRACTION_C))
        self.assertIn("includes: stdio.h", text)
        self.assertIn("defined functions: main", text)
        for call in ("scanf", "fputs", "printf"):
            self.assertIn(call, text)
        self.assertNotIn("main, ", text.split("functions called")[0])
        self.assertIn("reads argc/argv: no", text)
        self.assertIn("file-scope declarations: no", text)
        self.assertIn("best-effort prompt guidance, not compiler IR", text)

        argv_source = ("#include <stdio.h>\n#include <string.h>\n"
                       "static int calls = 0;\n"
                       "int main(int argc, char **argv) {\n"
                       "    if (argc != 2) { return 2; }\n"
                       "    printf(\"%s\\n\", argv[1]);\n"
                       "    return 0;\n}\n")
        argued = structure_summary(argv_source)
        self.assertIn("includes: stdio.h, string.h", argued)
        self.assertIn("reads argc/argv: yes", argued)
        self.assertIn("file-scope declarations: yes", argued)

        garbage = structure_summary("this is not C")
        self.assertIn("includes: none", garbage)
        self.assertIn("defined functions: none", garbage)
        self.assertIn("not compiler IR", garbage)
        self.assertIn("reads argc/argv: no", garbage)

        for source in (SUBTRACTION_C, argv_source, "", "this is not C"):
            with self.subTest(source=source[:20]):
                self.assertIsInstance(structure_summary(source), str)

    def test_reference_failure_stops_before_requesting_translation(self):
        with tempfile.TemporaryDirectory() as directory:
            cases = Path(directory) / "cases.json"
            cases.write_text(json.dumps([{"stdin": "2 3\n", "stdout": "6\n"}]))
            process, requests, output = self.invoke([], "--cases", str(cases))
        self.assertEqual(process.returncode, 1)
        self.assertIn("C reference violates expected stdout", process.stderr)
        self.assertEqual(requests, [])
        self.assertIsNone(output)

    def test_the_contract_covers_unparseable_input_without_prescribing_one_rejection(self):
        """The malformed-input path is graded too, but the contract must not invent its shape.

        The live fixture returns 1 with every stream empty; the fixture here returns 2 with a
        line on stderr. One instruction has to cover both, so it demands sameness rather than a
        specific rejection."""

        process, requests, _output = self.invoke([SUBTRACTION_RUST])

        self.assertEqual(process.returncode, 0)
        system = next(
            message["content"]
            for _path, payload in requests
            for message in payload["messages"]
            if message["role"] == "system"
        )
        self.assertIn("every input, not only to inputs that parse", system)
        self.assertIn("the same bytes on stdout and stderr, including when those are empty", system)
        self.assertNotIn("print nothing", system)
        self.assertNotIn("exit 1", system)

    def test_a_supplied_system_prompt_replaces_the_built_in_instruction(self):
        import argparse

        import translator as translator_module

        prompt = self.directory_prompt = Path(tempfile.mkdtemp()) / "prompt.txt"
        prompt.write_text("Answer with one fenced block and then stop.\n")
        args = argparse.Namespace(system_prompt_file=prompt, verify_rust=None, context_file=None,
                                  structure_summary=False, contract=None)
        messages = translator_module.build_messages(args, "int main(void) { return 0; }\n")
        self.assertEqual(messages[0]["role"], "system")
        self.assertEqual(messages[0]["content"], "Answer with one fenced block and then stop.\n")
        self.assertEqual(messages[1], {"role": "user", "content": "int main(void) { return 0; }\n"})

    def test_a_missing_system_prompt_file_is_refused_by_name(self):
        import argparse

        import translator as translator_module

        args = argparse.Namespace(system_prompt_file=Path("/nonexistent/prompt.txt"),
                                  verify_rust=None, context_file=None,
                                  structure_summary=False, contract=None)
        with self.assertRaises(SystemExit) as raised:
            translator_module.build_messages(args, "int main(void) { return 0; }\n")
        self.assertIn("/nonexistent/prompt.txt", str(raised.exception))

    def test_an_elided_body_is_named_as_elided(self):
        import translator as translator_module

        self.assertIn("elides code", translator_module.elision_note("match x { Ok(_) => { ... } }\n"))
        self.assertIn("elides code", translator_module.elision_note("fn f() { todo!() }\n"))
        self.assertEqual(translator_module.elision_note("fn f() -> u8 { 1 }\n"), "")

    def test_a_reasoning_only_cap_names_the_reasoning_not_the_text(self):
        import translator as translator_module

        choice = {"finish_reason": "length"}
        usage = {"completion_tokens": 8000, "completion_tokens_details": {"reasoning_tokens": 7974}}
        detail = translator_module.token_limit_detail(choice, "", usage)
        self.assertIn("reasoning_tokens=7974", detail)
        self.assertIn("no text at all", detail)
        plain = translator_module.token_limit_detail(choice, "fn main() {}", {"completion_tokens": 8000})
        self.assertNotIn("reasoning_tokens", plain)

    def test_a_capped_reply_that_is_a_tool_call_says_so(self):
        import translator as translator_module

        message = translator_module.token_limit_detail(
            {"finish_reason": "length"},
            '<tool_call>\n<function=write>\n<parameter=content>\nuse std::io::Read;\n',
            {"completion_tokens": 8000})
        self.assertIn("a tool-call envelope", message)
        self.assertNotIn("a fenced block was started", message)

    def test_the_failure_message_is_printed_after_the_evidence(self):
        """A capped run that wrote 31,000 characters has to show them, and still classify."""

        import io

        import translator as translator_module

        class Failure(Exception):
            content = "Some(text)\n```rust\npub fn update_flags"

        stream = io.StringIO()
        translator_module.report_failure(Failure("model reached the token limit before finishing; x"),
                                         stream)
        written = stream.getvalue()
        self.assertIn("pub fn update_flags", written)
        self.assertTrue(written.rstrip().endswith("x"),
                        "the arm classifies a run from its last line, so the message goes last")

    def test_the_token_limit_message_says_what_the_budget_was_spent_on(self):
        """A cap that is hit says nothing useful unless it says what consumed it.

        The earlier arms learned this the hard way: every capped run was the model calling a tool
        with empty content, and the log line recorded only "reached the token limit", which reads as
        verbosity and points at the wrong fix.
        """

        import translator as translator_module

        detail = translator_module.token_limit_detail(
            {"finish_reason": "length"},
            "reasoning...\n```rust\npub fn checked_div_rem",
            {"completion_tokens": 8000})
        self.assertIn("completion_tokens=8000", detail)
        self.assertIn("characters of text", detail)
        self.assertIn("fenced block was started", detail)
        self.assertIn("finish_reason='length'", detail)

    def test_the_system_prompt_forbids_tool_calls(self):
        """A model that answers with a tool call returns no source at all.

        Measured with the checked_divide contract in the prompt: 2 of 2 replies came back as
        finish_reason='tool_calls' with empty content, and `tool_choice: none` in the payload did
        not stop it. The sentence has to be in the prompt; 2 of 2 replies were text with it.
        """

        _process, requests, _output = self.invoke([SUBTRACTION_RUST])
        system = next(
            message["content"]
            for _path, payload in requests
            for message in payload["messages"]
            if message["role"] == "system"
        )
        self.assertIn("Do not call tools", system)
        self.assertIn("one fenced", system)

    def test_the_repair_request_asks_for_the_compilers_own_fix_to_be_applied(self):
        """The repair already shows rustc's suggested line; ask the model to use it.

        Five runs at fixed settings failed all three attempts on trait-scope
        E0599 while the repair request carried the hint and the exact suggested
        import, so the shape instruction now sits behind an action clause."""

        broken = SUBTRACTION_RUST.replace("use std::io::{self, Read};", "")
        self.assertNotIn("Read", broken.splitlines()[0])
        process, requests, _output = self.invoke([broken, SUBTRACTION_RUST])

        self.assertEqual(process.returncode, 0)
        repair = requests[-1][1]["messages"][-1]["content"]
        self.assertIn("Apply the changes the compiler's diagnostics suggest", repair)
        self.assertIn("error[", repair)
        self.assertIn(REPAIR_INSTRUCTION, repair)


class RepeatArmTest(unittest.TestCase):
    """The repeat runner's classifier decides how a run is counted, so it cannot guess."""

    @classmethod
    def setUpClass(cls):
        spec = importlib.util.spec_from_file_location(
            "repeat_arm", ROOT / "scripts" / "repeat_arm.py"
        )
        cls.arm = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(cls.arm)

    def test_a_build_failure_records_whether_the_candidate_elided_code(self):
        elided = ("Translation failed: Rust compilation failed:\n"
                  "error[E0586]: inclusive range with no end\n"
                  "the candidate elides code ({ ... }) instead of writing it\n")
        self.assertEqual(self.arm.build_detail(elided),
                         {"error_code": "E0586", "elision": True})
        plain = "Translation failed: Rust compilation failed:\nerror[E0308]: mismatched types\n"
        self.assertEqual(self.arm.build_detail(plain), {"error_code": "E0308", "elision": False})

    def test_a_capped_run_records_the_reasoning_tokens_it_spent(self):
        log = ("Translation failed: model reached the token limit "
               "[finish_reason='length', completion_tokens=8000, reasoning_tokens=7974, "
               "0 characters of text, no text at all]\n")
        self.assertEqual(self.arm.limit_detail(log),
                         {"finish_reason": "length", "completion_tokens": 8000,
                          "text_chars": 0, "tool_call": False, "reasoning_tokens": 7974})

    def test_a_capped_run_that_wrote_a_tool_call_is_recorded_as_one(self):
        log = ("Translation failed: model reached the token limit before finishing; x "
               "[finish_reason='length', completion_tokens=8000, 27575 characters of text, "
               "the text is a tool-call envelope]\n")
        self.assertEqual(self.arm.limit_detail(log)["tool_call"], True)

    def test_a_run_whose_log_carries_partial_text_still_classifies(self):
        log = ("partial text follows, unmodified:\nSome(text)\n\n"
               "Translation failed: model reached the token limit before finishing; x "
               "[finish_reason='length', completion_tokens=8000, 31548 characters of text]\n")
        self.assertEqual(self.arm.classify_run(log, 1, False), "token_limit")

    def test_a_capped_run_records_what_consumed_the_budget(self):
        log = ("Translation failed: model reached the token limit before finishing; the request "
               "allowed 8000 tokens; raise the cap or reduce reasoning effort "
               "[finish_reason='length', completion_tokens=8000, 7000 characters of text]\n")
        self.assertEqual(self.arm.classify_run(log, 1, False), "token_limit")
        self.assertEqual(self.arm.limit_detail(log),
                         {"finish_reason": "length", "completion_tokens": 8000, "text_chars": 7000,
                          "tool_call": False, "reasoning_tokens": None})
        self.assertIsNone(self.arm.limit_detail("something else failed\n"))

    def test_a_clean_run_is_passed(self):
        self.assertEqual(
            self.arm.classify_run("Passed 4 explicit cases.\n", 0, True), "passed"
        )

    def test_a_run_that_reached_grading_is_not_a_build_failure(self):
        log = "error[E0599]: no method named `x`\nTranslation failed: case 4, stdin=b'bad\\n'\n"
        self.assertEqual(
            self.arm.classify_run(log, 1, False), "reached_grading_failed"
        )
        self.assertEqual(self.arm.first_error_code(log), "E0599")

    def test_a_compile_failure_is_counted_before_grading(self):
        log = "Translation failed: Rust compilation failed:\nerror[E0599]: no method\n"
        self.assertEqual(self.arm.classify_run(log, 1, False), "build_failed")
        self.assertEqual(self.arm.count_repairs(log), 0)

    def test_a_terminal_token_limit_is_counted_separately(self):
        limit = ("Translation failed: model reached the token limit before finishing; "
                 "the request allowed 5000 tokens; raise the cap or reduce reasoning effort\n")
        for history in ("", "Attempt 1 failed. Requesting a repair.\n"
                            "Rust compilation failed:\nerror[E0599]: no method\n"):
            with self.subTest(history=history):
                self.assertEqual(self.arm.classify_run(history + limit, 1, False), "token_limit")

    def test_repairs_and_staged_blocks_are_counted_from_the_log(self):
        log = (
            "Attempt 1 failed. Requesting a repair.\n"
            "Attempt 2 failed, but exactly one fenced block in the reply passed.\n"
            "Translation failed: case 3\n"
        )
        self.assertEqual(self.arm.count_repairs(log), 1)
        self.assertTrue(self.arm.used_recovery(log))

    def test_an_unrecognized_failure_is_labelled_not_dropped(self):
        self.assertEqual(self.arm.classify_run("model returned no answer text\n", 1, False), "unknown")

    def test_a_salvaged_run_is_marked_in_its_own_row(self):
        # A run whose candidate came from a cut-off reply must be countable, or a reader comparing arms
        # cannot tell a file the model finished from one it was still talking about.
        marker = ("Recovered a closed fenced block from a reply that hit the token limit; the block is "
                  "complete and was graded as the candidate.")
        self.assertTrue(self.arm.salvaged_from_truncation(marker))
        self.assertFalse(self.arm.salvaged_from_truncation("Passed 4 explicit cases.\n"))

    def test_the_runner_needs_at_least_one_run(self):
        with self.assertRaises(SystemExit):
            self.arm.build_parser().parse_args(["--runs", "0", "--input-c", "x"])


if __name__ == "__main__":
    unittest.main()
class ArmIdentityTest(unittest.TestCase):
    """Every recorded run must say which program, cap and notes produced it."""

    def load(self):
        import importlib.util
        spec = importlib.util.spec_from_file_location("repeat_arm", ROOT / "scripts" / "repeat_arm.py")
        repeat_arm = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(repeat_arm)
        return repeat_arm

    def test_a_row_carries_the_program_the_cap_and_the_notes_digest(self):
        from io import StringIO
        from contextlib import redirect_stderr
        repeat_arm = self.load()
        forwarded = ["--endpoint", "http://127.0.0.1:8080/v1", "--model", "stub",
                     "--context-file", "docs/c11-rust2021-context.txt",
                     "--context-sha256", "e5c4a667", "--attempts", "3",
                     "--max-tokens", "5000", "--temperature", "0.1"]
        identity = repeat_arm.arm_identity(
            Path("examples/C_source_files/checked_divide/checked_divide.c"),
            Path("tests/fixtures/checked_divide/dev.json"), forwarded)
        self.assertEqual(identity, {
            "harness_revision": repeat_arm.harness_revision(),
            "program": "checked_divide.c", "cases": "dev.json",
            "max_tokens": "5000", "model": "stub", "context_sha256": "e5c4a667",
            "contract_sha256": "none", "prompt_sha256": "builtin",
        })
        self.assertEqual(repeat_arm.forwarded_flag(forwarded, "--temperature"), "0.1")
        self.assertIsNone(repeat_arm.forwarded_flag(forwarded, "--not-forwarded"))

    def test_a_forwarded_contract_appears_in_the_row_as_its_digest(self):
        """The contract is prompt input: a row without it is not comparable with one that has it."""
        import hashlib

        repeat_arm = self.load()
        contract = Path("examples/C_source_files/checked_divide/contract.md")
        identity = repeat_arm.arm_identity(
            Path("examples/C_source_files/checked_divide/checked_divide.c"),
            Path("tests/fixtures/checked_divide/dev.json"),
            ["--model", "stub", "--max-tokens", "5000", "--contract", str(contract)])
        self.assertEqual(identity["contract_sha256"],
                         hashlib.sha256(contract.read_bytes()).hexdigest())

    def test_an_unreadable_contract_is_undescribable_rather_than_none(self):
        repeat_arm = self.load()
        identity = repeat_arm.arm_identity(
            Path("examples/C_source_files/checked_divide/checked_divide.c"),
            Path("tests/fixtures/checked_divide/dev.json"),
            ["--model", "stub", "--max-tokens", "5000", "--contract", "absent.md"])
        self.assertIsNone(identity["contract_sha256"])

    def test_an_arm_without_notes_is_describable_and_records_none(self):
        """'No notes' is a condition worth recording, not an undescribable arm.

        The notes control has to run one arm with the pinned notes and one without, and the
        refusal fired before the output directory existed, so the notes-off arm could not start.
        An absent notes file is recorded as `none` so a row still says which condition produced it.
        """
        repeat_arm = self.load()
        identity = repeat_arm.arm_identity(
            Path("input.c"), Path("dev.json"), ["--model", "stub", "--max-tokens", "5000"])
        self.assertEqual(identity["context_sha256"], "none")
        pinned = repeat_arm.arm_identity(
            Path("input.c"), Path("dev.json"),
            ["--model", "stub", "--max-tokens", "5000", "--context-file", "notes.txt",
             "--context-sha256", "e5c4a667"])
        self.assertEqual(pinned["context_sha256"], "e5c4a667")
        file_only = repeat_arm.arm_identity(
            Path("input.c"), Path("dev.json"),
            ["--model", "stub", "--max-tokens", "5000", "--context-file", "notes.txt"])
        self.assertIsNone(file_only["context_sha256"],
                          "a notes file with no digest must stay undescribable")

    def test_the_runner_refuses_an_arm_it_could_not_describe(self):
        """A missing cap is how one family gets compared against another on different terms.

        Both families' runs recorded a cap, and the cap turned out to be the constraint on the
        second: three runs at 5000 produced no pass and the first pass needed 20000. An arm
        whose cap is not recorded cannot be read against an arm whose cap is.
        """
        from io import StringIO
        from contextlib import redirect_stderr
        repeat_arm = self.load()
        describe = ["--model", "stub", "--context-file", "notes.txt",
                    "--context-sha256", "e5c4a667", "--max-tokens", "5000"]
        for name in ("--max-tokens", "--context-sha256"):
            pair = [name, "5000" if name == "--max-tokens" else "e5c4a667"]
            trimmed = [value for value in describe if value not in pair]
            argv = (["--runs", "1", "--input-c", "input.c", "--cases", "dev.json",
                     "--output-dir", "/dev/null/nonexistent", "--"]
                    + trimmed + ["--endpoint", "http://127.0.0.1:1/v1"])
            with self.subTest(missing=name):
                errors = StringIO()
                with redirect_stderr(errors), self.assertRaises(SystemExit) as caught:
                    repeat_arm.main(argv)
                self.assertEqual(caught.exception.code, 2)
                message = errors.getvalue()
                self.assertIn("forward " + name, message)
                self.assertNotIn("Traceback", message, "the refusal must be a message, not a crash")

    def test_the_runner_refuses_forwarded_overrides_of_owned_arguments(self):
        import subprocess
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            command = [sys.executable, str(ROOT / "scripts" / "repeat_arm.py"),
                       "--input-c", str(Path(directory) / "missing.c"), "--cases", "dev.json"]
            forwarded = ["--", "--model", "stub", "--max-tokens", "5000",
                         "--context-sha256", "a" * 64, "--endpoint", "http://127.0.0.1:0/v1"]
            for index, override in enumerate((["--cases", "other.json"], ["--cases=other.json"],
                                              ["--output=" + str(Path(directory) / "other.rs")],
                                              ["--verify-rust", "other.rs"], ["--print-config"])):
                with self.subTest(override=override):
                    output = Path(directory) / f"arm-{index}"
                    process = subprocess.run(command + ["--output-dir", str(output)] + forwarded + override,
                                             capture_output=True, text=True, timeout=30)
                    self.assertEqual(process.returncode, 2, process.stdout + process.stderr)
                    self.assertIn("is set by the repeat runner", process.stderr)
                    self.assertFalse(output.exists())

    def test_arm_identity_uses_the_same_last_value_as_translator(self):
        repeat_arm = self.load()
        for first, last in ((["--max-tokens", "2500"], ["--max-tokens=5000"]),
                            (["--max-tokens=2500"], ["--max-tokens", "5000"])):
            with self.subTest(first=first, last=last):
                forwarded = ["--model=old", "--model", "new",
                             "--context-sha256", "a" * 64, "--context-sha256=" + "b" * 64,
                             *first, *last]
                identity = repeat_arm.arm_identity(Path("input.c"), Path("dev.json"), forwarded)
                self.assertEqual(
                    (identity["max_tokens"], identity["model"], identity["context_sha256"]),
                    ("5000", "new", "b" * 64),
                )


    def test_a_row_names_the_harness_revision_that_produced_it(self):
        """A row that does not say which revision of the runner made it cannot be reproduced.

        Wakeup 28 tried to run a sixteen-run arm, and the launcher inherited a directory that
        already held an earlier run's output, so every run stopped before translating. The rows
        all said `unknown`, and nothing in them would have said which harness had been run.
        """
        import subprocess
        repeat_arm = self.load()
        forwarded = ["--endpoint", "http://127.0.0.1:8080/v1", "--model", "stub",
                     "--context-sha256", "e5c4a667", "--max-tokens", "5000"]
        identity = repeat_arm.arm_identity(
            Path("examples/C_source_files/checked_divide/checked_divide.c"),
            Path("tests/fixtures/checked_divide/dev.json"), forwarded)
        self.assertEqual(identity["harness_revision"], repeat_arm.harness_revision())
        self.assertRegex(identity["harness_revision"], r"^[0-9a-f]{7,40}$")
        self.assertNotEqual(identity["harness_revision"], "unknown")

        repeat_arm.harness_revision = lambda: None
        argv = (["--runs", "1", "--input-c", "input.c", "--cases", "dev.json",
                 "--output-dir", "/dev/null/nonexistent", "--"]
                + forwarded + ["--endpoint", "http://127.0.0.1:1/v1"])
        from io import StringIO
        from contextlib import redirect_stderr
        errors = StringIO()
        with redirect_stderr(errors), self.assertRaises(SystemExit) as caught:
            repeat_arm.main(argv)
        self.assertEqual(caught.exception.code, 2)
        self.assertIn("harness revision", errors.getvalue())
        self.assertNotIn("Traceback", errors.getvalue(),
                         "the refusal must be a message, not a crash")

    def test_a_refused_overwrite_is_not_counted_as_a_translation_outcome(self):
        """A run that never reaches the model is a launcher failure, not evidence about the model.

        The translator refuses to overwrite an existing output, so a stale directory produced
        exit 2 with no translation attempt in the log at all. Counting that as `unknown` put a
        harness error into a tally read as translation evidence.
        """
        repeat_arm = self.load()
        log = ("usage: translator.py [-h] source --cases CASES (--output OUTPUT | ...) "
               "translator.py: error: output already exists: /tmp/candidate-1.rs\n")
        self.assertEqual(
            repeat_arm.classify_run(log, 2, True), "refused_stale_output")
        self.assertNotEqual(repeat_arm.classify_run(log, 2, False), "unknown")

    def test_the_runner_refuses_an_output_directory_that_already_holds_a_run(self):
        """The whole point of a repeat arm: one directory, one experiment.

        The refusal has to happen before the first run, because seven rows of a sixteen-run arm
        were burned finding out, and a stale row and a live row in one summary cannot be told
        apart from the summary itself.
        """
        import tempfile
        from pathlib import Path as PathClass
        from io import StringIO
        from contextlib import redirect_stderr
        repeat_arm = self.load()
        with tempfile.TemporaryDirectory() as directory:
            stale = PathClass(directory) / "candidate-3.rs"
            stale.write_text("// left by an earlier run\n")
            argv = (["--runs", "3", "--input-c", "input.c", "--cases", "dev.json",
                     "--output-dir", directory, "--"]
                    + ["--endpoint", "http://127.0.0.1:8080/v1", "--model", "stub",
                       "--context-sha256", "e5c4a667", "--max-tokens", "5000"])
            errors = StringIO()
            with redirect_stderr(errors), self.assertRaises(SystemExit) as caught:
                repeat_arm.main(argv)
            self.assertEqual(caught.exception.code, 2)
            message = errors.getvalue()
            self.assertIn("candidate-3.rs", message)
            self.assertIn("fresh", message)
            self.assertFalse((PathClass(directory) / "run-1.txt").exists(),
                             "the refusal must happen before the first run is launched")
            self.assertNotIn("Traceback", message,
                             "the refusal must be a message, not a crash")


class DocsCommandTest(unittest.TestCase):
    """The guide's commands are instructions to a reader, so they have to still run.

    An option renamed in a parser leaves the guide telling a reader to pass a flag that no longer
    exists, and a path or digest that moved makes the copy-paste fail after the reader has already
    spent the setup. Wakeup 32 found a stale notes digest in the guide by hand; this is the
    mechanical form of that check.
    """

    GUIDE = ROOT / "docs" / "TRANSLATION_HARNESS.md"

    def load(self):
        spec = importlib.util.spec_from_file_location("check_docs", ROOT / "scripts" / "check_docs.py")
        assert spec is not None and spec.loader is not None, "check_docs"
        loaded = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(loaded)
        return loaded

    def test_the_guide_commands_use_only_options_their_scripts_accept(self):
        checker = self.load()
        found = checker.problems(self.GUIDE.read_text(), ROOT)
        self.assertEqual(found, [], "\n".join(found))

    def test_an_option_a_script_does_not_accept_is_reported(self):
        checker = self.load()
        text = self.GUIDE.read_text().replace("--verify-rust", "--verify_rust")
        found = checker.problems(text, ROOT)
        self.assertTrue(any("--verify_rust" in problem for problem in found), found)

    def test_a_guide_path_that_does_not_exist_is_reported(self):
        checker = self.load()
        text = self.GUIDE.read_text().replace(
            "docs/c11-rust2021-context.txt", "docs/c11-rust2021-context-gone.txt", 1)
        found = checker.problems(text, ROOT)
        self.assertTrue(any("context-gone" in problem for problem in found), found)

    def test_a_stale_notes_digest_in_a_command_is_reported(self):
        """Derive the pinned digest instead of hardcoding it.

        The old version replaced one literal digest, so re-pinning the notes silently turned this
        test into a no-op that asserted "no problems" about untouched text.
        """
        import hashlib

        checker = self.load()
        current = hashlib.sha256((ROOT / "docs/c11-rust2021-context.txt").read_bytes()).hexdigest()
        original = self.GUIDE.read_text()
        text = original.replace(current, "0" * 64, 1)
        self.assertNotEqual(text, original, "the guide no longer pins the current notes digest")
        found = checker.problems(text, ROOT)
        self.assertTrue(any("digest" in problem.lower() for problem in found), found)


class ReproduceArmTest(unittest.TestCase):
    """A recorded arm is only evidence if its command can be rebuilt from the record.

    The summary names the program, the manifest, the model, the cap and the notes digest, and
    `scripts/reproduce_arm.py` turns those back into the invocation. A record that cannot produce
    its own command, or that produces one for a different arm, is not reproducible.
    """

    def load(self, module: str):
        spec = importlib.util.spec_from_file_location(module, ROOT / "scripts" / f"{module}.py")
        assert spec is not None and spec.loader is not None, module
        loaded = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(loaded)
        return loaded

    def record(self, **overrides):
        repeat_arm = self.load("repeat_arm")
        forwarded = ["--endpoint", "http://127.0.0.1:8080/v1", "--model", "stub-model",
                     "--context-file", "docs/c11-rust2021-context.txt",
                     "--context-sha256", "a" * 64, "--attempts", "3", "--max-tokens", "20000",
                     "--temperature", "0.1", "--reasoning-effort", "low"]
        source = Path("examples/C_source_files/checked_divide/checked_divide.c")
        cases = Path("tests/fixtures/checked_divide/dev.json")
        summary = {"runs": 16, "tally": {"passed": 16},
                   "identity": repeat_arm.arm_identity(source, cases, forwarded),
                   "arm_args": forwarded, "rows": []}
        summary.update(overrides)
        return summary, source, cases

    def test_a_summary_rebuilds_the_command_that_wrote_it(self):
        reproduce = self.load("reproduce_arm")
        summary, source, cases = self.record()
        command = reproduce.reproduction(summary, source, cases, Path("/tmp/fresh-arm"))
        deparse = " ".join(command)
        for expected in ("--runs 16", "--input-c", "--cases", "--output-dir /tmp/fresh-arm",
                         "--model stub-model", "--max-tokens 20000",
                         "--context-sha256 " + "a" * 64, "--temperature 0.1",
                         "--reasoning-effort low", "--endpoint http://127.0.0.1:8080/v1"):
            self.assertIn(expected, deparse)

    def test_the_rebuilt_command_records_the_same_identity_it_came_from(self):
        repeat_arm = self.load("repeat_arm")
        reproduce = self.load("reproduce_arm")
        summary, source, cases = self.record()
        command = reproduce.reproduction(summary, source, cases, Path("/tmp/fresh-arm"))
        parsed = repeat_arm.build_parser().parse_args(command[2:])
        forwarded = [value for value in parsed.arm_args if value != "--"]
        self.assertEqual(repeat_arm.arm_identity(parsed.input_c, parsed.cases, forwarded),
                         summary["identity"])

    def test_a_summary_whose_identity_disagrees_with_its_arguments_is_refused(self):
        reproduce = self.load("reproduce_arm")
        summary, source, cases = self.record()
        summary["identity"]["model"] = "a-different-model"
        errors = StringIO()
        with redirect_stderr(errors), self.assertRaises(SystemExit) as caught:
            reproduce.reproduction(summary, source, cases, Path("/tmp/fresh-arm"))
        self.assertEqual(caught.exception.code, 2)
        self.assertIn("model", errors.getvalue())
        self.assertIn("a-different-model", errors.getvalue())

    def test_a_source_whose_name_does_not_match_the_summary_is_refused(self):
        reproduce = self.load("reproduce_arm")
        summary, source, cases = self.record()
        errors = StringIO()
        with redirect_stderr(errors), self.assertRaises(SystemExit) as caught:
            reproduce.reproduction(summary, Path("elsewhere/other.c"), cases, Path("/tmp/fresh-arm"))
        self.assertEqual(caught.exception.code, 2)
        self.assertIn("checked_divide.c", errors.getvalue())

    def test_an_occupied_output_directory_means_the_command_cannot_run(self):
        repeat_arm = self.load("repeat_arm")
        reproduce = self.load("reproduce_arm")
        summary, source, cases = self.record()
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            occupied = Path(directory)
            (occupied / "run-1.txt").write_text("an earlier run\n")
            errors = StringIO()
            with redirect_stderr(errors), self.assertRaises(SystemExit) as caught:
                reproduce.reproduction(summary, source, cases, occupied)
            self.assertEqual(caught.exception.code, 2)
            self.assertIn("fresh", errors.getvalue())

    def test_the_cli_prints_a_command_and_refuses_a_bad_archive(self):
        reproduce = self.load("reproduce_arm")
        summary, source, cases = self.record()
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            folder = Path(directory)
            archive = folder / "run-summary.json"
            archive.write_text(json.dumps(summary))
            printed = StringIO()
            with redirect_stdout(printed):
                status = reproduce.main([str(archive), "--source", str(source),
                                         "--cases", str(cases),
                                         "--output-dir", str(folder / "fresh")])
            self.assertEqual(status, 0)
            self.assertIn("--runs 16", printed.getvalue())

            broken = json.loads(json.dumps(summary))
            del broken["arm_args"]
            archive.write_text(json.dumps(broken))
            errors = StringIO()
            with redirect_stderr(errors), self.assertRaises(SystemExit) as caught:
                reproduce.main([str(archive), "--source", str(source), "--cases", str(cases),
                                "--output-dir", str(folder / "fresh")])
            self.assertEqual(caught.exception.code, 2)
            self.assertIn("arm_args", errors.getvalue())


class PinsSidecarTest(unittest.TestCase):
    """The pins are only a citation if a checker can reach the sentence they claim.

    Wakeup 27 found that five rustdoc pins recorded claims as statements about what the notes
    said rather than as sentences from the page, so no claim matched the page's own text while
    every page's bytes and digest were unchanged, and that the same standard was pinned twice
    under http and https. Both are invisible to a byte comparison, so they are invariants here.
    """

    @classmethod
    def setUpClass(cls):
        cls.sidecar = json.loads((ROOT / "docs" / "c11-rust2021-context.sources.json").read_text())
        cls.notes = (ROOT / "docs" / cls.sidecar["notes"]["path"]).read_bytes()

    def test_no_source_is_pinned_twice(self):
        seen = {}
        for source in self.sidecar["sources"]:
            parsed = urlparse(source["url"])
            key = (parsed.netloc, parsed.path)
            self.assertIsNone(seen.get(key),
                              f"{source['url']} duplicates {seen.get(key)}")
            seen[key] = source["url"]

    def test_every_pin_records_how_its_claims_are_checked(self):
        for source in self.sidecar["sources"]:
            self.assertTrue(source["claims"], f"{source['url']} claims nothing")
            for claim in source["claims"]:
                self.assertTrue(claim.strip(), f"{source['url']} has an empty claim")
                self.assertNotIn("\n", claim, "a claim with a newline cannot be matched as a sentence")
            method = source["check_method"]
            self.assertIn("whitespace normaliz", method,
                          f"{source['url']} does not say how its claims are matched")
            self.assertIn("SHA-256", method, f"{source['url']} does not pin bytes")

    def test_every_claim_reads_as_a_sentence_taken_from_the_page(self):
        """A claim is a sentence from the page, and a paraphrase of one does not end like a sentence.

        Every claim pinned so far is a verbatim sentence or code line and ends with sentence
        punctuation; every claim pre-fix was a statement about the notes and ended mid-phrase,
        with words such as "results", "exist", "bytes" and "mode". That is the difference this
        asserts, and it is the part of the paraphrase defect a checker can reach offline.
        """
        for source in self.sidecar["sources"]:
            for claim in source["claims"]:
                self.assertTrue(claim.rstrip().endswith((".", ";")),
                                f"{source['url']} has a claim that does not end as a sentence: "
                                f"{claim[:80]}")

    def test_the_notes_digest_matches_the_file_the_translator_reads(self):
        self.assertEqual(hashlib.sha256(self.notes).hexdigest(), self.sidecar["notes"]["sha256"])
        self.assertEqual(len(self.notes), self.sidecar["notes"]["bytes"])

    def test_the_audit_fails_when_pdf_claims_cannot_be_checked(self):
        from contextlib import redirect_stdout
        from io import StringIO
        from unittest.mock import patch
        from scripts import check_pins

        body = b"PDF fixture with matching bytes and digest"
        sidecar = {"notes": self.sidecar["notes"], "sources": [{
            "url": "https://example.invalid/standard.pdf", "bytes": len(body),
            "sha256": hashlib.sha256(body).hexdigest(), "claims": ["A claim requiring extraction."],
        }]}
        with tempfile.TemporaryDirectory(dir=ROOT) as directory:
            pin_path = Path(directory) / "pins.json"
            pin_path.write_text(json.dumps(sidecar))
            output = StringIO()
            with (patch.object(check_pins, "fetch", return_value=(200, body)),
                  patch.object(check_pins, "extract", return_value=None),
                  patch.object(tempfile, "tempdir", directory), redirect_stdout(output)):
                status = check_pins.main([str(pin_path)])
            self.assertEqual(status, 1, output.getvalue())
            self.assertIn("claims could not be checked", output.getvalue())
            self.assertNotIn("pins match", output.getvalue())

    def test_a_claim_that_a_page_does_not_carry_is_recorded_as_replaced(self):
        """A claim is a sentence from the page, so a paraphrase is a replaced claim, not a claim."""
        for source in self.sidecar["sources"]:
            replaced = source.get("claims_replaced_because_they_paraphrased", [])
            for claim in replaced:
                self.assertNotIn(claim, source["claims"],
                                 f"{source['url']} still carries a claim the page does not say")
            for claim in source["claims"]:
                self.assertNotIn(claim, replaced, f"{source['url']} lists a live claim as replaced")


class FixtureFamilyTest(unittest.TestCase):
    """The fixture families the harness can grade, not just the one it has graded."""

    FIXTURES = ROOT / "tests" / "fixtures"

    def tests_each_family_has_two_balanced_disjoint_splits(self):
        families = sorted(q.name for q in self.FIXTURES.iterdir() if q.is_dir())
        # A pin, not a glob: adding a fixture is a deliberate act with a reference behind it, so the
        # list grows only when someone edits this line.
        self.assertEqual(families, ["bitmap_flags", "checked_divide", "csv_field_count", "length_prefixed",
                                  "run_length_encode"],
                         families)
        for family in families:
            with self.subTest(family=family):
                dev = json.loads((self.FIXTURES / family / "dev.json").read_text())
                hold = json.loads((self.FIXTURES / family / "holdout.json").read_text())
                self.assertEqual(len(dev), len(hold), json.dumps([dev, hold]))
                for case in dev + hold:
                    self.assertIn("stdin", case)
                    self.assertTrue("stdout" in case or "stdout_hex" in case, case)
                overlap = {c["stdin"] for c in dev} & {c["stdin"] for c in hold}
                self.assertEqual(overlap, set(), sorted(overlap))

    def tests_the_checked_divide_expectations_agree_with_the_c_reference(self):
        """Every split case is checked against the reference binary, not against the note."""
        import shutil
        import tempfile
        if shutil.which("clang") is None:
            self.skipTest("clang not installed: the C reference cannot be compiled")
        source = ROOT / "examples" / "C_source_files" / "checked_divide" / "checked_divide.c"
        with tempfile.TemporaryDirectory() as directory:
            binary = Path(directory) / "reference"
            built = subprocess.run(
                ["clang", "-std=c11", "-O0", "-g", "-fsanitize=undefined",
                 "-fno-sanitize-recover=undefined", "-o", str(binary), str(source)],
                capture_output=True, text=True, timeout=60)
            self.assertEqual(built.returncode, 0, built.stderr)
            for split in ("dev", "holdout"):
                cases = json.loads((self.FIXTURES / "checked_divide" / f"{split}.json").read_text())
                for case in cases:
                    with self.subTest(split=split, stdin=case["stdin"]):
                        ran = subprocess.run([str(binary)], input=case["stdin"],
                                             capture_output=True, text=True, timeout=20,
                                             env=dict(os.environ, TMPDIR=directory))
                        self.assertEqual(ran.stderr, "", ran.stderr)
                        self.assertEqual(ran.returncode, case.get("exit_code", 0))
                        self.assertEqual(ran.stdout, case["stdout"])

    def tests_no_stdin_bytes_are_shared_between_families(self):
        """The same bytes in two families must not be read as one expectation.

        The subtraction family, whose fixture is recorded with the run artifacts, rejects
        unparseable input silently with exit status 1; this family prints `invalid` and exits 0.
        Sharing a stdin string across families is therefore a landmine for a reader who
        reuses a case file, and a case was moved to `nope` when a test caught the collision.
        """
        seen = {}
        for family in sorted(q.name for q in self.FIXTURES.iterdir() if q.is_dir()):
            for case in json.loads((self.FIXTURES / family / "dev.json").read_text()) + \
                                 json.loads((self.FIXTURES / family / "holdout.json").read_text()):
                self.assertNotIn(case["stdin"], seen, f"{family} reuses {seen.get(case['stdin'])}")
                seen[case["stdin"]] = family
        self.assertGreater(len(seen), 1, seen)

    def tests_a_familys_unparseable_case_is_rejected_exactly_by_its_own_contract(self):
        """Rejection is per family: silent exit 1 here would miss this program's diagnostic."""
        cases = json.loads((self.FIXTURES / "checked_divide" / "dev.json").read_text())
        rejected = [c for c in cases if c["stdout"] == "invalid\n"]
        self.assertEqual([c["stdin"] for c in rejected], ["nope\n"])
        for case in rejected:
            self.assertEqual(case.get("exit_code", 0), 0, case)


class GradeArmTest(unittest.TestCase):
    """An archived arm records what generation did, not what the saved bytes do.

    The summary knows each run's development outcome and candidate path. It cannot know whether
    two runs saved the same bytes, and it does not grade the held-out cases. Both matter for the
    number a reader takes away: 11 of 16 runs is a different claim from 7 of 12 programs, and the
    guide quotes both.
    """

    def load(self):
        spec = importlib.util.spec_from_file_location("grade_arm", ROOT / "scripts" / "grade_arm.py")
        assert spec is not None and spec.loader is not None, "grade_arm"
        loaded = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(loaded)
        return loaded

    def setUp(self):
        self.directory = tempfile.mkdtemp(prefix="hermes-grade-arm-")
        self.addCleanup(shutil.rmtree, self.directory, True)

    def write(self, name, text):
        path = Path(self.directory) / name
        path.write_text(text)
        return path

    def test_the_contract_rate_counts_programs_and_says_what_was_measured(self):
        """Two runs that saved the same bytes satisfy the contract once, not twice.

        Behaviour and the contract are separate axes: 5 of 8 candidates passed both splits while
        none of them defined the function the contract requires, so a table that shows only the
        behaviour rate invites exactly the wrong reading.
        """

        grader = self.load()
        rows = [{"run": 1, "candidate": str(self.write("a.rs", "fn main() {}\n"))},
                {"run": 2, "candidate": str(self.write("b.rs", "fn main() {}\n"))},
                {"run": 3, "candidate": str(self.write("c.rs", "fn main() { }\n"))}]
        identifiers = grader.distinct_ids(rows)
        tally = grader.counts({1: "pass", 2: "pass", 3: "mismatch"}, {},
                              identifiers, {1: "api-ok", 2: "api-ok", 3: "signature"})
        self.assertEqual(tally["contract_runs"], 2)
        self.assertEqual(tally["contract_distinct"], 1)
        self.assertEqual(tally["contract_checked"], 3)

    def test_the_contract_verdict_separates_a_missing_signature_from_a_missing_operation(self):
        grader = self.load()
        contract = ROOT / "examples/C_source_files/checked_divide/contract.md"
        reference = ROOT / "tests/fixtures/checked_divide/reference.rs"
        bare = self.write("bare.rs", "fn main() {}\n")
        self.assertEqual(grader.contract_verdict(reference, contract), "api-ok")
        self.assertEqual(grader.contract_verdict(bare, contract), "signature")

    def test_a_report_without_a_contract_says_the_contract_was_not_checked(self):
        grader = self.load()
        rows = [{"run": 1, "candidate": str(self.write("a.rs", "fn main() {}\n"))}]
        identifiers = grader.distinct_ids(rows)
        rendered = grader.table(rows, {1: "pass"}, {1: "pass"}, identifiers)
        self.assertIn("contract", rendered)
        self.assertIn("not checked", rendered)

    def test_identical_bytes_count_as_one_program(self):
        grader = self.load()
        rows = [{"run": 1, "candidate": str(self.write("a.rs", "fn main() {}"))},
                {"run": 2, "candidate": str(self.write("b.rs", "fn main() {}"))},
                {"run": 3, "candidate": str(self.write("c.rs", "fn main() { }"))}]
        identifiers = grader.distinct_ids(rows)
        self.assertEqual(identifiers[1], identifiers[2])
        self.assertNotEqual(identifiers[1], identifiers[3])
        self.assertEqual(len(set(identifiers.values())), 2)

    def test_counts_carry_both_denominators(self):
        grader = self.load()
        identifiers = {1: 1, 2: 1, 3: 2}
        dev = {1: "pass", 2: "pass", 3: "fail"}
        holdout = {1: "pass", 2: "fail", 3: "fail"}
        summary = grader.counts(dev, holdout, identifiers)
        self.assertEqual(summary["runs"], 3)
        self.assertEqual(summary["distinct"], 2)
        self.assertEqual(summary["dev_runs"], 2)
        self.assertEqual(summary["dev_distinct"], 1)
        self.assertEqual(summary["both_runs"], 1)
        self.assertEqual(summary["both_distinct"], 1)

    def test_the_table_names_both_denominators(self):
        grader = self.load()
        rows = [{"run": 1, "candidate": "a.rs", "repairs": 0}]
        rendered = grader.table(rows, {1: "pass"}, {1: "pass"}, {1: 1})
        self.assertIn("per run", rendered)
        self.assertIn("per distinct", rendered)

    def test_a_run_that_saved_no_candidate_is_counted_but_not_numbered(self):
        """A token-limited run has no bytes to hash, and that is not an error.

        The first real arm graded after these checks hit this: three of twelve runs stopped at the
        cap before saving a file, and Path(None) crashed the grader instead of reporting them.
        """
        grader = self.load()
        rows = [{"run": 1, "candidate": None},
                {"run": 2, "candidate": str(self.write("a.rs", "fn main() {}"))}]
        identifiers = grader.distinct_ids(rows)
        self.assertEqual(identifiers, {2: 1})
        summary = grader.counts({1: "token_limit", 2: "pass"}, {2: "pass"}, identifiers)
        self.assertEqual(summary["runs"], 2)
        self.assertEqual(summary["distinct"], 1)
        self.assertEqual(summary["dev_distinct"], 1)

    def test_the_table_shows_an_unnumbered_run_without_crashing(self):
        grader = self.load()
        rendered = grader.table([{"run": 1, "candidate": None, "outcome": "token_limit"}],
                                {1: "token_limit"}, {}, {})
        self.assertIn("token_limit", rendered)

    def test_a_null_candidate_does_not_stop_the_arm_from_being_graded(self):
        summary = self.write("run-summary.json", json.dumps({"rows": [
            {"run": 1, "candidate": None, "outcome": "token_limit"},
            {"run": 2, "candidate": str(self.write("ok.rs", "fn main() {}")), "outcome": "passed"}]}))
        status = self.load().main(["--summary", str(summary), "--dev", "absent.json",
                                   "--holdout", "absent.json", "--no-run"])
        self.assertEqual(status, 0)

    def test_an_ungradeable_arm_reports_instead_of_compiling_nothing(self):
        """The compile path must also survive a null candidate, not just --no-run."""
        summary = self.write("run-summary.json", json.dumps({"rows": [
            {"run": 1, "candidate": None, "outcome": "token_limit"}]}))
        status = self.load().main([
            "--summary", str(summary),
            "--dev", str(ROOT / "tests/fixtures/checked_divide/dev.json"),
            "--holdout", str(ROOT / "tests/fixtures/checked_divide/holdout.json"),
            "--source", str(ROOT / "examples/C_source_files/checked_divide/checked_divide.c")])
        self.assertEqual(status, 0)

    def test_a_candidate_path_that_is_gone_still_refuses(self):
        summary = self.write("run-summary.json", json.dumps({"rows": [
            {"run": 1, "candidate": str(Path(self.directory) / "gone.rs"),
             "outcome": "passed"}]}))
        status = self.load().main(["--summary", str(summary), "--dev", "absent.json",
                                   "--holdout", "absent.json", "--no-run"])
        self.assertEqual(status, 2)

    def test_a_missing_summary_refuses_rather_than_reporting_zero(self):
        grader = self.load()
        status = grader.main(["--summary", str(Path(self.directory) / "absent.json"),
                              "--dev", "absent.json", "--holdout", "absent.json", "--no-run"])
        self.assertEqual(status, 2)


class MutateOracleTest(unittest.TestCase):
    """The mutation sweep measures the oracle, not the candidate."""

    def load(self):
        spec = importlib.util.spec_from_file_location(
            "mutate_oracle", ROOT / "scripts" / "mutate_oracle.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    SOURCE = """pub fn f(value: i32, mode: u8) -> Option<i32> {
    if !(-99..=99).contains(&value) || mode > 1 {
        return None;
    }
    match (value, mode) {
        (-99..=99, 0) => Some(value + 3),
        (-99..=99, 1) => Some(value - 2),
        _ => None,
    }
}
"""

    def test_swapping_arms_changes_both_bodies(self):
        module = self.load()
        swapped = module.swap_arms(self.SOURCE)
        self.assertIn("Some(value - 2)", swapped.splitlines()[5])
        self.assertIn("Some(value + 3)", swapped.splitlines()[6])

    def test_domain_mutations_move_only_the_lower_bound(self):
        module = self.load()
        self.assertIn("-98..=99", module.shift_bound(self.SOURCE, +1))
        self.assertIn("-100..=99", module.shift_bound(self.SOURCE, -1))

    def test_identical_arms_produce_no_mutation_rather_than_a_false_kill(self):
        module = self.load()
        same = self.SOURCE.replace("Some(value - 2)", "Some(value + 3)")
        with self.assertRaises(ValueError):
            module.swap_arms(same)

    def test_every_applicable_mutation_changes_the_text(self):
        module = self.load()
        produced = module.mutants(self.SOURCE)
        self.assertEqual(set(produced), {"swap-arms", "narrow-domain", "widen-domain"})
        for name, text in produced.items():
            self.assertNotEqual(text, self.SOURCE, name)

class VerifyScriptTest(unittest.TestCase):
    """The verification script must refuse the passes it actually produced by accident."""

    def repo(self):
        import os
        import shutil
        import subprocess
        import tempfile

        root = Path(tempfile.mkdtemp(prefix="hermes-verify-script-"))
        self.addCleanup(shutil.rmtree, root, True)
        (root / "scripts").mkdir()
        shutil.copy(ROOT / "scripts" / "check_and_verify.sh", root / "scripts" / "check_and_verify.sh")
        (root / "notes.txt").write_text("clean\n")
        env = dict(os.environ, GIT_AUTHOR_NAME="T", GIT_AUTHOR_EMAIL="t@example.com",
                   GIT_COMMITTER_NAME="T", GIT_COMMITTER_EMAIL="t@example.com")
        for argv in (["git", "init", "-q"], ["git", "add", "-A"], ["git", "commit", "-qm", "init"]):
            subprocess.run(argv, cwd=root, env=env, check=True, capture_output=True)
        return root, env

    def run_script(self, root, env, suite_cmd=None):
        import os
        import subprocess

        local = dict(env)
        if suite_cmd is None:
            local.pop("SUITE_CMD", None)
        else:
            local["SUITE_CMD"] = suite_cmd
        return subprocess.run(["sh", "scripts/check_and_verify.sh"], cwd=root, env=local,
                              capture_output=True, text=True, timeout=300)

    def test_a_suite_that_prints_no_count_is_not_a_pass(self):
        root, env = self.repo()
        run = self.run_script(root, env, "true")
        self.assertEqual(run.returncode, 1, run.stdout + run.stderr)
        self.assertIn("no readable", run.stdout)
        self.assertNotIn("VERIFICATION PASSED", run.stdout)

    def test_a_failing_document_check_refuses_the_pass(self):
        root, env = self.repo()
        (root / "scripts" / "check_docs.py").write_text("import sys\nsys.exit(3)\n")
        run = self.run_script(root, env, "echo Ran 4 tests in 0.1s")
        self.assertEqual(run.returncode, 3, run.stdout + run.stderr)
        self.assertIn("REFUSED to report pass: scripts/check_docs.py failed", run.stdout)
        self.assertNotIn("VERIFICATION PASSED", run.stdout)

    def test_a_document_check_that_is_absent_is_skipped_not_faked(self):
        root, env = self.repo()
        run = self.run_script(root, env, "echo Ran 4 tests in 0.1s")
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        self.assertIn("VERIFICATION PASSED", run.stdout)
        self.assertNotIn("check_docs.py", run.stdout)

    def test_a_clean_document_check_is_named_in_the_evidence(self):
        root, env = self.repo()
        (root / "scripts" / "check_docs.py").write_text("print('docs ok')\n")
        run = self.run_script(root, env, "echo Ran 4 tests in 0.1s")
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        self.assertIn("scripts/check_docs.py: ok", run.stdout)

    def test_the_count_is_the_one_the_suite_printed(self):
        root, env = self.repo()
        run = self.run_script(root, env, "echo Ran 7 tests in 0.01s")
        self.assertEqual(run.returncode, 0, run.stdout + run.stderr)
        self.assertIn("suite 7 tests green", run.stdout)

    def test_head_moving_during_the_suite_is_refused(self):
        root, env = self.repo()
        run = self.run_script(root, env, "git commit -q --allow-empty -m moved")
        self.assertEqual(run.returncode, 1, run.stdout + run.stderr)
        self.assertIn("HEAD moved", run.stdout)

    def test_a_dirty_tree_is_still_refused(self):
        root, env = self.repo()
        (root / "notes.txt").write_text("dirty\n")
        run = self.run_script(root, env, "true")
        self.assertEqual(run.returncode, 1, run.stdout + run.stderr)
        self.assertIn("tracked files are modified", run.stdout)



class FixtureCheckTest(unittest.TestCase):
    """A zero pass rate is only about the model if the fixture is passable at all."""

    SOURCE = ROOT / "examples/C_source_files/checked_divide/checked_divide.c"

    def load(self):
        import importlib.util

        spec = importlib.util.spec_from_file_location("check_fixture", ROOT / "scripts/check_fixture.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def fixture(self, dev, holdout, reference):
        import json
        import tempfile

        root = Path(tempfile.mkdtemp(prefix="hermes-fixture-"))
        self.addCleanup(__import__("shutil").rmtree, root, True)
        (root / "dev.json").write_text(json.dumps(dev))
        (root / "holdout.json").write_text(json.dumps(holdout))
        if reference is not None:
            (root / "reference.rs").write_text(reference)
        return root

    def test_the_checked_divide_fixture_is_passable_by_its_reference(self):
        status = self.load().main(["tests/fixtures/checked_divide", "--source", str(self.SOURCE)])
        self.assertEqual(status, 0)

    def test_a_case_shared_between_splits_is_refused_before_compiling(self):
        shared = [{"stdin": "4 3\n", "stdout": "1 1\n"}]
        root = self.fixture(shared, shared, "fn main() {}\n")
        status = self.load().main([str(root), "--source", str(self.SOURCE)])
        self.assertEqual(status, 1)

    def test_a_reference_that_mismatches_is_reported_as_a_broken_fixture(self):
        root = self.fixture([{"stdin": "4 3\n", "stdout": "1 1\n"}],
                            [{"stdin": "-7 2\n", "stdout": "-3 -1\n"}],
                            "fn main() { println!(\"wrong\"); }\n")
        status = self.load().main([str(root), "--source", str(self.SOURCE)])
        self.assertEqual(status, 1)

    def test_a_fixture_without_a_reference_is_not_gradable(self):
        root = self.fixture([{"stdin": "4 3\n", "stdout": "1 1\n"}],
                            [{"stdin": "-7 2\n", "stdout": "-3 -1\n"}], None)
        status = self.load().main([str(root), "--source", str(self.SOURCE)])
        self.assertEqual(status, 2)

class ProveCandidateTest(unittest.TestCase):
    """Behavior grading passes a program that ignores the contract; the proof is the missing gate."""

    ROOT_SCRIPTS = ROOT / "scripts"

    def load(self):
        import importlib.util

        spec = importlib.util.spec_from_file_location("prove_candidate",
                                                      ROOT / "scripts/prove_candidate.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def fake_kani(self, body: str):
        import stat
        import tempfile

        root = Path(tempfile.mkdtemp(prefix="hermes-fake-kani-"))
        self.addCleanup(__import__("shutil").rmtree, root, True)
        script = root / "kani"
        script.write_text("#!/bin/sh\n" + body)
        script.chmod(script.stat().st_mode | stat.S_IXUSR)
        return script

    def test_a_successful_verification_is_reported_as_proved(self):
        import subprocess

        kani = self.fake_kani('echo "VERIFICATION:- SUCCESSFUL"\nexit 0\n')
        status = self.load().main([str(ROOT / "examples/C_source_files/checked_divide/proof.rs"),
                                   "--candidate", str(ROOT / "tests/fixtures/checked_divide/reference.rs"),
                                   "--kani", str(kani)])
        self.assertEqual(status, 0)

    def test_a_failed_property_is_reported_as_disproved(self):
        kani = self.fake_kani('echo "VERIFICATION:- FAILED"\nexit 1\n')
        status = self.load().main([str(ROOT / "examples/C_source_files/checked_divide/proof.rs"),
                                   "--candidate", str(ROOT / "tests/fixtures/checked_divide/reference.rs"),
                                   "--kani", str(kani)])
        self.assertEqual(status, 1)

    def test_a_timed_out_prover_takes_its_solver_with_it(self):
        """kani drives cbmc as a grandchild, and killing only kani left a solver burning a core.

        Observed: a cbmc process still alive four minutes after a 20 s box had closed. The box has to
        close the whole session, or a timed-out proof keeps costing the machine.
        """

        import os
        import tempfile
        import time

        directory = Path(tempfile.mkdtemp(prefix="hermes-kani-child-"))
        self.addCleanup(__import__("shutil").rmtree, directory, True)
        pidfile = directory / "child.pid"
        kani = self.fake_kani(f'sleep 60 & echo $! > "{pidfile}"\nsleep 60\nexit 0\n')
        started = time.time()
        status = self.load().main([str(ROOT / "examples/C_source_files/checked_divide/proof.rs"),
                                   "--candidate", str(ROOT / "tests/fixtures/checked_divide/reference.rs"),
                                   "--kani", str(kani), "--timeout", "1"])
        self.assertEqual(status, 1)
        self.assertLess(time.time() - started, 30)
        child = int(pidfile.read_text().strip())
        deadline = time.time() + 10
        alive = True
        while time.time() < deadline:
            try:
                os.kill(child, 0)
            except ProcessLookupError:
                alive = False
                break
            time.sleep(0.1)
        self.assertFalse(alive, "the solver outlived the proof's timeout")

    def test_a_missing_contract_symbol_is_its_own_outcome(self):
        """The candidate that passed both splits defined no checked_div_rem; that is not a false property."""
        module = self.load()
        verdict, detail = module.classify(
            __import__("subprocess").CompletedProcess([], 1, "",
                                                      "error[E0425]: cannot find function `checked_div_rem`"))
        self.assertEqual(verdict, "not-provable")
        self.assertIn("checked_div_rem", detail)

    def test_a_prover_still_running_at_the_box_is_not_a_contract_failure(self):
        """i16 division exceeds five minutes here, so the box will be hit in practice."""
        kani = self.fake_kani("sleep 5\nexit 0\n")
        status = self.load().main([str(ROOT / "examples/C_source_files/checked_divide/proof.rs"),
                                   "--candidate", str(ROOT / "tests/fixtures/checked_divide/reference.rs"),
                                   "--kani", str(kani), "--timeout", "1"])
        self.assertEqual(status, 1)

    def test_a_missing_candidate_or_prover_exits_2(self):
        module = self.load()
        self.assertEqual(module.main([str(ROOT / "examples/C_source_files/checked_divide/proof.rs"),
                                      "--candidate", "absent.rs"]), 2)
        self.assertEqual(module.main([str(ROOT / "examples/C_source_files/checked_divide/proof.rs"),
                                      "--candidate", str(ROOT / "tests/fixtures/checked_divide/reference.rs"),
                                      "--kani", "absent-kani"]), 2)

class BuildCasesTest(unittest.TestCase):
    """A fixture is only worth measuring when its expected output came from the reference itself."""

    def setUp(self):
        import importlib.util

        spec = importlib.util.spec_from_file_location(
            "build_cases", ROOT / "scripts" / "build_cases.py")
        self.module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(self.module)
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.cases = self.root / "cases.json"

    def write_cases(self, document):
        self.cases.write_text(json.dumps(document), encoding="utf-8")

    def test_a_shared_input_across_the_splits_is_refused(self):
        self.write_cases({"dev": ["4 3\n", "7 2\n", "nope\n"],
                          "holdout": ["7 2\n", "5 0\n", "1 2 3\n"]})
        with self.assertRaises(SystemExit) as raised:
            self.module.build(self.cases, self.root / "out",
                              runner=lambda stdin: (b"", b"", 0))
        self.assertIn("holdout case 1 repeats a development input",
                      str(raised.exception))
        self.assertFalse((self.root / "out" / "dev.json").exists())

    def test_the_manifest_records_what_the_reference_did(self):
        self.write_cases({"dev": ["4 3\n", "-7 2\n", "nope\n"],
                          "holdout": ["7 -2\n", "5 0\n", ""]})

        def runner(stdin):
            return {b"4 3\n": (b"1 1\n", b"", 0)}.get(stdin, (b"invalid\n", b"", 0))

        self.module.build(self.cases, self.root / "out", runner=runner)
        dev = json.loads((self.root / "out" / "dev.json").read_text())
        self.assertEqual(dev[0], {"stdin": "4 3\n", "stdout": "1 1\n"})
        self.assertEqual(dev[2]["stdout"], "invalid\n")

    def test_bytes_that_are_not_text_are_written_as_hex(self):
        self.write_cases({"dev": ["a", "b", "c"], "holdout": ["d", "e", "f"]})
        self.module.build(self.cases, self.root / "out",
                          runner=lambda stdin: (b"\xff\n", b"", 0))
        dev = json.loads((self.root / "out" / "dev.json").read_text())
        self.assertEqual(dev[0], {"stdin": "a", "stdout_hex": "ff0a"})

    def test_every_committed_manifest_still_matches_its_reference(self):
        """A fixture built from the C reference goes stale the moment the C changes."""

        root = ROOT / "examples" / "C_source_files"
        declared = sorted(root.glob("*/cases.json"))
        self.assertTrue(declared, "no example declares cases, so this guard is testing nothing")
        for cases in declared:
            example = cases.parent
            sources = [path for path in example.glob("*.c") if path.name != "agent.py"]
            if len(sources) != 1:
                continue
            fixture = ROOT / "tests" / "fixtures" / example.name
            with self.subTest(example=example.name):
                runner = self.module.reference_runner(sources[0])
                built = self.module.build(cases, self.root / example.name, runner=runner)
                for key, filename in (("dev", "dev.json"), ("holdout", "holdout.json")):
                    committed = (fixture / filename).read_text(encoding="utf-8")
                    fresh = (built[key][0]).read_text(encoding="utf-8")
                    self.assertEqual(committed, fresh,
                                     f"{example.name}/{filename} no longer matches its reference")

    def test_a_nonzero_exit_is_recorded_not_hidden(self):
        self.write_cases({"dev": ["a", "b", "c"], "holdout": ["d", "e", "f"]})
        self.module.build(self.cases, self.root / "out",
                          runner=lambda stdin: (b"", b"read failed\n", 1))
        dev = json.loads((self.root / "out" / "dev.json").read_text())
        self.assertEqual(dev[0], {"stdin": "a", "stderr": "read failed\n", "exit_code": 1})


class CheckContractTest(unittest.TestCase):
    """Eight of eight candidates matched behavior on every case while defining no contract function."""

    CONTRACT = ROOT / "examples/C_source_files/checked_divide/contract.md"

    def load(self):
        import importlib.util

        spec = importlib.util.spec_from_file_location("check_contract", ROOT / "scripts/check_contract.py")
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        return module

    def candidate(self, body: str):
        import tempfile

        root = Path(tempfile.mkdtemp(prefix="hermes-contract-case-"))
        self.addCleanup(__import__("shutil").rmtree, root, True)
        path = root / "candidate.rs"
        path.write_text(body)
        return path

    def test_the_reference_satisfies_the_declared_api(self):
        status = self.load().main([str(self.CONTRACT), "--candidate",
                                   str(ROOT / "tests/fixtures/checked_divide/reference.rs")])
        self.assertEqual(status, 0)

    def test_a_program_that_only_prints_the_right_bytes_has_no_signature(self):
        status = self.load().main([str(self.CONTRACT), "--candidate", str(self.candidate(
            'fn main() { println!("1 1"); }\n'))])
        self.assertEqual(status, 1)

    def test_a_signature_without_the_required_checked_op_is_a_separate_failure(self):
        body = (
            "pub fn checked_div_rem(a: i32, b: i32) -> Option<(i32, i32)> {\n"
            "    if b == 0 || (a == i32::MIN && b == -1) { None } else { Some((a / b, a % b)) }\n"
            "}\n")
        status = self.load().main([str(self.CONTRACT), "--candidate", str(self.candidate(body))])
        self.assertEqual(status, 2)

    def test_a_contract_that_names_no_checked_op_requires_none(self):
        contract = Path(tempfile.mkdtemp(prefix="hermes-contract-norule-")) / "contract.md"
        self.addCleanup(shutil.rmtree, contract.parent, True)
        contract.write_text("Expose the following Rust interface and use it in the standalone program.\n\n"
                            "```rust\npub fn step(state: u8, byte: u8) -> Option<(u8, bool)>\n```\n\n"
                            "A comma separates fields. Call this helper from the line parser.\n")
        body = ("pub fn step(state: u8, byte: u8) -> Option<(u8, bool)> { let _ = state; \n"
                "    let _ = byte; Some((0, true)) }\n")
        output = StringIO()
        with redirect_stdout(output):
            status = self.load().main([str(contract), "--candidate", str(self.candidate(body))])
        self.assertEqual(status, 0, output.getvalue())
        self.assertIn("names no checked operation", output.getvalue())

    def test_a_contract_that_names_a_checked_op_still_requires_it(self):
        contract = Path(tempfile.mkdtemp(prefix="hermes-contract-rule-")) / "contract.md"
        self.addCleanup(shutil.rmtree, contract.parent, True)
        contract.write_text("```rust\npub fn div(a: i32, b: i32) -> Option<(i32, i32)>\n```\n\n"
                            "Use `checked_div` and `checked_rem` so nothing overflows.\n")
        body = "pub fn div(a: i32, b: i32) -> Option<(i32, i32)> { Some((a, b)) }\n"
        output = StringIO()
        with redirect_stdout(output):
            status = self.load().main([str(contract), "--candidate", str(self.candidate(body))])
        self.assertEqual(status, 2, output.getvalue())
        self.assertIn("checked", output.getvalue())

    def test_a_contract_with_no_rust_fence_cannot_be_checked(self):
        import tempfile

        root = Path(tempfile.mkdtemp(prefix="hermes-contract-empty-"))
        self.addCleanup(__import__("shutil").rmtree, root, True)
        empty = root / "contract.md"
        empty.write_text("Expose a function.\n")
        status = self.load().main([str(empty), "--candidate",
                                   str(ROOT / "tests/fixtures/checked_divide/reference.rs")])
        self.assertEqual(status, 2)
