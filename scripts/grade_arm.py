#!/usr/bin/env python3
"""Grade every saved candidate of an archived arm against two case sets, and separate the rates.

A run summary records what generation did: each run's development outcome and the path of the
bytes it saved. It cannot record two things a reader needs. It does not know that four runs saved
identical bytes, so "11 of 16 runs" and "7 of 12 programs" are different claims about the same
arm. And it never graded the held-out cases, so the both-split count is missing until someone
re-runs the verifier on the saved candidates.

This does both. It groups runs by the sha256 of their candidate bytes, grades each candidate
against the development and held-out manifests through translator.py, prints per-run rows and the
two denominators with exact intervals, and exits nonzero when a re-grade disagrees with the
recorded development outcome.

    python3 scripts/grade_arm.py --summary RUN-SUMMARY.json \\
        --dev tests/fixtures/checked_divide/dev.json \\
        --holdout tests/fixtures/checked_divide/holdout.json \\
        --source examples/C_source_files/checked_divide/checked_divide.c

Exit 0 when the re-grade agrees with the record, 1 when it disagrees, 2 when an input is missing.
`--no-run` skips compilation and reports only what the summary can support, grouped by bytes.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TRANSLATOR = ROOT / "translator.py"
SUMMARY = "Grade an archived arm's saved candidates and separate per-run from per-program rates."


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def distinct_ids(rows: list[dict]) -> dict[int, int]:
    """Number the runs by first appearance of their bytes, so two identical saves share a number."""
    seen: dict[str, int] = {}
    identifiers: dict[int, int] = {}
    for row in rows:
        if not row.get("candidate"):
            # A run that stopped at the cap saved nothing; it belongs in the run count and has no
            # bytes to number, so it must not enter the program denominator.
            continue
        key = digest(Path(row["candidate"]))
        identifiers[row["run"]] = seen.setdefault(key, len(seen) + 1)
    return identifiers


def binomial_cdf(k: int, n: int, p: float) -> float:
    return sum(math.comb(n, i) * p**i * (1.0 - p) ** (n - i) for i in range(k + 1))


def clopper_pearson(k: int, n: int, alpha: float = 0.05) -> tuple[float, float]:
    if k == 0:
        lower = 0.0
    else:
        low, high = 0.0, k / n
        for _ in range(200):
            middle = (low + high) / 2
            if 1.0 - binomial_cdf(k - 1, n, middle) < alpha / 2:
                low = middle
            else:
                high = middle
        lower = (low + high) / 2
    if k == n:
        upper = 1.0
    else:
        low, high = k / n, 1.0
        for _ in range(200):
            middle = (low + high) / 2
            if binomial_cdf(k, n, middle) > alpha / 2:
                low = middle
            else:
                high = middle
        upper = (low + high) / 2
    return lower, upper


def counts(development: dict[int, str], holdout: dict[int, str], identifiers: dict[int, int],
           contract: dict[int, str] | None = None) -> dict:
    """The same outcomes counted by run and by distinct program, because they differ.

    `contract` is a separate axis, not a stricter pass: a candidate can match every graded byte and
    still define no function the contract names, which is what eight of eight saved candidates did.
    """
    passed = [run for run, status in development.items() if status == "pass"]
    both = [run for run in passed if holdout.get(run) == "pass"]
    satisfying = [run for run, verdict in (contract or {}).items() if verdict == "api-ok"]
    first = {}
    for run, identifier in identifiers.items():
        first.setdefault(identifier, run)
    return {
        "runs": len(development),
        "distinct": len(set(identifiers.values())),
        "dev_runs": len(passed),
        "dev_distinct": len({identifiers[run] for run in passed if run in identifiers}),
        "both_runs": len(both),
        "both_distinct": len({identifiers[run] for run in both if run in identifiers}),
        # The contract denominators are the candidates that were checked, not every run: a run that
        # saved nothing was never offered to the gate and cannot dilute the rate.
        "contract_checked": len(contract or {}),
        "contract_programs": len({identifiers[run] for run in (contract or {}) if run in identifiers}),
        "contract_runs": len(satisfying),
        "contract_distinct": len({identifiers[run] for run in satisfying if run in identifiers}),
    }


def rate(k: int, n: int) -> str:
    if not n:
        return "n/a"
    lower, upper = clopper_pearson(k, n)
    return f"{k}/{n} ({lower:.2f}-{upper:.2f})"


def table(rows: list[dict], development: dict[int, str], holdout: dict[int, str],
          identifiers: dict[int, int], contract: dict[int, str] | None = None) -> str:
    header = f"{'run':>3}  {'program':>7}  {'repairs':>7}  {'dev':>9}  {'holdout':>7}  contract  recorded"
    lines = [header]
    for row in sorted(rows, key=lambda item: item["run"]):
        run = row["run"]
        lines.append(f"{run:>3}  {identifiers.get(run, '-'):>7}  {row.get('repairs', 0):>7}  "
                     f"{development.get(run, 'n/a'):>9}  {holdout.get(run, 'n/a'):>7}  "
                     f"{(contract or {}).get(run, '-'):>8}  {row.get('outcome', '')}")
    summary = counts(development, holdout, identifiers, contract)
    lines.append("")
    lines.append(f"dev passes     per run {rate(summary['dev_runs'], summary['runs'])}"
                 f"  per distinct {rate(summary['dev_distinct'], summary['distinct'])}")
    lines.append(f"both splits    per run {rate(summary['both_runs'], summary['runs'])}"
                 f"  per distinct {rate(summary['both_distinct'], summary['distinct'])}")
    if contract is None:
        # Silence here reads as "no contract failures". It has to read as "nobody looked".
        lines.append("contract       not checked (pass --contract CONTRACT.md to check the API "
                     "each candidate exposes)")
    else:
        lines.append(f"contract       per run "
                     f"{rate(summary['contract_runs'], summary['contract_checked'])}"
                     f"  per distinct "
                     f"{rate(summary['contract_distinct'], summary['contract_programs'])}"
                     f"  ({summary['contract_checked']} candidate(s) checked; a run that saved "
                     f"nothing is in no contract denominator)")
    return "\n".join(lines)


def contract_verdict(candidate: Path, contract: Path) -> str:
    """The contract's own verdict on one candidate, kept separate from its behaviour.

    `api-ok` means the declared signatures compile and the checked operation the contract names is
    present. `signature` and `no-checked-op` are different defects and are counted apart, because a
    candidate missing the symbol cannot be a contract pass by being behaviourally correct.
    """

    completed = subprocess.run(
        [sys.executable, "-B", str(ROOT / "scripts" / "check_contract.py"), str(contract),
         "--candidate", str(candidate)],
        cwd=ROOT, capture_output=True, text=True, timeout=300)
    if completed.returncode == 0:
        return "api-ok"
    detail = completed.stdout + completed.stderr
    if "signature MISSING" in detail:
        return "signature"
    if "which the contract requires" in detail:
        return "no-checked-op"
    return "unreadable"


def grade(candidate: Path, cases: Path, source: Path) -> str:
    completed = subprocess.run(
        [sys.executable, "-B", str(TRANSLATOR), str(source), "--verify-rust", str(candidate),
         "--cases", str(cases), "--json"],
        cwd=ROOT, capture_output=True, text=True, timeout=900)
    try:
        return json.loads(completed.stdout)["status"]
    except (json.JSONDecodeError, KeyError):
        return "unparsed"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=SUMMARY, allow_abbrev=False)
    parser.add_argument("--summary", required=True, help="run-summary.json from an archived arm")
    parser.add_argument("--dev", required=True, help="development case manifest")
    parser.add_argument("--holdout", required=True, help="held-out case manifest")
    parser.add_argument("--source", help="the C source the arm translated")
    parser.add_argument("--no-run", action="store_true",
                        help="report only what the summary supports; do not compile anything")
    parser.add_argument("--contract", help="the contract the arm was given, for the API verdict")
    parser.add_argument("--json", action="store_true", help="print a machine-readable summary")
    arguments = parser.parse_args(argv)

    summary_path = Path(arguments.summary)
    if not summary_path.exists():
        print(f"grade_arm.py: error: {summary_path} is missing", file=sys.stderr)
        return 2
    rows = json.loads(summary_path.read_text())["rows"]
    absent = [row["run"] for row in rows if not row.get("candidate")]
    missing = [row["candidate"] for row in rows
               if row.get("candidate") and not Path(row["candidate"]).exists()]
    if missing:
        print(f"grade_arm.py: error: {len(missing)} saved candidate(s) missing, first {missing[0]}",
              file=sys.stderr)
        return 2
    if absent:
        print(f"note: {len(absent)} run(s) saved no candidate (runs {', '.join(map(str, absent))}); "
              f"they count in the run denominator and in no program denominator.", file=sys.stderr)
    identifiers = distinct_ids(rows)
    recorded = {row["run"]: "pass" if row["outcome"] == "passed" else row["outcome"] for row in rows}

    contract = None
    if arguments.contract:
        contract_path = Path(arguments.contract)
        if not contract_path.exists():
            print(f"grade_arm.py: error: {contract_path} is missing", file=sys.stderr)
            return 2
        contract = {row["run"]: contract_verdict(Path(row["candidate"]), contract_path)
                    for row in rows if row.get("candidate")}

    if arguments.no_run:
        payload = {"counts": counts(recorded, {}, identifiers, contract), "recorded": recorded,
                   "distinct": identifiers, "contract": contract}
        print(json.dumps(payload, indent=2) if arguments.json
              else table(rows, recorded, {}, identifiers, contract))
        return 0

    dev_path, holdout_path = Path(arguments.dev), Path(arguments.holdout)
    source = Path(arguments.source) if arguments.source else None
    for required in (dev_path, holdout_path):
        if not required.exists():
            print(f"grade_arm.py: error: {required} is missing", file=sys.stderr)
            return 2
    if source is None:
        print("grade_arm.py: error: --source is required unless --no-run is passed", file=sys.stderr)
        return 2

    # A run that saved nothing cannot be compiled: it keeps the outcome the arm recorded, so it
    # stays visible in both denominators without being graded as if a file existed.
    gradable = [row for row in rows if row.get("candidate")]
    development = {row["run"]: recorded[row["run"]] for row in rows if not row.get("candidate")}
    development.update({row["run"]: grade(Path(row["candidate"]), dev_path, source)
                        for row in gradable})
    holdout = {row["run"]: "no candidate" for row in rows if not row.get("candidate")}
    holdout.update({row["run"]: grade(Path(row["candidate"]), holdout_path, source)
                    for row in gradable})
    disagreements = [run for run in development
                     if run in identifiers
                     and (development[run] == "pass") != (recorded[run] == "pass")]

    if arguments.json:
        print(json.dumps({"counts": counts(development, holdout, identifiers, contract),
                          "development": development, "holdout": holdout, "contract": contract,
                          "distinct": identifiers, "disagreements": disagreements}, indent=2))
    else:
        print(table(rows, development, holdout, identifiers, contract))
        if disagreements:
            print()
            print(f"re-grade disagrees with the record on runs {disagreements}")
    return 1 if disagreements else 0


if __name__ == "__main__":
    raise SystemExit(main())
