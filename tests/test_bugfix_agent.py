from io import BytesIO, StringIO
import json
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch
from urllib.error import URLError

from examples.bugfixes import agent, check

OVERLAP_FIX = """use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    let shift: usize = line.trim().parse().unwrap();
    let mut bytes = [1, 2, 3, 4, 5];
    bytes.copy_within(..3, shift);
    println!("{} {} {} {} {}", bytes[0], bytes[1], bytes[2], bytes[3], bytes[4]);
}
"""

LINE_FIX = """use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    print!("{line}");
}
"""


def model_replies(*texts):
    return [
        BytesIO(json.dumps({"choices": [{"message": {"content": text}}]}).encode())
        for text in texts
    ]


class BugfixAgentTest(unittest.TestCase):
    def test_missing_bufread_import_is_fixed_before_test_cases(self):
        candidate = r"""use std::io::{self, Read};

fn main() {
    let mut bytes = Vec::new();
    if !matches!(io::stdin().lock().read_until(b'\n', &mut bytes), Ok(len) if len > 0) {
        println!("invalid");
        return;
    }
    let Ok(line) = std::str::from_utf8(&bytes) else {
        println!("invalid");
        return;
    };
    let preview: String = line.trim_end_matches(['\r', '\n']).chars().take(2).collect();
    for byte in preview.bytes() {
        print!("{byte:02x}");
    }
    println!();
}
"""
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "utf8_preview", "--output-dir", directory, "--attempts", "1"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", candidate)) as send,
                patch("sys.stdout", new_callable=StringIO) as stdout,
            ):
                self.assertEqual(agent.main(), 0)
            self.assertEqual(send.call_count, 2)
            self.assertIn("applying a rustc suggestion", stdout.getvalue())
            self.assertIn("passed 3 cases", stdout.getvalue())
            result = Path(directory) / "utf8_preview" / "utf8_preview.rs"
            self.assertEqual(result.read_text(), "use std::io::BufRead;\n" + candidate)

    def test_translation_timeout_reuses_brief_and_repairs_on_fallback(self):
        brief, wrong, fixed = model_replies("Preserve the whole input line.", "fn main() {}", LINE_FIX)
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "line_capacity", "--output-dir", directory, "--attempts", "2",
                    "--planner-model", "planner", "--model", "primary", "--fallback-model", "fallback"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=[
                    brief, URLError(TimeoutError("timed out")), wrong, fixed,
                ]) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 0)
            calls = [json.loads(call.args[0].data) for call in send.call_args_list]
            self.assertEqual([call["model"] for call in calls],
                             ["planner", "primary", "fallback", "fallback"])
            self.assertEqual(calls[1]["messages"], calls[2]["messages"])
            self.assertEqual(calls[2]["messages"], calls[3]["messages"][:2])
            self.assertIn("primary timed out. Switching to fallback", stderr.getvalue())
            self.assertEqual((Path(directory) / "line_capacity" / "line_capacity.rs").read_text(), LINE_FIX)

    def test_hardening_mode_preserves_a_working_c_baseline(self):
        candidate = """use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    if io::stdin().read_to_string(&mut input).is_err() {
        println!("invalid");
        return;
    }
    let mut fields = input.split_whitespace().map(str::parse::<usize>);
    let (Some(Ok(start)), Some(Ok(count))) = (fields.next(), fields.next()) else {
        println!("invalid");
        return;
    };
    let samples = [10, 20, 30, 40, 50, 60];
    let Some(window) = start.checked_add(count).and_then(|end| samples.get(start..end)) else {
        println!("invalid");
        return;
    };
    println!("{}", window.iter().map(i32::to_string).collect::<Vec<_>>().join(" "));
}
"""
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "--hardening", "range_window", "--output-dir", directory]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Use a checked slice.", candidate)) as send,
                patch("sys.stdout", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
            planner, translator = [json.loads(call.args[0].data) for call in send.call_args_list]
            self.assertIn("working C11 program", planner["messages"][0]["content"])
            self.assertIn("Preserve", translator["messages"][0]["content"])
            self.assertEqual((Path(directory) / "range_window" / "range_window.rs").read_text(), candidate)

            argv = ["check", "--hardening", "range_window", "--output-dir", directory]
            with patch("sys.argv", argv), patch("sys.stdout", new_callable=StringIO) as stdout:
                self.assertEqual(check.main(), 0)
            self.assertIn("C and Rust passed 6 cases", stdout.getvalue())

    def test_compiler_edit_is_applied_before_checking_behavior(self):
        candidate = """use std::io;

fn main() {
    let mut line = String::new();
    let result = io::stdin().read_line(&mut line);
    if result.is_err() || result.unwrap().eq(0) {
        println!("invalid");
        return;
    }
    let Ok(index) = line.trim().parse::<i64>() else {
        println!("invalid");
        return;
    };
    match usize::try_from(index).ok().and_then(|index| [10, 20, 30].get(index)) {
        Some(record) => println!("{record}"),
        None => println!("missing"),
    }
}
"""
        for behavior_ok in (True, False):
            with self.subTest(behavior_ok=behavior_ok), tempfile.TemporaryDirectory() as directory:
                source = candidate if behavior_ok else candidate.replace("[10, 20, 30]", "[10, 20, 30, 999]")
                argv = ["agent", "batch_index", "--output-dir", directory, "--attempts", "1"]
                with (
                    patch("sys.argv", argv),
                    patch("translator.urlopen", side_effect=model_replies("Plan.", source)) as send,
                    patch("sys.stdout", new_callable=StringIO) as stdout,
                    patch("sys.stderr", new_callable=StringIO) as stderr,
                ):
                    self.assertEqual(agent.main(), int(not behavior_ok))
                self.assertEqual(send.call_count, 2)
                self.assertIn("applying a rustc suggestion", stdout.getvalue())
                result = Path(directory) / "batch_index" / "batch_index.rs"
                if behavior_ok:
                    self.assertEqual(result.read_text(), candidate.replace(".eq(0)", ".eq(&0)"))
                else:
                    self.assertFalse(result.exists())
                    self.assertIn("case 2", stderr.getvalue())

    def test_type_error_repair_includes_source_and_control_flow_guidance(self):
        broken = """use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    let index: usize = match line.trim().parse::<usize>() {
        Ok(index) => index,
        Err(_) => println!("invalid"),
    };
    match [10, 20, 30].get(index) {
        Some(record) => println!("{record}"),
        None => println!("missing"),
    }
}
"""
        fixed = """use std::io;

fn main() {
    let mut line = String::new();
    io::stdin().read_line(&mut line).unwrap();
    let Ok(index) = line.trim().parse::<i64>() else {
        println!("invalid");
        return;
    };
    match usize::try_from(index).ok().and_then(|index| [10, 20, 30].get(index)) {
        Some(record) => println!("{record}"),
        None => println!("missing"),
    }
}
"""
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "batch_index", "--output-dir", directory, "--attempts", "2"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", broken, fixed)) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
                self.assertEqual(send.call_count, 3)
                feedback = json.loads(send.call_args.args[0].data)["messages"][-1]["content"]
                self.assertIn("error[E0308]", feedback)
                self.assertIn('Err(_) => println!("invalid")', feedback)
                self.assertIn("use return;", feedback)
            self.assertEqual((Path(directory) / "batch_index" / "batch_index.rs").read_text(), fixed)

    def test_batch_plans_before_translating_and_repairs_bug(self):
        buggy = OVERLAP_FIX.replace("bytes.copy_within(..3, shift);",
                                     "for i in 0..3 { bytes[shift + i] = bytes[i]; }")
        plans = ("Preserve the entire input line.", "Copy from the original bytes.")
        replies = model_replies(*plans, LINE_FIX, buggy, OVERLAP_FIX)
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)
            argv = [
                "agent", "line_capacity", "overlap_copy", "--output-dir", directory, "--attempts", "2",
                "--planner-model", "qwen", "--planner-reasoning-effort", "low",
                "--planner-max-tokens", "512", "--model", "ornith", "--reasoning-effort", "none",
                "--max-tokens", "2048",
            ]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=replies) as send,
                patch("sys.stdout", new_callable=StringIO), patch("sys.stderr", new_callable=StringIO),
            ):
                self.assertEqual(agent.main(), 0)
                calls = [json.loads(call.args[0].data) for call in send.call_args_list]

            self.assertEqual([call["model"] for call in calls],
                             ["qwen", "qwen", "ornith", "ornith", "ornith"])
            self.assertIn("Reads and echoes the first input line", calls[0]["messages"][1]["content"])
            self.assertIn("Shifts the first three bytes", calls[1]["messages"][1]["content"])
            for call in calls[:2]:
                self.assertEqual(call["reasoning_effort"], "low")
                self.assertEqual(call["max_tokens"], 512)
            for call in calls[2:]:
                self.assertEqual(call["reasoning_effort"], "none")
                self.assertEqual(call["max_tokens"], 2048)
            self.assertIn(plans[1], calls[3]["messages"][1]["content"])
            self.assertIn("case 2", calls[4]["messages"][-1]["content"])
            self.assertEqual((output / "line_capacity" / "line_capacity.rs").read_text(), LINE_FIX)
            candidate = output / "overlap_copy" / "overlap_copy.rs"
            self.assertEqual(candidate.read_text(), OVERLAP_FIX)
            self.assertEqual((candidate.parent / "translation-brief.md").read_text(), plans[1] + "\n")
            argv = ["check", "overlap_copy", "--output-dir", directory, "line_capacity", "overlap_copy"]
            with patch("sys.argv", argv), patch("sys.stdout", new_callable=StringIO) as stdout:
                self.assertEqual(check.main(), 0)
            lines = stdout.getvalue().splitlines()
            self.assertTrue(lines[0].startswith("overlap_copy:"))
            self.assertTrue(lines[1].startswith("line_capacity:"))
            self.assertEqual(lines[2:], ["Verified 2/2 examples on 6 cases."])

    def test_unknown_selection_is_rejected_before_running_examples(self):
        for command, operation in ((agent, "run_batch"), (check, "check_example")):
            with self.subTest(command=command.__name__):
                with (
                    patch("sys.argv", ["bugfixes", "overlap_copy", "unknown_example"]),
                    patch.object(command, operation) as run_examples,
                    patch("sys.stderr", new_callable=StringIO) as stderr,
                    self.assertRaises(SystemExit) as error,
                ):
                    command.main()
                self.assertEqual(error.exception.code, 2)
                self.assertIn("unknown example names: unknown_example", stderr.getvalue())
                run_examples.assert_not_called()

    def test_held_back_failure_is_not_saved_or_sent_for_repair(self):
        wrong = OVERLAP_FIX.replace("bytes.copy_within(..3, shift);",
                                    "if shift != 2 { bytes.copy_within(..3, shift); }")
        with tempfile.TemporaryDirectory() as directory:
            argv = ["agent", "overlap_copy", "--output-dir", directory, "--attempts", "3"]
            with (
                patch("sys.argv", argv),
                patch("translator.urlopen", side_effect=model_replies("Plan.", wrong)) as send,
                patch("sys.stdout", new_callable=StringIO),
                patch("sys.stderr", new_callable=StringIO) as stderr,
            ):
                self.assertEqual(agent.main(), 1)
                self.assertEqual(send.call_count, 2)
                self.assertIn("held-back validation failed: case 3", stderr.getvalue())
            self.assertFalse((Path(directory) / "overlap_copy").exists())
