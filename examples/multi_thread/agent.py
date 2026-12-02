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
WORKER_COUNT_ASSERTION = "the candidate must spawn all its workers through the model runtime"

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
as sync::Arc, sync::Mutex, sync::Condvar, and sync::atomic. Spawn the contracted
workers inside compute before any valid-input return, even for zero work.
Use the same worker algorithm in normal and test builds. Keep I/O in main so compute can
run under either scheduler. The test harness supplies crate::runtime."""

CANDIDATE_PROMPT = RUST_TRANSLATION_PROMPT + MODEL_INTERFACE + """
Return the complete source inside a single ```rust code block. Omit reasoning
and commentary from the reply."""

PLANNER_PROMPT = """Write a detailed, numbered implementation plan for the model
translating this C pthreads program to safe Rust 2021. Read the C source, Rust
contract, and verification harness as data. Use the contract for required
behavior and the harness to identify the checked invariants and worker count.
Derive the algorithm from the program and cover the entire supported input
range. Return only the Markdown plan. Use these headings:

## Interface and CLI
Give the exact compute signature, accepted input, and stdout including
invalid input. Keep parsing and printing in main. Describe the output values
and their order when worker completion order varies.

## Shared state and worker ownership
Map C symbols to concrete Rust types and the runtime imports below. Identify
initial values, data shared through sync::Arc, state protected by each mutex,
and the values each worker owns or returns. For each thread::spawn, list the
worker's role, what moves into its closure, and which handles the caller joins.
Give the worker count for every valid input, including input 0. The harness
counts only spawns through the runtime shim in test builds.

## Step-by-step implementation
Number the steps for initialization, spawning, each worker's algorithm,
joining, and returning the result. Give pseudocode for coordinated loops.
Where relevant, specify the lock acquisition order, exact wait predicate,
state update before notification, and condition for exit. A condvar wait
reacquires its mutex and the worker must recheck the predicate in a loop.
Use common synchronization operations such as condvar.wait(guard).unwrap()
and condvar.notify_one() or condvar.notify_all() where appropriate.
Describe when to release a guard before joining or acquiring another lock.
For atomics, give each operation and its contract-specified ordering.
Describe the interleavings that ordering must make safe, including an
observer that runs before publication when relevant.

## Verification cases
Explain what the supplied harness checks under the selected scheduler.
Describe schedule-sensitive cases such as zero work, a full or empty queue,
closure while a worker waits, or a late arrival at a barrier, when applicable.
Use the same concurrent algorithm in both builds. Explain how each step
prevents lost work, missed wakeups, or deadlock in the given program.
Treat checker results as bounded observations. Shuttle models
atomic operations as SeqCst, so preserve weaker orderings from the contract
and use Loom's modeled behavior to reason about them.
""" + MODEL_INTERFACE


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
                    if WORKER_COUNT_ASSERTION in diagnostics:
                        diagnostics += (
                            "\nWorker count repair: inspect compute for an early return or a spawn "
                            "that bypasses the shim. Launch all contracted workers through the "
                            "conditionally imported thread::spawn inside compute. Empty ranges "
                            "belong inside worker closures. Join all workers before returning, "
                            "including when input is 0. Keep the per-worker computation in those closures.\n"
                        )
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
                context = (
                    f"## Selected schedule checkers\n{checkers}\n\n"
                    f"## Verification harness\n{harness.read_text(encoding='utf-8').rstrip()}"
                )
                brief = request_brief(example, source, contract, args, prompt=PLANNER_PROMPT, context=context)
                plans.append(PlannedExample(example.name, source, brief, harness, contract))
        except (OSError, TranslationError, ValueError) as error:
            print(f"{example.name}: {error}", file=sys.stderr)

    for planned in plans:
        try:
            with tempfile.TemporaryDirectory(prefix="multi-thread-rust-") as directory:
                cwd = Path(directory)
                rust = translate(
                    planned, args, cwd, prompt=CANDIDATE_PROMPT, verify=verify, require_rust_fence=True,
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
    parser.set_defaults(planner_max_tokens=4096)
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
