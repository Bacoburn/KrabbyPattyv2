"""Summarise every arm summary on disk into one table, grouped by what was actually run.

Every rate in the harness report has to name the thing it estimates: this model, this fixture, this
cap, this many runs. Summaries written by ``scripts/repeat_arm.py`` carry an ``identity`` block for
exactly that reason, so the table is built by reading them rather than by remembering them.

Usage:
    python3 scripts/arm_inventory.py ARTIFACT_DIR [ARTIFACT_DIR ...]
    python3 scripts/arm_inventory.py --fisher ARTIFACT_DIR/NEW ARTIFACT_DIR/OLD
"""

from __future__ import annotations

import argparse
import glob
import hashlib
import json
import sys
from collections import defaultdict
from math import comb
from pathlib import Path

# Outcomes that mean "the model produced nothing that could be compiled or judged", kept apart from
# outcomes that mean "the candidate ran and disagreed with a case". A build failure and a behaviour
# failure call for different fixes, so they must not be pooled into one failure column.
STOPPED_EARLY = ("token_limit", "build_failed", "failed_other", "refused_stale_output")


def summary_paths(roots):
    """Every run-summary.json under the given roots, in a stable order.

    A root may be a directory, a summary file, or a shell pattern. The pattern case is expanded here
    because a caller that passes the argument quoted, or through a pipe, hands over the asterisk itself.
    """
    paths = []
    for root in roots:
        text = str(root)
        if any(character in text for character in "*?["):
            expanded = [Path(path) for path in sorted(glob.glob(text, recursive=True))]
            paths.extend(path for path in expanded if path.is_file() and path.name == "run-summary.json")
            for path in expanded:
                if path.is_dir():
                    paths.extend(sorted(path.glob("**/run-summary.json")))
            continue
        root = Path(root)
        if root.is_file() and root.name == "run-summary.json":
            paths.append(root)
            continue
        paths.extend(sorted(root.glob("**/run-summary.json")))
    return paths


def notes_label(digest):
    """A short name for the condition a model was given: the pinned notes, or that it had none."""
    if not digest or digest == "unknown":
        return "unknown"
    if digest == "none":
        return "none"
    return f"pin:{str(digest)[:8]}"


def prompt_label(digest):
    """A short name for the instructions a model was given."""
    if not digest or digest == "unknown":
        return "unknown"
    if digest == "builtin":
        return "builtin"
    return f"p:{str(digest)[:8]}"


def prompt_of(identity, arm_args):
    """Read the prompt from the recorded arguments when the row predates prompt digests."""
    digest = identity.get("prompt_sha256")
    if digest:
        return prompt_label(digest)
    args = [str(a) for a in (arm_args or [])]
    if "--system-prompt-file" not in args:
        return "builtin" if args else "unknown"
    try:
        path = Path(args[args.index("--system-prompt-file") + 1])
        return f"p:{hashlib.sha256(path.read_bytes()).hexdigest()[:8]}"
    except (IndexError, OSError):
        return "unknown"


def load_arm(path):
    data = json.loads(Path(path).read_text())
    identity = data.get("identity") or {}
    tally = dict(data.get("tally") or {})
    return {
        "path": str(path),
        "model": identity.get("model") or "unknown",
        "program": identity.get("program") or Path(str(path)).parent.name,
        "cases": identity.get("cases") or "unknown",
        "max_tokens": identity.get("max_tokens") or "unknown",
        "notes": notes_label(identity.get("context_sha256")),
        "prompt": prompt_of(identity, data.get("arm_args")),
        "runs": sum(tally.values()) or int(data.get("runs") or 0),
        "tally": tally,
    }


def group_arms(arms):
    """Pool arms that agree on all four identity fields, because only those are comparable."""
    groups = defaultdict(lambda: {"runs": 0, "tally": defaultdict(int), "arm_count": 0})
    for arm in arms:
        key = (arm["model"], arm["program"], str(arm["max_tokens"]), arm["cases"], arm["notes"], arm["prompt"])
        group = groups[key]
        group["runs"] += arm["runs"]
        group["arm_count"] += 1
        for outcome, count in arm["tally"].items():
            group["tally"][outcome] += count
    return groups


def row_for(key, group):
    tally = dict(group["tally"])
    passed = tally.get("passed", 0)
    return {
        "model": key[0],
        "program": key[1],
        "max_tokens": key[2],
        "cases": key[3],
        "notes": key[4],
        "prompt": key[5],
        "arms": group["arm_count"],
        "runs": group["runs"],
        "passed": passed,
        "rate": (passed / group["runs"]) if group["runs"] else 0.0,
        "tally": dict(sorted(tally.items())),
    }


def format_table(rows):
    header = (f"{'model':30s} {'program':22s} {'cap':>6s} {'notes':>12s} {'prompt':>9s} {'arms':>4s} {'runs':>4s} "
              f"{'pass':>4s} {'rate':>6s}  outcomes")
    lines = [header, "-" * len(header)]
    for row in sorted(rows, key=lambda r: (r["model"], r["program"], str(r["max_tokens"]), r["notes"], r["prompt"])):
        outcomes = ", ".join(f"{name} {count}" for name, count in row["tally"].items())
        lines.append(
            f"{row['model'][:30]:30s} {row['program'][:22]:22s} {row['max_tokens']:>6s} "
            f"{row['notes']:>12s} {row['prompt']:>9s} {row['arms']:>4d} {row['runs']:>4d} {row['passed']:>4d} "
            f"{row['rate']:>6.3f}  {outcomes}"
        )
    return "\n".join(lines)


def fisher(a, b, c, d):
    """Two-sided Fisher exact test on a 2x2 table. Returns (odds ratio, p)."""
    n = a + b + c + d

    def probability(x, y, z, w):
        return comb(x + y, x) * comb(z + w, z) / comb(n, x + z)

    observed = probability(a, b, c, d)
    total = 0.0
    for x in range(0, min(a + b, a + c) + 1):
        y, z = a + b - x, a + c - x
        w = c + d - (a + c - x)
        if min(y, z, w) < 0:
            continue
        p = probability(x, y, z, w)
        if p <= observed + 1e-12:
            total += p
    odds = float("inf") if b * c == 0 else (a * d) / (b * c)
    return odds, total


def compare(first, second):
    """Fisher between two arms, read from each arm's own tally."""

    def split(arm):
        passed = int((arm.get("tally") or {}).get("passed", 0))
        return passed, int(arm["runs"]) - passed

    (a, b), (c, d) = split(first), split(second)
    odds, p = fisher(a, b, c, d)
    return {
        "first": (a, a + b),
        "second": (c, c + d),
        "odds_ratio": odds,
        "p": p,
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description="Summarise every arm summary on disk into one table")
    parser.add_argument("roots", nargs="*", help="artifact directories, or run-summary.json files")
    parser.add_argument("--fisher", nargs=2, metavar=("NEW", "OLD"),
                        help="two summary paths to compare instead of printing the table")
    arguments = parser.parse_args(argv)
    if not arguments.fisher and not arguments.roots:
        parser.error("give at least one root, or --fisher NEW OLD")

    if arguments.fisher:
        arms = [load_arm(path) for path in arguments.fisher]
        if any(not arm["runs"] for arm in arms):
            print("one of the two summaries records no runs", file=sys.stderr)
            return 2
        result = compare(arms[0], arms[1])
        print(f"first:  {result['first'][0]}/{result['first'][1]}")
        print(f"second: {result['second'][0]}/{result['second'][1]}")
        print(f"odds ratio {result['odds_ratio']:.3g}, Fisher exact two-sided p = {result['p']:.4g}")
        return 0

    paths = summary_paths(arguments.roots)
    if not paths:
        print("no run-summary.json found", file=sys.stderr)
        return 2
    arms = [load_arm(path) for path in paths]
    groups = group_arms(arms)
    rows = [row_for(key, group) for key, group in groups.items()]
    print(format_table(rows))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
