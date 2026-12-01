"""The recovery gate, exercised against rustc rather than against a log.

`used_recovery` is false in every archived row, so the branch that adopts a single passing fenced
block has never run in anger. A branch that has never fired is the one most likely to be quietly
broken, and until now only the log-detector beside it had a test (tests/test_translator.py:995);
the gate that decides by building had none. These build real code.
"""

import shutil
import sys
import tempfile
import unittest
from argparse import Namespace
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))

import translator  # noqa: E402

RUSTC = shutil.which("rustc")

ECHO_OK = 'fn main() {\n    println!("ok");\n}\n'
BROKEN = "fn main() { this is not rust }\n"


def block(code, tag="rust"):
    return f"```{tag}\n{code}```\n"


class RecoveryGateTest(unittest.TestCase):
    def setUp(self):
        if not RUSTC:
            self.skipTest("rustc is not installed")
        self._tmp = tempfile.TemporaryDirectory()
        self.root = Path(self._tmp.name)
        self.cwd = self.root / "work"
        self.cwd.mkdir()
        self.args = Namespace(rustc=RUSTC, build_timeout=120, timeout=30)
        # baselines pair each case with the C reference's Result, so the expected value is the
        # same shape compare() gets from a real run, not the JSON case's stdout field
        self.baselines = [(translator.Case(label="stdin", stdin=b"", expected={"stdout": b"ok\n"}),
                           translator.Result(0, b"ok\n", b""))]

    def tearDown(self):
        self._tmp.cleanup()

    def recover(self, reply):
        # the binary lives outside the workspace so the workspace shows only what the gate staged
        return translator.recover_from_blocks(self.args, reply, self.root / "built",
                                              self.baselines, self.cwd)

    def test_one_broken_block_and_one_passing_block_adopts_the_passing_one(self):
        reply = "Two attempts:\n\n" + block(BROKEN) + "\nand the fixed one:\n" + block(ECHO_OK)
        self.assertEqual(self.recover(reply), ECHO_OK,
                         "the gate exists to rescue exactly this reply shape")

    def test_two_passing_blocks_are_refused_rather_than_guessed(self):
        reply = block(ECHO_OK) + block(ECHO_OK)
        self.assertIsNone(self.recover(reply),
                          "choosing between two correct blocks would invent which one is the file")

    def test_one_passing_block_alone_is_left_to_the_extractor(self):
        self.assertIsNone(self.recover(block(ECHO_OK)),
                          "a single block is the extractor's job, not the gate's")
        self.assertEqual(list(self.cwd.glob("staged-*.rs")), [],
                         "a reply the gate declines must not leave staged files behind")

    def test_a_reply_with_no_fenced_blocks_returns_nothing(self):
        self.assertIsNone(self.recover("no code here at all"))

    def test_a_block_that_compiles_but_fails_a_case_is_not_adopted(self):
        wrong_output = 'fn main() {\n    println!("no");\n}\n'
        self.assertIsNone(self.recover(block(wrong_output) + block(BROKEN)),
                          "compiling is not passing: the gate grades against the baselines")

    def test_the_gate_stages_into_the_workspace_and_writes_no_candidate_source(self):
        self.recover(block(BROKEN) + block(ECHO_OK))
        staged = sorted(p.name for p in self.cwd.glob("staged-*.rs"))
        self.assertEqual(staged, ["staged-0.rs", "staged-1.rs"],
                         "one staged file per block, named for its index")
        self.assertEqual(sorted(p.name for p in self.cwd.iterdir()), staged,
                         "the gate writes nothing else into the workspace")


if __name__ == "__main__":
    unittest.main()
