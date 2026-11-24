"""Check generated Rust programs against the corpus expectations."""

import argparse
import json
from pathlib import Path
import sys
import tempfile

from translator import CandidateError, TranslationError, load_cases, run


ROOT = Path(__file__).resolve().parent
HARDENING_ROOT = ROOT.parent / "hardening"
DEFAULT_OUTPUT_DIR = ROOT / "generated"


def select_examples(names, *, hardening=False):
    root = HARDENING_ROOT if hardening else ROOT
    examples = {path.parent.name: path.parent for path in sorted(root.glob("*/cases.json"))}
    if not examples:
        raise ValueError("no examples found")
    if not names:
        return list(examples.values())
    requested = list(dict.fromkeys(names))
    unknown = [name for name in requested if name not in examples]
    if unknown:
        raise ValueError(f"unknown example names: {', '.join(unknown)}. "
                         f"Available: {', '.join(examples)}")
    return [examples[name] for name in requested]


class RustCompileError(CandidateError):
    def __init__(self, message, suggested_source):
        super().__init__(message)
        self.suggested_source = suggested_source


def build(command, cwd):
    try:
        result = run(command, cwd, timeout=60)
    except TranslationError as error:
        raise TranslationError(f"{command[0]}: {error}") from error
    if result.exit_code:
        diagnostics = result.stderr.decode(errors="replace")[:6000]
        raise TranslationError(f"{command[0]} exited {result.exit_code}:\n{diagnostics}")


def matches(result, expected):
    return all(getattr(result, field) == value for field, value in expected.items())


def check_c(source, cases, cc, cwd, *, hardening=False):
    binary = cwd / "c_reference"
    # Trap on undefined behavior so the build can run without libubsan.
    build(
        [cc, "-std=c11", "-Wall", "-Wextra", "-Werror", "-fsanitize=undefined",
         "-fsanitize-undefined-trap-on-error", "-pthread", source, "-o", binary],
        cwd,
    )
    reproduced = []
    for index, case in enumerate(cases):
        result = run([binary], cwd, stdin=case.stdin, timeout=2)
        if result.exit_code < 0 or b"runtime error:" in result.stderr:
            raise TranslationError(f"C execution failed on {case.label}: {result}")
        if not matches(result, case.expected):
            if hardening:
                raise TranslationError(
                    f"C baseline {case.label}, stdin={case.stdin!r}: "
                    f"expected {case.expected!r}; got {result}"
                )
            reproduced.append(index)
    if hardening:
        return reproduced
    if not reproduced:
        raise TranslationError("no test demonstrated the documented C bug")
    if len(reproduced) == len(cases):
        raise TranslationError("no baseline case matched the intended behavior in C")
    return reproduced


def rust_diagnostics(stderr):
    rendered = []
    errors = []
    for line in stderr.decode(errors="replace").splitlines():
        try:
            diagnostic = json.loads(line)
        except json.JSONDecodeError:
            rendered.append(line)
            continue
        if isinstance(diagnostic, dict):
            rendered.append(diagnostic.get("rendered") or diagnostic.get("message") or line)
            if diagnostic.get("level") == "error":
                errors.append(diagnostic)
    return "\n".join(rendered)[:6000], errors


def suggested_source(candidate, errors):
    # Apply one self-contained edit. Multipart suggestions need all their
    # spans, so leave them for the model rather than applying part of one.
    source = candidate.read_bytes()
    for diagnostic in errors:
        code = (diagnostic.get("code") or {}).get("code")
        for child in diagnostic.get("children", []):
            if len(child["spans"]) != 1:
                continue
            span = child["spans"][0]
            replacement = span.get("suggested_replacement")
            if span["file_name"] != str(candidate) or replacement is None:
                continue
            start, end = span["byte_start"], span["byte_end"]
            # rustc marks missing trait imports as MaybeIncorrect even when
            # the proposed edit just brings a standard I/O trait into scope.
            io_trait_import = (
                code == "E0599" and start == end
                and span.get("suggestion_applicability") == "MaybeIncorrect"
                and replacement.strip() in (
                    "use std::io::BufRead;", "use std::io::Read;",
                    "use std::io::Seek;", "use std::io::Write;",
                )
            )
            if span.get("suggestion_applicability") != "MachineApplicable" and not io_trait_import:
                continue
            if 0 <= start <= end <= len(source) and source[start:end] != replacement.encode():
                return (source[:start] + replacement.encode() + source[end:]).decode()
    return None


def build_rust(candidate, rustc, cwd):
    binary = cwd / "fixed"
    try:
        result = run(
            [rustc, "--edition=2021", "--error-format=json", "-F", "unsafe-code",
             candidate, "-o", binary], cwd, timeout=60,
        )
    except TranslationError as error:
        raise CandidateError(f"{rustc}: {error}") from error
    if result.exit_code:
        rendered, errors = rust_diagnostics(result.stderr)
        raise RustCompileError(f"{rustc} exited {result.exit_code}:\n{rendered}",
                               suggested_source(candidate, errors))
    return binary


def check_rust(binary, cases, cwd):
    for case in cases:
        try:
            result = run([binary], cwd, stdin=case.stdin, timeout=2)
        except TranslationError as error:
            raise CandidateError(f"{case.label}, stdin={case.stdin!r}: {error}") from error
        if not matches(result, case.expected):
            raise CandidateError(
                f"{case.label}, stdin={case.stdin!r}: expected {case.expected!r}; got {result}"
            )


def check_example(example, candidate, cc, rustc, *, hardening=False):
    if not candidate.is_file():
        raise TranslationError(f"missing {candidate}; generate it with examples.bugfixes.agent")
    cases = list(load_cases(example / "cases.json"))
    with tempfile.TemporaryDirectory(prefix="krabbypatty-example-") as directory:
        cwd = Path(directory)
        reproduced = check_c(example / f"{example.name}.c", cases, cc, cwd,
                             hardening=hardening)
        binary = build_rust(candidate, rustc, cwd)
        check_rust(binary, cases, cwd)
    return len(cases), [index + 1 for index in reproduced]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("examples", metavar="EXAMPLE", nargs="*",
                        help="example directory names (default: all)")
    parser.add_argument("--hardening", action="store_true", help="select the hardening examples")
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR,
                        help="directory of generated examples")
    parser.add_argument("--cc", default="cc")
    parser.add_argument("--rustc", default="rustc")
    args = parser.parse_intermixed_args()
    try:
        examples = select_examples(args.examples, hardening=args.hardening)
    except ValueError as error:
        parser.error(str(error))

    count = passed = 0
    for example in examples:
        candidate = args.output_dir.resolve() / example.name / f"{example.name}.rs"
        try:
            total, reproduced = check_example(example, candidate, args.cc, args.rustc,
                                              hardening=args.hardening)
        except (OSError, TranslationError, ValueError) as error:
            print(f"{example.name}: {error}", file=sys.stderr)
            continue
        if args.hardening:
            print(f"{example.name}: C and Rust passed {total} cases.")
        else:
            print(f"{example.name}: Rust passed {total} cases. C differed on {reproduced}.")
        count += 1
        passed += total
    print(f"Verified {count}/{len(examples)} examples on {passed} cases.")
    return int(count != len(examples))


if __name__ == "__main__":
    sys.exit(main())
