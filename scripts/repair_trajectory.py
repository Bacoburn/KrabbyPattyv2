#!/usr/bin/env python3
"""What happens between attempts: does a repair fix the error, move it, or repeat it?

`repair_effect.py` says how often a run that needed a repair still passed. It does not say whether the
second attempt addressed the first attempt's error. This reads each run log's attempt blocks and compares the
dominant rustc error code of the first failed attempt with the last one:

    rescued   the run ended passed, so a later attempt fixed it
    repeated  the last failed attempt has the same dominant code as the first, so the repair did not move it
    moved     the dominant code changed, so the failure changed shape rather than going away
    capped    the run ended on the token limit, so no further attempt was possible

Runs that needed no repair are counted separately and never enter the rate.
"""

from __future__ import annotations

import argparse
import glob
import json
import re
from collections import Counter
from pathlib import Path

DEFAULT_ARTIFACTS = "/Users/vansh/Development/_hermes-artifacts/2026-12-0*"

COLUMNS = ("scope", "runs", "needing a repair", "rescued", "repeated", "moved", "behaviour", "capped",
           "other", "rate")

ATTEMPT = re.compile(r"Attempt (\d+) failed\. Requesting a repair\.")
CODE = re.compile(r"error\[(E\d{4})\]")
# A behaviour failure: the candidate compiled and disagreed with the reference on some case.
MISMATCH = re.compile(r"Translation failed: case \d+")


def attempt_blocks(log_text):
    """Each failed attempt as (number, codes, kind), one entry per attempt number (first wins).

    kind is "compile" when rustc named a code, "behaviour" when the candidate compiled and disagreed with
    the reference, and "other" otherwise. Behaviour failures are the common case on fixtures small enough to
    compile every time, and calling them "other" hid them behind the same label as a silent failure.
    """

    blocks = []
    seen = set()
    for match in ATTEMPT.finditer(log_text):
        number = int(match.group(1))
        if number in seen:
            continue
        seen.add(number)
        tail = log_text[match.end():match.end() + 8000]
        next_match = ATTEMPT.search(tail)
        body = tail[:next_match.start()] if next_match else tail
        codes = CODE.findall(body)
        kind = "compile" if codes else ("behaviour" if MISMATCH.search(body) else "other")
        blocks.append((number, codes, kind))
    return blocks


def dominant(codes):
    if not codes:
        return None
    counts = Counter(codes)
    return sorted(counts.items(), key=lambda item: (-item[1], item[0]))[0][0]


def classify(outcome, blocks):
    """One of rescued / repeated / moved / behaviour / capped / other, or None when no repair was needed.

    A repair that ends in a behaviour failure is its own class: the compiler is satisfied and the program is
    wrong, which is a different problem from the one a compile-error hint can address.
    """

    if outcome == "token_limit":
        # A capped run belongs in the table whether or not it produced a failed attempt block: the cap is
        # the outcome, and dropping it made "runs needing a repair" quietly exclude the hardest runs.
        return "capped"
    if not blocks:
        return None
    if outcome == "passed":
        return "rescued"
    last = blocks[-1]
    if last[2] == "behaviour":
        return "behaviour"
    first, final = dominant(blocks[0][1]), dominant(last[1])
    if first is None or final is None:
        return "other"
    return "repeated" if first == final else "moved"


def collect(pattern):
    rows = []
    for summary_path in sorted(glob.glob(f"{pattern}/**/run-summary.json", recursive=True)):
        arm = Path(summary_path).parent
        summary = json.loads(Path(summary_path).read_text())
        model = (summary.get("identity") or {}).get("model") or (summary.get("rows") or [{}])[0].get("model") or "unknown"
        for row in summary.get("rows") or []:
            log = arm / f"run-{row.get('run')}.txt"
            text = log.read_text(errors="replace") if log.exists() else ""
            rows.append({
                "arm": str(arm),
                "run": row.get("run"),
                "model": model if row.get("model") in (None, "") else row["model"],
                "outcome": row.get("outcome"),
                "repairs": row.get("repairs") or 0,
                "class": classify(row.get("outcome"), attempt_blocks(text)),
            })
    return rows


def line(scope, subset):
    """One table row: scope, run count, runs needing a repair, then a count per class and the rescue rate."""

    needing = [r for r in subset if r["class"]]
    tally = Counter(r["class"] for r in needing)
    total = len(needing)
    rescues = tally.get("rescued", 0)
    rate = f"{rescues / total:.3f}" if total else "-"
    return (scope, len(subset), total, rescues, tally.get("repeated", 0), tally.get("moved", 0),
            tally.get("behaviour", 0), tally.get("capped", 0), tally.get("other", 0), rate)


def aggregate(rows):
    """One line per model and one pooled line, over runs that needed a repair."""

    models = sorted({r["model"] for r in rows})
    out = [line("pooled", rows)]
    for model in models:
        out.append(line(model, [r for r in rows if r["model"] == model]))
    return out


def arms_table(rows, needles):
    """One row per named arm, so a comparison table names its own rows instead of trusting prose.

    Prose that quotes two arm totals goes stale as soon as another arm lands; this cannot, because the rows
    are the arms it names and nothing else.
    """

    out = []
    for needle in needles:
        subset = [r for r in rows if needle in r["arm"]]
        if not subset:
            raise SystemExit(f"arm {needle!r} matched no run; an empty row would read as a measurement")
        out.append(line(needle, subset))
    return out


def shape_sentence(table):
    """One derived line so the prose above a table does not have to restate its numbers."""

    pooled = table[0]  # aggregate() puts the pool first; COLUMNS names the fields
    repeated, moved, rescued = (pooled[COLUMNS.index(column)] for column in ("repeated", "moved", "rescued"))
    if not repeated:
        return "No run in this pool failed twice with the same dominant code."
    parts = [f"repeated ({repeated}) is the largest class"]
    ratio_moved = f"{repeated / moved:.1f}x moved ({moved})" if moved else "and moved is empty"
    ratio_rescued = f"{repeated / rescued:.1f}x rescued ({rescued})" if rescued else "and no run was rescued"
    return ", ".join(parts + [ratio_moved + ", " + ratio_rescued]) + "."


def format_table(table):
    widths = [max(len(str(row[i])) for row in [COLUMNS] + table) for i in range(len(COLUMNS))]
    lines = ["  ".join(str(value).ljust(widths[i]) for i, value in enumerate(COLUMNS)).rstrip(),
             "-" * (sum(widths) + 2 * (len(COLUMNS) - 1))]
    for row in table:
        lines.append("  ".join(str(value).ljust(widths[i]) for i, value in enumerate(row)).rstrip())
    return "\n".join(lines)


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("roots", nargs="*", default=[], help=f"artifact globs (default {DEFAULT_ARTIFACTS})")
    parser.add_argument("--json", action="store_true", help="print the runs and the table as JSON")
    parser.add_argument("--exclude", action="append", default=[], metavar="SUBSTRING",
                        help="drop runs whose arm path contains SUBSTRING (repeatable); use it to state a "
                             "baseline that does not contain the arm being judged")
    arguments = parser.parse_args(argv)

    patterns = arguments.roots or [DEFAULT_ARTIFACTS]
    rows = []
    for pattern in patterns:
        rows.extend(collect(pattern))
    for needle in arguments.exclude:
        kept = [row for row in rows if needle not in row["arm"]]
        if len(kept) == len(rows):
            raise SystemExit(f"--exclude {needle!r} matched no arm; a baseline that silently equals the pool "
                             "would make the comparison circular in the other direction")
        rows = kept
    if not rows:
        raise SystemExit("nothing found under the given roots")
    table = aggregate(rows)
    if arguments.json:
        print(json.dumps({"table": table, "runs": rows, "exclude": arguments.exclude}, indent=1))
    else:
        if arguments.exclude:
            print("excluding arms matching: " + ", ".join(arguments.exclude))
        print(format_table(table))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
