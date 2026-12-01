"""The repair prompt must not contain the answer.

`compare` raises CandidateError whose text carries the reference's expected bytes ("C:    ...\nRust: ..."),
and `translate` pastes that text into the repair request. A run that then passes has been told the expected
output for the case it just failed, which makes a repaired pass a weaker measurement than it looks, and would
put held-out expectations into a prompt if a held-out split were ever passed to `--cases`.

These tests pin the boundary: compiler diagnostics reach the model unchanged, mismatches reach it as
"which case differs" with the bytes withheld.
"""

import json
import subprocess
import sys
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT))

import translator  # noqa: E402

SENTINEL = "ANSWER-7f3a"

SOURCE = f"""#include <stdio.h>
int main(void) {{
    printf("{SENTINEL}\\n");
    return 0;
}}
"""

CORRECT_RUST = f'fn main() {{\n    println!("{SENTINEL}");\n}}\n'
WRONG_RUST = 'fn main() {\n    println!("not-the-answer");\n}\n'


class RepairPromptTest(unittest.TestCase):
    def run_translator(self, replies, *options):
        requests = []
        remaining = iter(replies)

        class Handler(BaseHTTPRequestHandler):
            def do_POST(self):
                payload = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                requests.append(payload)
                content = next(remaining, "")
                data = json.dumps({"choices": [{"message": {"content": content}}]}).encode()
                self.send_response(200)
                self.send_header("Content-Length", str(len(data)))
                self.end_headers()
                self.wfile.write(data)

            def log_message(self, *_):
                pass

        with HTTPServer(("127.0.0.1", 0), Handler) as server, tempfile.TemporaryDirectory() as directory:
            cwd = Path(directory)
            source, cases = cwd / "input.c", cwd / "cases.json"
            source.write_text(SOURCE)
            cases.write_text(json.dumps([{"stdin": "", "stdout": f"{SENTINEL}\n"}]))
            thread = threading.Thread(target=server.serve_forever)
            thread.start()
            try:
                process = subprocess.run(
                    [sys.executable, str(ROOT / "translator.py"), str(source),
                     "--cases", str(cases), "--output", str(cwd / "out.rs"),
                     "--model", "stub-model", "--endpoint", f"http://127.0.0.1:{server.server_port}/v1",
                     *options],
                    capture_output=True, text=True, timeout=60,
                )
            finally:
                server.shutdown()
                thread.join()
        return process, requests

    def test_a_mismatch_repair_does_not_carry_the_expected_bytes(self):
        # the C source itself prints the sentinel, so the whole conversation legitimately contains it;
        # what must not contain it is the part the harness adds: the mismatch report after the instruction
        process, requests = self.run_translator([WRONG_RUST, CORRECT_RUST], "--attempts", "2")
        self.assertEqual(process.returncode, 0, process.stderr)
        self.assertEqual(len(requests), 2, "a mismatch should cost one repair round")
        repair = requests[1]["messages"][-1]["content"]
        self.assertIn(translator.REPAIR_INSTRUCTION, repair)
        self.assertIn("case", repair.lower(), "the model should still learn which case differs")
        self.assertNotIn(SENTINEL, repair,
                         "the repair prompt carried the expected output, so a repaired pass was told the answer")

    def test_compiler_diagnostics_still_reach_the_model_unchanged(self):
        broken = "fn main() { let x: i32 = \"text\"; }\n"
        process, requests = self.run_translator([broken, CORRECT_RUST], "--attempts", "2")
        self.assertEqual(process.returncode, 0, process.stderr)
        repair = requests[1]["messages"][-1]["content"]
        self.assertIn("E0308", repair, "a type error is a diagnostic, not an answer, and must survive")


class RepairSafeTest(unittest.TestCase):
    def test_a_mismatch_keeps_the_case_and_drops_both_outputs(self):
        detail = ("case 2, stdin=b'4 3\\n'\n"
                  f"C:    exit=0, stdout=b'{SENTINEL}\\n', stderr=b''\n"
                  "Rust: exit=0, stdout=b'not-the-answer\\n', stderr=b''")
        safe = translator.repair_safe(detail)
        self.assertNotIn(SENTINEL, safe)
        self.assertNotIn("not-the-answer", safe)
        self.assertIn("case 2", safe)
        self.assertIn("stdin=b'4 3\\n'", safe, "the input is not an answer and helps locate the bug")

    def test_a_compile_failure_passes_through_untouched(self):
        detail = "Rust compilation failed:\nerror[E0308]: mismatched types\n  --> candidate.rs:1:5"
        self.assertEqual(translator.repair_safe(detail), detail)

    def test_text_without_a_reference_block_is_unchanged(self):
        self.assertEqual(translator.repair_safe("something else entirely"), "something else entirely")


if __name__ == "__main__":
    unittest.main()
