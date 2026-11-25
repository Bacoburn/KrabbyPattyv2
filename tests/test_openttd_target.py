"""Regression test for the isolated OpenTTD save-container target."""

import importlib.util
from pathlib import Path
import subprocess
import sys
import unittest


ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "targets" / "openttd_save"
VERDICTS = {
    "true_equivalence", "latent_hardened", "security_win",
    "functional_bug", "rust_robustness_bug", "oracle_fault_unmatched",
}


class OpenTTDTargetTest(unittest.TestCase):
    def test_target_files_are_present(self):
        for name in ("save_scan.c", "generate_fixtures.py", "evaluate.py",
                     "candidate.rs", "contract.md", "proof.rs", "README.md"):
            with self.subTest(name=name):
                self.assertTrue((TARGET / name).is_file())

    def test_fixtures_have_distinct_names_and_known_verdicts(self):
        spec = importlib.util.spec_from_file_location(
            "fixtures", TARGET / "generate_fixtures.py")
        assert spec is not None and spec.loader is not None
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
        fixtures = module.build_fixtures()
        names = [name for name, _, _ in fixtures]
        self.assertEqual(len(names), len(set(names)))
        for name, payload, verdict in fixtures:
            with self.subTest(fixture=name):
                self.assertIsInstance(payload, bytes)
                self.assertGreater(len(payload), 0)
                self.assertIn(verdict, VERDICTS)
        verdicts = {verdict for _, _, verdict in fixtures}
        self.assertIn("true_equivalence", verdicts)
        self.assertIn("security_win", verdicts)

    def test_bipartite_harness_agrees_with_expected_verdicts(self):
        result = subprocess.run([sys.executable, str(TARGET / "evaluate.py")],
                                capture_output=True, text=True, timeout=180)
        self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
        self.assertIn("match", result.stdout)
