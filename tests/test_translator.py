from http.server import BaseHTTPRequestHandler, HTTPServer
from io import BytesIO
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import threading
from types import SimpleNamespace
import unittest
from unittest.mock import patch

from translator import TranslationError, fuzz_cases, request_translation


ROOT = Path(__file__).resolve().parents[1]
SUM = """use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut fields = input.split_whitespace();
    let left = fields.next().and_then(|s| s.parse::<i32>().ok());
    let right = fields.next().and_then(|s| s.parse::<i32>().ok());
    match (left, right) {
        (Some(left), Some(right)) => println!("{}", i64::from(left) + i64::from(right)),
        _ => {
            eprintln!("expected two integers");
            std::process::exit(2);
        }
    }
}
"""


class TranslatorTest(unittest.TestCase):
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
            serving = threading.Thread(target=server.serve_forever)
            serving.start()
            try:
                output = Path(directory) / "sum.rs"
                process = subprocess.run(
                    [
                        sys.executable, str(ROOT / "translator.py"), str(ROOT / "examples/sum.c"),
                        "--cases", str(ROOT / "examples/sum-cases.json"), "--output", str(output),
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
             f"Here's the corrected Rust source:\n\n```rust\n{SUM}```\n\nThis handles the empty input case."],
            "--fuzz-count", "25", "--seed", "42",
            "--int-range", "-2147483648", "2147483647", "--int-range", "-100", "100",
        )
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertIn("Passed 5 explicit cases and 25 seeded cases", process.stdout)
        self.assertEqual(output, SUM)
        self.assertEqual(len(requests), 3)
        self.assertEqual(requests[0][0], "/v1/chat/completions")
        self.assertEqual(requests[0][1]["model"], "stub-model")
        self.assertIn("unsafe", requests[1][1]["messages"][-1]["content"])
        self.assertIn("case 1", requests[2][1]["messages"][-1]["content"])

    def test_fuzz_only_mismatch_does_not_write_result(self):
        broken = SUM.replace("i64::from(left) + i64::from(right)",
                             "i64::from(left) + i64::from(right) + i64::from(left == 1)")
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
