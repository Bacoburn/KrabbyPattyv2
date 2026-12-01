#!/usr/bin/env python3
"""Run one translator arm several times and count what each run actually did.

One run cannot support a claim about a change: at fixed settings this arm has
produced a trait-scope build failure, a grading failure and a full pass on
different runs. This runner holds the settings identical across runs, writes
one log per run, classifies each run from its own output only, and tallies the
outcomes so a comparison can be stated against the spread rather than against
one lucky sample.

Usage:

    python3 scripts/repeat_arm.py --runs 5 --input-c input.c --cases dev.json \
        --output-dir <dir> --log-prefix run -- \
        --endpoint http://127.0.0.1:8080/v1 --model <id> \
        --context-file docs/c11-rust2021-context.txt \
        --context-sha256 <digest> --attempts 3 --max-tokens 2500 \
        --temperature 0.1 --reasoning-effort low

Everything after ``--`` is forwarded to ``translator.py`` unchanged, so a flag
that is dropped here cannot silently change the arm. The runner adds the output
path itself, one per run.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]


def classify_run(log: str, exit_code: int, output_exists: bool) -> str:
    """Label one run from its own output, never from memory or from other runs.

    A run that reached grading outranks one that stopped at the build, because a
    log can contain a compile error from an early attempt and a case failure
    from a later one; counting the compile error first would hide the grading
    evidence.
    """
    if exit_code == 0 and output_exists:
        return "passed"
    if "error: output already exists" in log:
        return "refused_stale_output"
    # The one-line terminal message wins over diagnostics from prior attempts.
    if log.rstrip().split("\n")[-1].startswith(
        "Translation failed: model reached the token limit before finishing;"
    ):
        return "token_limit"
    if "Translation failed: case" in log:
        return "reached_grading_failed"
    if "Rust compilation failed" in log or "error[E" in log:
        return "build_failed"
    if "Translation failed" in log:
        return "failed_other"
    return "unknown"


def salvaged_from_truncation(log: str) -> bool:
    """True when the run's candidate came from a reply that hit the token limit after closing its block.

    Such a run is real evidence, but it is not the same evidence as a reply that stopped on its own: the
    message was cut off, so the file is graded without the model having finished speaking. The arm counts
    these separately so a reader can subtract them instead of discovering them in a log.
    """

    return "Recovered a closed fenced block from a reply that hit the token limit" in log


def first_error_code(log: str) -> str | None:
    match = re.search(r"error\[(E\d+)\]", log)
    return match.group(1) if match else None


def build_detail(log: str) -> dict | None:
    """A build failure has two shapes worth telling apart: a wrong translation and an unfinished one.

    A candidate carrying `{ ... }` or todo!() never had a chance to compile, so it belongs in a
    different column from a candidate that compiled-adjacent mistakes into a type error.
    """

    if "Rust compilation failed" not in log and "error[E" not in log:
        return None
    return {"error_code": first_error_code(log), "elision": "elides code" in log}


def limit_detail(log: str) -> dict | None:
    """Read back the cap line's own evidence: why the reply stopped and what it was writing.

    A capped run that lost its tokens to a tool call and a capped run that lost them to long text
    need opposite fixes, and the classifier alone cannot tell them apart.
    """

    match = re.search(
        r"\[finish_reason=(?P<reason>'[^']*'|None), "
        r"(?:completion_tokens=(?P<tokens>\d+), )?"
        r"(?:reasoning_tokens=(?P<reasoning>\d+), )?"
        r"(?P<chars>\d+) characters of text", log)
    if not match:
        return None
    reason = match.group("reason")
    return {
        "finish_reason": None if reason == "None" else reason.strip("'"),
        "completion_tokens": int(match.group("tokens")) if match.group("tokens") else None,
        "text_chars": int(match.group("chars")),
        # Kept apart from text_chars on purpose: a tool-call envelope is a different failure from a
        # long answer, and the two arms before this one were read as the same thing.
        "tool_call": "tool-call envelope" in log,
        # The part of the cap that was spent before any text existed. Absent on servers that do not
        # report it, which is why it is None rather than 0.
        "reasoning_tokens": (int(match.group("reasoning")) if match.group("reasoning") else None),
    }


def count_repairs(log: str) -> int:
    return len(re.findall(r"Attempt (\d+) failed\. Requesting a repair\.", log))


def used_recovery(log: str) -> bool:
    return "but exactly one fenced block in the reply passed" in log


def forwarded_flag(forwarded: list[str], name: str) -> str | None:
    """Read the last value of an explicit option, as argparse's store action does.

    The runner forwards its arguments verbatim, so the arm's identity is in that list and the
    summary can record it rather than restating it: a row that does not say which program or
    which notes digest it ran cannot be compared with a row that does.
    """
    for index in range(len(forwarded) - 1, -1, -1):
        value = forwarded[index]
        if value == name and index + 1 < len(forwarded):
            return forwarded[index + 1]
        if value.startswith(name + "="):
            return value.split("=", 1)[1]
    return None


def harness_revision() -> str | None:
    """The revision of this runner, so a row can name the harness that produced it.

    A row records the program, the cap and the notes digest; without the revision it cannot be
    reproduced, because the runner's own contract is what its rows mean.
    """
    revision = subprocess.run(["git", "rev-parse", "HEAD"], cwd=str(ROOT),
                              capture_output=True, text=True)
    if revision.returncode != 0:
        return None
    return revision.stdout.strip() or None


def contract_digest(forwarded: list[str]) -> str | None:
    """The contract is prompt input, so a row that omits it cannot be compared with a row that has it."""
    path = forwarded_flag(forwarded, "--contract")
    if path is None:
        return "none"
    contract = Path(path)
    if not contract.is_file():
        return None
    return hashlib.sha256(contract.read_bytes()).hexdigest()


def prompt_digest(forwarded: list[str]) -> str:
    """The instruction set is part of the condition; a built-in prompt is named, a file is hashed."""
    path = forwarded_flag(forwarded, "--system-prompt-file")
    if path is None:
        return "builtin"
    file = Path(path)
    if not file.is_file():
        return "missing"
    return hashlib.sha256(file.read_bytes()).hexdigest()


def arm_identity(input_c: Path, cases: Path, forwarded: list[str]) -> dict:
    notes_file = forwarded_flag(forwarded, "--context-file")
    digest = forwarded_flag(forwarded, "--context-sha256")
    described_digest = "none" if notes_file is None and digest is None else digest
    return {
        "harness_revision": harness_revision(),
        "program": Path(input_c).name,
        "cases": Path(cases).name,
        "max_tokens": forwarded_flag(forwarded, "--max-tokens"),
        "model": forwarded_flag(forwarded, "--model"),
        "context_sha256": described_digest,
        "contract_sha256": contract_digest(forwarded),
        "prompt_sha256": prompt_digest(forwarded),
    }


def build_parser() -> argparse.ArgumentParser:
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("--runs", type=int, default=1, help="how many times to run the arm")
    parser.add_argument("--input-c", required=True, help="path to the C source")
    parser.add_argument("--cases", required=True, help="path to the grading cases JSON")
    parser.add_argument("--output-dir", required=True, help="where logs and candidates go")
    parser.add_argument("--log-prefix", default="run", help="prefix for <prefix>-<n>.txt")
    parser.add_argument("arm_args", nargs=argparse.REMAINDER)
    return parser


def main(argv: list[str] | None = None) -> int:
    parser = build_parser()
    args = parser.parse_args(argv)
    if args.runs < 1:
        parser.error("--runs must be at least 1")
    forwarded = [a for a in args.arm_args if a != "--"]
    if not forwarded:
        parser.error("no arm arguments given after --")
    for argument in forwarded:
        option = argument.partition("=")[0]
        if option in {"--cases", "--output", "--verify-rust", "--print-config"}:
            parser.error(f"{option} cannot be forwarded; the manifest or mode is set by the repeat runner")
    identity = arm_identity(args.input_c, args.cases, forwarded)
    if identity["harness_revision"] is None:
        parser.error("the runner must be able to name the harness revision that produced each "
                     "row, and `git rev-parse HEAD` did not answer in " + str(ROOT)
                     + "; run the arm from a checkout")
    undescribed = [name for name, value in identity.items()
                   if value is None and name != "harness_revision"]
    if undescribed:
        parser.error(
            "the runner must be able to describe every run in one line; forward "
            + " and ".join(f"--{name.replace('_', '-')}" for name in undescribed)
            + " so a row can be compared with a row from another program or cap")

    output_dir = Path(args.output_dir)
    output_dir.mkdir(parents=True, exist_ok=True)
    earlier = sorted(p.name for p in output_dir.iterdir()
                     if p.is_file() and (p.name.startswith(f"{args.log_prefix}-")
                                         or p.name.startswith("candidate-")))
    if earlier:
        parser.error(
            "the output directory " + str(output_dir) + " already holds an earlier run ("
            + ", ".join(earlier[:5]) + (", ..." if len(earlier) > 5 else "") + "), and the "
            "translator refuses to overwrite an existing output, so every run in this arm would "
            "stop before reaching the model while the tally would read as translation evidence; "
            "use a fresh directory")
    rows = []
    for number in range(1, args.runs + 1):
        candidate = output_dir / f"candidate-{number}.rs"
        log_path = output_dir / f"{args.log_prefix}-{number}.txt"
        command = [
            sys.executable, str(ROOT / "translator.py"), args.input_c,
            "--cases", args.cases, "--output", str(candidate), *forwarded,
        ]
        process = subprocess.run(command, capture_output=True, text=True, cwd=ROOT)
        log = process.stdout + ("\n" + process.stderr if process.stderr else "")
        log_path.write_text(log)
        rows.append(
            {
                "run": number,
                "exit_code": process.returncode,
                "outcome": classify_run(log, process.returncode, candidate.exists()),
                "first_error_code": first_error_code(log),
                "limit_detail": limit_detail(log),
                "build_detail": build_detail(log),
                "repairs": count_repairs(log),
                "used_recovery": used_recovery(log),
                "salvaged_from_truncation": salvaged_from_truncation(log),
                "log": str(log_path),
                "candidate": str(candidate) if candidate.exists() else None,
                **identity,
            }
        )
        print(
            f"run {number}/{args.runs}: {rows[-1]['outcome']}"
            + (f" ({rows[-1]['first_error_code']})" if rows[-1]["first_error_code"] else "")
            + f" exit={process.returncode}",
            flush=True,
        )

    tally: dict[str, int] = {}
    for row in rows:
        tally[row["outcome"]] = tally.get(row["outcome"], 0) + 1
    salvaged = sum(1 for row in rows if row["salvaged_from_truncation"])
    summary = {"runs": args.runs, "tally": tally, "salvaged_from_truncation": salvaged, "rows": rows,
               "identity": identity, "arm_args": forwarded}
    summary_path = output_dir / f"{args.log_prefix}-summary.json"
    summary_path.write_text(json.dumps(summary, indent=2) + "\n")
    print("\n" + f"summary: {summary_path}")
    for outcome, count in sorted(tally.items()):
        print(f"  {outcome}: {count}")
    if salvaged:
        print(f"  salvaged from a truncated reply: {salvaged}")
    if rows and rows[-1]["candidate"]:
        print(f"  last candidate: {rows[-1]['candidate']}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())