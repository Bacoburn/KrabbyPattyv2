"""Report the shape of an arm's capped runs, not just how many there were.

A run that stops at the token limit can have spent its budget on reasoning, on a tool call, or on plain
verbosity, and those need opposite fixes. The per-run evidence is already in `run-summary.json` under each
row's `limit_detail`; this reads it back and puts the median, and the range it sits inside, on one line
per arm. The range matters: two capped runs of 118 KB and 0.6 KB have a median of 59 KB that describes
neither of them, and that spread is itself the finding.

Usage: python3 -B scripts/cap_shape.py <artifact-root> [<artifact-root> ...] [--json]
"""

from __future__ import annotations

import argparse
import json
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from arm_inventory import summary_paths  # noqa: E402

CAP_OUTCOMES = ("token_limit",)


def read_arm(path: Path) -> dict:
    data = json.loads(Path(path).read_text())
    rows = data.get("rows") or []
    capped = [row for row in rows if row.get("outcome") in CAP_OUTCOMES]
    details = [row.get("limit_detail") or {} for row in capped]
    chars = [d["text_chars"] for d in details if isinstance(d.get("text_chars"), int)]
    tokens = [d["completion_tokens"] for d in details if isinstance(d.get("completion_tokens"), int)]
    reasoning = [d["reasoning_tokens"] for d in details if isinstance(d.get("reasoning_tokens"), int)]
    identity = data.get("identity") or {}
    return {
        "arm": str(Path(path).parent),
        "arm_name": Path(path).parent.name,
        "model": identity.get("model") or "unknown",
        "program": identity.get("program") or "unknown",
        "cap": str(identity.get("max_tokens") or "unknown"),
        "runs": len(rows),
        "capped": len(capped),
        "median_chars": int(statistics.median(chars)) if chars else None,
        "median_tokens": int(statistics.median(tokens)) if tokens else None,
        "reasoning_share": (round(sum(reasoning) / sum(tokens), 3)
                            if reasoning and tokens and sum(tokens) else None),
        "min_chars": min(chars) if chars else None,
        "max_chars": max(chars) if chars else None,
        "tool_calls": sum(1 for d in details if d.get("tool_call") is True),
    }


def format_table(arms: list[dict]) -> str:
    header = (f"{'model':28s} {'program':18s} {'cap':>6s} {'arm':22s} {'runs':>4s} {'capped':>6s} "
              f"{'median KB':>9s} {'KB range':>13s} {'median tok':>10s} {'reasoning':>9s} {'tool calls':>10s}")
    lines = [header, "-" * len(header)]
    for row in arms:
        kb = f"{row['median_chars'] / 1024:.1f}" if row["median_chars"] is not None else "-"
        low, high = row.get("min_chars"), row.get("max_chars")
        if low is None or high is None:
            spread = "-"
        elif low == high:
            spread = f"{low / 1024:.1f}"
        else:
            spread = f"{low / 1024:.1f}-{high / 1024:.1f}"
        share = f"{row['reasoning_share']:.3f}" if row["reasoning_share"] is not None else "-"
        lines.append(
            f"{row['model'][:28]:28s} {row['program'][:18]:18s} {row['cap']:>6s} "
            f"{row.get('arm_name', '-')[:22]:22s} {row['runs']:>4d} "
            f"{row['capped']:>6d} {kb:>9s} {spread:>13s} {str(row['median_tokens'] or '-'):>10s} {share:>9s} "
            f"{row['tool_calls']:>10d}"
        )
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    summary = (__doc__ or "Report the shape of an arm's capped runs.").strip().splitlines()[0]
    parser = argparse.ArgumentParser(description=summary)
    parser.add_argument("roots", nargs="*", default=[])
    parser.add_argument("--json", action="store_true", help="print the rows as JSON")
    args = parser.parse_args(argv)
    roots = [Path(root) for root in (args.roots or [])]
    paths = summary_paths(roots)
    if not paths:
        print(f"nothing gradable under {', '.join(str(r) for r in roots)}", file=sys.stderr)
        return 2
    arms = sorted((read_arm(Path(p)) for p in paths),
                  key=lambda r: (r["model"], r["program"], r["cap"], r["arm_name"]))
    if args.json:
        print(json.dumps(arms, indent=2))
    else:
        print(format_table(arms))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
