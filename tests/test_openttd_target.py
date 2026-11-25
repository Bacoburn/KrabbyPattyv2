"""Regression tests for the isolated OpenTTD save-container target."""

import importlib.util
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
TARGET = ROOT / "targets" / "openttd_save"
VERDICTS = {
    "true_equivalence", "latent_hardened", "security_win",
    "functional_bug", "rust_robustness_bug", "oracle_fault_unmatched",
}


def load_fixture_module(name="fixtures"):
    spec = importlib.util.spec_from_file_location(
        name, TARGET / "generate_fixtures.py")
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


class OpenTTDTargetTest(unittest.TestCase):
    def test_target_files_are_present(self):
        for name in ("save_scan.c", "generate_fixtures.py", "evaluate.py",
                     "prepare_target.py", "verify_proof.py", "candidate.rs",
                     "contract.md", "proof.rs", "README.md"):
            with self.subTest(name=name):
                self.assertTrue((TARGET / name).is_file())

    def test_fixtures_split_into_dev_and_hidden(self):
        fixtures = load_fixture_module().build_fixtures()
        names = [name for name, _, _, _ in fixtures]
        self.assertEqual(len(names), len(set(names)))
        self.assertEqual(len(fixtures), 14)
        for name, payload, verdict, suite in fixtures:
            with self.subTest(fixture=name):
                self.assertIsInstance(payload, bytes)
                self.assertGreater(len(payload), 0)
                self.assertIn(verdict, VERDICTS)
                self.assertIn(suite, ("dev", "hidden"))
        self.assertEqual(len([f for f in fixtures if f[3] == "dev"]), 9)
        self.assertEqual(len([f for f in fixtures if f[3] == "hidden"]), 5)
        self.assertEqual(len(load_fixture_module("hidden").build_fixtures("hidden")), 5)

    def test_bipartite_harness_agrees_on_dev_and_hidden(self):
        for suite, count in (("dev", 9), ("hidden", 5)):
            with self.subTest(suite=suite):
                result = subprocess.run(
                    [sys.executable, str(TARGET / "evaluate.py"), "--suite", suite],
                    capture_output=True, text=True, timeout=180)
                self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
                rows = [line for line in result.stdout.splitlines()
                        if line.rstrip().endswith("yes") or line.rstrip().endswith("NO")]
                self.assertEqual(len(rows), count)
                self.assertTrue(all(line.rstrip().endswith("yes") for line in rows))

    def test_prepare_target_builds_and_records_manifest(self):
        with tempfile.TemporaryDirectory(prefix="kp-target-test-") as directory:
            result = subprocess.run(
                [sys.executable, str(TARGET / "prepare_target.py"),
                 "--output-dir", directory],
                capture_output=True, text=True, timeout=180)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            manifest = json.loads(
                (Path(directory) / "target-manifest.json").read_text(encoding="utf-8"))
            for key in ("source", "stripped_target", "instrumented_oracle"):
                self.assertEqual(len(manifest[key]["sha256"]), 64)
            self.assertTrue((Path(directory) / "save_scan_stripped").is_file())
            self.assertTrue((Path(directory) / "save_scan_oracle").is_file())

    def test_kani_proof_verifies_control_candidate(self):
        with tempfile.TemporaryDirectory(prefix="kp-kani-test-") as directory:
            report = Path(directory) / "kani-report.log"
            result = subprocess.run(
                [sys.executable, str(TARGET / "verify_proof.py"),
                 "--output", str(report)],
                capture_output=True, text=True, timeout=600)
            self.assertEqual(result.returncode, 0, result.stdout + result.stderr)
            text = report.read_text(encoding="utf-8")
            self.assertIn("VERIFICATION:- SUCCESSFUL", text)
