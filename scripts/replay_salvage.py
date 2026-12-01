"""Ask what the truncation recovery would have done to runs that were already recorded.

An arm that ran without `--recover-fenced-truncation` threw away every reply that hit the token limit, even
when the reply had closed its one code block first. Re-running the arm costs hours of generation; the replies
themselves are still on disk, so this script replays them offline instead: for each capped run it applies the
translator's own `recovered_block` rule, builds the block if there is one, and grades it against the fixture's
explicit cases. Nothing is generated, so the answer has no sampling noise and is exactly what the flag would
have produced for these runs.

    python3 -B scripts/replay_salvage.py <arm dir> --input-c <source.c> --cases <cases.json>
"""

import argparse
import json
import sys
import tempfile
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import translator  # noqa: E402

PARTIAL = "partial text follows, unmodified:\n"
FAILURE = "\nTranslation failed: "


def partial_text(log: str) -> str:
    """The model's reply as it was cut off, without the harness's own sentences around it."""

    start = log.find(PARTIAL)
    if start < 0:
        return ""
    body = log[start + len(PARTIAL):]
    end = body.rfind(FAILURE)
    return body if end < 0 else body[:end]


def grade(code, args, baselines, directory):
    candidate = Path(directory) / "salvaged.rs"
    candidate.write_text(code)
    try:
        translator.check_explicit(args, candidate, Path(directory) / "salvaged", baselines, Path(directory))
    except translator.CandidateError:
        return "does not build"
    except translator.TranslationError as error:
        if "differs" in str(error) or "differ" in str(error):
            return "builds, disagrees with a case"
        return "builds, then failed: " + str(error).splitlines()[0][:80]
    return "builds and passes"


def replay(arm, args, baselines):
    summary_path = Path(arm) / "run-summary.json"
    summary = json.loads(summary_path.read_text())
    rows = []
    with tempfile.TemporaryDirectory(prefix="salvage-replay-") as directory:
        for row in summary.get("rows", []):
            if row.get("outcome") != "token_limit":
                continue
            log_path = Path(row.get("log") or "")
            log = log_path.read_text(errors="replace") if log_path.exists() else ""
            code = translator.recovered_block(partial_text(log))
            verdict = "no single closed block" if code is None else grade(code, args, baselines, directory)
            rows.append((row.get("run"), verdict))
    return rows


def table(rows):
    lines = ["run  verdict"]
    for number, verdict in rows:
        lines.append(f"{str(number):>3}  {verdict}")
    counts = {}
    for _, verdict in rows:
        counts[verdict] = counts.get(verdict, 0) + 1
    lines.append("")
    lines.append(f"{len(rows)} capped run(s): " + ", ".join(f"{v} {c}" for v, c in sorted(counts.items())))
    return "\n".join(lines)


def main():
    parser = argparse.ArgumentParser(description=(__doc__ or "").splitlines()[0])
    parser.add_argument("arms", nargs="+", help="arm output directories, each with a run-summary.json")
    parser.add_argument("--input-c", type=Path, required=True,
                        help="C source; resolved to an absolute path because compilation runs "
                             "in a temporary directory")
    parser.add_argument("--cases", type=Path, required=True)
    parser.add_argument("--label", default=None, help="print this instead of the directory name")
    parser.add_argument("--json", type=Path, default=None,
                        help="also write the verdicts here, so a document can quote them without a rerun")
    options = parser.parse_args()

    args = SimpleNamespace(rustc="rustc", cc="cc", build_timeout=180, timeout=30)
    cases = translator.load_cases(options.cases)
    with tempfile.TemporaryDirectory(prefix="salvage-reference-") as directory:
        directory = Path(directory)
        c_binary = directory / "reference"
        translator.build_reference(args, options.input_c.resolve(), c_binary, directory)
        baselines = [(case, translator.reference(c_binary, case, directory, args.timeout)) for case in cases]

    report = {}
    for arm in options.arms:
        rows = replay(arm, args, baselines)
        print(f"=== {options.label or Path(arm).name} ===")
        print(table(rows))
        print()
        report[options.label or Path(arm).name] = {
            "arm": str(Path(arm).resolve()),
            "capped_runs": len(rows),
            "rows": [[number, verdict] for number, verdict in rows],
        }
    if options.json:
        options.json.write_text(json.dumps(report, indent=1) + "\n")


if __name__ == "__main__":
    main()
