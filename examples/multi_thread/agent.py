"""Translate pthreads examples to safe Rust and check their worker schedules."""

import argparse
from functools import partial
import os
from pathlib import Path
import shutil
import sys
import tempfile

from examples.C_source_files.agent import (
    PlannedExample, RUST_TRANSLATION_PROMPT, add_translation_args, request_brief, save, translate,
)
from examples.C_source_files.check import add_example_args, build_rust, select_examples
from translator import CandidateError, TranslationError, positive, run


ROOT = Path(__file__).resolve().parent
MODEL = ROOT / "model"
TARGET_DIR = ROOT.parents[1] / "target" / "multi-thread-model"
REPORT = "concurrency-report.log"

MODEL_INTERFACE = """
Expose pub fn compute(input: u8) -> Vec<i64> at crate root. Have main parse
the input, invoke compute, and print its values separated by spaces with one
final newline. Print invalid for rejected input as in the C source.
Route all threads, atomics and synchronization primitives through these imports:

#[cfg(test)]
use crate::runtime::{sync, thread};
#[cfg(not(test))]
use std::{sync, thread};

Use thread::spawn with owned data, join the workers, and use sync paths such
as sync::Arc, sync::Mutex, sync::Condvar, and sync::atomic. Use the identical
worker algorithm in normal and test builds. Keep I/O in main so compute can
run under either scheduler. The test harness supplies crate::runtime.

Return the complete source inside a single ```rust code block. Omit reasoning
and commentary from the reply."""


def check_schedules(candidate, harness, cwd, *, args):
    reports = []
    with tempfile.TemporaryDirectory(prefix="model-", dir=cwd) as directory:
        workspace = Path(directory)
        for name in ("Cargo.toml", "Cargo.lock", "model.rs"):
            shutil.copyfile(MODEL / name, workspace / name)
        shutil.copyfile(harness, workspace / "harness.rs")
        shutil.copyfile(candidate, workspace / "candidate.rs")
        checkers = ("loom", "shuttle") if args.checker == "both" else (args.checker,)
        try:
            for checker in checkers:
                reports.append(f"== {checker.title()} ==\n".encode())
                try:
                    result = run(
                        ["env", f"SHUTTLE_ITERATIONS={args.shuttle_iterations}",
                         "cargo", "test", "--locked", "--features", checker, "--target-dir", TARGET_DIR,
                         "--test", "model", "--", "--nocapture", "--test-threads=1"],
                        workspace, timeout=args.check_timeout,
                    )
                except TranslationError as error:
                    reports.append(f"{checker}: {error}\n".encode())
                    raise CandidateError(f"{checker}: {error}") from error
                reports.extend((result.stdout, result.stderr))
                if result.exit_code:
                    diagnostics = (result.stdout[-4000:] + result.stderr[-4000:]).decode(errors="replace")
                    raise CandidateError(f"{checker} exited {result.exit_code}.\n{diagnostics}")
        finally:
            (cwd / REPORT).write_bytes(b"".join(reports))


def recheck(candidate, harness, args):
    if not candidate.is_file():
        raise TranslationError(f"missing saved Rust candidate {candidate}")
    with tempfile.TemporaryDirectory(prefix=".recheck-", dir=candidate.parent) as directory:
        cwd = Path(directory)
        report = cwd / REPORT
        try:
            build_rust(candidate, args.rustc, cwd)
        except (OSError, TranslationError) as error:
            report.write_text(f"Rust compilation failed before schedule checking.\n{error}\n", encoding="utf-8")
            raise
        else:
            check_schedules(candidate, harness, cwd, args=args)
        finally:
            if report.is_file():
                report.replace(candidate.with_name(REPORT))


def run_batch(examples, args):
    plans = []
    passed = 0
    checkers = "Loom and Shuttle" if args.checker == "both" else args.checker.title()
    verify = partial(check_schedules, args=args)
    for example in examples:
        destination = args.output_dir / example.name
        harness = example / "harness.rs"
        try:
            if os.path.lexists(destination):
                recheck(destination / f"{example.name}.rs", harness, args)
                print(f"{example.name}: saved candidate passed {checkers}.", flush=True)
                passed += 1
            else:
                source = (example / f"{example.name}.c").read_text(encoding="utf-8")
                contract = (example / "contract.md").read_text(encoding="utf-8")
                brief = request_brief(example, source, contract, args)
                plans.append(PlannedExample(example.name, source, brief, harness, contract))
        except (OSError, TranslationError, ValueError) as error:
            print(f"{example.name}: {error}", file=sys.stderr)

    for planned in plans:
        try:
            with tempfile.TemporaryDirectory(prefix="multi-thread-rust-") as directory:
                cwd = Path(directory)
                rust = translate(
                    planned, args, cwd, prompt=RUST_TRANSLATION_PROMPT + MODEL_INTERFACE,
                    verify=verify, require_rust_fence=True,
                )
                destination = save(planned, rust, args.output_dir, cwd, report_name=REPORT)
        except (OSError, TranslationError, ValueError) as error:
            print(f"{planned.name}: {error}", file=sys.stderr)
            continue
        print(f"{planned.name}: passed {checkers}. Saved {destination}.", flush=True)
        passed += 1
    print(f"Completed {passed}/{len(examples)} multithreaded Rust translations with {checkers}.")
    return int(passed != len(examples))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_translation_args(parser)
    add_example_args(parser, output_dir=ROOT / "generated")
    parser.add_argument("--checker", choices=("loom", "shuttle", "both"), default="loom",
                        help="schedule checker (default: %(default)s)")
    parser.add_argument("--shuttle-iterations", type=positive, default=64,
                        help="Shuttle schedules per input (default: %(default)s)")
    parser.add_argument("--check-timeout", type=positive, default=180,
                        help="seconds allowed per checker invocation (default: %(default)s)")
    args = parser.parse_intermixed_args()
    args.output_dir = args.output_dir.resolve()
    try:
        examples = select_examples(args.examples, exclude=args.exclude, root=ROOT)
    except ValueError as error:
        parser.error(str(error))
    for example in examples:
        if not (example / "contract.md").is_file() or not (example / "harness.rs").is_file():
            parser.error(f"{example.name} requires contract.md and harness.rs")
    for tool in (args.rustc, "cargo"):
        if not shutil.which(tool):
            parser.error(f"{tool} is required on PATH")
    try:
        return run_batch(examples, args)
    except KeyboardInterrupt:
        print("Multithreaded translation interrupted.", file=sys.stderr)
        return 130


if __name__ == "__main__":
    sys.exit(main())
