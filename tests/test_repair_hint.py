"""A repair request may name the error code it is repairing, and must not name the answer.

The trajectory table shows the same dominant rustc code coming back unchanged in a third of the runs that
needed a repair. Naming that code in the next request is the cheapest available intervention, and it has to
stay inside the same boundary as `repair_safe`: an error code is a fact about the candidate, the reference's
expected bytes are not.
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
# E0308: mismatched types, then E0277: a trait bound the candidate does not satisfy.
BROKEN_ONE = 'fn main() {\n    let x: i32 = "not an int";\n    println!("{}", x);\n}\n'
BROKEN_TWO = 'fn main() {\n    let x: i32 = "still not";\n    println!("{}", x);\n}\n'


class RepairHintUnitTest(unittest.TestCase):
    def test_the_dominant_code_is_named(self):
        text = "error[E0308]: mismatched types\nerror[E0277]: trait bound\nerror[E0308]: again"
        self.assertIn("E0308", translator.repair_hint(text, []))

    def test_the_count_includes_every_attempt_that_showed_it(self):
        first = "error[E0308]: mismatched types"
        hint = translator.repair_hint(first, [first])
        self.assertIn("2 of the attempts", hint)

    def test_a_mismatch_report_gets_no_hint(self):
        self.assertEqual(translator.repair_hint("case 1, stdin=b''\nthe reference output differs", []), "")

    def test_a_withheld_report_of_the_right_shape_gets_no_hint(self):
        text = f"{translator.WITHHELD}\ncase 2, stdin=b'1\\n'"
        self.assertEqual(translator.repair_hint(text, [text]), "")


class RepairHintRequestTest(unittest.TestCase):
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
                    capture_output=True, text=True, timeout=180)
            finally:
                server.shutdown()
                thread.join()
        return process, requests

    def last_user_message(self, request):
        return [m for m in request["messages"] if m["role"] == "user"][-1]["content"]

    def test_the_hint_is_absent_without_the_flag(self):
        process, requests = self.run_translator([BROKEN_ONE, CORRECT_RUST], "--attempts", "2")
        self.assertEqual(process.returncode, 0, process.stderr[-800:])
        self.assertNotIn("has now appeared", self.last_user_message(requests[1]))

    def test_the_hint_names_the_code_the_compiler_reported(self):
        process, requests = self.run_translator([BROKEN_ONE, CORRECT_RUST], "--attempts", "2", "--repair-hint")
        self.assertEqual(process.returncode, 0, process.stderr[-800:])
        message = self.last_user_message(requests[1])
        self.assertIn("E0308", message)
        self.assertIn("has now appeared", message)

    def test_the_hint_does_not_reintroduce_the_answer(self):
        # First reply is broken, so the repair request carries diagnostics plus the hint; the answer sentinel
        # lives in the C source, which the model already saw, but must not appear inside the repair message.
        process, requests = self.run_translator([BROKEN_ONE, BROKEN_TWO], "--attempts", "2", "--repair-hint")
        self.assertNotEqual(process.returncode, 0)
        message = self.last_user_message(requests[1])
        self.assertIn("E0308", message)
        self.assertNotIn(SENTINEL, message)

    def test_the_flag_is_offered_on_the_command_line(self):
        process = subprocess.run([sys.executable, str(ROOT / "translator.py"), "--help"],
                                 capture_output=True, text=True, timeout=60)
        self.assertEqual(process.returncode, 0)
        self.assertIn("--repair-hint", process.stdout)


if __name__ == "__main__":
    unittest.main()
