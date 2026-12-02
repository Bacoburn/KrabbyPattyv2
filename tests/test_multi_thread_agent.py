from io import BytesIO, StringIO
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
        early_return = RUST.replace(
            "    let total = ", "    if input == 0 { return vec![0]; }\n    let total = ", 1,
        )
        plan = "## Step-by-step implementation\n1. Share an atomic counter.\n2. Spawn and join both workers."
        brief, first, prose, third = model_replies(
            plan,
            f"```rust\n{early_return}```",
            "The writer updates the counter with `fetch_add`.",
            f"```rust\n{wrong}```",
        )
        truncated = BytesIO(json.dumps({"choices": [{
            "message": {"content": "```rust\nfn main() {"},
            "finish_reason": "length",
        }]}).encode())
        fixed = BytesIO(json.dumps({"choices": [{
            "message": {"content": f"```rust\n{RUST}```\n\nThis implementation"},
            "finish_reason": "length",
        }]}).encode())
        with TemporaryDirectory() as directory:
            argv = ["translate-multi", "atomic_counter", "--checker", "both",
                    "--output-dir", directory]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=[brief, first, prose, third, truncated, fixed]) as model,
                patch.object(agent, "run", side_effect=[
                    Result(1, b"Loom input 0\n",
                           b"the candidate must spawn all its workers through the model runtime\n"
                           b"  left: 0\n right: 2\n"),
                    Result(1, b"counterexample on the third attempt\n", b""),
                    Result(0, b"Loom passed\n", b""),
                    Result(0, b"Shuttle passed\n", b""),
                ]) as cargo,
                patch("sys.stdout", new_callable=StringIO) as stdout,
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 0)
            commands = [call.args[0] for call in cargo.call_args_list]
            self.assertEqual([command[command.index("--features") + 1] for command in commands],
                             ["loom", "loom", "loom", "shuttle"])
            calls = [json.loads(call.args[0].data) for call in model.call_args_list]
            planner = calls[0]
            self.assertEqual(planner["max_tokens"], 4096)
            self.assertIn("## Step-by-step implementation", planner["messages"][0]["content"])
            self.assertIn("crate::runtime::{sync, thread}", planner["messages"][0]["content"])
            self.assertIn("## Selected schedule checkers\nLoom and Shuttle", planner["messages"][1]["content"])
            self.assertIn("pub const WORKERS: usize = 2", planner["messages"][1]["content"])
            for request in calls[1:]:
                self.assertTrue(request["messages"][1]["content"].endswith(plan))
            self.assertIn("crate::runtime", calls[1]["messages"][0]["content"])
            self.assertIn("single ```rust code block", calls[1]["messages"][0]["content"])
            repair = calls[2]["messages"][-1]["content"]
            self.assertIn("left: 0", repair)
            self.assertIn("conditionally imported thread::spawn inside compute", repair)
            self.assertIn("Join all workers before returning, including when input is 0.", repair)
            self.assertEqual(calls[3]["messages"][:-1], calls[2]["messages"])
            self.assertIn("counterexample on the third attempt", calls[4]["messages"][-1]["content"])
            self.assertEqual(calls[5]["messages"][:-1], calls[1]["messages"])
            self.assertNotIn("assistant", [message["role"] for message in calls[5]["messages"]])
            self.assertIn("attempt 2/5 failed. Retrying the model request.\nmodel reply must contain", stderr.getvalue())
            self.assertIn("attempt 4/5 failed. Requesting a fresh translation after truncation.", stderr.getvalue())
            self.assertIn("(5/5)", stdout.getvalue())
            bundle = Path(directory) / "atomic_counter"
            self.assertEqual((bundle / "atomic_counter.rs").read_text(), RUST)
            self.assertEqual((bundle / "translation-brief.md").read_text(), plan + "\n")
            report = (bundle / agent.REPORT).read_text()
            self.assertIn("== Loom ==\nLoom passed", report)
            self.assertIn("== Shuttle ==\nShuttle passed", report)
            self.assertNotIn("assertion failed", report)

    def test_missing_sync_imports_are_fixed_without_requesting_a_repair(self):
        source = RUST.replace("sync::Arc", "Arc") + """
fn make_condvar() -> Arc<Condvar> {
    Arc::new(sync::Condvar::new())
}
"""
        with TemporaryDirectory() as directory:
            argv = ["translate-multi", "atomic_counter", "--attempts", "1", "--planner-max-tokens", "3000",
                    "--output-dir", directory]
            replies = model_replies("Share the atomic counter.", f"```rust\n{source}```")
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=replies) as model,
                patch.object(agent, "run", return_value=Result(0, b"Loom passed\n", b"")) as cargo,
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            self.assertEqual(model.call_count, 2)
            self.assertEqual(json.loads(model.call_args_list[0].args[0].data)["max_tokens"], 3000)
            self.assertEqual(cargo.call_count, 1)
            self.assertIn("applying a rustc suggestion", stdout.getvalue())
            saved_rust = (Path(directory) / "atomic_counter" / "atomic_counter.rs").read_text()
            self.assertEqual(saved_rust.count("use self::sync::Arc;"), 1)
            self.assertEqual(saved_rust.count("use self::sync::Condvar;"), 1)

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
