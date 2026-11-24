"""Recheck generated hardening examples with Kani and save their reports."""

import argparse
import json
from pathlib import Path
import shutil
import sys
import tempfile

from translator import CandidateError, TranslationError, run


ROOT = Path(__file__).resolve().parent
DEFAULT_OUTPUT_DIR = ROOT / "generated-kani"
KANI_REPORT_NAME = "kani-report.log"


def select_examples(names):
    examples = {path.parent.name: path.parent for path in sorted(ROOT.glob("*/proof.rs"))}
    if not examples:
        raise ValueError("no examples have a Kani proof")
    if not names:
        return list(examples.values())
    requested = list(dict.fromkeys(names))
    unknown = [name for name in requested if name not in examples]
    if unknown:
        raise ValueError(f"unknown example names: {', '.join(unknown)}. "
                         f"Examples with Kani proofs: {', '.join(examples)}")
    return [examples[name] for name in requested]


class RustCompileError(CandidateError):
    def __init__(self, message, suggested_source):
        super().__init__(message)
        self.suggested_source = suggested_source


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
        raise TranslationError(f"missing {candidate}. Generate it with ./translate.sh {example.name}")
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
    parser.add_argument("examples", metavar="EXAMPLE", nargs="*",
                        help="example directory names (default: all with Kani proofs)")
    parser.add_argument("--output-dir", type=Path, default=DEFAULT_OUTPUT_DIR,
                        help="directory for verified Rust programs, briefs, and Kani reports")
    parser.add_argument("--rustc", default="rustc")
    # Continue accepting flags from the former corpus and verification selectors.
    parser.add_argument("--hardening", "--kani", action="store_true", help=argparse.SUPPRESS)


def verification_examples(parser, args):
    try:
        examples = select_examples(args.examples)
        if not shutil.which("kani"):
            raise ValueError("Kani is required. Run cargo install --locked kani-verifier and cargo kani setup.")
        return examples
    except ValueError as error:
        parser.error(str(error))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    add_verification_args(parser)
    args = parser.parse_intermixed_args()
    examples = verification_examples(parser, args)

    passed = 0
    output_dir = args.output_dir.resolve()
    for example in examples:
        candidate = output_dir / example.name / f"{example.name}.rs"
        try:
            recheck_kani(example, candidate, args.rustc)
        except (OSError, TranslationError, ValueError) as error:
            print(f"{example.name}: {error}", file=sys.stderr)
            continue
        print(f"{example.name}: Kani proof passed.")
        passed += 1
    print(f"Verified {passed}/{len(examples)} examples with Kani.")
    return int(passed != len(examples))


if __name__ == "__main__":
    sys.exit(main())
