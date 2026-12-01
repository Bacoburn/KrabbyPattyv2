#!/usr/bin/env python3
"""Rebuild the command that produced an archived repeat arm.

A `run-summary.json` written by `scripts/repeat_arm.py` records the program, the
grading manifest, the model, the cap, the notes digest, the harness revision and
the forwarded arm arguments. That record is what makes the arm evidence rather
than an anecdote, and it is only worth recording if someone else can rerun it.

This reads the archive and prints the invocation that would reproduce it in a
fresh output directory. It rebuilds the command from `arm_args` and first checks
that `arm_args` still agree with the recorded identity: if they disagree, the
archive describes two different arms and printing either one would be a guess.

The source and manifest are named by path here, not carried in the summary,
because a basename cannot locate a file. Each supplied path must end in the
basename the summary recorded, so a rerun cannot quietly grade a different
program under the same row.

Usage:

    python3 scripts/reproduce_arm.py <run-summary.json> \
        --source examples/C_source_files/checked_divide/checked_divide.c \
        --cases tests/fixtures/checked_divide/dev.json \
        --output-dir /path/to/fresh-arm

The printed command is a shell word list, already quoted. It is printed, not
run: a reproduction is a new experiment with its own record.
"""

from __future__ import annotations

import argparse
import json
import shlex
import sys
from pathlib import Path
from typing import NoReturn

sys.path.insert(0, str(Path(__file__).resolve().parent))

import repeat_arm  # noqa: E402  (path is set above so the sibling module resolves)

OWNED = ("--cases", "--output", "--verify-rust", "--print-config")


def refuse(message: str) -> NoReturn:
    print(f"reproduce_arm.py: error: {message}", file=sys.stderr)
    raise SystemExit(2)


def reproduction(summary: dict, source: Path, cases: Path, output_dir: Path) -> list[str]:
    """Return the argv that reruns `summary` into `output_dir`."""
    for key in ("runs", "identity", "arm_args"):
        if key not in summary:
            refuse(f"the archive has no {key} field, so the arm it describes cannot be rebuilt")
    identity = summary["identity"]
    forwarded = list(summary["arm_args"])
    if not forwarded:
        refuse("the archive records no forwarded arm arguments, so the arm cannot be rebuilt")
    for argument in forwarded:
        option = argument.partition("=")[0]
        if option in OWNED:
            refuse(f"the archive forwards {option}, which the runner owns; this summary predates "
                   "that restriction and its rows cannot be rerun as written")

    recorded = repeat_arm.arm_identity(source, cases, forwarded)
    for name in ("program", "cases", "max_tokens", "model", "context_sha256"):
        if recorded[name] != identity.get(name):
            refuse(
                f"the archive's recorded {name} ({identity.get(name)!r}) disagrees with its own "
                f"arguments ({recorded[name]!r}); this record describes two different arms, so "
                "there is no single command to rebuild")
    if Path(source).name != identity["program"]:
        refuse(f"the archive ran {identity['program']}, not {Path(source).name}; rebuild with the "
               "program the arms rows were produced from")

    runs = summary["runs"]
    if not isinstance(runs, int) or runs < 1:
        refuse(f"the archive records runs={runs!r}, which is not a usable run count")
    if output_dir.exists() and any(output_dir.iterdir()):
        refuse(f"{output_dir} is not empty, and the runner refuses to add runs to a directory that "
               "already holds one; choose a fresh output directory")

    return [
        "python3", "scripts/repeat_arm.py",
        "--runs", str(runs),
        "--input-c", str(source),
        "--cases", str(cases),
        "--output-dir", str(output_dir),
        "--", *forwarded,
    ]


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0],
                                     allow_abbrev=False)
    parser.add_argument("summary", help="a run-summary.json written by scripts/repeat_arm.py")
    parser.add_argument("--source", required=True, help="the C source to translate")
    parser.add_argument("--cases", required=True, help="the grading manifest to use")
    parser.add_argument("--output-dir", required=True, help="a fresh directory for the rerun")
    return parser


def main(argv: list[str] | None = None) -> int:
    args = build_parser().parse_args(argv)
    archive = Path(args.summary)
    summary: object
    try:
        summary = json.loads(archive.read_text())
    except OSError as error:
        refuse(f"{archive} cannot be read: {error}")
    except ValueError as error:
        refuse(f"{archive} is not JSON: {error}")
    if not isinstance(summary, dict):
        refuse(f"{archive} holds a {type(summary).__name__}, not a run summary object")

    command = reproduction(summary, Path(args.source), Path(args.cases), Path(args.output_dir))
    revision = summary["identity"].get("harness_revision")
    print(shlex.join(command))
    if revision and revision != repeat_arm.harness_revision():
        print(f"# recorded at harness revision {revision}; current checkout is "
              f"{repeat_arm.harness_revision()}", file=sys.stderr)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
