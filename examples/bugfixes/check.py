"""Check generated Rust programs against the corpus expectations."""

import argparse
import json
from pathlib import Path
import shutil
import sys
import tempfile

from translator import CandidateError, TranslationError, load_cases, run


ROOT = Path(__file__).resolve().parent
HARDENING_ROOT = ROOT.parent / "hardening"
DEFAULT_OUTPUT_DIR = ROOT / "generated"
KANI_REPORT_NAME = "kani-report.log"


def select_examples(names, *, hardening=False, kani=False):
    root = HARDENING_ROOT if hardening else ROOT
    check_file = "proof.rs" if kani else "cases.json"
    examples = {path.parent.name: path.parent for path in sorted(root.glob(f"*/{check_file}"))}
    if not examples:
        raise ValueError("no examples have a Kani proof" if kani else "no examples found")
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


def check_kani(candidate, proof, cwd):
    report = cwd / KANI_REPORT_NAME
    with tempfile.TemporaryDirectory(prefix="kani-", dir=cwd) as directory:
        workspace = Path(directory)
        shutil.copyfile(candidate, workspace / "candidate.rs")
        shutil.copyfile(proof, workspace / "proof.rs")
        try:
            # Match the edition used to build the standalone translation.
            result = run(
                ["env", "RUSTFLAGS=--edition=2021", "kani", "proof.rs", "--harness", "verify",
                 "--exact", "--output-format=regular",
                 "-Z", "concrete-playback", "--concrete-playback=print"],
                workspace, timeout=120,
            )
        except TranslationError as error:
            report.write_text(f"Kani: {error}\n", encoding="utf-8")
            raise TranslationError(f"Kani: {error}") from error
    report.write_bytes(result.stdout + result.stderr)
    if result.exit_code:
        stdout = result.stdout.decode(errors="replace")
        stderr = result.stderr.decode(errors="replace")
        _, heading, summary = stdout.rpartition("\nSUMMARY:")
        diagnostics = heading + summary if heading else stdout
        raise CandidateError(f"Kani exited {result.exit_code}:\n{diagnostics[-4000:]}{stderr[-2000:]}")


def recheck_kani(example, candidate, rustc):
    if not candidate.is_file():
        raise TranslationError(f"missing {candidate}; generate it with examples.bugfixes.agent --kani")
    with tempfile.TemporaryDirectory(prefix=".kani-", dir=candidate.parent) as directory:
        cwd = Path(directory)
        report = cwd / KANI_REPORT_NAME
        try:
            build_rust(candidate, rustc, cwd)
        except (OSError, TranslationError) as error:
            report.write_text(f"Rust compilation failed before Kani ran.\n{error}\n", encoding="utf-8")
            raise
        else:
            check_kani(candidate, example / "proof.rs", cwd)
        finally:
            if report.is_file():
                saved_report = report.replace(candidate.with_name(KANI_REPORT_NAME))
                print(f"{example.name}: saved {saved_report}.", flush=True)


def add_verification_args(parser):
    parser.add_argument("--kani", action="store_true",
                        help="verify examples with Kani proof harnesses instead of running cases")


def verification_examples(parser, args):
    try:
        examples = select_examples(args.examples, hardening=args.hardening, kani=args.kani)
        if args.kani and not shutil.which("kani"):
            raise ValueError("Kani is required. Run cargo install --locked kani-verifier and cargo kani setup.")
        return examples
    except ValueError as error:
        parser.error(str(error))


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
    add_verification_args(parser)
    args = parser.parse_intermixed_args()
    examples = verification_examples(parser, args)

    count = passed = 0
    for example in examples:
        candidate = args.output_dir.resolve() / example.name / f"{example.name}.rs"
        try:
            if args.kani:
                recheck_kani(example, candidate, args.rustc)
                print(f"{example.name}: Kani proof passed.")
                count += 1
                continue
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
    method = "with Kani" if args.kani else f"on {passed} cases"
    print(f"Verified {count}/{len(examples)} examples {method}.")
    return int(count != len(examples))


if __name__ == "__main__":
    sys.exit(main())
