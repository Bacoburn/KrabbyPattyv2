#!/usr/bin/env python3
"""Mutate a candidate and require the fixture's Kani proof to reject every mutant.

A proof that passes for a correct candidate says the contract is satisfiable. It says nothing
about whether the proof would catch a wrong one. This applies small, deterministic semantic
mutations to a candidate and runs the same proof against each; a mutant that still verifies is a
hole in the oracle, and is reported as surviving rather than quietly counted as a kill.

    python3 -B scripts/mutate_oracle.py <fixture dir> --candidate candidate.rs

The fixture directory must hold `proof.rs`; the candidate is copied in beside it so the proof's
`#[path = "candidate.rs"]` resolves. Nothing is written back to the source candidate.
"""

from __future__ import annotations

import argparse
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT_KANI = Path.home() / ".cargo/bin/kani"
SUMMARY = "Mutate a candidate and require the proof to reject every mutant."


def swap_arms(source: str) -> str:
    """Exchange the bodies of the two match arms; a proof must notice mode 0 and mode 1 differ."""
    arms = list(re.finditer(r"^(?P<indent>\s*)(?P<pattern>[^\n]*?)\s*=>\s*(?P<body>[^,\n]+),\s*$",
                            source, re.M))
    if len(arms) < 2:
        raise ValueError("need at least two match arms to swap")
    first, second = arms[0], arms[1]
    first_line = first.group(0).replace(first.group("body"), second.group("body"), 1)
    second_line = second.group(0).replace(second.group("body"), first.group("body"), 1)
    if first_line == first.group(0) and second_line == second.group(0):
        raise ValueError("arms carry identical bodies; nothing to swap")
    return source.replace(first.group(0), first_line, 1).replace(second.group(0), second_line, 1)


def shift_bound(source: str, delta: int) -> str:
    """Move the inclusive lower bound of the guarded range by `delta`."""
    match = re.search(r"(-?\d+)\.\.=(-?\d+)", source)
    if not match:
        raise ValueError("no inclusive range to shift")
    low = int(match.group(1)) + delta
    return source[:match.start()] + f"{low}..={match.group(2)}" + source[match.end():]


MUTATIONS = {
    "swap-arms": swap_arms,
    "narrow-domain": lambda source: shift_bound(source, +1),
    "widen-domain": lambda source: shift_bound(source, -1),
}


def mutants(source: str) -> dict[str, str]:
    """Every mutation that applies to this candidate, keyed by name."""
    produced = {}
    for name, apply in MUTATIONS.items():
        try:
            changed = apply(source)
        except ValueError:
            continue
        if changed != source:
            produced[name] = changed
    return produced


def proves(fixture: Path, candidate: Path, kani: Path) -> tuple[bool, str]:
    with tempfile.TemporaryDirectory(prefix="hermes-mutant-") as directory:
        work = Path(directory)
        shutil.copy(fixture / "proof.rs", work / "proof.rs")
        shutil.copy(candidate, work / "candidate.rs")
        run = subprocess.run([str(kani), "proof.rs"], cwd=work, capture_output=True, text=True,
                             timeout=1800)
        return "VERIFICATION:- SUCCESSFUL" in run.stdout, run.stdout


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=SUMMARY)
    parser.add_argument("fixture", help="directory holding proof.rs")
    parser.add_argument("--candidate", required=True, help="candidate.rs that must verify")
    parser.add_argument("--kani", default=str(DEFAULT_KANI), help="path to the kani binary")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    fixture = Path(args.fixture)
    candidate = Path(args.candidate)
    kani = Path(args.kani)
    for path in (fixture / "proof.rs", candidate):
        if not path.is_file():
            print(f"missing {path}", file=sys.stderr)
            return 2
    if not kani.is_file():
        print(f"missing kani at {kani}", file=sys.stderr)
        return 2

    source = candidate.read_text()
    baseline_ok, baseline_output = proves(fixture, candidate, kani)
    if not baseline_ok:
        print("the unmutated candidate does not verify, so no mutant result means anything")
        print(baseline_output[-400:])
        return 1

    survivors, killed = [], []
    with tempfile.TemporaryDirectory(prefix="hermes-mutants-") as directory:
        for name, changed in mutants(source).items():
            path = Path(directory) / f"{name}.rs"
            path.write_text(changed)
            ok, _ = proves(fixture, path, kani)
            (survivors if ok else killed).append(name)
            print(f"  {name}: {'SURVIVED (oracle hole)' if ok else 'killed'}")

    print(f"{len(killed)} killed, {len(survivors)} survived in {fixture.name}")
    if survivors:
        print("surviving mutants: " + ", ".join(survivors), file=sys.stderr)
        return 1
    if not killed:
        print("no mutation applied to this candidate; nothing was tested", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
