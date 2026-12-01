#!/usr/bin/env python3
"""Check a candidate against the contract's proof, not just against sample inputs.

`--verify-rust` compares stdout, stderr and exit status on a case list. That passes a program which
happens to print the right bytes while ignoring the contract's API: the first candidate to pass a
held-out split in this harness defined no `checked_div_rem` at all, so the fixture's proof could not
even name it. Behavior grading cannot see that, and a contract is what the corpus exists to check.

This script copies the candidate beside the fixture's `proof.rs`, runs Kani, and reports three
outcomes distinctly:

  proved        Kani verified every harness in the proof file
  disproved     a property failed
  not-provable  the candidate does not build against the proof (a missing symbol lands here, and it
                is a contract failure even though no property was falsified)
  timed-out     the prover was still running at the box; it proved nothing either way

Division contracts make the last outcome common: the same property is proved in 1.0 s at i8 and not
proved in 14 minutes at i32.

    python3 -B scripts/prove_candidate.py examples/C_source_files/checked_divide/proof.rs \
        --candidate tests/fixtures/checked_divide/reference.rs
"""

from __future__ import annotations

import argparse
import os
import shutil
import signal
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT_KANI = Path.home() / ".cargo" / "bin" / "kani"


def kill_session(process):
    """Kill the prover and everything it spawned.

    kani drives cbmc as a child process; a plain process.kill() leaves the solver running, burning a
    core after the proof has already been reported as timed out. The prover is started in its own
    session so the whole group can be signalled at once.
    """

    try:
        os.killpg(os.getpgid(process.pid), signal.SIGKILL)
    except (ProcessLookupError, PermissionError):
        process.kill()


def kani_path(explicit: str | None) -> Path | None:
    """Kani is a cargo subcommand install; PATH is often missing it on this machine."""
    if explicit:
        path = Path(explicit).expanduser()
        return path if path.is_file() else None
    found = shutil.which("kani")
    if found:
        return Path(found)
    return DEFAULT_KANI if DEFAULT_KANI.is_file() else None


def classify(completed: subprocess.CompletedProcess[str]) -> tuple[str, str]:
    output = f"{completed.stdout}\n{completed.stderr}"
    if "VERIFICATION:- SUCCESSFUL" in output or "VERIFICATION SUCCESSFUL" in output:
        return "proved", ""
    if "VERIFICATION:- FAILED" in output or "VERIFICATION FAILED" in output:
        failed = [line.strip() for line in output.splitlines()
                  if "Check " in line and "FAILED" in line]
        return "disproved", failed[0] if failed else "a property failed"
    if "cannot find function" in output or "not found in" in output:
        missing = [line.strip() for line in output.splitlines() if "cannot find" in line]
        return "not-provable", missing[0] if missing else "the proof cannot name the contract's function"
    return "not-provable", "kani produced no verdict"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Prove a candidate against a fixture's Kani proof.")
    parser.add_argument("proof", help="the fixture's proof.rs")
    parser.add_argument("--candidate", required=True, help="the translation to check")
    parser.add_argument("--kani", help=f"path to kani (default {DEFAULT_KANI})")
    parser.add_argument("--timeout", type=int, default=1800, help="seconds (default 1800)")
    arguments = parser.parse_args(argv)

    proof = Path(arguments.proof)
    candidate = Path(arguments.candidate)
    missing = [str(path) for path in (proof, candidate) if not path.is_file()]
    if missing:
        print(f"prove_candidate.py: error: missing {', '.join(missing)}", file=sys.stderr)
        return 2
    kani = kani_path(arguments.kani)
    if kani is None:
        print("prove_candidate.py: error: missing kani (looked on PATH and at "
              f"{DEFAULT_KANI}); install it or pass --kani", file=sys.stderr)
        return 2

    with tempfile.TemporaryDirectory(prefix="hermes-prove-") as directory:
        workspace = Path(directory)
        shutil.copy(proof, workspace / "proof.rs")
        # proof.rs names its sibling candidate.rs, so the copy has to use that name.
        shutil.copy(candidate, workspace / "candidate.rs")
        environment = dict(os.environ, CARGO_TERM_COLOR="never")
        # Own session, so the timeout can kill the solver too: kani is the parent and cbmc the
        # grandchild, and killing kani alone left a cbmc solver running after the box had closed
        # (one observed at four minutes past a 20 s box).
        prover = subprocess.Popen([str(kani), "proof.rs"], cwd=workspace, env=environment,
                                  stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True,
                                  start_new_session=True)
        try:
            stdout, stderr = prover.communicate(timeout=arguments.timeout)
        except subprocess.TimeoutExpired:
            # A prover still running has proved nothing and falsified nothing. Saying so keeps a
            # slow proof from being read as a contract failure.
            kill_session(prover)
            prover.communicate()
            outcome, detail = "timed-out", f"no verdict within {arguments.timeout}s"
        else:
            completed = subprocess.CompletedProcess([str(kani), "proof.rs"], prover.returncode,
                                                    stdout, stderr)
            outcome, detail = classify(completed)

    print(f"{candidate.name}: {outcome}" + (f"  ({detail})" if detail else ""))
    if outcome != "proved":
        print(f"prove_candidate.py: {candidate.name} is not proved against {proof.name} ({outcome}); "
              f"a passing case list does not establish the contract.", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
