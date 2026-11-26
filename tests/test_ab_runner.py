"""Tests for the A/B experiment runner's response handling."""

import importlib.util
import json
from pathlib import Path
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, HTTPServer
import unittest


ROOT = Path(__file__).resolve().parents[1]
MODULE_PATH = ROOT / "targets" / "openttd_save" / "run_ab_experiment.py"


def load_module():
    spec = importlib.util.spec_from_file_location("ab_experiment", MODULE_PATH)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class StubHandler(BaseHTTPRequestHandler):
    content = None

    def do_POST(self):
        length = int(self.headers["Content-Length"])
        self.rfile.read(length)
        body = json.dumps({
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": self.content,
                    "reasoning_content": "thinking only",
                },
                "finish_reason": "length",
            }],
            "usage": {"total_tokens": 128},
        }).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, format, *args):
        pass


class ABRunnerTest(unittest.TestCase):
    def test_extract_code_prefers_fenced_rust_block(self):
        module = load_module()
        text = "Notes before.\n```rust\nfn main() {}\n```\nNotes after."
        self.assertEqual(module.extract_code(text), "fn main() {}\n")

    def test_reasoning_only_responses_are_logged_not_fatal(self):
        module = load_module()
        server = HTTPServer(("127.0.0.1", 0), StubHandler)
        worker = threading.Thread(target=server.serve_forever, daemon=True)
        worker.start()
        try:
            with tempfile.TemporaryDirectory(prefix="kp-ab-test-") as directory:
                result = module.run_condition(
                    "A", f"http://127.0.0.1:{server.server_port}/v1", "stub", 2,
                    [{"role": "system", "content": "x"},
                     {"role": "user", "content": "y"}],
                    False, Path(directory), "rustc", 10, 128)
        finally:
            server.shutdown()
            server.server_close()

        self.assertEqual(result["attempts_used"], 2)
        self.assertFalse(result["compiled"])
        self.assertEqual(result["hidden_verdicts"], {"compile_failed": 1})
        for turn in result["turns"]:
            self.assertIn("no final answer", turn["diagnostics"])
