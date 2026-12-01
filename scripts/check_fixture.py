#!/usr/bin/env python3
"""Prove a fixture can be passed before any arm result about it means anything.

A zero pass rate has two very different readings: the model cannot translate the program, or the
fixture asks for something no correct translation produces. Both look identical in an arm summary,
and both were unruled-out for the checked_divide arms until a hand-written reference was graded
against the same splits.

This script closes that gap. For a fixture directory it requires:

1. a reference translation (`reference.rs`) that the harness itself passes on both splits, and
2. dev and held-out stdin strings that do not overlap, since a shared case leaks the answer.

It compiles through `translator.py --verify-rust`, the same path `grade_arm.py` uses, so a fixture
that passes here is gradable there.

    python3 -B scripts/check_fixture.py tests/fixtures/checked_divide \
        --source examples/C_source_files/checked_divide/checked_divide.c
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TRANSLATOR = ROOT / "translator.py"
SPLITS = ("dev", "holdout")


def grade(reference: Path, cases: Path, source: Path) -> tuple[str, str]:
    """Return the harness verdict for one split, and the reason when it is not a pass."""
    completed = subprocess.run(
        [sys.executable, "-B", str(TRANSLATOR), str(source), "--verify-rust", str(reference),
         "--cases", str(cases), "--json"],
        cwd=ROOT, capture_output=True, text=True, timeout=900)
    try:
        payload = json.loads(completed.stdout)
    except json.JSONDecodeError:
        detail = (completed.stderr or completed.stdout).strip().splitlines()
        return "unparsed", detail[-1] if detail else "no output"
    status = payload.get("status", "unparsed")
    if status == "pass":
        return status, ""
    mismatches = [case.get("label", "?") for case in payload.get("cases", [])
                  if case.get("verdict") != "match"]
    build = payload.get("candidate_build", "unknown")
    return status, f"build {build}, mismatching cases {mismatches or 'none reported'}"


def stdin_collection(cases: Path) -> list[str]:
    payload = json.loads(cases.read_text())
    rows = payload["cases"] if isinstance(payload, dict) else payload
    return [str(row.get("stdin", "")) for row in rows]


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Check that a fixture is passable and that its splits do not overlap.")
    parser.add_argument("fixture", help="directory holding dev.json, holdout.json and reference.rs")
    parser.add_argument("--source", required=True, help="the C source the fixture translates")
    parser.add_argument("--reference", help="reference translation (default <fixture>/reference.rs)")
    arguments = parser.parse_args(argv)

    fixture = Path(arguments.fixture)
    source = Path(arguments.source)
    reference = Path(arguments.reference) if arguments.reference else fixture / "reference.rs"

    missing = [str(path) for path in
               [source, reference, *(fixture / f"{split}.json" for split in SPLITS)]
               if not path.is_file()]
    if missing:
        print(f"check_fixture.py: error: missing {', '.join(missing)}", file=sys.stderr)
        return 2

    overlap = set(stdin_collection(fixture / "dev.json")) & set(
        stdin_collection(fixture / "holdout.json"))
    if overlap:
        shown = ", ".join(repr(case) for case in sorted(overlap)[:3])
        print(f"check_fixture.py: error: {len(overlap)} stdin case(s) appear in both splits, "
              f"so the held-out split leaks answers: {shown}", file=sys.stderr)
        return 1

    failures = 0
    for split in SPLITS:
        status, detail = grade(reference, fixture / f"{split}.json", source)
        marker = "pass" if status == "pass" else "FAIL"
        print(f"{split:>8}: {marker}" + (f"  ({detail})" if detail else ""))
        failures += status != "pass"

    if failures:
        print(f"check_fixture.py: the reference translation does not pass {failures} split(s), "
              f"so a zero pass rate from any arm says nothing about the model.", file=sys.stderr)
        return 1
    print(f"check_fixture.py: {fixture.name} is passable by its reference and its splits are "
          f"disjoint over {sum(len(stdin_collection(fixture / f'{s}.json')) for s in SPLITS)} cases.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
