from io import StringIO
import json
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from examples.multi_thread import agent
from tests.test_hardening_agent import model_replies
from translator import Result


RUST = """#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

pub fn compute(input: u8) -> Vec<i64> {
    let total = sync::Arc::new(sync::atomic::AtomicI64::new(0));
    let workers: Vec<_> = (0..2).map(|_| {
        let total = sync::Arc::clone(&total);
        thread::spawn(move || {
            for _ in 0..input {
                total.fetch_add(1, sync::atomic::Ordering::Relaxed);
            }
        })
    }).collect();
    for worker in workers {
        worker.join().unwrap();
    }
    vec![total.load(sync::atomic::Ordering::Relaxed)]
}
fn main() {}
"""


class MultiThreadAgentTest(unittest.TestCase):
    def test_both_checkers_gate_publication_and_retry_failed_translations(self):
        wrong = RUST.replace("fetch_add(1,", "fetch_add(2,")
        with TemporaryDirectory() as directory:
            argv = ["translate-multi", "atomic_counter", "--checker", "both",
                    "--attempts", "2", "--output-dir", directory]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Share an atomic counter.", wrong, RUST)) as model,
                patch.object(agent, "run", side_effect=[
                    Result(1, b"assertion failed under Loom\n", b""),
                    Result(0, b"Loom passed\n", b""),
                    Result(0, b"Shuttle passed\n", b""),
                ]) as cargo,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
            commands = [call.args[0] for call in cargo.call_args_list]
            self.assertEqual([command[command.index("--features") + 1] for command in commands],
                             ["loom", "loom", "shuttle"])
            calls = [json.loads(call.args[0].data) for call in model.call_args_list]
            self.assertIn("crate::runtime", calls[1]["messages"][0]["content"])
            self.assertIn("assertion failed under Loom", calls[2]["messages"][-1]["content"])
            bundle = Path(directory) / "atomic_counter"
            self.assertEqual((bundle / "atomic_counter.rs").read_text(), RUST)
            self.assertEqual((bundle / "translation-brief.md").read_text(), "Share an atomic counter.\n")
            report = (bundle / agent.REPORT).read_text()
            self.assertIn("== Loom ==\nLoom passed", report)
            self.assertIn("== Shuttle ==\nShuttle passed", report)
            self.assertNotIn("assertion failed", report)

    def test_recheck_records_failure_without_requesting_a_translation(self):
        with TemporaryDirectory() as directory:
            bundle = Path(directory) / "atomic_counter"
            bundle.mkdir()
            candidate = bundle / "atomic_counter.rs"
            candidate.write_text(RUST)
            argv = ["translate-multi", "atomic_counter", "--checker", "shuttle",
                    "--shuttle-iterations", "80", "--output-dir", directory]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=AssertionError("unexpected model request")),
                patch.object(agent, "run", return_value=Result(1, b"deadlock detected\n", b"")) as cargo,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 1)
            command = cargo.call_args.args[0]
            self.assertIn("SHUTTLE_ITERATIONS=80", command)
            self.assertIn("shuttle", command)
            self.assertIn("deadlock detected", (bundle / agent.REPORT).read_text())
            self.assertEqual(candidate.read_text(), RUST)
