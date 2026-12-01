"""Measure what the repair loop earns, per arm and pooled.

Every arm row records `repairs` (how many attempts the run burnt before it stopped) and `outcome`, so the
loop's value is computable and had never been computed. A run with `repairs >= 1` that ended `passed` is a
run the repair rescued: without the compiler feedback it would have been a failure under the same budget.

    python3 -B scripts/repair_effect.py /Users/vansh/Development/_hermes-artifacts/2026-12-0*

Rescue rate is rescued / needing-repair, not rescued / runs. Pooling across arms mixes models and fixtures,
so the pooled line is a summary of the archive rather than a property of any condition.
"""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from arm_inventory import summary_paths  # noqa: E402


def attempts_of(data: dict) -> str:
    args = data.get("arm_args") or []
    if "--attempts" in args:
        index = args.index("--attempts")
        if index + 1 < len(args):
            return str(args[index + 1])
    return "unknown"


def read_arm(path: Path) -> dict:
    data = json.loads(Path(path).read_text())
    rows = data.get("rows") or []
    identity = data.get("identity") or {}
    needing = [row for row in rows if (row.get("repairs") or 0) > 0]
    rescued = [row for row in needing if row.get("outcome") == "passed"]
    return {
        "arm_name": Path(path).parent.name,
        "model": identity.get("model") or "unknown",
        "program": identity.get("program") or "unknown",
        "cap": str(identity.get("max_tokens") or "unknown"),
        "attempts": attempts_of(data),
        "runs": len(rows),
        "needing_repair": len(needing),
        "rescued": len(rescued),
        "rate": (len(rescued) / len(needing)) if needing else None,
    }


def pool(arms: list[dict], model: str | None = None) -> dict:
    chosen = [a for a in arms if model is None or a["model"] == model]
    needing = sum(a["needing_repair"] for a in chosen)
    rescued = sum(a["rescued"] for a in chosen)
    return {"scope": model or "pooled", "arms": len(chosen), "runs": sum(a["runs"] for a in chosen),
            "needing_repair": needing, "rescued": rescued,
            "rate": (rescued / needing) if needing else None}


def format_arm_table(arms: list[dict]) -> str:
    header = (f"{'model':30s} {'program':18s} {'cap':>6s} {'arm':24s} {'att':>4s} {'runs':>4s} "
              f"{'repair':>6s} {'saved':>5s} {'rate':>5s}")
    lines = [header, "-" * len(header)]
    for a in arms:
        rate = "-" if a["rate"] is None else f"{a['rate']:.2f}"
        lines.append(f"{a['model'][:30]:30s} {a['program'][:18]:18s} {a['cap']:>6s} "
                     f"{a['arm_name'][:24]:24s} {a['attempts']:>4s} {a['runs']:>4d} "
                     f"{a['needing_repair']:>6d} {a['rescued']:>5d} {rate:>5s}")
    return "\n".join(lines)


def format_pool_table(pools: list[dict]) -> str:
    header = f"{'scope':30s} {'arms':>4s} {'runs':>4s} {'needing repair':>14s} {'rescued':>7s} {'rate':>5s}"
    lines = [header, "-" * len(header)]
    for p in pools:
        rate = "-" if p["rate"] is None else f"{p['rate']:.3f}"
        lines.append(f"{p['scope'][:30]:30s} {p['arms']:>4d} {p['runs']:>4d} "
                     f"{p['needing_repair']:>14d} {p['rescued']:>7d} {rate:>5s}")
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    summary = (__doc__ or "Measure what the repair loop earns.").strip().splitlines()[0]
    parser = argparse.ArgumentParser(description=summary)
    parser.add_argument("roots", nargs="*", default=[])
    parser.add_argument("--json", action="store_true", help="print the arms and the pool as JSON")
    args = parser.parse_args(argv)
    paths = summary_paths([Path(root) for root in (args.roots or [])])
    if not paths:
        print("nothing gradable under the given roots", file=sys.stderr)
        return 2
    arms = sorted((read_arm(Path(p)) for p in paths),
                  key=lambda a: (a["model"], a["program"], a["cap"], a["arm_name"]))
    models = sorted({a["model"] for a in arms})
    pools = [pool(arms)] + [pool(arms, model) for model in models]
    if args.json:
        print(json.dumps({"arms": arms, "pool": pools}, indent=2))
    else:
        print(format_arm_table(arms))
        print()
        print(format_pool_table(pools))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
