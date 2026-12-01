"""Report which compiler errors end an arm's failed builds, not just how many failed.

`cap_shape.py` answers why a run stopped at the token limit; this answers why a build failed. Both are
recorded per row (`build_detail.error_code`) and neither is visible in a pass count. Codes are printed with
their count, most frequent first, and the arm is named so two arms on one condition stay distinguishable.

Usage: python3 -B scripts/error_shape.py <artifact-root> [<artifact-root> ...] [--json]
"""

from __future__ import annotations

import argparse
import json
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from arm_inventory import summary_paths  # noqa: E402

BUILD_OUTCOMES = ("build_failed",)


def read_arm(path: Path) -> dict:
    data = json.loads(Path(path).read_text())
    rows = data.get("rows") or []
    failed = [row for row in rows if row.get("outcome") in BUILD_OUTCOMES]
    codes = Counter()
    unnamed = 0
    for row in failed:
        detail = row.get("build_detail") or {}
        code = detail.get("error_code") or row.get("first_error_code")
        if code:
            codes[code] += 1
        else:
            unnamed += 1
    if unnamed:
        codes["unparsed"] += unnamed
    identity = data.get("identity") or {}
    return {
        "arm_name": Path(path).parent.name,
        "model": identity.get("model") or "unknown",
        "program": identity.get("program") or "unknown",
        "cap": str(identity.get("max_tokens") or "unknown"),
        "runs": len(rows),
        "build_failed": len(failed),
        "codes": dict(codes.most_common()),
    }


def format_table(arms: list[dict]) -> str:
    header = (f"{'model':28s} {'program':18s} {'cap':>6s} {'arm':22s} {'runs':>4s} "
              f"{'failed':>6s} {'compiler errors, most frequent first':s}")
    lines = [header, "-" * len(header)]
    for row in arms:
        counted = ", ".join(f"{code} x{count}" for code, count in row["codes"].items()) or "-"
        lines.append(
            f"{row['model'][:28]:28s} {row['program'][:18]:18s} {row['cap']:>6s} "
            f"{row['arm_name'][:22]:22s} {row['runs']:>4d} {row['build_failed']:>6d} {counted}"
        )
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    summary = (__doc__ or "Report which compiler errors end an arm's failed builds.").strip().splitlines()[0]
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
