"""The context document's Rust claims are checked, and the checker can fail.

A prompt document is a set of claims a model may act on, so a claim in it deserves the same treatment as a
test: something that runs. scripts/check_context_claims.py pairs each claim with a verbatim anchor and a
snippet that settles it. These tests keep the pairing honest: every anchor must still be present in the
document, and the judge must reject both a missing anchor and a wrong expectation.
"""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))

import check_context_claims as claims  # noqa: E402

RUSTC = shutil.which("rustc")


class AnchorTest(unittest.TestCase):
    def test_every_claim_anchors_text_that_is_still_in_the_document(self):
        missing = claims.check_document_anchors(claims.DOC.read_text())
        self.assertEqual(missing, [], "these claims describe sentences the document no longer has")

    def test_an_anchor_that_is_not_in_the_document_is_reported(self):
        with patch.object(claims, "CLAIMS", [{"id": "gone", "anchor": "a sentence nobody wrote"}]):
            self.assertEqual(claims.check_document_anchors(claims.DOC.read_text()), ["gone"])


@unittest.skipUnless(RUSTC, "rustc is not installed")
class JudgeTest(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.work = Path(self._tmp.name)

    def tearDown(self):
        self._tmp.cleanup()

    def test_a_true_claim_passes(self):
        claim = {"id": "div", "snippet": 'fn main() {\n    println!("{:?}", 7i32.checked_div(2));\n}\n',
                 "stdout": "Some(3)", "exit_code": 0}
        ok, detail = claims.judge(claim, RUSTC, self.work)
        self.assertTrue(ok, detail)

    def test_a_wrong_expectation_fails(self):
        claim = {"id": "div", "snippet": 'fn main() {\n    println!("{:?}", 7i32.checked_div(2));\n}\n',
                 "stdout": "Some(4)", "exit_code": 0}
        ok, detail = claims.judge(claim, RUSTC, self.work)
        self.assertFalse(ok, "the judge must be able to reject a claim, or it proves nothing")
        self.assertIn("Some(3)", detail)

    def test_a_compile_error_claim_passes_only_with_that_error(self):
        claim = {"id": "q", "snippet": 'fn main() {\n    let n: i32 = "7".parse()?;\n}\n',
                 "compile_error": "E0277"}
        ok, detail = claims.judge(claim, RUSTC, self.work)
        self.assertTrue(ok, detail)

    def test_the_whole_document_passes(self):
        run = subprocess.run([sys.executable, str(ROOT / "scripts" / "check_context_claims.py")],
                             capture_output=True, text=True, timeout=300)
        self.assertEqual(run.returncode, 0, run.stdout[-600:] + run.stderr[-300:])


if __name__ == "__main__":
    unittest.main()
