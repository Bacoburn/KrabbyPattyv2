"""Partition an arm's passing runs by whether they exposed the helper the contract named.

A contract that asks for an exposed helper is graded by compiling the candidate as a library and calling that
helper, so a passing run can still fail the contract on a single keyword. This script answers exactly one
question per arm: of the runs that passed their cases, how many declared the helper the contract named, and
how many of those made it `pub`. It reads candidates and logs, never a grade cache, so it cannot inherit a
stale verdict. The contract's api-ok count is a separate number, from `scripts/grade_table.py`.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

SOURCE_ROOT = Path(__file__).resolve().parent.parent
DEFAULT_ARTIFACTS = Path("/Users/vansh/Development/_hermes-artifacts")

FN = re.compile(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)")
COLUMNS = ("arm", "passing runs", "declares the helper", "exposes it", "private", "absent")


def helper_name(contract_path):
    """The first function name the contract's code block names, or None when it names no function."""

    text = Path(contract_path).read_text()
    block = re.search(r"```rust\n(.*?)```", text, re.S)
    body = block.group(1) if block else text
    found = re.search(r"\bfn\s+([A-Za-z_][A-Za-z0-9_]*)", body)
    return found.group(1) if found else None


COMMENT = re.compile(r"//[^\n]*|/\*.*?\*/", re.S)


def strip_comments(source):
    """The source with comments removed, so a name mentioned in a comment is not read as a declaration."""

    return COMMENT.sub("", source)


def visibility(source, name):
    """One of exposes / private / absent for a named function in a candidate's source."""

    code = strip_comments(source)
    declarations = list(re.finditer(rf"\b(?:pub(?:\([^)]*\))?\s+)?fn\s+{re.escape(name)}\b", code))
    if not declarations:
        return "absent"
    if any(re.match(r"pub", declaration.group(0)) for declaration in declarations):
        return "exposes"
    return "private"


def partition(candidates, name):
    """Counts per class over every candidate source given."""

    counts = {"exposes": 0, "private": 0, "absent": 0}
    for source in candidates:
        counts[visibility(source, name)] += 1
    return counts


def arm_contract_path(summary, arm_dir):
    """The contract the arm was actually given, from its own argument list, falling back to the fixture."""

    arguments = summary.get("arm_args") or []
    if "--contract" in arguments:
        given = Path(arguments[arguments.index("--contract") + 1])
        candidate = given if given.is_absolute() else SOURCE_ROOT / given
        if candidate.exists():
            return candidate
    identity = (summary.get("identity") or {}).get("program") or ""
    stem = Path(identity).stem or Path(identity).name
    for guess in (Path(arm_dir).parent / "contract.md", SOURCE_ROOT / "examples" / "C_source_files" / stem / "contract.md"):
        if guess.exists():
            return guess
    return None


def collect(arm_dir):
    """One row for an arm directory, or None when it has no summary or no passing run to judge."""

    summary_path = Path(arm_dir) / "run-summary.json"
    if not summary_path.exists():
        return None
    summary = json.loads(summary_path.read_text())
    contract = arm_contract_path(summary, arm_dir)
    if contract is None:
        return None
    name = helper_name(contract)
    if name is None:
        return None
    passing = [row for row in summary.get("rows", []) if row.get("outcome") == "passed"]
    sources = []
    for row in passing:
        candidate = Path(row.get("candidate") or "")
        if candidate.exists():
            sources.append(candidate.read_text())
    counts = partition(sources, name)
    return (Path(arm_dir).name, len(sources), counts["exposes"] + counts["private"], counts["exposes"],
            counts["private"], counts["absent"])


def format_table(rows):
    """Text table with a header, sized to its widest cell."""

    widths = [len(COLUMNS[index]) for index in range(len(COLUMNS))]
    for row in rows:
        for index, cell in enumerate(row):
            widths[index] = max(widths[index], len(str(cell)))
    out = []
    for row in [COLUMNS] + list(rows):
        out.append("  ".join(str(cell).ljust(widths[index]) for index, cell in enumerate(row)).rstrip())
    out.insert(1, "-" * len(out[0]))
    return "\n".join(out)


def main(argv=None):
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("arms", nargs="+", help="arm directories that contain run-summary.json")
    parser.add_argument("--json", action="store_true", help="emit the rows as JSON")
    arguments = parser.parse_args(argv)

    rows = []
    for arm in arguments.arms:
        row = collect(arm)
        if row is None:
            print(f"skipping {arm}: no summary, no contract, or no named helper", file=sys.stderr)
            continue
        rows.append(row)
    if not rows:
        raise SystemExit("nothing to report")

    if arguments.json:
        print(json.dumps([dict(zip(COLUMNS, row)) for row in rows], indent=1))
    else:
        print(format_table(rows))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
