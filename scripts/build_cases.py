#!/usr/bin/env python3
"""Turn declared inputs into case manifests whose expected output came from the reference itself.

Every rate in this harness was one fixture, because a fixture needs three things and only
`checked_divide` had them: inputs, expected output, and a reference translation that proves the
fixture is passable at all. Hand-writing expected output is how a fixture quietly asks for something
no correct translation produces, and a zero pass rate then means nothing.

This script builds the first two from the C reference, compiled with the same flags the validator
uses, so the expected bytes are the reference's own behaviour rather than a transcription of it. The
third, `reference.rs`, is still written by hand and checked by `scripts/check_fixture.py`: a fixture
nobody has passed is not evidence about a model.

Inputs are declared, not generated, because a generated stream needs a grammar per example and a
grammar that is wrong produces a fixture that is wrong. Declaring three to five inputs per split by
hand is cheap; declaring expected output by hand is not.

    python3 -B scripts/build_cases.py --source examples/C_source_files/bitmap_flags/bitmap_flags.c \
        --cases examples/C_source_files/bitmap_flags/cases.json --out tests/fixtures/bitmap_flags
"""

from __future__ import annotations

import argparse
import json
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# The validator's own flags: an expected byte that only appears under different flags is a fixture
# that grades the compiler's settings instead of the translation.
C_FLAGS = ["-std=c11", "-O0", "-g", "-fsanitize=undefined",
           "-fno-sanitize-recover=undefined", "-pthread"]
MINIMUM_CASES = 3
# Compiled references have to outlive the runner that closes over them.
_KEEPALIVE: list = []
SPLITS = (("dev", "development", "dev.json"), ("holdout", "holdout", "holdout.json"))


def as_field(name: str, value: bytes) -> dict:
    """Write text as text and anything else as hex, so bytes survive the round trip.

    Empty output is left out on purpose: the loader treats a missing stream as empty, and a case whose
    expectation was "nothing was written" should not carry a field that looks like a written nothing.
    """

    if not value:
        return {}
    try:
        return {name: value.decode("utf-8")}
    except UnicodeDecodeError:
        return {f"{name}_hex": value.hex()}


def reference_runner(source: Path):
    """Compile the C reference once and answer each input with what it actually printed."""

    directory = tempfile.TemporaryDirectory(prefix="hermes-cases-")
    binary = Path(directory.name) / "reference"
    compiled = subprocess.run(["clang", *C_FLAGS, "-o", str(binary), str(source)],
                              capture_output=True, text=True, timeout=300)
    if compiled.returncode != 0:
        raise SystemExit(f"clang refused {source}:\n{compiled.stderr.strip()[:800]}")

    def run(stdin: bytes) -> tuple[bytes, bytes, int]:
        completed = subprocess.run([str(binary)], input=stdin, capture_output=True, timeout=120)
        return completed.stdout, completed.stderr, completed.returncode

    _KEEPALIVE.append(directory)
    return run


def build(cases_path: Path, out_dir: Path, runner=None) -> dict:
    cases_path, out_dir = Path(cases_path), Path(out_dir)
    document = json.loads(cases_path.read_text(encoding="utf-8"))
    splits = {}
    for key, label, _ in SPLITS:
        declared = document.get(key)
        if not isinstance(declared, list) or len(declared) < MINIMUM_CASES:
            raise SystemExit(f"{cases_path}: {label} needs at least {MINIMUM_CASES} inputs")
        for index, item in enumerate(declared, 1):
            if not isinstance(item, str):
                raise SystemExit(f"{cases_path}: {label} case {index} must be a string of stdin bytes")
        seen = {}
        for index, item in enumerate(declared, 1):
            if item in seen:
                raise SystemExit(f"{cases_path}: {label} case {index} repeats {label} case {seen[item]}")
            seen[item] = index
        splits[key] = declared

    development = splits["dev"]
    for index, item in enumerate(splits["holdout"], 1):
        if item in development:
            raise SystemExit(
                f"{cases_path}: holdout case {index} repeats a development input; "
                "a shared input is a leaked case, and the fix is a different input, not a filter")

    if runner is None:
        raise SystemExit("build() needs a runner; main() supplies the compiled reference")

    written = {}
    for key, _, filename in SPLITS:
        manifest = []
        for index, item in enumerate(splits[key], 1):
            stdout, stderr, code = runner(item.encode("utf-8"))
            entry = {"stdin": item}
            entry.update(as_field("stdout", stdout))
            entry.update(as_field("stderr", stderr))
            if code != 0:
                entry["exit_code"] = code
            manifest.append(entry)
        out_dir.mkdir(parents=True, exist_ok=True)
        target = out_dir / filename
        target.write_text(json.dumps(manifest, indent=1) + "\n", encoding="utf-8")
        written[key] = (target, len(manifest))
    return written


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(
        description="Build dev and held-out case manifests from a C reference.")
    parser.add_argument("--source", required=True, type=Path, help="the C reference to run")
    parser.add_argument("--cases", required=True, type=Path, help="declared dev and holdout inputs")
    parser.add_argument("--out", required=True, type=Path, help="fixture directory to write")
    arguments = parser.parse_args(argv)

    runner = reference_runner(arguments.source)
    written = build(arguments.cases, arguments.out, runner=runner)
    for key, (target, count) in written.items():
        print(f"{key}: {count} case(s) -> {target}")
    print("now write reference.rs and prove the fixture with scripts/check_fixture.py")
    return 0


if __name__ == "__main__":
    sys.exit(main())
