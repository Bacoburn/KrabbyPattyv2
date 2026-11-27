"""Portability and behavior checks for the multithreaded C corpus."""

from pathlib import Path
import subprocess
import tempfile
import unittest


ROOT = Path(__file__).resolve().parents[1]
EXAMPLES = ROOT / "examples" / "multi_thread"


class MultiThreadCTest(unittest.TestCase):
    def test_barrier_phases_compiles_and_runs_on_host(self):
        source = EXAMPLES / "barrier_phases" / "barrier_phases.c"
        with tempfile.TemporaryDirectory(prefix="kp-mt-c-") as directory:
            binary = Path(directory) / "barrier_phases"
            compile_result = subprocess.run(
                ["cc", "-std=c11", "-Wall", "-Wextra", "-Werror", "-pthread",
                 str(source), "-o", str(binary)],
                capture_output=True, text=True, timeout=60,
            )
            self.assertEqual(compile_result.returncode, 0, compile_result.stderr)
            for n in range(9):
                with self.subTest(input=n):
                    result = subprocess.run(
                        [str(binary)], input=f"{n}\n".encode(),
                        capture_output=True, timeout=10,
                    )
                    self.assertEqual(result.returncode, 0,
                                     result.stderr.decode("utf-8", "replace"))
                    expected = f"{2 * n + 1} {2 * n + 1}"
                    self.assertEqual(result.stdout.decode().strip(), expected)

    def test_every_multithreaded_c_source_compiles_on_host(self):
        sources = sorted(EXAMPLES.glob("*/*.c"))
        self.assertTrue(sources)
        with tempfile.TemporaryDirectory(prefix="kp-mt-all-") as directory:
            for source in sources:
                with self.subTest(example=source.parent.name):
                    binary = Path(directory) / source.stem
                    result = subprocess.run(
                        ["cc", "-std=c11", "-Wall", "-Wextra", "-Werror",
                         "-pthread", str(source), "-o", str(binary)],
                        capture_output=True, text=True, timeout=60,
                    )
                    self.assertEqual(result.returncode, 0, result.stderr)
