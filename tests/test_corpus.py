"""Structural checks for the bundled C-to-Rust corpus."""

from pathlib import Path
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
CORPUS = ROOT / "examples" / "C_source_files"
PROOF_MARKERS = (
    '"candidate.rs"',
    "#[kani::proof]",
    "fn verify(",
    "kani::any",
    "candidate::",
    "assert",
)


class CorpusTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.readme = (CORPUS / "README.md").read_text(encoding="utf-8")
        cls.examples = sorted(
            path for path in CORPUS.iterdir()
            if path.is_dir()
            and not path.name.startswith("generated")
            and any(path.glob("*.c"))
        )

    def test_corpus_is_discovered(self):
        self.assertGreater(len(self.examples), 0)

    def test_every_example_is_documented_and_provable(self):
        for example in self.examples:
            with self.subTest(example=example.name):
                self.assertTrue((example / "contract.md").is_file())
                self.assertTrue((example / "proof.rs").is_file())
                self.assertIn(f"]({example.name}/)", self.readme)
                proof = (example / "proof.rs").read_text(encoding="utf-8")
                self.assertTrue(proof.startswith("#![forbid(unsafe_code)]"))
                for marker in PROOF_MARKERS:
                    self.assertIn(marker, proof)

    def test_every_c_reference_compiles_strictly(self):
        with tempfile.TemporaryDirectory(prefix="kp-corpus-") as directory:
            for example in self.examples:
                with self.subTest(example=example.name):
                    source = next(example.glob("*.c"))
                    binary = Path(directory) / example.name
                    result = subprocess.run(
                        ["cc", "-std=c11", "-Wall", "-Wextra", "-Werror",
                         "-pthread", str(source), "-o", str(binary)],
                        capture_output=True, text=True, timeout=60,
                    )
                    self.assertEqual(result.returncode, 0, result.stderr)
