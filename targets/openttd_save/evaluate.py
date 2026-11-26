"""Bipartite differential harness for the OpenTTD save-container scanner.

The C oracle and the Rust candidate receive identical raw savegame bytes on
stdin.  A sanitizer fault in C plus a structured rejection in Rust is a
security win, not a differential failure.  See README.md for the full policy.
"""

import argparse
import importlib.util
import json
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SANITIZER_MARKERS = ("AddressSanitizer", "runtime error:", "AddressSanitizer: ")


def load_fixtures(path, suite=None):
    spec = importlib.util.spec_from_file_location("fixtures", path)
    assert spec is not None and spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.build_fixtures(suite)


def run(binary, payload, timeout):
    try:
        process = subprocess.run([str(binary)], input=payload,
                                 capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        return {"exit": None, "stdout": b"", "stderr": b"",
                "timeout": True, "sanitizer": False}
    stderr = process.stderr.decode("utf-8", "replace")
    return {"exit": process.returncode, "stdout": process.stdout,
            "stderr": process.stderr, "timeout": False,
            "sanitizer": any(marker in stderr for marker in SANITIZER_MARKERS)}


def build(binary, source, cc, rustc, cwd):
    if source.suffix == ".c":
        command = [cc, "-std=c11", "-O0", "-g", "-fsanitize=address,undefined",
                   "-fno-sanitize-recover=undefined", str(source), "-o", str(binary)]
    else:
        command = [rustc, "--edition=2021", str(source), "-o", str(binary)]
    result = subprocess.run(command, capture_output=True, text=True, cwd=cwd)
    if result.returncode:
        raise RuntimeError(f"build failed for {source}:\n{result.stderr}")


def classify(c_result, r_result):
    if (r_result["timeout"] or r_result["exit"] == 101
            or b"panicked at" in r_result["stderr"]):
        return "rust_robustness_bug"
    r_rejection = r_result["exit"] == 0 and r_result["stdout"].startswith(b"error ")
    c_fault = (c_result["timeout"] or c_result["sanitizer"]
               or c_result["exit"] is None or c_result["exit"] < 0
               or c_result["exit"] > 0)
    if c_fault:
        return "security_win" if r_rejection else "oracle_fault_unmatched"
    if c_result["stdout"] == r_result["stdout"]:
        return "true_equivalence"
    if r_rejection:
        return "latent_hardened"
    return "functional_bug"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--candidate", type=Path, default=HERE / "candidate.rs")
    parser.add_argument("--fixtures", type=Path, default=HERE / "generate_fixtures.py")
    parser.add_argument("--suite", choices=("dev", "hidden", "all"), default="dev",
                        help="dev fixtures are visible; hidden fixtures are scored only")
    parser.add_argument("--output", type=Path, default=None)
    parser.add_argument("--cc", default="cc")
    parser.add_argument("--rustc", default="rustc")
    parser.add_argument("--timeout", type=int, default=10)
    parser.add_argument("--score-only", action="store_true",
                        help="score a model candidate without failing on expected verdicts")
    args = parser.parse_args()

    output = args.output or HERE / f"results-{args.suite}.jsonl"
    selected = None if args.suite == "all" else args.suite
    fixtures = load_fixtures(args.fixtures.resolve(), selected)
    rows = []
    with __import__("tempfile").TemporaryDirectory(prefix="kp-bipartite-") as directory:
        cwd = Path(directory)
        oracle = cwd / "oracle"
        candidate = cwd / "candidate"
        build(oracle, HERE / "save_scan.c", args.cc, args.rustc, cwd)
        build(candidate, args.candidate.resolve(), args.cc, args.rustc, cwd)
        for name, payload, expected, suite in fixtures:
            c_result = run(oracle, payload, args.timeout)
            r_result = run(candidate, payload, args.timeout)
            actual = classify(c_result, r_result)
            rows.append({
                "fixture": name,
                "suite": suite,
                "expected": expected,
                "actual": actual,
                "match": expected == actual,
                "c_exit": c_result["exit"],
                "r_exit": r_result["exit"],
                "c_sanitizer": c_result["sanitizer"],
                "c_stdout": c_result["stdout"].decode("utf-8", "replace"),
                "r_stdout": r_result["stdout"].decode("utf-8", "replace"),
            })

    with output.open("w", encoding="utf-8") as stream:
        for row in rows:
            stream.write(json.dumps(row, sort_keys=True) + "\n")

    print(f"{'fixture':28} {'expected':20} {'actual':22} match")
    for row in rows:
        print(f"{row['fixture']:28} {row['expected']:20} {row['actual']:22} "
              f"{'yes' if row['match'] else 'NO'}")
    print(f"Results: {output}")
    if args.score_only:
        return 0
    return 0 if all(row["match"] for row in rows) else 1


if __name__ == "__main__":
    sys.exit(main())
