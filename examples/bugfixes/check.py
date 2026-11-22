"""Validate the intended behavior of standalone C/Rust bug-fix pairs."""

import argparse
from pathlib import Path
import sys
import tempfile

from translator import TranslationError, load_cases, run


ROOT = Path(__file__).resolve().parent


def build(command, cwd):
    result = run(command, cwd, timeout=60)
    if result.exit_code:
        diagnostics = result.stderr.decode(errors="replace")
        raise TranslationError(f"{command[0]} exited {result.exit_code}:\n{diagnostics}")


def matches(result, expected):
    return all(getattr(result, field) == value for field, value in expected.items())


def check_example(example, cc, rustc):
    cases = list(load_cases(example / "cases.json"))
    with tempfile.TemporaryDirectory(prefix="krabbypatty-example-") as directory:
        cwd = Path(directory)
        c_binary = cwd / "buggy"
        rust_binary = cwd / "fixed"
        build(
            [cc, "-std=c11", "-Wall", "-Wextra", "-Werror", "-fsanitize=undefined",
             "-fno-sanitize-recover=undefined", example / f"{example.name}.c", "-o", c_binary],
            cwd,
        )
        build(
            [rustc, "--edition=2021", "-D", "warnings", "-F", "unsafe-code",
             example / f"{example.name}.rs", "-o", rust_binary],
            cwd,
        )
        reproduced = []
        for index, case in enumerate(cases, 1):
            c_result = run([c_binary], cwd, stdin=case.stdin, timeout=2)
            rust_result = run([rust_binary], cwd, stdin=case.stdin, timeout=2)
            if c_result.exit_code < 0 or b"runtime error:" in c_result.stderr:
                raise TranslationError(f"C execution failed on case {index}: {c_result}")
            if not matches(rust_result, case.expected):
                raise TranslationError(
                    f"Rust case {index}, stdin={case.stdin!r}: "
                    f"expected {case.expected!r}; got {rust_result}"
                )
            if not matches(c_result, case.expected):
                reproduced.append(index)
        if not reproduced:
            raise TranslationError("no test demonstrated the documented C bug")
        if len(reproduced) == len(cases):
            raise TranslationError("no test preserved behavior shared by both versions")
    return len(cases), reproduced


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("example", nargs="?", help="one example directory name (default: all)")
    parser.add_argument("--cc", default="cc")
    parser.add_argument("--rustc", default="rustc")
    args = parser.parse_args()
    examples = sorted(path.parent for path in ROOT.glob("*/cases.json"))
    if args.example:
        examples = [path for path in examples if path.name == args.example]
    if not examples:
        parser.error("no matching examples")
    passed = 0
    for example in examples:
        try:
            total, reproduced = check_example(example, args.cc, args.rustc)
        except (OSError, TranslationError, ValueError) as error:
            print(f"{example.name}: {error}", file=sys.stderr)
            return 1
        print(f"{example.name}: Rust passed {total} cases. C differed on {reproduced}.")
        passed += total
    print(f"Verified {len(examples)} examples on {passed} cases.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
