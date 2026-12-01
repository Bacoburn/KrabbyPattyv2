"""Grade every archived arm against its own fixture and print one table.

`grade_arm.py` grades one arm and needs four paths. `arm_inventory.py` pools arms but can only report
what the run summaries recorded, which is the development outcome: never the held-out split, never the
contract verdict. This walks the artifact directories, resolves each arm's fixture from the identity
block it recorded, grades it, caches the result next to the arm, and prints the pooled table.

    python3 scripts/grade_table.py ARTIFACT_DIR [ARTIFACT_DIR ...]
    python3 scripts/grade_table.py --refresh ARTIFACT_DIR   # ignore the cache

Grading compiles every saved candidate, so results are cached in `<arm>/grade.json` keyed by the
sha256 of the run summary. A changed summary invalidates its own entry; nothing else does.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import subprocess
import sys
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
GRADER = ROOT / "scripts" / "grade_arm.py"
SOURCE_ROOT = ROOT / "examples" / "C_source_files"
FIXTURE_ROOT = ROOT / "tests" / "fixtures"


from arm_inventory import notes_label, prompt_of  # noqa: E402

# One implementation of "which summaries were asked for", shared with arm_inventory so a quoted glob
# behaves the same in both tools.
from arm_inventory import summary_paths  # noqa: E402


def resolve(summary_path):
    """Everything the grader needs, read from the arm's own record. Returns None plus a reason if not."""
    summary_path = Path(summary_path)
    try:
        data = json.loads(summary_path.read_text())
    except (OSError, json.JSONDecodeError) as error:
        return None, f"summary unreadable: {error}"
    identity = data.get("identity") or {}
    program = identity.get("program")
    if not program:
        return None, "no identity block, so the fixture cannot be resolved"
    stem = Path(program).stem
    source = SOURCE_ROOT / stem / f"{stem}.c"
    cases = identity.get("cases") or "dev.json"
    dev = FIXTURE_ROOT / stem / str(cases)
    holdout = FIXTURE_ROOT / stem / "holdout.json"
    contract = SOURCE_ROOT / stem / "contract.md"
    # The arm's own argument list is the authority on which contract it was given; the fixture path is
    # only the convention. A missing contract means the contract column is simply not checked.
    arguments = data.get("arm_args") or []
    if "--contract" in arguments:
        given = Path(arguments[arguments.index("--contract") + 1])
        contract = given if given.is_absolute() else ROOT / given
    missing = [str(path) for path in (source, dev, holdout) if not path.exists()]
    if missing:
        return None, "missing " + ", ".join(missing)
    return {
        "summary": summary_path,
        "model": identity.get("model") or "unknown",
        "stem": stem,
        "max_tokens": str(identity.get("max_tokens") or "unknown"),
        "notes": notes_label(identity.get("context_sha256")),
        "prompt": prompt_of(identity, arguments),
        "source": source,
        "dev": dev,
        "holdout": holdout,
        "contract": contract if contract.exists() else None,
    }, None


def run_grader(arm):
    command = [sys.executable, "-B", str(GRADER), "--summary", str(arm["summary"]),
               "--dev", str(arm["dev"]), "--holdout", str(arm["holdout"]), "--source", str(arm["source"]),
               "--json"]
    if arm["contract"]:
        command += ["--contract", str(arm["contract"])]
    result = subprocess.run(command, capture_output=True, text=True, cwd=ROOT)
    if result.returncode not in (0, 1) or not result.stdout.strip():
        return None, (result.stderr or result.stdout or "grader produced nothing")[-400:]
    try:
        return json.loads(result.stdout), None
    except json.JSONDecodeError as error:
        return None, f"grader JSON unreadable: {error}"


def cached_grade(arm, refresh=False, runner=run_grader):
    """A grade is reusable only while the summary it was computed from is unchanged."""
    cache = arm["summary"].parent / "grade.json"
    digest = hashlib.sha256(arm["summary"].read_bytes()).hexdigest()
    if not refresh and cache.exists():
        try:
            stored = json.loads(cache.read_text())
        except json.JSONDecodeError:
            stored = {}
        if stored.get("summary_sha256") == digest and stored.get("arm") == str(arm["summary"]):
            return stored["grade"], "cached"
    grade, error = runner(arm)
    if grade is None:
        return None, error
    cache.write_text(json.dumps({"summary_sha256": digest, "arm": str(arm["summary"]), "grade": grade},
                                indent=2, sort_keys=True))
    return grade, "graded"


def aggregate(records):
    """Pool graded counts by (model, fixture, cap). Counts only: no rate is computed from a mixed pool."""
    groups = defaultdict(lambda: defaultdict(int))
    for record in records:
        counts = (record["grade"] or {}).get("counts") or {}
        key = (record["model"], record["stem"], record["max_tokens"], record["notes"], record["prompt"])
        for name, value in counts.items():
            groups[key][name] += int(value)
        groups[key]["arms"] += 1
    return groups


def format_table(groups):
    header = (f"{'model':28s} {'fixture':18s} {'cap':>6s} {'notes':>12s} {'prompt':>9s} {'arms':>4s} {'runs':>4s} "
              f"{'dev':>7s} {'both':>7s} {'contract':>9s}")
    lines = [header, "-" * len(header)]
    for key in sorted(groups, key=lambda k: (k[0], k[1], k[2], k[3], k[4])):
        counts = groups[key]
        dev = f"{counts['dev_runs']}/{counts['runs']}" if counts["runs"] else "-"
        both = f"{counts['both_runs']}/{counts['runs']}" if counts["runs"] else "-"
        contract = (f"{counts['contract_runs']}/{counts['contract_checked']}"
                    if counts["contract_checked"] else "-")
        lines.append(f"{key[0][:28]:28s} {key[1][:18]:18s} {key[2]:>6s} {key[3]:>12s} {key[4]:>9s} {counts['arms']:>4d} "
                     f"{counts['runs']:>4d} {dev:>7s} {both:>7s} {contract:>9s}")
    return "\n".join(lines)


def main(argv=None, runner=run_grader):
    parser = argparse.ArgumentParser(description="Grade every archived arm and print one pooled table")
    parser.add_argument("roots", nargs="*", help="artifact directories, or run-summary.json files")
    parser.add_argument("--refresh", action="store_true", help="re-grade even when a cache exists")
    arguments = parser.parse_args(argv)
    if not arguments.roots:
        parser.error("give at least one artifact directory")

    records, skipped = [], []
    for path in summary_paths(arguments.roots):
        arm, reason = resolve(path)
        if arm is None:
            skipped.append((str(path), reason))
            continue
        grade, status = cached_grade(arm, refresh=arguments.refresh, runner=runner)
        if grade is None:
            skipped.append((str(path), status))
            continue
        records.append({**arm, "grade": grade, "status": status})

    if not records:
        print("nothing gradable", file=sys.stderr)
        for path, reason in skipped:
            print(f"  {path}: {reason}", file=sys.stderr)
        return 2
    graded = sum(1 for record in records if record["status"] == "graded")
    print(format_table(aggregate(records)))
    print(f"\n{len(records)} arm(s) pooled, {graded} graded now, {len(records) - graded} from cache.")
    if skipped:
        print(f"{len(skipped)} arm(s) not graded:")
        for path, reason in skipped:
            print(f"  {path}: {reason}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
