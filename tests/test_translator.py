from http.server import BaseHTTPRequestHandler, HTTPServer
from io import BytesIO
import json
from pathlib import Path
import socket
import subprocess
import sys
import tempfile
import threading
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from urllib.error import HTTPError, URLError

from translator import (
    ModelOutputError, ModelTimeoutError, ModelTokenLimitError, TranslationError, fuzz_cases, request_translation,
)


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

        trailing_fence = f"{rust}```"
        for content, reason in (
            (rust, "stop"), (trailing_fence, "stop"), (f"```rust\n{rust}```\nExtra", "length"),
        ):
            with self.subTest(content=content), patch("translator.urlopen", return_value=response(content, reason)):
                self.assertEqual(request_translation(args, [], recover_fenced_truncation=True), rust)

        for content in (rust, trailing_fence):
            with patch("translator.urlopen", return_value=response(content, "length")):
                with self.assertRaises(ModelTokenLimitError):
                    request_translation(args, [], recover_fenced_truncation=True)

        with patch("translator.urlopen", return_value=response(trailing_fence, "stop")):
            with self.assertRaises(ModelOutputError):
                request_translation(args, [], require_rust_fence=True)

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
                data = json.dumps({"choices": [{"message": {"content": source}}]}).encode()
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
        self.assertIn("case 1", requests[2][1]["messages"][-1]["content"])

    def test_fuzz_only_mismatch_does_not_write_result(self):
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
        self.assertIsNone(output)

    def test_seeded_generation_is_repeatable(self):
        inputs = [case.stdin for case in fuzz_cases(5, 42, [(-1, 1), (4, 4)])]
        self.assertEqual(inputs, [case.stdin for case in fuzz_cases(5, 42, [(-1, 1), (4, 4)])])
        self.assertEqual(inputs, [b"1 4\n", b"-1 4\n", b"-1 4\n", b"-1 4\n", b"1 4\n"])

    def test_reference_failure_stops_before_requesting_translation(self):
        with tempfile.TemporaryDirectory() as directory:
            cases = Path(directory) / "cases.json"
            cases.write_text(json.dumps([{"stdin": "2 3\n", "stdout": "6\n"}]))
            process, requests, output = self.invoke([], "--cases", str(cases))
        self.assertEqual(process.returncode, 1)
        self.assertIn("C reference violates expected stdout", process.stderr)
        self.assertEqual(requests, [])
        self.assertIsNone(output)


if __name__ == "__main__":
    unittest.main()
